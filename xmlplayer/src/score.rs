//! MusicXML → a timeline: every part's notes (or one part's), on MIDI channels, with tempo,
//! dynamics, the part's MIDI setup, lyrics, and staff text, in seconds at the written tempo.
//!
//! Nothing here knows what will play it: lyrics come out as written (with their syllabic
//! position and length), staff text as written and, where it reads as `name value` pairs, as
//! parameters; `cc 74 64` in staff text is a controller.
//!
//! Left out: repeats and jumps (the score plays straight through), grace notes.

use std::collections::HashMap;
use std::io::Read;

/// An argument of a text message.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Sym(String),
    Num(f64),
    /// a length in seconds at the written tempo: milliseconds at the playing speed when sent
    Dur(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// velocity 0: note off
    Note { pitch: u8, velocity: u8 },
    Ctrl { cc: u8, value: u8 },
    Program(u8),
    /// a message out of the text outlet: its selector is the first argument
    Text(Vec<Arg>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// seconds from the start, at the written tempo
    pub t: f64,
    /// MIDI channel 1..16; None for what belongs to the whole score (measure, tempo)
    pub ch: Option<u8>,
    pub kind: Kind,
}

impl Event {
    /// Sent again when playing starts later in the score, so it starts as the score has it there:
    /// controllers, programs, parameters, tempo.
    pub fn chased(&self) -> bool {
        match &self.kind {
            Kind::Ctrl { .. } | Kind::Program(_) => true,
            Kind::Text(a) => matches!(a.first(), Some(Arg::Sym(s)) if s == "param" || s == "tempo"),
            Kind::Note { .. } => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub channel: u8,
}

/// Which notes to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// 1-based; 0: every part
    pub part: usize,
    /// which line of lyrics (1 the first)
    pub verse: usize,
    /// one note at a time: each part's first voice, and the first note of each chord (for a
    /// singer)
    pub mono: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { part: 0, verse: 1, mono: false }
    }
}

pub struct Score {
    pub title: String,
    pub parts: Vec<Part>,
    /// as numbered in the score, and when each starts
    pub measures: Vec<(String, f64)>,
    pub events: Vec<Event>,
    /// seconds, at the written tempo
    pub length: f64,
    pub notes: usize,
}

/// MuseScore, Finale, Sibelius and Dorico all write a <!DOCTYPE> line, which roxmltree refuses
/// unless asked.
const XML: roxmltree::ParsingOptions = roxmltree::ParsingOptions { allow_dtd: true, nodes_limit: u32::MAX };

/// A note's velocity with no dynamics written (mezzo-forte).
const DEFAULT_VELOCITY: f64 = 80.0;

/// Read a MusicXML file: `.musicxml` / `.xml` (text) or `.mxl` (compressed).
pub fn read_file(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if bytes.starts_with(b"PK") {
        return read_mxl(&bytes).map_err(|e| format!("{path}: {e}"));
    }
    String::from_utf8(bytes).map_err(|_| format!("{path}: not UTF-8 text (is it MusicXML?)"))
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

type Node<'a> = roxmltree::Node<'a, 'a>;

fn child<'a>(n: Node<'a>, tag: &str) -> Option<Node<'a>> {
    n.children().find(|c| c.has_tag_name(tag))
}

fn child_text<'a>(n: Node<'a>, tag: &str) -> Option<&'a str> {
    child(n, tag).and_then(|c| c.text()).map(str::trim)
}

fn child_num(n: Node, tag: &str) -> Option<f64> {
    child_text(n, tag).and_then(|t| t.parse().ok())
}

fn num_attr(n: Node, name: &str) -> Option<f64> {
    n.attribute(name).and_then(|t| t.trim().parse().ok()).filter(|x: &f64| x.is_finite())
}

/// A pedal attribute of <sound>: yes / no / a number (0..100).
fn pedal(n: Node, name: &str) -> Option<u8> {
    match n.attribute(name)? {
        "yes" => Some(127),
        "no" => Some(0),
        v => v.parse::<f64>().ok().map(|x| (x * 1.27).round().clamp(0.0, 127.0) as u8),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Syllabic {
    Single,
    Begin,
    Middle,
    End,
}

impl Syllabic {
    fn name(self) -> &'static str {
        ["single", "begin", "middle", "end"][self as usize]
    }
}

/// A note as the part has it, in quarter notes.
#[derive(Clone, Debug)]
struct RawNote {
    start: f64,
    dur: f64,
    pitch: u8,
    voice: String,
    tie_start: bool,
    tie_stop: bool,
    lyric: Option<(Syllabic, String)>,
    velocity: f64,
}

/// Something a part says at a position (quarters), not a note.
struct Mark {
    at: f64,
    kind: Kind,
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

fn is_number(s: &str) -> bool {
    s.parse::<f64>().is_ok_and(f64::is_finite)
}

/// A message's argument: a number if it reads as one.
fn arg(s: &str) -> Arg {
    match s.parse::<f64>() {
        Ok(x) if x.is_finite() => Arg::Num(x),
        _ => Arg::Sym(s.to_string()),
    }
}

/// Staff text → controllers (`cc 74 64`, `cc74 64`) and parameters (`jaw 1.2 breathiness 0.4`,
/// also `jaw=1.2, breathiness: 0.4`): any word that starts with a letter followed by a number.
pub fn staff_text(text: &str) -> (Vec<(u8, u8)>, Vec<(String, f64)>) {
    let tokens: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == '=' || c == ',' || c == ':' || c == ';').filter(|t| !t.is_empty()).collect();
    let (mut ccs, mut params) = (Vec::new(), Vec::new());
    let midi = |s: &str| s.parse::<f64>().ok().filter(|x| (0.0..=127.0).contains(x)).map(|x| x.round() as u8);
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        let lower = t.to_ascii_lowercase();
        if lower == "cc" {
            if let (Some(c), Some(v)) = (tokens.get(i + 1).and_then(|s| midi(s)), tokens.get(i + 2).and_then(|s| midi(s))) {
                ccs.push((c, v));
                i += 3;
                continue;
            }
        } else if let Some(c) = lower.strip_prefix("cc").and_then(midi) {
            if let Some(v) = tokens.get(i + 1).and_then(|s| midi(s)) {
                ccs.push((c, v));
                i += 2;
                continue;
            }
        }
        if t.starts_with(|c: char| c.is_alphabetic()) {
            if let Some(v) = tokens.get(i + 1).filter(|s| is_number(s)) {
                params.push((t.to_string(), v.parse().unwrap_or(0.0)));
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    (ccs, params)
}

/// Read a score's timeline.
pub fn plan(xml: &str, opts: Options) -> Result<Score, String> {
    let doc = roxmltree::Document::parse_with_options(xml, XML).map_err(|e| format!("not MusicXML: {e}"))?;
    let root = doc.root_element();
    if root.has_tag_name("score-timewise") {
        return Err("a timewise MusicXML score: export it as partwise (MuseScore does)".into());
    }
    if !root.has_tag_name("score-partwise") {
        return Err(format!("not a MusicXML score (it starts <{}>)", root.tag_name().name()));
    }
    let title = child(root, "work").and_then(|w| child_text(w, "work-title")).or_else(|| child_text(root, "movement-title")).unwrap_or("").to_string();
    // the part list: names, and each part's MIDI channel, program, volume and pan
    let mut setup: HashMap<String, (String, Option<u8>, Vec<Kind>)> = HashMap::new();
    for sp in root.descendants().filter(|n| n.has_tag_name("score-part")) {
        let id = sp.attribute("id").unwrap_or("").to_string();
        let name = child_text(sp, "part-name").unwrap_or("").to_string();
        let mut ch = None;
        let mut init = Vec::new();
        if let Some(mi) = child(sp, "midi-instrument") {
            ch = child_num(mi, "midi-channel").map(|c| c.clamp(1.0, 16.0) as u8);
            if let Some(p) = child_num(mi, "midi-program") {
                init.push(Kind::Program((p - 1.0).clamp(0.0, 127.0) as u8));
            }
            if let Some(v) = child_num(mi, "volume") {
                init.push(Kind::Ctrl { cc: 7, value: (v * 1.27).round().clamp(0.0, 127.0) as u8 });
            }
            if let Some(p) = child_num(mi, "pan") {
                init.push(Kind::Ctrl { cc: 10, value: ((p + 90.0) / 180.0 * 127.0).round().clamp(0.0, 127.0) as u8 });
            }
        }
        setup.insert(id, (name, ch, init));
    }
    let part_nodes: Vec<Node> = root.children().filter(|n| n.has_tag_name("part")).collect();
    if part_nodes.is_empty() {
        return Err("the score has no parts".into());
    }
    if opts.part > part_nodes.len() {
        return Err(format!("part {}: the score has {} part(s)", opts.part, part_nodes.len()));
    }
    let parts: Vec<Part> = part_nodes
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let s = p.attribute("id").and_then(|id| setup.get(id));
            let name = s.map(|s| s.0.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("part {}", i + 1));
            Part { name, channel: s.and_then(|s| s.1).unwrap_or((i % 16) as u8 + 1) }
        })
        .collect();

    let mut tempi: Vec<(f64, f64)> = Vec::new();
    let mut measures: Vec<(String, f64)> = Vec::new();
    let mut length_q: f64 = 0.0;
    // per part: its notes and its marks
    let mut played: Vec<(u8, Vec<RawNote>, Vec<Mark>)> = Vec::new();
    for (pi, pnode) in part_nodes.iter().enumerate() {
        let first = pi == 0;
        let wanted = opts.part == 0 || opts.part == pi + 1;
        let mut raw: Vec<RawNote> = Vec::new();
        let mut marks: Vec<Mark> = Vec::new();
        if let Some(init) = pnode.attribute("id").and_then(|id| setup.get(id)) {
            marks.extend(init.2.iter().map(|k| Mark { at: 0.0, kind: k.clone() }));
        }
        let mut divisions = 1.0;
        let mut start = 0.0;
        let mut first_voice: Option<String> = None;
        let mut velocity = DEFAULT_VELOCITY;
        for m in pnode.children().filter(|n| n.has_tag_name("measure")) {
            if first {
                measures.push((m.attribute("number").unwrap_or("").to_string(), start));
            }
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
                    "sound" | "direction" => {
                        let sound = if el.has_tag_name("sound") { Some(el) } else { child(el, "sound") };
                        let mut tempo = sound.and_then(|s| num_attr(s, "tempo")).filter(|t| *t > 0.0);
                        if el.has_tag_name("direction") {
                            let words: Vec<&str> = el.descendants().filter(|n| n.has_tag_name("words")).filter_map(|n| n.text()).collect();
                            if !words.is_empty() {
                                let text = words.join(" ");
                                let (ccs, params) = staff_text(&text);
                                let mut a = vec![Arg::Sym("text".into())];
                                a.extend(text.split_whitespace().map(arg));
                                marks.push(Mark { at: pos, kind: Kind::Text(a) });
                                for (cc, value) in ccs {
                                    marks.push(Mark { at: pos, kind: Kind::Ctrl { cc, value } });
                                }
                                for (name, v) in params {
                                    marks.push(Mark { at: pos, kind: Kind::Text(vec![Arg::Sym("param".into()), Arg::Sym(name), Arg::Num(v)]) });
                                }
                            }
                            // a metronome mark with no <sound tempo>
                            if tempo.is_none() {
                                if let Some(mm) = el.descendants().find(|n| n.has_tag_name("metronome")) {
                                    let unit = child_text(mm, "beat-unit").map(|u| match u {
                                        "whole" => 4.0,
                                        "half" => 2.0,
                                        "eighth" => 0.5,
                                        "16th" => 0.25,
                                        _ => 1.0,
                                    });
                                    let dot = if child(mm, "beat-unit-dot").is_some() { 1.5 } else { 1.0 };
                                    if let (Some(per), Some(unit)) = (child_num(mm, "per-minute"), unit) {
                                        tempo = Some(per * unit * dot);
                                    }
                                }
                            }
                            // a pedal mark with no <sound damper-pedal>
                            if sound.and_then(|s| s.attribute("damper-pedal")).is_none() {
                                if let Some(p) = el.descendants().find(|n| n.has_tag_name("pedal")).and_then(|p| p.attribute("type")) {
                                    match p {
                                        "start" | "resume" => marks.push(Mark { at: pos, kind: Kind::Ctrl { cc: 64, value: 127 } }),
                                        "stop" | "discontinue" => marks.push(Mark { at: pos, kind: Kind::Ctrl { cc: 64, value: 0 } }),
                                        _ => {}
                                    }
                                }
                            }
                        }
                        if let Some(t) = tempo {
                            tempi.push((pos, t));
                        }
                        if let Some(s) = sound {
                            if let Some(d) = num_attr(s, "dynamics") {
                                velocity = (d * 0.9).clamp(1.0, 127.0);
                            }
                            for (name, cc) in [("damper-pedal", 64), ("sostenuto-pedal", 66), ("soft-pedal", 67)] {
                                if let Some(v) = pedal(s, name) {
                                    marks.push(Mark { at: pos, kind: Kind::Ctrl { cc, value: v } });
                                }
                            }
                        }
                    }
                    "note" => {
                        let dur = child_num(el, "duration").unwrap_or(0.0) / divisions;
                        if child(el, "grace").is_some() {
                            continue;
                        }
                        let chord = child(el, "chord").is_some();
                        let at = if chord { last_start } else { pos };
                        if !chord {
                            last_start = pos;
                            pos += dur;
                        }
                        end = end.max(pos);
                        let voice = child_text(el, "voice").unwrap_or("1").to_string();
                        if let Some(d) = num_attr(el, "dynamics") {
                            velocity = (d * 0.9).clamp(1.0, 127.0);
                        }
                        let Some(pitch) = child(el, "pitch").and_then(|p| {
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
                        }) else {
                            continue; // a rest, or unpitched
                        };
                        let fv = first_voice.get_or_insert_with(|| voice.clone());
                        if opts.mono && (chord || *fv != voice) {
                            continue;
                        }
                        let ties: Vec<&str> = el.children().filter(|c| c.has_tag_name("tie")).filter_map(|c| c.attribute("type")).collect();
                        let lyric = el.children().filter(|c| c.has_tag_name("lyric")).find(|l| l.attribute("number").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1) == opts.verse).and_then(|l| {
                            let text: Vec<&str> = l.children().filter(|c| c.has_tag_name("text")).filter_map(|c| c.text()).map(str::trim).filter(|t| !t.is_empty()).collect();
                            if text.is_empty() {
                                return None;
                            }
                            let syl = match child_text(l, "syllabic") {
                                Some("begin") => Syllabic::Begin,
                                Some("middle") => Syllabic::Middle,
                                Some("end") => Syllabic::End,
                                _ => Syllabic::Single,
                            };
                            Some((syl, text.join(" ")))
                        });
                        raw.push(RawNote { start: at, dur, pitch, voice, tie_start: ties.contains(&"start"), tie_stop: ties.contains(&"stop"), lyric, velocity });
                    }
                    _ => {}
                }
            }
            start = end.max(pos);
        }
        length_q = length_q.max(start);
        if !wanted {
            continue;
        }
        // ties: a tied-on note lengthens the one it continues (same pitch and voice)
        let mut notes: Vec<RawNote> = Vec::new();
        let mut open: HashMap<(u8, String), usize> = HashMap::new();
        for n in raw {
            if n.tie_stop {
                if let Some(&i) = open.get(&(n.pitch, n.voice.clone())) {
                    let p = &mut notes[i];
                    p.dur = n.start + n.dur - p.start;
                    p.tie_start = n.tie_start;
                    if !n.tie_start {
                        open.remove(&(n.pitch, n.voice));
                    }
                    continue;
                }
            }
            if n.tie_start {
                open.insert((n.pitch, n.voice.clone()), notes.len());
            }
            notes.push(n);
        }
        played.push((parts[pi].channel, notes, marks));
    }
    if played.iter().all(|p| p.1.is_empty()) {
        return Err(if opts.part == 0 { "the score has no notes".into() } else { format!("part {} has no notes", opts.part) });
    }

    tempi.sort_by(|a, b| a.0.total_cmp(&b.0));
    tempi.dedup_by(|b, a| (a.0 - b.0).abs() < 1e-9);
    if tempi.first().is_none_or(|t| t.0 > 0.0) {
        tempi.insert(0, (0.0, 120.0));
    }
    let sec = |q: f64| seconds(&tempi, q);

    // the timeline, each event with a rank for its moment: measure, tempo, controllers and
    // programs, text, note-offs a note-on at the same pitch follows, a note-on (its word and
    // lyric just before it), other note-offs (after the note-on: legato)
    let mut ev: Vec<(f64, u8, Event)> = Vec::new();
    for (n, q) in &measures {
        let num = if is_number(n) { arg(n) } else { Arg::Sym(n.clone()) };
        ev.push((0.0, 0, Event { t: sec(*q), ch: None, kind: Kind::Text(vec![Arg::Sym("measure".into()), num]) }));
    }
    for (q, bpm) in &tempi {
        ev.push((0.0, 1, Event { t: sec(*q), ch: None, kind: Kind::Text(vec![Arg::Sym("tempo".into()), Arg::Num(*bpm)]) }));
    }
    let mut n_notes = 0;
    for (ch, notes, marks) in &played {
        let ch = Some(*ch);
        for m in marks {
            let rank = if matches!(m.kind, Kind::Text(_)) { 3 } else { 2 };
            ev.push((0.0, rank, Event { t: sec(m.at), ch, kind: m.kind.clone() }));
        }
        n_notes += notes.len();
        for (i, n) in notes.iter().enumerate() {
            let (t0, t1) = (sec(n.start), sec(n.start + n.dur));
            if let Some((syl, text)) = &n.lyric {
                if *syl == Syllabic::Begin {
                    // the whole word, from this voice's notes up to its end
                    let mut pieces = vec![text.clone()];
                    for m in notes[i + 1..].iter().filter(|m| m.voice == n.voice) {
                        match &m.lyric {
                            Some((Syllabic::Middle, t)) => pieces.push(t.clone()),
                            Some((Syllabic::End, t)) => {
                                pieces.push(t.clone());
                                break;
                            }
                            Some(_) => break,
                            None => {}
                        }
                    }
                    ev.push((0.0, 5, Event { t: t0, ch, kind: Kind::Text(vec![Arg::Sym("word".into()), Arg::Sym(pieces.join("-"))]) }));
                } else if *syl == Syllabic::Single {
                    ev.push((0.0, 5, Event { t: t0, ch, kind: Kind::Text(vec![Arg::Sym("word".into()), Arg::Sym(text.clone())]) }));
                }
                ev.push((0.0, 5, Event { t: t0, ch, kind: Kind::Text(vec![Arg::Sym("lyric".into()), Arg::Sym(text.clone()), Arg::Sym(syl.name().into()), Arg::Dur(t1 - t0)]) }));
            }
            let velocity = n.velocity.round().clamp(1.0, 127.0) as u8;
            ev.push((0.0, 5, Event { t: t0, ch, kind: Kind::Note { pitch: n.pitch, velocity } }));
            ev.push((0.0, 6, Event { t: t1, ch, kind: Kind::Note { pitch: n.pitch, velocity: 0 } }));
        }
    }
    // a note-off at the moment a note-on of the same pitch and channel starts goes first
    let ons: std::collections::HashSet<(u64, Option<u8>, u8)> = ev
        .iter()
        .filter_map(|(_, _, e)| match e.kind {
            Kind::Note { pitch, velocity } if velocity > 0 => Some((e.t.to_bits(), e.ch, pitch)),
            _ => None,
        })
        .collect();
    for (_, rank, e) in ev.iter_mut() {
        if let Kind::Note { pitch, velocity: 0 } = e.kind {
            if ons.contains(&(e.t.to_bits(), e.ch, pitch)) {
                *rank = 4;
            }
        }
    }
    // stable: within a rank, as written (a word and lyric stay just before their note)
    ev.sort_by(|a, b| a.2.t.total_cmp(&b.2.t).then(a.1.cmp(&b.1)));
    Ok(Score {
        title,
        parts,
        measures: measures.iter().map(|(n, q)| (n.clone(), sec(*q))).collect(),
        events: ev.into_iter().map(|(_, _, e)| e).collect(),
        length: sec(length_q),
        notes: n_notes,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn head(divisions: u32, tempo: Option<f64>) -> String {
        let sound = tempo.map(|t| format!("<direction><direction-type><words>Moderato</words></direction-type><sound tempo=\"{t}\"/></direction>")).unwrap_or_default();
        format!(
            "<?xml version=\"1.0\"?><!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \"http://www.musicxml.org/dtds/partwise.dtd\">\
             <score-partwise version=\"4.0\"><work><work-title>Test</work-title></work>\
             <part-list><score-part id=\"P1\"><part-name>Voice</part-name></score-part></part-list><part id=\"P1\">\
             <measure number=\"1\"><attributes><divisions>{divisions}</divisions></attributes>{sound}"
        )
    }

    pub(crate) fn note(step: &str, octave: u32, dur: u32, extra: &str) -> String {
        format!("<note><pitch><step>{step}</step><octave>{octave}</octave></pitch><duration>{dur}</duration><voice>1</voice>{extra}</note>")
    }

    pub(crate) fn lyric(syllabic: &str, text: &str) -> String {
        format!("<lyric number=\"1\"><syllabic>{syllabic}</syllabic><text>{text}</text></lyric>")
    }

    fn sym(a: &Arg) -> String {
        match a {
            Arg::Sym(s) => s.clone(),
            Arg::Num(x) => format!("{x}"),
            Arg::Dur(x) => format!("{x}s"),
        }
    }

    /// The timeline as text: "t ch what".
    fn lines(s: &Score) -> Vec<String> {
        s.events
            .iter()
            .map(|e| {
                let what = match &e.kind {
                    Kind::Note { pitch, velocity } => format!("note {pitch} {velocity}"),
                    Kind::Ctrl { cc, value } => format!("ctrl {value} {cc}"),
                    Kind::Program(p) => format!("program {p}"),
                    Kind::Text(a) => a.iter().map(sym).collect::<Vec<_>>().join(" "),
                };
                format!("{} {} {what}", e.t, e.ch.map_or("-".into(), |c| c.to_string()))
            })
            .collect()
    }

    #[test]
    fn notes_words_lyrics_and_legato_in_order() {
        // C4 "hel" + E4 "lo", G4 no lyric, a rest, C5 "world"; 60 bpm
        let xml = head(1, Some(60.0))
            + &note("C", 4, 1, &lyric("begin", "hel"))
            + &note("E", 4, 1, &lyric("end", "lo"))
            + &note("G", 4, 1, "")
            + "<note><rest/><duration>1</duration><voice>1</voice></note></measure><measure number=\"2\">"
            + &note("C", 5, 2, &lyric("single", "world"))
            + "</measure></part></score-partwise>";
        let s = plan(&xml, Options::default()).unwrap();
        assert_eq!((s.title.as_str(), s.notes, s.parts[0].channel), ("Test", 4, 1));
        assert_eq!(
            lines(&s),
            [
                "0 - measure 1",
                "0 - tempo 60",
                "0 1 text Moderato",
                "0 1 word hel-lo",
                "0 1 lyric hel begin 1s",
                "0 1 note 60 80",
                // legato: the next note-on before this note-off
                "1 1 lyric lo end 1s",
                "1 1 note 64 80",
                "1 1 note 60 0",
                "2 1 note 67 80",
                "2 1 note 64 0",
                "3 1 note 67 0",
                "4 - measure 2",
                "4 1 word world",
                "4 1 lyric world single 2s",
                "4 1 note 72 80",
                "6 1 note 72 0",
            ]
        );
        assert_eq!(s.length, 6.0);
    }

    #[test]
    fn staff_text_gives_parameters_and_controllers() {
        let (cc, p) = staff_text("jaw 1.2 breathiness=0.4, dolce cc 74 64 CC7 100");
        assert_eq!(p, [("jaw".to_string(), 1.2), ("breathiness".to_string(), 0.4)]);
        assert_eq!(cc, [(74, 64), (7, 100)]);
        assert_eq!(staff_text("Allegro con brio"), (vec![], vec![]));
        let dir = |w: &str| format!("<direction><direction-type><words>{w}</words></direction-type></direction>");
        let xml = head(1, None) + &dir("jaw 1.2 cc 1 30") + &note("C", 4, 1, "") + "</measure></part></score-partwise>";
        let l = lines(&plan(&xml, Options::default()).unwrap());
        assert_eq!(&l[2..5], ["0 1 ctrl 30 1", "0 1 text jaw 1.2 cc 1 30", "0 1 param jaw 1.2"]);
    }

    #[test]
    fn the_example_song_plays_its_words_lyrics_and_staff_text() {
        let xml = include_str!("../package/help/xmlplayer-example.musicxml");
        // the same song in chimera~'s help and its test folder
        assert_eq!(xml, include_str!("../../max/chimera/help/chimera-song.musicxml"));
        assert_eq!(xml, include_str!("../../max/test/chimera-song.musicxml"));
        let s = plan(xml, Options { mono: true, ..Options::default() }).unwrap();
        assert_eq!((s.notes, s.measures.len()), (12, 6));
        assert!((s.length - 6.0 * 4.0 * 60.0 / 96.0).abs() < 1e-9);
        let l = lines(&s);
        let has = |x: &str| l.iter().any(|y| y.ends_with(x));
        assert!(has("1 word lit-tle") && has("1 lyric lit begin 0.625s") && has("1 lyric tle end 0.625s"), "{l:?}");
        assert!(has("1 word good-night") && has("1 param jaw 1.4") && has("1 param vibratoDepth 30"), "{l:?}");
        // the tie: one six-beat C (a whole note and a half note)
        assert!(has("1 lyric friend single 3.75s"), "{l:?}");
        // two notes with no lyric (the melisma): 12 notes, 10 lyrics
        assert_eq!(l.iter().filter(|x| x.contains(" lyric ")).count(), 10);
    }

    #[test]
    fn a_repeated_pitch_ends_before_it_starts_again() {
        let xml = head(1, Some(60.0)) + &note("C", 4, 1, "") + &note("C", 4, 1, "") + "</measure></part></score-partwise>";
        let l = lines(&plan(&xml, Options::default()).unwrap());
        assert_eq!(&l[3..], ["0 1 note 60 80", "1 1 note 60 0", "1 1 note 60 80", "2 1 note 60 0"]);
    }

    #[test]
    fn parts_go_to_their_channels_and_mono_keeps_one_line() {
        let xml = "<?xml version=\"1.0\"?><score-partwise><part-list>\
            <score-part id=\"A\"><part-name>Sop</part-name><midi-instrument id=\"A1\"><midi-channel>3</midi-channel><midi-program>53</midi-program><volume>100</volume></midi-instrument></score-part>\
            <score-part id=\"B\"><part-name>Piano</part-name></score-part></part-list>\
            <part id=\"A\"><measure number=\"1\"><attributes><divisions>1</divisions></attributes>"
            .to_string()
            + &note("C", 4, 2, "<tie type=\"start\"/>")
            + "</measure><measure number=\"2\">"
            + &note("C", 4, 2, "<tie type=\"stop\"/>")
            + "</measure></part><part id=\"B\"><measure number=\"1\"><attributes><divisions>1</divisions></attributes>"
            + &note("C", 3, 2, "")
            + "<note><chord/><pitch><step>E</step><octave>3</octave></pitch><duration>2</duration><voice>1</voice></note>"
            + "<backup><duration>2</duration></backup>"
            + "<note><pitch><step>G</step><octave>2</octave></pitch><duration>2</duration><voice>2</voice></note>"
            + "</measure><measure number=\"2\"><note><rest/><duration>2</duration><voice>1</voice></note></measure></part></score-partwise>";
        let s = plan(&xml, Options::default()).unwrap();
        assert_eq!(s.parts.iter().map(|p| (p.name.as_str(), p.channel)).collect::<Vec<_>>(), [("Sop", 3), ("Piano", 2)]);
        let l = lines(&s);
        assert!(l.contains(&"0 3 program 52".into()) && l.contains(&"0 3 ctrl 127 7".into()), "{l:?}");
        // the tie made one two-bar note (120 bpm: 2 s)
        assert!(l.contains(&"0 3 note 60 80".into()) && l.contains(&"2 3 note 60 0".into()), "{l:?}");
        assert_eq!(s.notes, 4, "C (tied), and the piano's C, E and G");
        // part 2 alone, one line: the chord's E and voice 2 left out
        let s = plan(&xml, Options { part: 2, mono: true, ..Options::default() }).unwrap();
        assert_eq!(s.notes, 1);
        assert!(lines(&s).contains(&"0 2 note 48 80".into()));
        assert!(plan(&xml, Options { part: 3, ..Options::default() }).is_err());
    }
}
