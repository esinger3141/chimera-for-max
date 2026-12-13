//! Text to speech for `chimera~`: text (English, Turkish, Finnish) or IPA → phrases → a gestural
//! plan, and where each word falls in it, as the web app's `src/ui/speech.ts` and `words.ts` and
//! the plugin's `speech.rs` do. Planning allocates: Max's main or scheduler thread, never audio.

use std::io::Read;
use std::sync::OnceLock;

use chimera::anatomy::human::BodyMix;
use chimera::phonetics::english::{EnglishG2P, Phrase};
use chimera::phonetics::ipa::tokenize_ipa;
use chimera::phonetics::planner::{self, PhraseInput, PlanOptions, plan_phrases};
use chimera::phonetics::{Intonation, Plan, finnish, turkish};

/// The pronouncing dictionary, parsed once (the plugin's `g2p()`).
pub(crate) fn g2p() -> &'static EnglishG2P {
    static G2P: OnceLock<EnglishG2P> = OnceLock::new();
    G2P.get_or_init(|| {
        static GZ: &[u8] = include_bytes!("../../../public/data/cmudict.txt.gz");
        let mut text = String::new();
        let mut g = EnglishG2P::new();
        // without the dictionary the letter-to-sound rules still speak
        if flate2::read::GzDecoder::new(GZ).read_to_string(&mut text).is_ok() {
            g.load_dict(&text);
        }
        g
    })
}

/// Load the dictionary now rather than on the first `speak` (it takes a moment).
pub fn warm() {
    g2p();
}

/// The language words are read in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Turkish,
    Finnish,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        match s {
            "en" | "english" => Some(Lang::English),
            "tr" | "turkish" => Some(Lang::Turkish),
            "fi" | "finnish" => Some(Lang::Finnish),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        ["en", "tr", "fi"][self as usize]
    }

    /// The engine's lyric reader for this language.
    pub fn lyrics(self) -> chimera::phonetics::syllables::Lang {
        use chimera::phonetics::syllables::Lang as L;
        [L::En, L::Tr, L::Fi][self as usize]
    }
}

/// A word and its span in the plan's time (s).
#[derive(Clone, Debug, PartialEq)]
pub struct WordSpan {
    pub text: String,
    pub t0: f64,
    pub t1: f64,
}

/// A planned utterance.
pub struct Utterance {
    pub plan: Plan,
    pub words: Vec<WordSpan>,
}

/// The website's `ipaToPhrases`: `|`, `.`, `?` and `!` separate phrases.
fn ipa_phrases(text: &str) -> Vec<Phrase> {
    text.split(['|', '.', '?', '!']).map(str::trim).filter(|p| !p.is_empty()).map(|p| Phrase { segments: tokenize_ipa(p), intonation: Intonation::Statement, pause: 0.3, words: Vec::new() }).collect()
}

/// Plan `text` (IPA if `ipa`, else words in `lang`) at pitch `f0` and speed `rate`; None if there is
/// nothing to say.
pub fn plan(text: &str, ipa: bool, lang: Lang, body: BodyMix, f0: f64, rate: f64) -> Option<Utterance> {
    let phrases = if ipa {
        ipa_phrases(text)
    } else {
        match lang {
            Lang::English => g2p().to_phrases(text),
            Lang::Turkish => turkish::to_phrases(text),
            Lang::Finnish => finnish::to_phrases(text),
        }
    };
    if phrases.iter().all(|p| p.segments.is_empty()) {
        return None;
    }
    let input: Vec<PhraseInput> = phrases.iter().map(|p| PhraseInput { segments: p.segments.clone(), intonation: Some(p.intonation), pause: Some(p.pause) }).collect();
    let english_speech = ipa || lang == Lang::English;
    let plan = plan_phrases(&input, &PlanOptions { body, t0: 0.0, rate: Some(rate), f0: Some(f0), english_speech, ..Default::default() });
    let words = word_spans(&phrases, &plan);
    Some(Utterance { plan, words })
}

/// words.ts → wordSpans: each word from its first planned segment's start to its last's end. A
/// word ends at a segment marked `word_end` or at its phrase's end; without written words (IPA),
/// a word is shown as its IPA.
fn word_spans(phrases: &[Phrase], plan: &Plan) -> Vec<WordSpan> {
    let mut out = Vec::new();
    let mut j = 0;
    for p in phrases {
        let (mut wi, mut t0, mut ipa) = (0, None, String::new());
        for (i, s) in p.segments.iter().enumerate() {
            // a diphthong plans as its two vowels
            let n = planner::expand(&s.ipa).map_or(1, |e| e.len());
            let (first, last) = (plan.segments.get(j), plan.segments.get(j + n - 1));
            j += n;
            let (Some(first), Some(last)) = (first, last) else {
                continue;
            };
            let start = *t0.get_or_insert(first.t0);
            ipa.push_str(&s.ipa);
            if s.word_end == Some(true) || i == p.segments.len() - 1 {
                out.push(WordSpan { text: p.words.get(wi).cloned().unwrap_or_else(|| ipa.clone()), t0: start, t1: last.t1 });
                wi += 1;
                t0 = None;
                ipa.clear();
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_words_are_planned_in_order() {
        let u = plan("Hello, can you hear me?", false, Lang::English, BodyMix::MALE, 110.0, 1.0).unwrap();
        let w: Vec<&str> = u.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(w.iter().map(|s| s.to_lowercase()).collect::<Vec<_>>(), ["hello", "can", "you", "hear", "me"]);
        assert!(u.words.windows(2).all(|p| p[0].t0 < p[1].t0 && p[0].t1 <= p[1].t1 + 1e-9));
        assert!(u.plan.end >= u.words.last().unwrap().t1 && !u.plan.gestures.is_empty());
    }

    #[test]
    fn ipa_and_other_languages_plan_too() {
        assert!(plan("həˈloʊ", true, Lang::English, BodyMix::MALE, 110.0, 1.0).is_some());
        assert!(plan("merhaba", false, Lang::Turkish, BodyMix::FEMALE, 200.0, 1.0).is_some());
        assert!(plan("hyvää päivää", false, Lang::Finnish, BodyMix::MALE, 110.0, 1.2).is_some());
        assert!(plan("   ", false, Lang::English, BodyMix::MALE, 110.0, 1.0).is_none());
    }
}
