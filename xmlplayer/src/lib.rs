//! xmlplayer: plays a MusicXML score as notes, controllers, raw MIDI and text messages (lyrics,
//! staff text, measures), for the Max object `xmlplayer` (`xmlplayer.c`), which keeps the time
//! and calls [`xmlplayer_poll`] when the next event is due.
//!
//! Times are milliseconds on the caller's clock (Max's scheduler). Messages come from Max's main
//! or scheduler thread, never audio, so reading and planning may allocate.

pub mod score;

use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use score::{Arg, Event, Kind, Options, Score};

/// The release, from xmlplayer/VERSION ("0.1 beta" → "v0.1 beta").
pub fn version() -> String {
    format!("v{}", include_str!("../VERSION").trim())
}

/// The player: a score, where it is, and what is waiting to go out.
pub struct Player {
    path: String,
    xml: Option<String>,
    opts: Options,
    score: Option<Score>,
    playing: bool,
    looping: bool,
    /// the next event to send
    next: usize,
    /// the clock time (ms) of the score's time 0 at this speed
    t0: f64,
    speed: f64,
    /// notes on now: (channel, pitch), for stop
    sounding: Vec<(u8, u8)>,
    out: VecDeque<Event>,
    /// the event last handed to C, and its text arguments as C strings
    current: Option<Event>,
    current_args: Vec<(Option<CString>, f64)>,
    text: CString,
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

fn text(args: Vec<Arg>) -> Event {
    Event { t: 0.0, ch: None, kind: Kind::Text(args) }
}

fn sym(s: &str) -> Arg {
    Arg::Sym(s.to_string())
}

impl Player {
    pub fn new() -> Player {
        Player { path: String::new(), xml: None, opts: Options::default(), score: None, playing: false, looping: false, next: 0, t0: 0.0, speed: 1.0, sounding: Vec::new(), out: VecDeque::new(), current: None, current_args: Vec::new(), text: CString::default() }
    }

    /// Read a file and plan it; a summary to post. Its description, then `done`, go out.
    pub fn read(&mut self, path: &str) -> Result<String, String> {
        let xml = score::read_file(path)?;
        let s = score::plan(&xml, self.opts)?;
        self.stop();
        self.path = path.to_string();
        self.xml = Some(xml);
        self.score = Some(s);
        self.info();
        self.out.push_back(text(vec![sym("done")]));
        Ok(self.summary())
    }

    /// Read from text (tests, and a score built in Max).
    pub fn read_xml(&mut self, xml: &str) -> Result<String, String> {
        let s = score::plan(xml, self.opts)?;
        self.stop();
        self.path = "(text)".into();
        self.xml = Some(xml.to_string());
        self.score = Some(s);
        self.info();
        self.out.push_back(text(vec![sym("done")]));
        Ok(self.summary())
    }

    fn summary(&self) -> String {
        let Some(s) = &self.score else {
            return String::new();
        };
        let name = std::path::Path::new(&self.path).file_name().map_or(self.path.clone(), |f| f.to_string_lossy().into_owned());
        let parts: Vec<String> = s.parts.iter().enumerate().map(|(i, p)| format!("{} {} (ch {})", i + 1, p.name, p.channel)).collect();
        format!(
            "xmlplayer: {name}{}: {} notes, {} measures, {}:{:02}; parts: {}",
            if s.title.is_empty() { String::new() } else { format!(" \"{}\"", s.title) },
            s.notes,
            s.measures.len(),
            (s.length / 60.0) as u64,
            (s.length % 60.0).round() as u64,
            parts.join(", ")
        )
    }

    /// The score's description, out of the text outlet: title, parts (n name channel), measures,
    /// length (s).
    pub fn info(&mut self) {
        let Some(s) = &self.score else {
            return;
        };
        let mut msgs = vec![text(vec![sym("title"), sym(&s.title)]), text(vec![sym("parts"), Arg::Num(s.parts.len() as f64)])];
        for (i, p) in s.parts.iter().enumerate() {
            msgs.push(text(vec![sym("part"), Arg::Num((i + 1) as f64), sym(&p.name), Arg::Num(p.channel as f64)]));
        }
        msgs.push(text(vec![sym("measures"), Arg::Num(s.measures.len() as f64)]));
        msgs.push(text(vec![sym("length"), Arg::Num(s.length)]));
        self.out.extend(msgs);
    }

    /// New options: the score read again with them (it stops).
    pub fn set_options(&mut self, opts: Options) -> Result<Option<String>, String> {
        if opts == self.opts {
            return Ok(None);
        }
        self.opts = opts;
        let Some(xml) = self.xml.clone() else {
            return Ok(None);
        };
        let s = score::plan(&xml, opts)?;
        self.stop();
        self.score = Some(s);
        Ok(Some(self.summary()))
    }

    /// Play from a measure (as the score numbers it; "" the start) at clock time `now`.
    pub fn play(&mut self, now: f64, from: &str) -> Result<(), String> {
        self.stop();
        let s = self.score.as_ref().ok_or("play: no score (send read first)")?;
        let at = if from.is_empty() {
            0.0
        } else {
            let from = from.trim_end_matches(".0");
            s.measures.iter().find(|m| m.0 == from).ok_or_else(|| format!("play: no measure {from}"))?.1
        };
        // what the score has set by then: controllers, programs, parameters, the tempo
        let mut chase: Vec<Event> = s.events.iter().take_while(|e| e.t < at).filter(|e| e.chased()).cloned().collect();
        if let Some(i) = chase.iter().rposition(|e| matches!(&e.kind, Kind::Text(a) if a.first() == Some(&sym("tempo")))) {
            let keep = chase[i].clone();
            chase.retain(|e| !matches!(&e.kind, Kind::Text(a) if a.first() == Some(&sym("tempo"))));
            chase.push(keep);
        }
        self.next = s.events.iter().position(|e| e.t >= at).unwrap_or(s.events.len());
        self.t0 = now - at * 1000.0 / self.speed;
        self.playing = true;
        self.out.push_back(text(vec![sym("playing"), Arg::Num(1.0)]));
        self.out.extend(chase);
        Ok(())
    }

    /// Stop: every sounding note ends.
    pub fn stop(&mut self) {
        for (ch, pitch) in std::mem::take(&mut self.sounding) {
            self.out.push_back(Event { t: 0.0, ch: Some(ch), kind: Kind::Note { pitch, velocity: 0 } });
        }
        if self.playing {
            self.playing = false;
            self.out.push_back(text(vec![sym("playing"), Arg::Num(0.0)]));
        }
    }

    /// A new speed (1 the written tempo), from the same place.
    pub fn set_speed(&mut self, now: f64, speed: f64) {
        let speed = speed.clamp(0.01, 100.0);
        let pos = (now - self.t0) * self.speed;
        self.speed = speed;
        self.t0 = now - pos / speed;
    }

    pub fn set_loop(&mut self, on: bool) {
        self.looping = on;
    }

    /// Queue what is due at `now`. Returns the ms until the next event is due, or None when not
    /// playing.
    pub fn poll(&mut self, now: f64) -> Option<f64> {
        if !self.playing {
            return None;
        }
        let s = self.score.as_ref()?;
        let at = |e: &Event| self.t0 + e.t * 1000.0 / self.speed;
        while let Some(e) = s.events.get(self.next) {
            if at(e) > now {
                break;
            }
            let mut e = e.clone();
            if let Kind::Text(a) = &mut e.kind {
                for x in a.iter_mut() {
                    if let Arg::Dur(d) = x {
                        *x = Arg::Num((*d * 1000.0 / self.speed).round());
                    }
                }
            }
            if let (Kind::Note { pitch, velocity }, Some(ch)) = (&e.kind, e.ch) {
                if *velocity > 0 {
                    self.sounding.push((ch, *pitch));
                } else if let Some(i) = self.sounding.iter().position(|n| *n == (ch, *pitch)) {
                    self.sounding.remove(i);
                }
            }
            self.out.push_back(e);
            self.next += 1;
        }
        let end = self.t0 + s.length * 1000.0 / self.speed;
        if let Some(e) = s.events.get(self.next) {
            return Some((at(e) - now).max(0.0));
        }
        if now < end {
            return Some(end - now);
        }
        if self.looping {
            let _ = self.play(now, "");
            // the playing 0 / playing 1 a restart reports is noise in a loop
            self.out.retain(|e| !matches!(&e.kind, Kind::Text(a) if a.first() == Some(&sym("playing"))));
            return Some(0.0);
        }
        self.playing = false;
        self.out.push_back(text(vec![sym("playing"), Arg::Num(0.0)]));
        None
    }

    pub fn pop(&mut self) -> Option<Event> {
        self.out.pop_front()
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }
}

// ------------------------------------------------------------------ the C ABI

/// An event for C. kind: 0 note (a pitch, b velocity: 0 is off), 1 controller (a number,
/// b value), 2 program change (a), 3 text (argc arguments: [`xmlplayer_arg`]). ch: 1..16, or 0.
#[repr(C)]
pub struct XpEvent {
    pub kind: u32,
    pub ch: u32,
    pub a: i32,
    pub b: i32,
    pub argc: u32,
}

fn cstr<'a>(p: *const c_char) -> std::borrow::Cow<'a, str> {
    if p.is_null() { "".into() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy() }
}

#[unsafe(no_mangle)]
pub extern "C" fn xmlplayer_new() -> *mut Player {
    catch_unwind(|| Box::into_raw(Box::new(Player::new()))).unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `h` from `xmlplayer_new`, not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_free(h: *mut Player) {
    if !h.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(h) })));
    }
}

fn result(h: &mut Player, r: std::thread::Result<Result<Option<String>, String>>) -> u32 {
    let (code, msg) = match r {
        Ok(Ok(None)) => (0, String::new()),
        Ok(Ok(Some(t))) => (2, t),
        Ok(Err(e)) => (1, e),
        Err(_) => (1, "xmlplayer: internal error".into()),
    };
    h.text = CString::new(msg.replace('\0', "")).unwrap_or_default();
    code
}

/// Read a MusicXML file. 0 ok; 1 error, 2 a summary to post: `xmlplayer_text`.
///
/// # Safety
/// `h` a live handle, `path` a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_read(h: *mut Player, path: *const c_char) -> u32 {
    let Some(h) = (unsafe { h.as_mut() }) else { return 1 };
    let path = cstr(path).into_owned();
    let r = catch_unwind(AssertUnwindSafe(|| h.read(&path).map(Some)));
    result(h, r)
}

/// Set the part (0 all), verse and mono; a score read is planned again. Codes as `xmlplayer_read`.
///
/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_options(h: *mut Player, part: i32, verse: i32, mono: i32) -> u32 {
    let Some(h) = (unsafe { h.as_mut() }) else { return 1 };
    let opts = Options { part: part.max(0) as usize, verse: verse.max(1) as usize, mono: mono != 0 };
    let r = catch_unwind(AssertUnwindSafe(|| h.set_options(opts)));
    result(h, r)
}

/// Play from measure `from` ("" the start) at clock time `now` (ms). Codes as `xmlplayer_read`.
///
/// # Safety
/// `h` a live handle, `from` a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_play(h: *mut Player, now: f64, from: *const c_char) -> u32 {
    let Some(h) = (unsafe { h.as_mut() }) else { return 1 };
    let from = cstr(from).into_owned();
    let r = catch_unwind(AssertUnwindSafe(|| h.play(now, &from).map(|_| None)));
    result(h, r)
}

/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_stop(h: *mut Player) {
    if let Some(h) = unsafe { h.as_mut() } {
        let _ = catch_unwind(AssertUnwindSafe(|| h.stop()));
    }
}

/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_speed(h: *mut Player, now: f64, speed: f64) {
    if let Some(h) = unsafe { h.as_mut() } {
        h.set_speed(now, speed);
    }
}

/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_loop(h: *mut Player, on: i32) {
    if let Some(h) = unsafe { h.as_mut() } {
        h.set_loop(on != 0);
    }
}

/// Queue the score's description (`info`).
///
/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_info(h: *mut Player) {
    if let Some(h) = unsafe { h.as_mut() } {
        let _ = catch_unwind(AssertUnwindSafe(|| h.info()));
    }
}

/// Queue what is due at `now` (ms); the ms until the next is due, or -1 when stopped.
///
/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_poll(h: *mut Player, now: f64) -> f64 {
    let Some(h) = (unsafe { h.as_mut() }) else { return -1.0 };
    catch_unwind(AssertUnwindSafe(|| h.poll(now))).ok().flatten().unwrap_or(-1.0)
}

/// The next queued event into `out`: 1, or 0 when none is left.
///
/// # Safety
/// `h` a live handle, `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_pop(h: *mut Player, out: *mut XpEvent) -> u32 {
    let Some(h) = (unsafe { h.as_mut() }) else { return 0 };
    let Some(e) = h.pop() else { return 0 };
    let ch = e.ch.map_or(0, u32::from);
    let ev = match &e.kind {
        Kind::Note { pitch, velocity } => XpEvent { kind: 0, ch, a: *pitch as i32, b: *velocity as i32, argc: 0 },
        Kind::Ctrl { cc, value } => XpEvent { kind: 1, ch, a: *cc as i32, b: *value as i32, argc: 0 },
        Kind::Program(p) => XpEvent { kind: 2, ch, a: *p as i32, b: 0, argc: 0 },
        Kind::Text(a) => {
            h.current_args = a
                .iter()
                .map(|x| match x {
                    Arg::Sym(s) => (Some(CString::new(s.replace('\0', "")).unwrap_or_default()), 0.0),
                    Arg::Num(n) | Arg::Dur(n) => (None, *n),
                })
                .collect();
            XpEvent { kind: 3, ch, a: 0, b: 0, argc: a.len() as u32 }
        }
    };
    h.current = Some(e);
    if !out.is_null() {
        unsafe { out.write(ev) };
    }
    1
}

/// Argument `i` of the text event last popped: a C string, or null for a number (in `num`).
///
/// # Safety
/// `h` a live handle, `num` writable; the string is valid until the next pop.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_arg(h: *mut Player, i: u32, num: *mut f64) -> *const c_char {
    let Some(h) = (unsafe { h.as_mut() }) else { return std::ptr::null() };
    match h.current_args.get(i as usize) {
        Some((Some(s), _)) => s.as_ptr(),
        Some((None, x)) => {
            if !num.is_null() {
                unsafe { num.write(*x) };
            }
            std::ptr::null()
        }
        None => std::ptr::null(),
    }
}

/// The last call's error or summary, valid until the next call.
///
/// # Safety
/// `h` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xmlplayer_text(h: *mut Player) -> *const c_char {
    match unsafe { h.as_ref() } {
        Some(h) => h.text.as_ptr(),
        None => c"".as_ptr(),
    }
}

#[cfg(test)]
mod tests {
    use super::score::tests::{head, lyric, note};
    use super::*;

    fn song() -> String {
        let dir = |w: &str| format!("<direction><direction-type><words>{w}</words></direction-type></direction>");
        head(1, Some(60.0))
            + &dir("jaw 1.1 cc 1 20")
            + &note("C", 4, 2, &lyric("single", "one"))
            + &note("D", 4, 2, "")
            + "</measure><measure number=\"2\">"
            + &dir("jaw 1.5")
            + &note("E", 4, 4, &lyric("single", "two"))
            + "</measure></part></score-partwise>"
    }

    /// Run from `now` until stopped, polling when told: (clock ms, event).
    fn run(p: &mut Player, mut now: f64) -> Vec<(f64, Event)> {
        let mut out = Vec::new();
        for _ in 0..1000 {
            let next = p.poll(now);
            while let Some(e) = p.pop() {
                out.push((now, e));
            }
            match next {
                Some(d) => now += d,
                None => break,
            }
        }
        out
    }

    fn is_text(e: &Event, first: &str) -> bool {
        matches!(&e.kind, Kind::Text(a) if a.first() == Some(&sym(first)))
    }

    #[test]
    fn reading_sends_the_description_then_done() {
        let mut p = Player::new();
        p.read_xml(&song()).unwrap();
        let out: Vec<Event> = std::iter::from_fn(|| p.pop()).collect();
        assert!(is_text(&out[0], "title") && out.iter().any(|e| is_text(e, "part")));
        assert_eq!(out.last().map(|e| e.kind.clone()), Some(Kind::Text(vec![sym("done")])));
        // a file that isn't there: an error, nothing sent, the score before kept
        assert!(p.read("/no/such/score.musicxml").is_err());
        assert!(p.pop().is_none());
        assert!(p.play(0.0, "").is_ok());
    }

    #[test]
    fn it_plays_on_time_and_says_when_it_stops() {
        let mut p = Player::new();
        p.read_xml(&song()).unwrap();
        while p.pop().is_some() {}
        p.play(1000.0, "").unwrap();
        let out = run(&mut p, 1000.0);
        let notes: Vec<(f64, u8, u8)> = out
            .iter()
            .filter_map(|(t, e)| match e.kind {
                Kind::Note { pitch, velocity } => Some((*t, pitch, velocity)),
                _ => None,
            })
            .collect();
        assert_eq!(notes, [(1000.0, 60, 80), (3000.0, 62, 80), (3000.0, 60, 0), (5000.0, 64, 80), (5000.0, 62, 0), (9000.0, 64, 0)]);
        // the lyric's length is in ms at the playing speed
        let lyr = out.iter().find(|(_, e)| is_text(e, "lyric")).unwrap();
        assert_eq!(lyr.1.kind, Kind::Text(vec![sym("lyric"), sym("one"), sym("single"), Arg::Num(2000.0)]));
        assert!(is_text(&out[0].1, "playing") && is_text(&out.last().unwrap().1, "playing"));
        assert!(!p.is_playing());
    }

    #[test]
    fn playing_from_a_measure_sets_what_came_before_and_stop_ends_its_notes() {
        let mut p = Player::new();
        p.read_xml(&song()).unwrap();
        while p.pop().is_some() {}
        p.play(0.0, "2").unwrap();
        let mut first = Vec::new();
        while let Some(e) = p.pop() {
            first.push(e);
        }
        // playing 1, then measure 1's controller, parameter and tempo
        assert!(first.iter().any(|e| e.kind == Kind::Ctrl { cc: 1, value: 20 }));
        assert!(first.iter().any(|e| e.kind == Kind::Text(vec![sym("param"), sym("jaw"), Arg::Num(1.1)])));
        assert!(first.iter().any(|e| is_text(e, "tempo")));
        assert!(!first.iter().any(|e| matches!(e.kind, Kind::Note { .. })));
        assert_eq!(p.poll(0.0), Some(4000.0));
        let due: Vec<Event> = std::iter::from_fn(|| p.pop()).collect();
        assert!(due.iter().any(|e| e.kind == Kind::Note { pitch: 64, velocity: 80 }));
        p.stop();
        let ends: Vec<Event> = std::iter::from_fn(|| p.pop()).collect();
        assert_eq!(ends[0].kind, Kind::Note { pitch: 64, velocity: 0 });
        assert!(is_text(&ends[1], "playing"));
        assert!(p.play(0.0, "7").is_err());
    }

    #[test]
    fn speed_and_loop() {
        let mut p = Player::new();
        p.read_xml(&song()).unwrap();
        p.set_speed(0.0, 2.0);
        p.play(0.0, "").unwrap();
        let out = run(&mut p, 0.0);
        let last_off = out.iter().rev().find(|(_, e)| matches!(e.kind, Kind::Note { velocity: 0, .. })).unwrap().0;
        assert_eq!(last_off, 4000.0);
        p.set_loop(true);
        p.play(0.0, "").unwrap();
        let mut now = 0.0;
        let mut ons = 0;
        while now < 20000.0 {
            now += p.poll(now).unwrap();
            ons += std::iter::from_fn(|| p.pop()).filter(|e| matches!(e.kind, Kind::Note { velocity: 1.., .. })).count();
        }
        assert!(ons >= 12, "looped: {ons} notes in 20 s");
    }
}
