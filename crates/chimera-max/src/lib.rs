//! The CHIMERA engine as a static library for the Max external `chimera~` (`max/chimera~.c`).
//!
//! The C side stays thin: it forwards every Max message to [`chimera_max_message`] as a selector,
//! the numeric arguments (NaN for a symbol) and the symbol arguments joined by spaces, and calls
//! [`chimera_max_render`] from its perform routine. Every parameter's name, range and meaning
//! lives here, in [`PARAMS_HELP`].
//!
//! Threads: messages come from Max's main or scheduler thread, rendering from the audio thread.
//! The engine sits behind a mutex that each holds only briefly and without allocating. A body
//! switch builds the new airway before taking the lock, swaps it in, and frees the old one after.

pub mod head2d;
mod hershey;
pub mod laser;
pub mod score;
pub mod speech;
mod hershey_data;

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use chimera::anatomy::human::{ArticKey, ArticPatch, BodyMix, NEUTRAL};
use chimera::control::singer::Singer;
use chimera::engine::Engine;
use chimera::phonetics::beatbox::BeatStep;
use chimera::phonetics::planner;
use chimera::voice::human_voice::{SourcePatch, VoiceTelemetry};

/// The source parameters, in `engine_set_source` order.
pub const SOURCE_NAMES: [&str; 12] = ["f0", "glide", "pressure", "breathiness", "tension", "fry", "roughness", "vibratoDepth", "vibratoRate", "drift", "voiced", "brightness"];

/// Posted by the `help` message.
/// The release, from max/VERSION ("0.1 beta" → "v0.1 beta"): the help's first line and `version`.
pub fn version() -> String {
    format!("v{}", include_str!("../../../max/VERSION").trim())
}

pub const PARAMS_HELP: &str = "chimera~ messages:
  articulators (target; each glides there at its own speed):
    jaw -0.1..2.6 cm | tbX 1..4.8 | tbY 4.8..9.2 (tongue body, cm) | ttX 3.5..8 | ttY 5..10.8 (tongue tip, cm)
    ttCurl 0..1 | root -1..1 | lipAp -0.4..2.4 | lipProt -0.2..1.5 | lipWidth 0..1 | labiodental 0..1
    velum -0.25..1.4 | larynx -1.6..1.6 | epilarynx 0..1 | ventricular 0..1 | lateral 0..1 | dorsum 0..1
    tipFree 0/1 (tongue tip follows jaw and tongue body) | reset (or neutral: all articulators to rest, tip freed)
    vowel <ipa> (e.g. vowel a, vowel i, vowel u, vowel ə) | vowels (post the list)
    @autoreset 1 (default): a vowel resets the mouth first; 0: it moves only what it sets
  source:
    f0 Hz | glide s | pressure cmH2O | breathiness 0..1 | tension 0..1 | fry 0..1 | roughness 0..1
    vibratoDepth cents | vibratoRate Hz | drift cents | voiced 0/1 | brightness 0..1
  speech:
    speak <text> (use quotes for commas: speak \"Hello, can you hear me?\") | speakipa <ipa>
    rate 0.25..4 (speed, default 1) | lang en|tr|fi (the language words are read in) | stop
    while it speaks, the third outlet sends speaking 1, word <each word>, speaking 0
  performance:
    gate 0..1 (breath; 0 is silence) | bend semitones | note <midi> <velocity> (velocity 0 releases)
    beat <id> [accent] (B t tss Pf K ^K ! P! kch m) | stop
  body <female 0..1> <child 0..1>, or body male|female|child (rebuilds the airway)
  video: bang (draw the 2D head, out of the second outlet as a jit_matrix) | dim <w> <h> (default 640 480)
    attributes, each 1 or 0: handles particles turbulence trails gaze expression rendertext (default 1),
    renderparams (default 0: the formants, numbers and slots)
    drag the handles: jit.window's right outlet into chimera~ (mouse, mouseidle; size w h if the
    window isn't the matrix's size); shift-drag the lips to spread them; tipFree 1 frees the tip
  changes: every parameter that changes comes out of the third outlet as <name> <value>
    (body <female> <child>); dump sends them all
  laser: each bang's strokes, points in -1..1 (y up), as a dictionary out of the fourth outlet
    (@laserout 1) and as JSON to a host (@lasersend 1 @laserhost 127.0.0.1 @laserport 9000
    @laserproto udp|tcp); layers, each 1 or 0: laserhead lasermouth lasertext (default 1),
    laserairway laserfibres laserhandles laserreadouts lasertrails laserparticles laserturbulence
  score (sing a MusicXML file: notes, rhythm, tempo, lyrics, and staff text such as
    \"jaw 1.2 breathiness 0.4\" naming any parameter above):
    read [file] (.musicxml, .xml or .mxl; no file: a dialog) | play [measure] | stop | speed 0.25..4
    part <n> (default: the first with lyrics) | verse <n> (default 1)
    a note with no lyric carries the vowel on to its pitch; several syllables on one note are all
    sung within it; while it plays, the third outlet sends playing 1, measure <n>, word <syllable>,
    playing 0. Needs audio on: the score keeps time by the voice.
  help | version (post the release)";

/// What the performer has set, kept so a rebuilt engine (new sample rate) sounds the same, and
/// so every change can be reported once.
#[derive(Clone)]
struct Settings {
    artic: ArticPatch,
    tip_free: Option<bool>,
    source: SourcePatch,
    gate: f64,
    /// semitones
    bend: f64,
    body: BodyMix,
    /// speaking speed (1 normal)
    rate: f64,
    lang: speech::Lang,
}

/// What is being said: its words on the voice clock.
struct Spoken {
    id: u64,
    /// the voice-clock time of the plan's time 0
    offset: f64,
    /// the voice-clock time it ends
    end: f64,
    words: Vec<speech::WordSpan>,
}

impl Spoken {
    /// The word sounding at voice-clock time `clock`, as speech.ts's spokenWordNow finds it.
    fn word_at(&self, clock: f64) -> Option<usize> {
        let pt = clock - self.offset;
        self.words.iter().position(|w| pt >= w.t0 && pt < w.t1 + 0.05)
    }
}

/// A source patch as one value per `SOURCE_NAMES` entry (voiced as 0 or 1).
fn source_values(p: &SourcePatch) -> [Option<f64>; 12] {
    [p.f0, p.glide, p.pressure, p.breathiness, p.tension, p.fry, p.roughness, p.vibrato_depth, p.vibrato_rate, p.drift, p.voiced.map(|b| b as u8 as f64), p.brightness]
}

/// A patch setting `SOURCE_NAMES[i]` to `x`.
fn source_patch(i: usize, x: f64) -> SourcePatch {
    let mut p = SourcePatch::default();
    match i {
        0 => p.f0 = Some(x),
        1 => p.glide = Some(x),
        2 => p.pressure = Some(x),
        3 => p.breathiness = Some(x),
        4 => p.tension = Some(x),
        5 => p.fry = Some(x),
        6 => p.roughness = Some(x),
        7 => p.vibrato_depth = Some(x),
        8 => p.vibrato_rate = Some(x),
        9 => p.drift = Some(x),
        10 => p.voiced = Some(x != 0.0),
        _ => p.brightness = Some(x),
    }
    p
}

/// A score being sung (or ready to be): the timeline, where it is, and the singer.
struct Player {
    score: score::Score,
    singer: Singer,
    playing: bool,
    /// the next event to fire
    next: usize,
    /// the voice-clock time of the score's time 0, at this speed
    t0: f64,
    speed: f64,
    /// the measure last reported
    measure: Option<usize>,
    /// the syllable at the lips, and a key that changes with each one (for the video)
    word: Option<(u64, String)>,
    words: u64,
}

/// The file a score came from, to read again for another part or verse.
struct ScoreFile {
    path: String,
    xml: String,
    part: Option<usize>,
    verse: usize,
}

/// The whole mouth at rest, the tongue tip freed.
fn rest() -> ArticPatch {
    let mut p = ArticPatch::default();
    for (k, x) in NEUTRAL.to_array().iter().enumerate() {
        p.values[k] = Some(*x);
    }
    p
}

pub struct Chimera {
    engine: Mutex<Engine>,
    settings: Mutex<Settings>,
    /// the note `note` is sounding (mono, last note wins)
    note: Mutex<Option<u8>>,
    /// the last message's error, for `chimera_max_error`
    error: Mutex<CString>,
    /// parameter changes not yet sent out, one `name value…` line each
    changes: Mutex<Vec<String>>,
    /// a vowel resets the mouth first (the `autoreset` attribute)
    autoreset: AtomicBool,
    /// the changes handed to C, valid until the next `chimera_max_take_changes`
    changes_out: Mutex<CString>,
    speech: Mutex<Option<Spoken>>,
    next_speech: AtomicU64,
    /// the word last reported (speech id, word index)
    last_word: Mutex<Option<(u64, usize)>>,
    /// the score read (`read`), and its player. Lock order: player, then engine.
    player: Mutex<Option<Player>>,
    score_file: Mutex<Option<ScoreFile>>,
}

fn body_name(b: BodyMix) -> &'static str {
    if b.child >= 0.5 {
        "child"
    } else if b.female >= 0.5 {
        "female"
    } else {
        "male"
    }
}

fn mtof(m: f64) -> f64 {
    440.0 * chimera::math::pow(2.0, (m - 69.0) / 12.0)
}

impl Chimera {
    pub fn new(sample_rate: f64) -> Chimera {
        let engine = Engine::new(sample_rate);
        // what the engine starts with, so the first change reported is a real one
        let bank = &engine.voice().artic;
        let mut artic = ArticPatch::default();
        for (k, x) in bank.target.to_array().iter().enumerate() {
            artic.values[k] = Some(*x);
        }
        let settings = Settings { artic, tip_free: Some(bank.tip_free), source: SourcePatch::from_source(&engine.voice().source), gate: 0.0, bend: 0.0, body: BodyMix::MALE, rate: 1.0, lang: speech::Lang::English };
        Chimera {
            engine: Mutex::new(engine),
            settings: Mutex::new(settings),
            note: Mutex::new(None),
            error: Mutex::new(CString::default()),
            changes: Mutex::new(Vec::new()),
            autoreset: AtomicBool::new(true),
            changes_out: Mutex::new(CString::default()),
            speech: Mutex::new(None),
            next_speech: AtomicU64::new(1),
            last_word: Mutex::new(None),
            player: Mutex::new(None),
            score_file: Mutex::new(None),
        }
    }

    fn changed(&self, line: String) {
        self.changes.lock().unwrap_or_else(|e| e.into_inner()).push(line);
    }

    /// The parameter changes since the last call, one `name value…` line each.
    pub fn take_changes(&self) -> Vec<String> {
        std::mem::take(&mut *self.changes.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Every parameter's current value, as changes (the `dump` message).
    fn dump(&self) {
        let s = self.settings().clone();
        for (k, v) in s.artic.values.iter().enumerate() {
            if let Some(x) = v {
                self.changed(format!("{} {x}", ArticKey::NAMES[k]));
            }
        }
        if let Some(t) = s.tip_free {
            self.changed(format!("tipFree {}", t as u8));
        }
        for (i, v) in source_values(&s.source).iter().enumerate() {
            if let Some(x) = v {
                self.changed(format!("{} {x}", SOURCE_NAMES[i]));
            }
        }
        self.changed(format!("gate {}", s.gate));
        self.changed(format!("bend {}", s.bend));
        self.changed(format!("body {} {}", s.body.female, s.body.child));
        self.changed(format!("rate {}", s.rate));
        self.changed(format!("lang {}", s.lang.code()));
    }

    fn speech(&self) -> std::sync::MutexGuard<'_, Option<Spoken>> {
        self.speech.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Say `text` (IPA if `ipa`), cutting off whatever was being said.
    fn speak(&self, text: &str, ipa: bool) -> Result<(), String> {
        let s = self.settings().clone();
        let f0 = s.source.f0.unwrap_or_else(|| chimera::engine::default_f0(s.body));
        let u = speech::plan(text, ipa, s.lang, s.body, f0, s.rate).ok_or_else(|| format!("speak: nothing to say in '{text}'"))?;
        // the worklet's lead: the plan starts a moment from now, on the voice clock
        let offset = self.engine().schedule(&u.plan.gestures, 0.03, true);
        let id = self.next_speech.fetch_add(1, Ordering::Relaxed);
        let was = self.speech().replace(Spoken { id, offset, end: offset + u.plan.end, words: u.words });
        if was.is_none() {
            self.changed("speaking 1".into());
        }
        Ok(())
    }

    /// Stop following what was being said.
    fn cut_speech(&self) {
        if self.speech().take().is_some() {
            *self.last_word.lock().unwrap_or_else(|e| e.into_inner()) = None;
            self.changed("speaking 0".into());
        }
    }

    /// Follow the speech and the score: report words, measures and ends; fire the score's notes
    /// and settings when their time comes. Returns whether either is still going (the caller
    /// polls again soon while it is).
    pub fn poll(&self) -> bool {
        let speaking = self.poll_speech();
        let playing = self.poll_score();
        speaking || playing
    }

    fn player(&self) -> std::sync::MutexGuard<'_, Option<Player>> {
        self.player.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Read (or read again) a score: the file's part and verse, in the language set.
    fn load_score(&self, file: ScoreFile) -> Result<String, String> {
        let lang = self.settings().lang.lyrics();
        let s = score::plan(&file.xml, file.part, file.verse, lang).map_err(|e| format!("read: {}: {e}", file.path))?;
        if s.notes == 0 {
            return Err(format!("read: {}: part '{}' has no notes", file.path, s.part));
        }
        self.stop_score();
        let mut summary = format!(
            "chimera~ score: {}{} — {} ({} of {}), {} notes, {} measures, {}:{:02}",
            if s.title.is_empty() { "" } else { &s.title },
            if s.title.is_empty() { "" } else { "," },
            s.part,
            file.part.map_or_else(|| "part with lyrics".to_string(), |p| format!("part {p}")),
            s.parts.len(),
            s.notes,
            s.measures.len(),
            (s.length / 60.0) as u64,
            (s.length % 60.0) as u64
        );
        if file.verse != 1 {
            summary += &format!(", verse {}", file.verse);
        }
        for w in s.warnings.iter().take(20) {
            summary += &format!("\nchimera~ score: {w}");
        }
        let mut singer = Singer::new();
        singer.body = self.settings().body;
        let _ = singer.set_syllables(s.syllables.clone());
        *self.player() = Some(Player { score: s, singer, playing: false, next: 0, t0: 0.0, speed: 1.0, measure: None, word: None, words: 0 });
        *self.score_file.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
        Ok(summary)
    }

    /// Read a score again with another part or verse.
    fn reload_score(&self, part: Option<Option<usize>>, verse: Option<usize>) -> Result<String, String> {
        let file = self.score_file.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or("no score: send read first")?;
        let next = ScoreFile { part: part.unwrap_or(file.part), verse: verse.unwrap_or(file.verse), path: file.path.clone(), xml: file.xml.clone() };
        match self.load_score(next) {
            Ok(s) => Ok(s),
            Err(e) => {
                // keep the score that was read
                *self.score_file.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
                Err(e)
            }
        }
    }

    /// Sing the score from a measure (its number as written, or the first).
    fn play_score(&self, from: &str) -> Result<(), String> {
        self.stop_score();
        *self.note.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.engine().stop_speech();
        self.cut_speech();
        // the singer's breath does the sounding: no drone under it
        self.set_gate(0.0);
        let mut g = self.player();
        let p = g.as_mut().ok_or("play: no score (send read first)")?;
        let m = if from.is_empty() { 0 } else { p.score.measures.iter().position(|m| m.number == from).ok_or_else(|| format!("play: no measure {from}"))? };
        let at = p.score.measures[m].t;
        p.singer.vibrato = 35.0;
        // what the staff text set before that measure
        let mut set: Vec<(String, f64)> = Vec::new();
        for e in p.score.events.iter().take_while(|e| e.t < at) {
            if let score::Action::Set(v) = &e.action {
                set.extend(v.iter().cloned());
            }
        }
        p.next = p.score.events.iter().position(|e| e.t >= at).unwrap_or(p.score.events.len());
        p.t0 = self.engine().clock() + 0.05 - at / p.speed;
        p.measure = None;
        p.playing = true;
        drop(g);
        self.apply_set(&set);
        self.changed("playing 1".into());
        Ok(())
    }

    /// Staff text's settings, as messages; vibratoDepth also sets the singer's vibrato.
    fn apply_set(&self, set: &[(String, f64)]) {
        for (name, v) in set {
            if name == "vibratoDepth" {
                if let Some(p) = self.player().as_mut() {
                    p.singer.vibrato = *v;
                }
            }
            if let Err(e) = self.message(name, &[*v], "") {
                self.changed(format!("error {e}"));
            }
        }
    }

    /// Stop singing the score.
    fn stop_score(&self) {
        let mut g = self.player();
        let Some(p) = g.as_mut() else {
            return;
        };
        p.singer.stop_all(&mut self.engine());
        p.word = None;
        if p.playing {
            p.playing = false;
            self.changed("playing 0".into());
        }
    }

    /// Fire the score's events that are due; report the measure; end at the last note.
    fn poll_score(&self) -> bool {
        let now = self.engine().clock();
        let body = self.settings().body;
        loop {
            let mut g = self.player();
            let Some(p) = g.as_mut() else {
                return false;
            };
            if !p.playing {
                return false;
            }
            p.singer.body = body;
            // notes under the player's lock; staff text outside it, since it sends messages
            let mut set = Vec::new();
            while let Some(e) = p.score.events.get(p.next) {
                if p.t0 + e.t / p.speed > now {
                    break;
                }
                p.next += 1;
                match &e.action {
                    score::Action::Set(v) => set.extend(v.iter().cloned()),
                    score::Action::On { midi, velocity, syllable, text } => {
                        p.singer.set_cursor(*syllable);
                        p.singer.note_on(&mut self.engine(), *midi, *velocity);
                        if let Some(t) = text {
                            p.words += 1;
                            p.word = Some((p.words, t.clone()));
                            self.changed(format!("word {}", t.split_whitespace().collect::<Vec<_>>().join("_")));
                        }
                    }
                    score::Action::Off { midi } => {
                        p.singer.note_off(&mut self.engine(), *midi);
                        if p.singer.sounding_note().is_none() {
                            p.word = None;
                        }
                    }
                }
                // settings come before the notes at their moment: apply them first
                if !set.is_empty() && !matches!(p.score.events.get(p.next).map(|e| &e.action), Some(score::Action::Set(_))) {
                    break;
                }
            }
            if !set.is_empty() {
                drop(g);
                self.apply_set(&set);
                continue;
            }
            let m = p.score.measures.iter().rposition(|m| p.t0 + m.t / p.speed <= now);
            if m.is_some() && m != p.measure {
                p.measure = m;
                self.changed(format!("measure {}", m.map_or("", |i| p.score.measures[i].number.as_str())));
            }
            if p.next >= p.score.events.len() && now >= p.t0 + p.score.length / p.speed {
                p.playing = false;
                p.word = None;
                self.changed("playing 0".into());
                return false;
            }
            return true;
        }
    }

    /// Follow the speech: report each word as it starts and the end. Returns whether it is still
    /// speaking.
    fn poll_speech(&self) -> bool {
        let clock = self.engine().clock();
        let mut sp = self.speech();
        let Some(spoken) = sp.as_ref() else {
            return false;
        };
        let key = spoken.word_at(clock).map(|i| (spoken.id, i));
        let mut last = self.last_word.lock().unwrap_or_else(|e| e.into_inner());
        if key != *last {
            *last = key;
            if let Some((_, i)) = key {
                let w: String = spoken.words[i].text.split_whitespace().collect::<Vec<_>>().join("_");
                self.changed(format!("word {w}"));
            }
        }
        if clock >= spoken.end {
            *sp = None;
            *last = None;
            self.changed("speaking 0".into());
            return false;
        }
        true
    }

    /// The word sounding now and a key that changes with each new word (for the video).
    pub fn word_now(&self) -> Option<(u64, String)> {
        if let Some(w) = self.player().as_ref().filter(|p| p.playing).and_then(|p| p.word.clone()) {
            // the score's keys stay apart from speech's (whose id sits above bit 20)
            return Some((w.0 | 1 << 63, w.1));
        }
        let clock = self.engine().clock();
        let sp = self.speech();
        let spoken = sp.as_ref()?;
        let i = spoken.word_at(clock)?;
        Some(((spoken.id << 20) | i as u64, spoken.words[i].text.clone()))
    }

    fn engine(&self) -> std::sync::MutexGuard<'_, Engine> {
        self.engine.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn settings(&self) -> std::sync::MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn render(&self, out: &mut [f32]) {
        self.engine().render(out);
    }

    /// The voice's telemetry (for the video) and what it was playing. Taken under the engine's
    /// lock, so the audio thread waits for it: it copies, and allocates only the first time.
    pub fn snapshot_into(&self, t: &mut VoiceTelemetry) -> head2d::Snap {
        let word = self.word_now();
        let mut e = self.engine();
        e.telemetry(t);
        let info = e.info();
        head2d::Snap { body: info.body, n_ph: info.n_ph, n_or: info.n_or, sample_rate: e.sample_rate, word }
    }

    pub fn snapshot(&self) -> (head2d::Snap, VoiceTelemetry) {
        let mut t = VoiceTelemetry::default();
        let snap = self.snapshot_into(&mut t);
        (snap, t)
    }

    /// Rebuild for a new sample rate (allocates: Max's dsp method, not the audio thread).
    pub fn set_sample_rate(&self, sample_rate: f64) {
        if self.engine().sample_rate == sample_rate {
            return;
        }
        let s = self.settings().clone();
        let mut e = Engine::new(sample_rate);
        e.set_body(s.body);
        e.set_artic(&s.artic, s.tip_free);
        e.set_source(&s.source);
        e.set_bend(mtof(69.0 + s.bend) / 440.0);
        e.set_gate(s.gate);
        // a new voice clock: the score's times no longer hold
        self.stop_score();
        *self.engine() = e;
    }

    fn set_artic(&self, patch: &ArticPatch, tip_free: Option<bool>) {
        {
            let mut s = self.settings();
            for (k, v) in patch.values.iter().enumerate() {
                if v.is_some() && s.artic.values[k] != *v {
                    s.artic.values[k] = *v;
                    self.changed(format!("{} {}", ArticKey::NAMES[k], v.unwrap_or_default()));
                }
            }
            if tip_free.is_some() && s.tip_free != tip_free {
                s.tip_free = tip_free;
                self.changed(format!("tipFree {}", (tip_free == Some(true)) as u8));
            }
        }
        self.engine().set_artic(patch, tip_free);
    }

    fn set_source(&self, patch: &SourcePatch) {
        {
            let mut s = self.settings();
            let old = source_values(&s.source);
            for (i, v) in source_values(patch).iter().enumerate() {
                if v.is_some() && old[i] != *v {
                    self.changed(format!("{} {}", SOURCE_NAMES[i], v.unwrap_or_default()));
                }
            }
            s.source.merge(patch);
        }
        self.engine().set_source(patch);
    }

    fn set_gate(&self, level: f64) {
        {
            let mut s = self.settings();
            if s.gate != level {
                s.gate = level;
                self.changed(format!("gate {level}"));
            }
        }
        self.engine().set_gate(level);
    }

    fn set_body(&self, body: BodyMix) {
        let fs = self.engine().sample_rate;
        // built outside the lock: the audio thread keeps rendering meanwhile
        let mut voice = Engine::prepare_voice(fs, body);
        self.engine().install_voice(&mut voice, body);
        drop(voice); // the old voice, freed here rather than on the audio thread
        let f0 = self.engine().voice().source.f0;
        let mut s = self.settings();
        if s.body != body {
            s.body = body;
            self.changed(format!("body {} {}", body.female, body.child));
        }
        // install_voice gave the new body its own default pitch
        if s.source.f0 != Some(f0) {
            s.source.f0 = Some(f0);
            self.changed(format!("f0 {f0}"));
        }
    }

    /// One Max message. `nums[i]` is argument i as a number (NaN for a symbol); `text` is the
    /// symbol arguments joined by spaces. Ok(Some(text)) asks the caller to post it. An OSC
    /// address counts by its last part, so `/chimera/jaw 1.2` from `[udpreceive]` is `jaw 1.2`.
    pub fn message(&self, sel: &str, nums: &[f64], text: &str) -> Result<Option<String>, String> {
        self.message_full(sel, nums, text, text)
    }

    /// [`Chimera::message`] with `full`, every argument as text, numbers included (what `speak`
    /// says: "speak I have 3 cats").
    pub fn message_full(&self, sel: &str, nums: &[f64], text: &str, full: &str) -> Result<Option<String>, String> {
        let sel = sel.rsplit('/').next().unwrap_or(sel);
        let num = |i: usize| -> Result<f64, String> { nums.get(i).copied().filter(|x| x.is_finite()).ok_or_else(|| format!("{sel}: expects a number")) };
        if let Some(k) = ArticKey::from_name(sel) {
            self.set_artic(ArticPatch::default().set(k, num(0)?), None);
            return Ok(None);
        }
        if let Some(i) = SOURCE_NAMES.iter().position(|n| *n == sel) {
            self.set_source(&source_patch(i, num(0)?));
            return Ok(None);
        }
        match sel {
            "tipFree" | "tipfree" => self.set_artic(&ArticPatch::default(), Some(num(0)? != 0.0)),
            "reset" | "neutral" => self.set_artic(&rest(), Some(true)),
            "autoreset" => self.autoreset.store(num(0)? != 0.0, Ordering::Relaxed),
            "dump" => self.dump(),
            "vowel" => {
                let body = body_name(self.settings().body);
                let table = planner::vowel_table();
                let v = table.get(body).and_then(|t| t.get(text.trim())).ok_or_else(|| format!("vowel: no vowel '{}' (send 'vowels' for the list)", text.trim()))?;
                // autoreset: the whole mouth, what the vowel leaves out at rest, as the web app's
                // vowel pad does (analysis.ts); otherwise an open soft palate, say, stays open
                let mut p = if self.autoreset.load(Ordering::Relaxed) { rest() } else { ArticPatch::default() };
                for (k, x) in v.artic.values.iter().enumerate() {
                    if x.is_some() {
                        p.values[k] = *x;
                    }
                }
                self.set_artic(&p, Some(true));
            }
            "vowels" => {
                let body = body_name(self.settings().body);
                let names: Vec<&str> = planner::vowel_table().get(body).map(|t| t.keys().map(String::as_str).collect()).unwrap_or_default();
                return Ok(Some(format!("chimera~ vowels: {}", names.join(" "))));
            }
            "gate" => self.set_gate(num(0)?),
            "bend" => {
                let st = num(0)?;
                {
                    let mut s = self.settings();
                    if s.bend != st {
                        s.bend = st;
                        self.changed(format!("bend {st}"));
                    }
                }
                self.engine().set_bend(mtof(69.0 + st) / 440.0);
            }
            "note" => {
                let m = num(0)?;
                let vel = nums.get(1).copied().filter(|x| x.is_finite()).unwrap_or(100.0);
                let key = m.round().clamp(0.0, 127.0) as u8;
                let mut note = self.note.lock().unwrap_or_else(|e| e.into_inner());
                if vel > 0.0 {
                    *note = Some(key);
                    self.set_source(&SourcePatch::f0(mtof(m)));
                    self.set_gate((vel / 127.0).clamp(0.0, 1.0));
                } else if *note == Some(key) {
                    *note = None;
                    self.set_gate(0.0);
                }
            }
            "beat" => {
                let id = text.split_whitespace().next().ok_or("beat: expects a sound id (B t tss Pf K ^K ! P! kch m)")?;
                if !chimera::phonetics::beatbox::BEAT_SOUNDS.iter().any(|s| s.id == id) {
                    return Err(format!("beat: no sound '{id}'"));
                }
                let mut step = BeatStep::new(id);
                step.accent = nums.iter().copied().find(|x| x.is_finite());
                self.engine().beat_hit(&step);
            }
            "stop" => {
                self.stop_score();
                *self.note.lock().unwrap_or_else(|e| e.into_inner()) = None;
                self.engine().stop_speech();
                self.cut_speech();
                self.set_gate(0.0);
            }
            "read" => {
                let path = full.trim();
                if path.is_empty() {
                    return Err("read: expects a MusicXML file".into());
                }
                let xml = score::read_file(path)?;
                return self.load_score(ScoreFile { path: path.to_string(), xml, part: None, verse: 1 }).map(Some);
            }
            "play" => self.play_score(full.trim())?,
            "speed" => {
                let x = num(0)?.clamp(0.25, 4.0);
                let now = self.engine().clock();
                if let Some(p) = self.player().as_mut() {
                    // the same place in the score, from now on at the new speed
                    let pos = (now - p.t0) * p.speed;
                    p.speed = x;
                    p.t0 = now - pos / x;
                }
                self.changed(format!("speed {x}"));
            }
            "part" => return self.reload_score(Some(Some(num(0)?.max(1.0) as usize)), None).map(Some),
            "verse" => return self.reload_score(None, Some(num(0)?.max(1.0) as usize)).map(Some),
            "speak" => self.speak(full.trim(), false)?,
            "speakipa" => self.speak(full.trim(), true)?,
            "rate" => {
                let r = num(0)?.clamp(0.25, 4.0);
                let mut s = self.settings();
                if s.rate != r {
                    s.rate = r;
                    self.changed(format!("rate {r}"));
                }
            }
            "lang" => {
                let l = speech::Lang::parse(text.trim()).ok_or_else(|| format!("lang: no language '{}' (en, tr or fi)", text.trim()))?;
                let mut s = self.settings();
                if s.lang != l {
                    s.lang = l;
                    self.changed(format!("lang {}", l.code()));
                }
            }
            "body" => {
                let body = match text.trim() {
                    "male" => BodyMix::MALE,
                    "female" => BodyMix::FEMALE,
                    "child" => BodyMix::CHILD,
                    "" => BodyMix::new(num(0)?, nums.get(1).copied().unwrap_or(0.0)),
                    other => return Err(format!("body: no body '{other}' (male, female, child or two numbers)")),
                };
                self.set_body(body);
            }
            "help" | "params" => return Ok(Some(PARAMS_HELP.replacen("chimera~", &format!("chimera~ {}", version()), 1))),
            "version" => return Ok(Some(format!("chimera~ {}", version()))),
            _ => return Err(format!("chimera~: no message '{sel}' (send 'help')")),
        }
        Ok(None)
    }
}

// ------------------------------------------------------------------ the C ABI

/// # Safety
/// Returns an owned handle; free it with `chimera_max_free`.
#[unsafe(no_mangle)]
pub extern "C" fn chimera_max_new(sample_rate: f64) -> *mut Chimera {
    catch_unwind(|| Box::into_raw(Box::new(Chimera::new(sample_rate)))).unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `h` must come from `chimera_max_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_free(h: *mut Chimera) {
    if !h.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(h) })));
    }
}

/// # Safety
/// `h` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_set_sample_rate(h: *mut Chimera, sample_rate: f64) {
    if h.is_null() {
        return;
    }
    let h = unsafe { &*h };
    let _ = catch_unwind(AssertUnwindSafe(|| h.set_sample_rate(sample_rate)));
}

/// Render `n` samples into `out` (silence if the engine panicked).
///
/// # Safety
/// `h` must be a live handle and `out..out+n` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_render(h: *mut Chimera, out: *mut f32, n: usize) {
    let out = unsafe { std::slice::from_raw_parts_mut(out, n) };
    if h.is_null() {
        out.fill(0.0);
        return;
    }
    let h = unsafe { &*h };
    if catch_unwind(AssertUnwindSafe(|| h.render(out))).is_err() {
        out.fill(0.0);
    }
}

/// Handle one Max message. Returns 0 (done), 1 (error: read `chimera_max_text`) or 2 (post
/// `chimera_max_text` to the Max window).
///
/// # Safety
/// `h` must be a live handle, `sel` and `text` NUL-terminated UTF-8, `nums..nums+argc` readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_message(h: *mut Chimera, sel: *const c_char, nums: *const f64, argc: usize, text: *const c_char, full: *const c_char) -> u32 {
    if h.is_null() || sel.is_null() {
        return 1;
    }
    let h = unsafe { &*h };
    let sel = unsafe { CStr::from_ptr(sel) }.to_string_lossy();
    let text = if text.is_null() { Default::default() } else { unsafe { CStr::from_ptr(text) }.to_string_lossy() };
    let full = if full.is_null() { text.clone() } else { unsafe { CStr::from_ptr(full) }.to_string_lossy() };
    let nums = if nums.is_null() || argc == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(nums, argc) } };
    let out = catch_unwind(AssertUnwindSafe(|| h.message_full(&sel, nums, &text, &full))).unwrap_or_else(|_| Err(format!("{sel}: internal error")));
    let (code, msg) = match out {
        Ok(None) => (0, String::new()),
        Ok(Some(t)) => (2, t),
        Err(e) => (1, e),
    };
    *h.error.lock().unwrap_or_else(|e| e.into_inner()) = CString::new(msg.replace('\0', "")).unwrap_or_default();
    code
}

/// The text of the last message's error or reply, valid until the next message.
///
/// # Safety
/// `h` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_text(h: *mut Chimera) -> *const c_char {
    if h.is_null() {
        return c"".as_ptr();
    }
    let h = unsafe { &*h };
    h.error.lock().unwrap_or_else(|e| e.into_inner()).as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(c: &Chimera, n: usize) -> f64 {
        let mut buf = vec![0f32; n];
        c.render(&mut buf);
        (buf.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>() / n as f64).sqrt()
    }

    #[test]
    fn a_note_sounds_and_its_release_falls_silent() {
        let c = Chimera::new(48000.0);
        c.message("vowel", &[f64::NAN], "a").unwrap();
        c.message("note", &[57.0, 100.0], "").unwrap();
        let on = rms(&c, 24000);
        c.message("note", &[57.0, 0.0], "").unwrap();
        rms(&c, 24000);
        let off = rms(&c, 4800);
        assert!(on > 1e-3, "note on: rms {on}");
        assert!(off < on * 0.05, "note off: rms {off} vs {on}");
    }

    #[test]
    fn a_laser_frame_through_the_c_calls_reaches_a_udp_receiver() {
        let rx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let port = rx.local_addr().unwrap().port() as u32;
        let c = Box::into_raw(Box::new(Chimera::new(48000.0)));
        let v = chimera_max_video_new(640, 480);
        let host = CString::new("127.0.0.1").unwrap();
        unsafe {
            (*c).message("vowel", &[f64::NAN], "a").unwrap();
            chimera_max_video_laser(v, head2d::layer::HEAD | head2d::layer::MOUTH);
            chimera_max_video_laser_net(v, 1, host.as_ptr(), port, 0);
            let (mut w, mut h) = (0usize, 0usize);
            assert!(!chimera_max_video_draw(c, v, 0, &mut w, &mut h).is_null());
            let json = CStr::from_ptr(chimera_max_video_laser_frame(v, 1)).to_str().unwrap().to_owned();
            let mut buf = vec![0u8; 65_536];
            let n = rx.recv(&mut buf).unwrap_or_else(|e| { let err = chimera_max_video_laser_error(v); panic!("{e}; sender: {:?}", (!err.is_null()).then(|| CStr::from_ptr(err))) });
            assert_eq!(std::str::from_utf8(&buf[..n]).unwrap(), json);
            assert!(json.starts_with("{\"format\":\"chimera-laser\"") && json.contains("\"layer\":\"mouth\""));
            assert!(chimera_max_video_laser_error(v).is_null());
            // off: no JSON asked for, nothing built
            chimera_max_video_laser_net(v, 0, host.as_ptr(), port, 0);
            assert!(chimera_max_video_laser_frame(v, 0).is_null());
            chimera_max_video_free(v);
            drop(Box::from_raw(c));
        }
    }

    #[test]
    fn speaking_reports_its_words_and_its_end() {
        let c = Chimera::new(48000.0);
        c.message_full("speak", &[f64::NAN, 3.0, f64::NAN], "I cats", "I have 3 cats").unwrap();
        assert_eq!(c.take_changes(), ["speaking 1"]);
        let mut buf = vec![0f32; 480];
        let mut words = Vec::new();
        let mut rms = 0.0;
        for _ in 0..1000 {
            c.render(&mut buf);
            rms += buf.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
            let more = c.poll();
            words.extend(c.take_changes());
            if !more {
                break;
            }
        }
        assert!(rms > 1e-2, "it spoke: energy {rms}");
        assert_eq!(words.last().map(String::as_str), Some("speaking 0"), "{words:?}");
        let said: Vec<String> = words.iter().filter_map(|w| w.strip_prefix("word ")).map(str::to_lowercase).collect();
        assert_eq!(said.first().map(String::as_str), Some("i"), "{words:?}");
        assert!(said.len() >= 4 && said.last().map(String::as_str) == Some("cats"), "{said:?}");
        // stop cuts it off and says so
        c.message("speak", &[f64::NAN], "hello").unwrap();
        c.take_changes();
        c.message("stop", &[], "").unwrap();
        assert!(c.take_changes().contains(&"speaking 0".to_string()));
        assert!(!c.poll());
    }

    /// A two-measure song at 120 bpm: "hel-lo" over two notes, a melisma, staff text, a rest,
    /// then "world".
    const SONG: &str = r#"<?xml version="1.0"?><score-partwise version="4.0"><work><work-title>Song</work-title></work>
<part-list><score-part id="P1"><part-name>Voice</part-name></score-part></part-list><part id="P1">
<measure number="1"><attributes><divisions>1</divisions></attributes>
<direction><direction-type><words>breathiness 0.3 jaw 1.1</words></direction-type><sound tempo="120"/></direction>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><lyric><syllabic>begin</syllabic><text>hel</text></lyric></note>
<note><pitch><step>E</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><lyric><syllabic>end</syllabic><text>lo</text></lyric></note>
<note><pitch><step>G</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice></note>
<note><rest/><duration>1</duration><voice>1</voice></note></measure>
<measure number="2"><direction><direction-type><words>tension 0.7</words></direction-type></direction>
<note><pitch><step>C</step><octave>5</octave></pitch><duration>2</duration><voice>1</voice><lyric><text>world</text></lyric></note>
<note><rest/><duration>2</duration><voice>1</voice></note></measure></part></score-partwise>"#;

    fn play_out(c: &Chimera) -> (Vec<String>, f64) {
        let mut buf = vec![0f32; 480];
        let (mut out, mut energy) = (Vec::new(), 0.0);
        for _ in 0..2000 {
            c.render(&mut buf);
            energy += buf.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
            let more = c.poll();
            out.extend(c.take_changes());
            if !more {
                break;
            }
        }
        (out, energy)
    }

    #[test]
    fn a_score_is_read_and_sung_with_its_words_measures_and_staff_text() {
        let path = std::env::temp_dir().join(format!("chimera-song-{}.musicxml", std::process::id()));
        std::fs::write(&path, SONG).unwrap();
        let c = Chimera::new(48000.0);
        let p = path.to_string_lossy().to_string();
        let summary = c.message_full("read", &[f64::NAN], &p, &p).unwrap().unwrap();
        assert!(summary.contains("Song") && summary.contains("4 notes") && summary.contains("2 measures"), "{summary}");
        assert!(c.message("play", &[], "").is_ok());
        let (out, energy) = play_out(&c);
        assert!(energy > 1e-2, "it sang: energy {energy}");
        assert_eq!(out.iter().find(|l| l.starts_with("playing")).map(String::as_str), Some("playing 1"), "{out:?}");
        assert_eq!(out.last().map(String::as_str), Some("playing 0"), "{out:?}");
        let words: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("word ")).collect();
        assert_eq!(words.len(), 3, "hel, lo, (melisma), world: {out:?}");
        let measures: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("measure ")).collect();
        assert_eq!(measures, ["1", "2"]);
        // the staff text set its parameters, the second before the second measure's word
        let at = |l: &str| out.iter().position(|x| x == l).unwrap_or_else(|| panic!("no '{l}' in {out:?}"));
        assert!(at("breathiness 0.3") < at("measure 1") || at("breathiness 0.3") < at(&format!("word {}", words[0])));
        assert!(at("jaw 1.1") > 0);
        assert!(at("tension 0.7") < at(&format!("word {}", words[2])));
        // playing again from measure 2 sings only "world", with measure 1's settings applied first
        c.message("jaw", &[0.5], "").unwrap();
        c.take_changes();
        c.message("play", &[2.0], "2").unwrap();
        let (out, _) = play_out(&c);
        assert!(out.contains(&"jaw 1.1".to_string()), "{out:?}");
        assert_eq!(out.iter().filter(|l| l.starts_with("word ")).count(), 1, "{out:?}");
        // stop ends it and says so
        c.message("play", &[], "").unwrap();
        c.take_changes();
        c.message("stop", &[], "").unwrap();
        assert!(c.take_changes().contains(&"playing 0".to_string()));
        assert!(!c.poll());
        assert!(c.message("play", &[9.0], "9").is_err());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn changes_are_reported_once_from_messages_vowels_and_bodies() {
        let c = Chimera::new(48000.0);
        assert!(c.take_changes().is_empty());
        c.message("jaw", &[1.0], "").unwrap();
        c.message("jaw", &[1.0], "").unwrap();
        c.message("breathiness", &[0.4], "").unwrap();
        c.message("note", &[69.0, 127.0], "").unwrap();
        assert_eq!(c.take_changes(), ["jaw 1", "breathiness 0.4", "f0 440", "gate 1"]);
        c.message("velum", &[1.0], "").unwrap();
        c.take_changes();
        // autoreset (the default): the vowel puts the soft palate back
        c.message("vowel", &[f64::NAN], "u").unwrap();
        let ch = c.take_changes();
        assert!(ch.contains(&format!("velum {}", NEUTRAL.velum)), "{ch:?}");
        assert!(ch.iter().any(|l| l.starts_with("lipAp ")), "{ch:?}");
        // without it the soft palate stays where it was
        c.message("autoreset", &[0.0], "").unwrap();
        c.message("velum", &[1.0], "").unwrap();
        c.message("vowel", &[f64::NAN], "i").unwrap();
        assert!(!c.take_changes().iter().any(|l| l.starts_with("velum ") && l != "velum 1"));
        assert_eq!(c.engine().voice().artic.target.velum, 1.0);
        // reset does what autoreset does, without a vowel
        c.message("reset", &[], "").unwrap();
        assert!(c.take_changes().contains(&format!("velum {}", NEUTRAL.velum)));
        c.message("body", &[f64::NAN], "female").unwrap();
        let ch = c.take_changes();
        assert!(ch.contains(&"body 1 0".to_string()) && ch.iter().any(|l| l.starts_with("f0 ")), "{ch:?}");
        c.message("dump", &[], "").unwrap();
        assert_eq!(c.take_changes().len(), 17 + 1 + 12 + 3 + 2);
    }

    /// A vowel is the whole mouth, as the web app's vowel pad sets it (analysis.ts fills the keys a
    /// vowel leaves out with NEUTRAL): an open soft palate left by a drag made "vowel u" a nasal hum.
    #[test]
    fn a_vowel_resets_what_it_does_not_set() {
        let c = Chimera::new(48000.0);
        for (k, x) in [("velum", 1.4), ("labiodental", 1.0), ("epilarynx", 1.0), ("ventricular", 1.0), ("lateral", 1.0), ("dorsum", 1.0)] {
            c.message(k, &[x], "").unwrap();
        }
        c.message("vowel", &[f64::NAN], "u").unwrap();
        let t = c.engine().voice().artic.target;
        assert_eq!((t.velum, t.labiodental, t.epilarynx, t.ventricular, t.lateral, t.dorsum), (NEUTRAL.velum, NEUTRAL.labiodental, NEUTRAL.epilarynx, NEUTRAL.ventricular, NEUTRAL.lateral, NEUTRAL.dorsum));
    }

    #[test]
    fn every_parameter_name_is_accepted() {
        let c = Chimera::new(44100.0);
        for k in ArticKey::NAMES {
            c.message(k, &[0.5], "").unwrap();
        }
        for k in SOURCE_NAMES {
            c.message(k, &[0.5], "").unwrap();
        }
        c.message("/chimera/jaw", &[1.0], "").unwrap();
        c.message("/f0", &[220.0], "").unwrap();
        assert!(c.message("nonsense", &[], "").is_err());
        assert!(c.message("jaw", &[f64::NAN], "x").is_err());
    }

    #[test]
    fn dragging_handles_moves_the_articulators() {
        let c = Chimera::new(48000.0);
        let mut v = Video::new(640, 480);
        let mut buf = vec![0f32; 1600];
        let mut frame = |c: &Chimera, v: &mut Video| {
            c.render(&mut buf);
            let snap = c.snapshot_into(&mut v.tele);
            v.head.draw_dt(snap, &v.tele, head2d::Flags::ALL, 1.0 / 30.0);
        };
        frame(&c, &mut v);
        let view = v.head().view.unwrap();
        // image pixel of a handle (inverse of View::to_body), checked against pick
        let at = |i: usize| {
            let h = view.handles[i];
            let p = view.to_body(0.0, 0.0);
            let q = view.to_body(1.0, 1.0);
            ((h.x - p.x) / (q.x - p.x), (h.y - p.y) / (q.y - p.y))
        };
        let (jx, jy) = at(2);
        assert_eq!(view.pick(jx, jy), Some(head2d::HandleId::Jaw));
        let jaw0 = c.engine().voice().artic.target.jaw;
        // grab the jaw and pull it 40 px down: it opens
        v.mouse(&c, jx, jy, true, false, true);
        c.take_changes();
        v.mouse(&c, jx, jy + 40.0, true, false, true);
        let jaw1 = c.engine().voice().artic.target.jaw;
        assert!(jaw1 > jaw0 + 0.5, "jaw {jaw0} → {jaw1}");
        // a drag reports the parameter it moves
        assert_eq!(c.take_changes(), [format!("jaw {jaw1}")]);
        v.mouse(&c, jx, jy + 40.0, false, false, true);
        // a window twice the image's size: the same handle at twice the coordinates
        frame(&c, &mut v);
        let view = v.head().view.unwrap();
        let (tx, ty) = {
            let h = view.handles[0];
            let p = view.to_body(0.0, 0.0);
            let q = view.to_body(1.0, 1.0);
            ((h.x - p.x) / (q.x - p.x), (h.y - p.y) / (q.y - p.y))
        };
        v.set_window(1280.0, 960.0);
        let tb0 = c.engine().voice().artic.target.tb_x;
        v.mouse(&c, tx * 2.0, ty * 2.0, true, false, true);
        v.mouse(&c, tx * 2.0 + 40.0, ty * 2.0, true, false, true);
        let tb1 = c.engine().voice().artic.target.tb_x;
        assert!(tb1 > tb0 + 0.5, "tongue x {tb0} → {tb1}");
        // hidden handles can't be grabbed
        v.mouse(&c, 0.0, 0.0, false, false, false);
        let jaw2 = c.engine().voice().artic.target.jaw;
        v.mouse(&c, jx, jy, true, false, false);
        v.mouse(&c, jx, jy + 40.0, true, false, false);
        assert_eq!(c.engine().voice().artic.target.jaw, jaw2);
    }

    #[test]
    fn body_and_sample_rate_switches_keep_the_voice_alive() {
        let c = Chimera::new(48000.0);
        c.message("gate", &[1.0], "").unwrap();
        c.message("body", &[f64::NAN], "female").unwrap();
        assert!(rms(&c, 24000) > 1e-3);
        c.set_sample_rate(44100.0);
        assert!(rms(&c, 22050) > 1e-3);
        assert!(rms(&c, 4410).is_finite());
    }
}

// ------------------------------------------------------------------ video (Max's main thread)

/// The 2D head, the telemetry it is drawn from, and the mouse dragging its handles.
pub struct Video {
    head: head2d::Head2d,
    tele: VoiceTelemetry,
    drag: Option<Drag>,
    /// the size of the window the mouse coordinates come from, if it isn't the image's
    window: Option<(f64, f64)>,
    /// the laser frames: sent here when a target is set, and the last one as text for Max
    laser: laser::Sender,
    laser_on: bool,
    laser_json: CString,
    laser_error: CString,
}

/// A handle being dragged: which, where the drag began (body cm), and the targets then.
struct Drag {
    id: head2d::HandleId,
    start: chimera::anatomy::geom::Vec2,
    a0: chimera::anatomy::human::HumanArtic,
}

impl Video {
    pub fn new(w: usize, h: usize) -> Video {
        Video { head: head2d::Head2d::new(w, h), tele: VoiceTelemetry::default(), drag: None, window: None, laser: laser::Sender::new(), laser_on: false, laser_json: CString::default(), laser_error: CString::default() }
    }

    pub fn head(&self) -> &head2d::Head2d {
        &self.head
    }

    /// The size of the window the mouse coordinates come from (`jit.window`'s `size w h`).
    pub fn set_window(&mut self, w: f64, h: f64) {
        self.window = (w > 0.0 && h > 0.0).then_some((w, h));
    }

    /// A mouse event in window coordinates (`jit.window`'s `mouse` and `mouseidle`): pressing on a
    /// handle grabs it, moving drags it (as AnatomyView.tsx's onMove maps a drag to articulators),
    /// releasing lets go. Without a press it only highlights the handle under the pointer.
    /// Handles can be grabbed only while they are drawn.
    pub fn mouse(&mut self, c: &Chimera, x: f64, y: f64, down: bool, shift: bool, handles_shown: bool) {
        let (iw, ih) = self.head.size();
        let (x, y) = match self.window {
            Some((ww, wh)) => (x * iw as f64 / ww, y * ih as f64 / wh),
            None => (x, y),
        };
        let Some(view) = self.head.view else {
            return;
        };
        if !down {
            self.drag = None;
            self.head.active = if handles_shown { view.pick(x, y) } else { None };
            return;
        }
        let p = view.to_body(x, y);
        let Some(d) = self.drag.as_ref() else {
            // a press: grab the handle under it, if any
            if let Some(id) = handles_shown.then(|| view.pick(x, y)).flatten() {
                let a0 = c.engine().voice().artic.target;
                self.drag = Some(Drag { id, start: p, a0 });
                self.head.active = Some(id);
            }
            return;
        };
        let t = self.head.tract();
        let k = t.scale();
        let (dx, dy) = ((p.x - d.start.x) / k, (p.y - d.start.y) / k);
        let a0 = &d.a0;
        let mut patch = ArticPatch::default();
        let mut tip_free = None;
        use head2d::HandleId as H;
        match d.id {
            H::Tongue => {
                let q = t.un_p(p.x, p.y);
                patch.set(ArticKey::TbX, q.x).set(ArticKey::TbY, q.y);
            }
            H::Tip => {
                let q = t.un_p(p.x, p.y);
                patch.set(ArticKey::TtX, q.x).set(ArticKey::TtY, q.y);
                tip_free = Some(false);
            }
            H::Jaw => {
                patch.set(ArticKey::Jaw, (a0.jaw - dy).clamp(-0.1, 2.6));
            }
            H::Lips => {
                if shift {
                    patch.set(ArticKey::LipWidth, (a0.lip_width + dx * 0.6).clamp(0.0, 1.0));
                } else {
                    patch.set(ArticKey::LipAp, (a0.lip_ap - dy * 1.2).clamp(-0.4, 2.4)).set(ArticKey::LipProt, (a0.lip_prot + dx).clamp(-0.2, 1.5));
                }
            }
            H::Velum => {
                patch.set(ArticKey::Velum, (a0.velum - dy * 0.9).clamp(0.0, 1.4));
            }
            H::Larynx => {
                patch.set(ArticKey::Larynx, (a0.larynx + dy).clamp(-1.6, 1.6));
            }
        }
        c.set_artic(&patch, tip_free);
    }
}

/// A head `w × h` pixels; free with `chimera_max_video_free`.
#[unsafe(no_mangle)]
pub extern "C" fn chimera_max_video_new(w: usize, h: usize) -> *mut Video {
    catch_unwind(|| Box::into_raw(Box::new(Video::new(w, h)))).unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `v` must come from `chimera_max_video_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_free(v: *mut Video) {
    if !v.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(v) })));
    }
}

/// Draw the voice as it is now; `flags` picks the extras (`head2d::Flags`: 1 handles, 2 readouts,
/// 4 particles, 8 turbulence, 16 trails, 32 gaze, 64 expression). Returns the image (ARGB chars, `w * 4` bytes a row, the size
/// asked for, at least 16 × 16) or null; `w` and `h` get its size.
///
/// # Safety
/// `h` and `v` must be live handles; `w` and `hgt` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_draw(h: *mut Chimera, v: *mut Video, flags: u32, w: *mut usize, hgt: *mut usize) -> *const u8 {
    if h.is_null() || v.is_null() {
        return std::ptr::null();
    }
    let (h, v) = unsafe { (&*h, &mut *v) };
    let ok = catch_unwind(AssertUnwindSafe(|| {
        let snap = h.snapshot_into(&mut v.tele);
        v.head.draw(snap, &v.tele, head2d::Flags(flags));
    }));
    if ok.is_err() {
        return std::ptr::null();
    }
    let (ww, hh) = v.head.size();
    unsafe {
        *w = ww;
        *hgt = hh;
    }
    v.head.argb.as_ptr()
}

/// A mouse event from the window showing the video (see `Video::mouse`). `down` and `shift` are
/// 0 or 1; `handles_shown` is the `handles` attribute.
///
/// # Safety
/// `h` and `v` must be live handles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_mouse(h: *mut Chimera, v: *mut Video, x: f64, y: f64, down: u32, shift: u32, handles_shown: u32) {
    if h.is_null() || v.is_null() {
        return;
    }
    let (h, v) = unsafe { (&*h, &mut *v) };
    let _ = catch_unwind(AssertUnwindSafe(|| v.mouse(h, x, y, down != 0, shift != 0, handles_shown != 0)));
}

/// Record these layers for the laser from the next frame on (`head2d::layer`: 1 head, 2 mouth,
/// 4 airway, 8 fibres, 16 text, 32 handles, 64 readouts, 128 trails, 256 particles,
/// 512 turbulence); 0 records none.
///
/// # Safety
/// `v` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_laser(v: *mut Video, mask: u32) {
    if !v.is_null() {
        unsafe { &mut *v }.head.set_laser(mask);
    }
}

/// Send each laser frame to `host`:`port` (`tcp` 1: TCP, else UDP) while `on` is 1; 0 stops.
/// Cheap to call on every frame: only a change does anything.
///
/// # Safety
/// `v` must be a live handle; `host` a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_laser_net(v: *mut Video, on: u32, host: *const c_char, port: u32, tcp: u32) {
    if v.is_null() {
        return;
    }
    let v = unsafe { &mut *v };
    let host = if host.is_null() { String::new() } else { unsafe { CStr::from_ptr(host) }.to_string_lossy().into_owned() };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let target = (on != 0 && !host.is_empty() && port > 0 && port < 65536).then(|| laser::Target { host, port: port as u16, tcp: tcp != 0 });
        v.laser_on = target.is_some();
        v.laser.set_target(target);
    }));
}

/// After a frame is drawn: its laser JSON (`head2d::Head2d::laser_json`), sent on if sending is
/// on; returns the JSON if `want` is 1 (valid until the next call), else null.
///
/// # Safety
/// `v` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_laser_frame(v: *mut Video, want: u32) -> *const c_char {
    if v.is_null() {
        return std::ptr::null();
    }
    let v = unsafe { &mut *v };
    if want == 0 && !v.laser_on {
        return std::ptr::null();
    }
    let ok = catch_unwind(AssertUnwindSafe(|| {
        let json = v.head.laser_json();
        if v.laser_on {
            v.laser.send(&json);
        }
        if want != 0 {
            v.laser_json = CString::new(json).unwrap_or_default();
        }
    }));
    if ok.is_err() || want == 0 {
        return std::ptr::null();
    }
    v.laser_json.as_ptr()
}

/// A problem sending laser frames since the last call (valid until the next), or null.
///
/// # Safety
/// `v` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_laser_error(v: *mut Video) -> *const c_char {
    if v.is_null() {
        return std::ptr::null();
    }
    let v = unsafe { &mut *v };
    match v.laser.take_error() {
        Some(e) => {
            v.laser_error = CString::new(e).unwrap_or_default();
            v.laser_error.as_ptr()
        }
        None => std::ptr::null(),
    }
}

/// The size of the window the mouse coordinates come from; 0 0: the image's own.
///
/// # Safety
/// `v` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_video_window(v: *mut Video, w: f64, h: f64) {
    if !v.is_null() {
        unsafe { &mut *v }.set_window(w, h);
    }
}

/// The parameter changes since the last call, one `name value…` line each ("" if none), valid
/// until the next call.
///
/// # Safety
/// `h` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_take_changes(h: *mut Chimera) -> *const c_char {
    if h.is_null() {
        return c"".as_ptr();
    }
    let h = unsafe { &*h };
    let text = catch_unwind(AssertUnwindSafe(|| h.take_changes().join("\n"))).unwrap_or_default();
    let mut out = h.changes_out.lock().unwrap_or_else(|e| e.into_inner());
    *out = CString::new(text.replace('\0', "")).unwrap_or_default();
    out.as_ptr()
}

/// Follow the speech (see `Chimera::poll`): 1 while it is speaking, so call again soon.
///
/// # Safety
/// `h` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chimera_max_poll(h: *mut Chimera) -> u32 {
    if h.is_null() {
        return 0;
    }
    let h = unsafe { &*h };
    catch_unwind(AssertUnwindSafe(|| h.poll())).unwrap_or(false) as u32
}

/// Load the pronouncing dictionary now (a moment's work), rather than on the first `speak`.
#[unsafe(no_mangle)]
pub extern "C" fn chimera_max_warm() {
    let _ = catch_unwind(speech::warm);
}
