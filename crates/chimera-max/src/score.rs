//! A MusicXML score for `chimera~` to sing by itself: one part's notes (pitches, rhythms, ties,
//! rests), its tempo, the lyrics of one verse, and staff text that sets the voice
//! ("jaw 1.2 breathiness 0.4"), turned into a timeline of note-ons, note-offs and settings in
//! seconds, and the syllables the engine's [`Singer`](chimera::control::singer::Singer) sings
//! them with, one per note-on.
//!
//! - A note with no lyric continues the previous syllable's vowel at its own pitch (melisma).
//! - A note whose lyric has several syllables ("hello", "hel-lo") sings them all within the
//!   note: each but the last gets a short slot, the last holds to the note's end.
//! - A word sung across notes ("hel" begin, "lo" end) is read as the whole word, so the
//!   dictionary pronounces it, then split back one syllable a note.
//! - Notes that follow one another without a rest are sung legato.
//!
//! Left out: repeats and jumps (the score plays straight through), grace notes, every voice but
//! the part's first, and chord notes but the first of each chord. Planning allocates: Max's
//! main or scheduler thread, never audio.

use std::io::Read;

use chimera::anatomy::human::ArticKey;
use chimera::phonetics::Syllable;
use chimera::phonetics::sing::LiveSyllable;
use chimera::phonetics::syllables::{Lang, lyrics_in};
use chimera::phonetics::mandarin::MandarinLexicon;

use crate::SOURCE_NAMES;

/// What happens at a moment in the score.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// staff text: parameters to set (name, value)
    Set(Vec<(String, f64)>),
    /// a key goes down: sing syllable `syllable` (the singer's list index); `text` is the
    /// syllable as written (None for a melisma)
    On { midi: u8, velocity: f64, syllable: usize, text: Option<String> },
    /// the key goes up
    Off { midi: u8 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// seconds from the score's start, at its written tempo
    pub t: f64,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub struct Measure {
    /// as the score numbers it ("1", "12", "X1")
    pub number: String,
    pub t: f64,
}

/// A score read and planned for singing.
pub struct Score {
    pub title: String,
    pub part: String,
    pub parts: Vec<String>,
    pub measures: Vec<Measure>,
    /// in time order; at the same time, settings come first, then note-ons, then note-offs (a
    /// note-on before the note-off it follows is what makes them legato)
    pub events: Vec<Event>,
    /// the singer's lyrics: one per note-on, in order
    pub syllables: Vec<LiveSyllable>,
    pub notes: usize,
    /// staff text and lyrics it couldn't use, to tell the user
    pub warnings: Vec<String>,
    /// seconds, at the written tempo
    pub length: f64,
}

/// MuseScore, Finale, Sibelius and Dorico all write a <!DOCTYPE> line, which roxmltree refuses
/// unless asked.
const XML: roxmltree::ParsingOptions = roxmltree::ParsingOptions { allow_dtd: true, nodes_limit: u32::MAX };

/// The longest a syllable but the last gets when several share one note (s, written tempo).
const SYLLABLE_SLOT: f64 = 0.16;
/// The velocity of a note with no dynamics written (the singer's full breath).
const DEFAULT_VELOCITY: f64 = 96.0;

/// Read a MusicXML file: `.musicxml` / `.xml` (text) or `.mxl` (compressed).
pub fn read_file(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read: {path}: {e}"))?;
    if bytes.starts_with(b"PK") {
        return read_mxl(&bytes).map_err(|e| format!("read: {path}: {e}"));
    }
    String::from_utf8(bytes).map_err(|_| format!("read: {path}: not UTF-8 text (is it MusicXML?)"))
}

/// The score inside an `.mxl`: META-INF/container.xml names it.
fn read_mxl(bytes: &[u8]) -> Result<String, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("not a readable .mxl ({e})"))?;
    let mut entry = |name: &str| -> Result<String, String> {
        let mut f = zip.by_name(name).map_err(|_| format!("no {name} inside"))?;
        let mut s = String::new();
        f.read_to_string(&mut s).map_err(|e| format!("{name}: {e}"))?;
        Ok(s)
    };
    let container = entry("META-INF/container.xml")?;
    let doc = roxmltree::Document::parse_with_options(&container, XML).map_err(|e| format!("container.xml: {e}"))?;
    let root = doc.descendants().find(|n| n.has_tag_name("rootfile")).and_then(|n| n.attribute("full-path")).ok_or("container.xml names no score")?;
    entry(root)
}

fn child<'a>(n: roxmltree::Node<'a, 'a>, tag: &str) -> Option<roxmltree::Node<'a, 'a>> {
    n.children().find(|c| c.has_tag_name(tag))
}

fn child_text<'a>(n: roxmltree::Node<'a, 'a>, tag: &str) -> Option<&'a str> {
    child(n, tag).and_then(|c| c.text()).map(str::trim)
}

fn child_num(n: roxmltree::Node, tag: &str) -> Option<f64> {
    child_text(n, tag).and_then(|t| t.parse().ok())
}

/// A note as the part has it, in quarter notes.
#[derive(Clone, Debug)]
struct RawNote {
    start: f64,
    dur: f64,
    /// None: a rest
    midi: Option<u8>,
    tie_start: bool,
    tie_stop: bool,
    lyric: Option<Lyric>,
    velocity: f64,
}

#[derive(Clone, Debug)]
struct Lyric {
    syllabic: Syllabic,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Syllabic {
    Single,
    Begin,
    Middle,
    End,
}

/// Staff text at a position (quarters).
struct Words {
    at: f64,
    text: String,
    measure: String,
}

/// Every name staff text may set, with the number it takes.
fn settable(name: &str) -> Option<&'static str> {
    if let Some(k) = ArticKey::from_name(name) {
        return Some(ArticKey::NAMES[k as usize]);
    }
    if let Some(n) = SOURCE_NAMES.iter().find(|n| **n == name) {
        return Some(n);
    }
    match name {
        "tipFree" | "tipfree" => Some("tipFree"),
        "bend" => Some("bend"),
        _ => None,
    }
}

/// Staff text → settings: "jaw 1.2 breathiness 0.4", also "jaw=1.2, breathiness: 0.4". Text
/// that names no parameter ("dolce", "Allegro") is not for chimera~: None, and no warning.
fn settings_in(text: &str) -> Option<(Vec<(String, f64)>, Vec<String>)> {
    let tokens: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == '=' || c == ',' || c == ':' || c == ';').filter(|t| !t.is_empty()).collect();
    if !tokens.iter().any(|t| settable(t).is_some()) {
        return None;
    }
    let (mut out, mut bad) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < tokens.len() {
        match (settable(tokens[i]), tokens.get(i + 1).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite())) {
            (Some(name), Some(v)) => {
                out.push((name.to_string(), v));
                i += 2;
            }
            (Some(name), None) => {
                bad.push(format!("'{name}' has no number"));
                i += 1;
            }
            (None, v) => {
                bad.push(format!("'{}' is not a parameter", tokens[i]));
                // its number goes with it
                i += if v.is_some() { 2 } else { 1 };
            }
        }
    }
    Some((out, bad))
}

/// Seconds at a position, through the tempo changes (quarter, bpm), sorted, the first at 0.
fn seconds(tempi: &[(f64, f64)], q: f64) -> f64 {
    let mut t = 0.0;
    for (i, &(at, bpm)) in tempi.iter().enumerate() {
        let end = tempi.get(i + 1).map_or(f64::INFINITY, |n| n.0);
        if q <= at {
            break;
        }
        t += (q.min(end) - at) * 60.0 / bpm;
    }
    t
}

/// Plan a score from MusicXML text. `part`: 1-based, None for the first part with lyrics (or the
/// first part). `verse`: which lyric line (1 the first).
pub fn plan(xml: &str, part: Option<usize>, verse: usize, lang: Lang) -> Result<Score, String> {
    let doc = roxmltree::Document::parse_with_options(xml, XML).map_err(|e| format!("not MusicXML: {e}"))?;
    let root = doc.root_element();
    if root.has_tag_name("score-timewise") {
        return Err("a timewise MusicXML score: export it as partwise (MuseScore does)".into());
    }
    if !root.has_tag_name("score-partwise") {
        return Err(format!("not a MusicXML score (it starts <{}>)", root.tag_name().name()));
    }
    let title = child(root, "work").and_then(|w| child_text(w, "work-title")).or_else(|| child_text(root, "movement-title")).unwrap_or("").to_string();
    let names: Vec<(String, String)> = root
        .descendants()
        .filter(|n| n.has_tag_name("score-part"))
        .map(|n| (n.attribute("id").unwrap_or("").to_string(), child_text(n, "part-name").unwrap_or("").to_string()))
        .collect();
    let parts: Vec<roxmltree::Node> = root.children().filter(|n| n.has_tag_name("part")).collect();
    if parts.is_empty() {
        return Err("the score has no parts".into());
    }
    let index = match part {
        Some(p) if p >= 1 && p <= parts.len() => p - 1,
        Some(p) => return Err(format!("part {p}: the score has {} part(s)", parts.len())),
        None => parts.iter().position(|p| p.descendants().any(|n| n.has_tag_name("lyric"))).unwrap_or(0),
    };
    let pnode = parts[index];
    let pid = pnode.attribute("id").unwrap_or("");
    let part_name = names.iter().find(|(id, _)| id == pid).map(|(_, n)| n.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("part {}", index + 1));
    let part_list: Vec<String> = parts.iter().enumerate().map(|(i, p)| names.iter().find(|(id, _)| Some(id.as_str()) == p.attribute("id")).map(|(_, n)| n.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("part {}", i + 1))).collect();

    // ---- walk the part's measures in quarter notes
    let mut raw: Vec<RawNote> = Vec::new();
    let mut words: Vec<Words> = Vec::new();
    let mut tempi: Vec<(f64, f64)> = Vec::new();
    let mut measures: Vec<(String, f64)> = Vec::new();
    let mut divisions = 1.0;
    let mut start = 0.0;
    let mut voice: Option<String> = None;
    let mut velocity = DEFAULT_VELOCITY;
    let mut warnings = Vec::new();
    for m in pnode.children().filter(|n| n.has_tag_name("measure")) {
        let number = m.attribute("number").unwrap_or("").to_string();
        measures.push((number.clone(), start));
        let (mut pos, mut end, mut last_start) = (start, start, start);
        for el in m.children().filter(|n| n.is_element()) {
            match el.tag_name().name() {
                "attributes" => {
                    if let Some(d) = child_num(el, "divisions").filter(|d| *d > 0.0) {
                        divisions = d;
                    }
                }
                "backup" => pos -= child_num(el, "duration").unwrap_or(0.0) / divisions,
                "forward" => pos += child_num(el, "duration").unwrap_or(0.0) / divisions,
                "sound" => {
                    if let Some(t) = el.attribute("tempo").and_then(|t| t.parse().ok()).filter(|t: &f64| *t > 0.0) {
                        tempi.push((pos, t));
                    }
                }
                "direction" => {
                    let text: Vec<&str> = el.descendants().filter(|n| n.has_tag_name("words")).filter_map(|n| n.text()).collect();
                    if !text.is_empty() {
                        words.push(Words { at: pos, text: text.join(" "), measure: number.clone() });
                    }
                    if let Some(s) = child(el, "sound") {
                        if let Some(t) = s.attribute("tempo").and_then(|t| t.parse().ok()).filter(|t: &f64| *t > 0.0) {
                            tempi.push((pos, t));
                        }
                        if let Some(d) = s.attribute("dynamics").and_then(|t| t.parse::<f64>().ok()) {
                            velocity = (d * 0.9).clamp(1.0, 127.0);
                        }
                    }
                    // a metronome mark with no <sound tempo>: its beats a minute
                    if child(el, "sound").and_then(|s| s.attribute("tempo")).is_none() {
                        if let Some(mm) = el.descendants().find(|n| n.has_tag_name("metronome")) {
                            let per = child_num(mm, "per-minute");
                            let unit = child_text(mm, "beat-unit").map(|u| match u {
                                "whole" => 4.0,
                                "half" => 2.0,
                                "eighth" => 0.5,
                                "16th" => 0.25,
                                _ => 1.0,
                            });
                            let dotted = child(mm, "beat-unit-dot").is_some();
                            if let (Some(per), Some(unit)) = (per, unit) {
                                tempi.push((pos, per * unit * if dotted { 1.5 } else { 1.0 }));
                            }
                        }
                    }
                }
                "note" => {
                    if child(el, "grace").is_some() {
                        continue;
                    }
                    let dur = child_num(el, "duration").unwrap_or(0.0) / divisions;
                    let chord = child(el, "chord").is_some();
                    let at = if chord { last_start } else { pos };
                    if !chord {
                        last_start = pos;
                        pos += dur;
                    }
                    end = f64::max(end, pos);
                    let v = child_text(el, "voice").unwrap_or("1").to_string();
                    let v0 = voice.get_or_insert_with(|| v.clone());
                    if chord || *v0 != v {
                        continue;
                    }
                    if let Some(d) = el.attribute("dynamics").and_then(|t| t.parse::<f64>().ok()) {
                        velocity = (d * 0.9).clamp(1.0, 127.0);
                    }
                    let midi = child(el, "pitch").and_then(|p| {
                        let step = match child_text(p, "step")? {
                            "C" => 0,
                            "D" => 2,
                            "E" => 4,
                            "F" => 5,
                            "G" => 7,
                            "A" => 9,
                            "B" => 11,
                            _ => return None,
                        };
                        let alter = child_num(p, "alter").unwrap_or(0.0).round() as i32;
                        let octave = child_num(p, "octave")? as i32;
                        Some((12 * (octave + 1) + step + alter).clamp(0, 127) as u8)
                    });
                    let ties: Vec<&str> = el.children().filter(|c| c.has_tag_name("tie")).filter_map(|c| c.attribute("type")).collect();
                    let lyric = el
                        .children()
                        .filter(|c| c.has_tag_name("lyric"))
                        .find(|l| l.attribute("number").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1) == verse)
                        .and_then(|l| {
                            let text: Vec<&str> = l.children().filter(|c| c.has_tag_name("text")).filter_map(|c| c.text()).map(str::trim).filter(|t| !t.is_empty()).collect();
                            if text.is_empty() {
                                return None;
                            }
                            let syllabic = match child_text(l, "syllabic") {
                                Some("begin") => Syllabic::Begin,
                                Some("middle") => Syllabic::Middle,
                                Some("end") => Syllabic::End,
                                _ => Syllabic::Single,
                            };
                            Some(Lyric { syllabic, text: text.join(" ") })
                        });
                    raw.push(RawNote { start: at, dur, midi, tie_start: ties.contains(&"start"), tie_stop: ties.contains(&"stop"), lyric, velocity });
                }
                _ => {}
            }
        }
        start = end.max(pos);
    }
    let length_q = start;

    // ---- ties: a tied-on note lengthens the one before
    let mut notes: Vec<RawNote> = Vec::new();
    for n in raw {
        if n.midi.is_none() {
            continue;
        }
        if n.tie_stop {
            if let Some(prev) = notes.last_mut().filter(|p| p.midi == n.midi && p.tie_start) {
                prev.dur = n.start + n.dur - prev.start;
                prev.tie_start = n.tie_start;
                continue;
            }
        }
        notes.push(n);
    }

    // ---- lyrics: each note's syllables (empty: a melisma)
    let g2p = crate::speech::g2p();
    let zh = MandarinLexicon::new();
    let read = |t: &str| -> Vec<Syllable> { lyrics_in(t, g2p, &zh, lang).into_iter().filter(|s| s.melisma != Some(true)).collect() };
    let mut per_note: Vec<Vec<Syllable>> = vec![Vec::new(); notes.len()];
    let mut i = 0;
    while i < notes.len() {
        let Some(l) = notes[i].lyric.clone() else {
            i += 1;
            continue;
        };
        // a word across notes: begin, middle…, end
        let mut idx = vec![i];
        if l.syllabic == Syllabic::Begin {
            let mut j = i + 1;
            while j < notes.len() {
                match notes[j].lyric.as_ref().map(|x| x.syllabic) {
                    Some(Syllabic::Middle) => idx.push(j),
                    Some(Syllabic::End) => {
                        idx.push(j);
                        break;
                    }
                    Some(_) => break,
                    None => {}
                }
                j += 1;
            }
        }
        let pieces: Vec<String> = idx.iter().map(|&k| notes[k].lyric.as_ref().map(|x| x.text.clone()).unwrap_or_default()).collect();
        let whole = read(&pieces.join("-"));
        // one syllable a piece when each piece is one: the dictionary's pronunciation, split back
        let each: Vec<Vec<Syllable>> = if whole.len() == pieces.len() { whole.into_iter().map(|s| vec![s]).collect() } else { pieces.iter().map(|p| read(p)).collect() };
        for (k, syl) in idx.iter().zip(each) {
            if syl.is_empty() {
                warnings.push(format!("the lyric '{}' gave nothing to sing: the note continues the vowel before", notes[*k].lyric.as_ref().map(|x| x.text.as_str()).unwrap_or("")));
            }
            per_note[*k] = syl;
        }
        i = idx.last().map_or(i, |l| l + 1);
    }

    // ---- tempo, in seconds
    tempi.sort_by(|a, b| a.0.total_cmp(&b.0));
    if tempi.first().is_none_or(|t| t.0 > 0.0) {
        tempi.insert(0, (0.0, 120.0));
    }
    let sec = |q: f64| seconds(&tempi, q);

    // ---- the timeline
    let mut events: Vec<Event> = Vec::new();
    let mut syllables: Vec<LiveSyllable> = Vec::new();
    for w in &words {
        if let Some((set, bad)) = settings_in(&w.text) {
            for b in bad {
                warnings.push(format!("measure {}: \"{}\": {b}", w.measure, w.text.trim()));
            }
            if !set.is_empty() {
                events.push(Event { t: sec(w.at), action: Action::Set(set) });
            }
        }
    }
    for (k, n) in notes.iter().enumerate() {
        let midi = n.midi.unwrap_or(60);
        let (t0, t1) = (sec(n.start), sec(n.start + n.dur));
        let syl = &per_note[k];
        if syl.is_empty() {
            events.push(Event { t: t0, action: Action::On { midi, velocity: n.velocity, syllable: syllables.len(), text: None } });
            syllables.push(LiveSyllable { melisma: true, ..LiveSyllable::ah() });
        } else {
            let slot = ((t1 - t0) / syl.len() as f64).min(SYLLABLE_SLOT);
            for (j, s) in syl.iter().enumerate() {
                events.push(Event { t: t0 + slot * j as f64, action: Action::On { midi, velocity: n.velocity, syllable: syllables.len(), text: Some(s.text.clone()) } });
                syllables.push(LiveSyllable::from(s));
            }
        }
        // a note that runs straight into one of the same pitch hands its key over: no note-off
        let next_same = notes.get(k + 1).is_some_and(|m| m.midi == n.midi && (m.start - (n.start + n.dur)).abs() < 1e-9);
        if !next_same {
            events.push(Event { t: t1, action: Action::Off { midi } });
        }
    }
    let rank = |a: &Action| match a {
        Action::Set(_) => 0,
        Action::On { .. } => 1,
        Action::Off { .. } => 2,
    };
    events.sort_by(|a, b| a.t.total_cmp(&b.t).then(rank(&a.action).cmp(&rank(&b.action))));
    let n_notes = notes.len();
    Ok(Score {
        title,
        part: part_name,
        parts: part_list,
        measures: measures.into_iter().map(|(number, q)| Measure { number, t: sec(q) }).collect(),
        events,
        syllables,
        notes: n_notes,
        warnings,
        length: sec(length_q),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(divisions: u32, tempo: Option<f64>) -> String {
        let sound = tempo.map(|t| format!("<direction><direction-type><words>Moderato</words></direction-type><sound tempo=\"{t}\"/></direction>")).unwrap_or_default();
        format!(
            "<?xml version=\"1.0\"?><score-partwise version=\"4.0\"><work><work-title>Test</work-title></work>\
             <part-list><score-part id=\"P1\"><part-name>Voice</part-name></score-part></part-list><part id=\"P1\">\
             <measure number=\"1\"><attributes><divisions>{divisions}</divisions></attributes>{sound}"
        )
    }

    fn note(step: &str, octave: u32, dur: u32, extra: &str) -> String {
        format!("<note><pitch><step>{step}</step><octave>{octave}</octave></pitch><duration>{dur}</duration><voice>1</voice><type>quarter</type>{extra}</note>")
    }

    fn lyric(syllabic: &str, text: &str) -> String {
        format!("<lyric number=\"1\"><syllabic>{syllabic}</syllabic><text>{text}</text></lyric>")
    }

    fn ons(s: &Score) -> Vec<(f64, u8, Option<String>)> {
        s.events
            .iter()
            .filter_map(|e| match &e.action {
                Action::On { midi, text, .. } => Some(((e.t * 1000.0).round() / 1000.0, *midi, text.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn notes_lyrics_and_tempo_make_a_timeline() {
        // C4 "hel" + D4 "lo" (one word), E4 with no lyric (melisma), rest, G4 "world"; 60 bpm
        let xml = head(1, Some(60.0))
            + &note("C", 4, 1, &lyric("begin", "hel"))
            + &note("D", 4, 1, &lyric("end", "lo"))
            + &note("E", 4, 1, "")
            + "<note><rest/><duration>1</duration><voice>1</voice></note></measure><measure number=\"2\">"
            + &note("G", 4, 2, &lyric("single", "world"))
            + "</measure></part></score-partwise>";
        let s = plan(&xml, None, 1, Lang::En).unwrap();
        assert_eq!(s.title, "Test");
        assert_eq!(s.part, "Voice");
        assert_eq!(s.notes, 4);
        assert_eq!(s.measures.len(), 2);
        assert!((s.measures[1].t - 4.0).abs() < 1e-9, "measure 2 at {}", s.measures[1].t);
        let o = ons(&s);
        assert_eq!(o.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(), [(0.0, 60), (1.0, 62), (2.0, 64), (4.0, 67)]);
        assert_eq!(o[2].2, None, "a note with no lyric is a melisma");
        assert!(s.syllables[2].melisma && !s.syllables[0].melisma);
        assert_eq!(s.syllables.len(), 4);
        // legato: at 1.0 the D's note-on comes before the C's note-off
        let at1: Vec<&Action> = s.events.iter().filter(|e| (e.t - 1.0).abs() < 1e-9).map(|e| &e.action).collect();
        assert!(matches!(at1[0], Action::On { midi: 62, .. }) && matches!(at1[1], Action::Off { midi: 60 }));
        // the rest: E's note-off at 3, nothing until 4
        assert!(s.events.iter().any(|e| (e.t - 3.0).abs() < 1e-9 && e.action == Action::Off { midi: 64 }));
        assert!((s.length - 6.0).abs() < 1e-9);
    }

    #[test]
    fn a_word_of_several_syllables_on_one_note_sings_them_all_within_it() {
        let xml = head(1, Some(60.0)) + &note("C", 4, 2, &lyric("single", "hello")) + &note("D", 4, 2, &lyric("single", "ti-ger")) + "</measure></part></score-partwise>";
        let s = plan(&xml, None, 1, Lang::En).unwrap();
        let o = ons(&s);
        assert_eq!(o.len(), 4, "{o:?}");
        assert_eq!((o[0].0, o[1].0), (0.0, SYLLABLE_SLOT));
        assert_eq!((o[2].0, o[3].0), (2.0, 2.0 + SYLLABLE_SLOT));
        assert!(o[..2].iter().all(|x| x.1 == 60) && o[2..].iter().all(|x| x.1 == 62));
        // one note-off each, at the notes' ends
        let offs: Vec<f64> = s.events.iter().filter(|e| matches!(e.action, Action::Off { .. })).map(|e| e.t).collect();
        assert_eq!(offs, [2.0, 4.0]);
    }

    #[test]
    fn staff_text_sets_named_parameters_and_ignores_other_text() {
        let dir = |w: &str| format!("<direction><direction-type><words>{w}</words></direction-type></direction>");
        let xml = head(1, None) + &dir("dolce") + &dir("jaw 1.2 breathiness 0.4") + &note("C", 4, 1, &lyric("single", "ah")) + &dir("tension=0.8, velum: 0.6 wobble 3") + &note("D", 4, 1, "") + "</measure></part></score-partwise>";
        let s = plan(&xml, None, 1, Lang::En).unwrap();
        let sets: Vec<(f64, Vec<(String, f64)>)> = s
            .events
            .iter()
            .filter_map(|e| match &e.action {
                Action::Set(v) => Some((e.t, v.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[0], (0.0, vec![("jaw".into(), 1.2), ("breathiness".into(), 0.4)]));
        assert_eq!(sets[1], (0.5, vec![("tension".into(), 0.8), ("velum".into(), 0.6)]));
        // the settings come before the note at the same moment
        assert!(matches!(s.events[0].action, Action::Set(_)));
        assert_eq!(s.warnings.len(), 1, "{:?}", s.warnings);
        assert!(s.warnings[0].contains("'wobble' is not a parameter"));
    }

    #[test]
    fn the_sample_song_in_the_help_reads_without_warnings() {
        let s = plan(include_str!("../../../max/chimera/help/chimera-song.musicxml"), None, 1, Lang::En).unwrap();
        assert!(s.warnings.is_empty(), "{:?}", s.warnings);
        assert_eq!((s.notes, s.measures.len()), (12, 6));
        let texts: Vec<String> = ons(&s).into_iter().map(|o| o.2.unwrap_or_else(|| "-".into())).collect();
        // lit-tle across two notes; two melisma notes; beautiful, morning, good-night within a note
        assert!(texts.len() >= 15, "{texts:?}");
        assert_eq!(texts.iter().filter(|t| *t == "-").count(), 2, "{texts:?}");
        // 96 bpm, six bars of 4/4
        assert!((s.length - 6.0 * 4.0 * 60.0 / 96.0).abs() < 1e-9);
        assert_eq!(include_str!("../../../max/chimera/help/chimera-song.musicxml"), include_str!("../../../max/test/chimera-song.musicxml"));
    }

    #[test]
    fn ties_rests_chords_and_other_voices_are_handled() {
        let xml = head(2, Some(120.0))
            + &note("C", 4, 2, &(lyric("single", "la") + "<tie type=\"start\"/>"))
            + "</measure><measure number=\"2\">"
            + &note("C", 4, 2, "<tie type=\"stop\"/>")
            + "<note><chord/><pitch><step>E</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice></note>"
            + "<backup><duration>2</duration></backup>"
            + "<note><pitch><step>C</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice></note>"
            + &note("F", 4, 2, "<alter>1</alter>")
            + "</measure></part></score-partwise>";
        let s = plan(&xml, None, 1, Lang::En).unwrap();
        // the tie made one note of two bars' C; the chord's E and voice 2 are left out
        assert_eq!(s.notes, 2);
        let o = ons(&s);
        assert_eq!(o.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(), [(0.0, 60), (1.0, 65)]);
        assert!(s.events.iter().any(|e| e.action == Action::Off { midi: 60 } && (e.t - 1.0).abs() < 1e-9));
    }
}
