//! Sending the head to laser-chimera's bridge (`chimera-laser`): content frames ([`crate::chlf`])
//! over a WebSocket, off Max's threads. The newest frame waits in a slot and a sender thread takes
//! it; a frame not yet sent when the next arrives is dropped, so a slow or absent bridge never
//! holds Max up.
//!
//! The connection says `{"type":"hello","role":"content"}` first, as the browser does, and
//! numbers its frames from 1 (the bridge drops a frame numbered no higher than the last). The
//! bridge's `error` messages (another sender is drawing, a bad frame) come back as messages for
//! the Max window. While the bridge is away, the sender tries again once a second. The bridge
//! blanks the lasers when no frame has come for a second: whoever drives the video must keep
//! drawing.

use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tungstenite::{Message, WebSocket};

/// laser-chimera's config version (`docs/laser.md` → `hello`): content frames don't depend on it
const HELLO: &str = r#"{"type":"hello","role":"content","version":8}"#;

/// Where frames go: the bridge's host and port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
}

impl Target {
    fn url(&self) -> String {
        if self.host.contains(':') { format!("ws://[{}]:{}/", self.host, self.port) } else { format!("ws://{}:{}/", self.host, self.port) }
    }
}

/// Something for the Max window: a problem, or news (connected).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub error: bool,
    pub text: String,
}

#[derive(Default)]
struct Slot {
    frame: Option<Vec<u8>>,
    target: Option<Target>,
    quit: bool,
    /// not yet reported
    notes: Vec<Note>,
    /// frames sent (tests, diagnostics)
    sent: u64,
}

/// The sender: a thread, started on first use, stopped on drop.
pub struct Sender {
    slot: Arc<(Mutex<Slot>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Default for Sender {
    fn default() -> Self {
        Self::new()
    }
}

impl Sender {
    pub fn new() -> Sender {
        Sender { slot: Arc::new((Mutex::new(Slot::default()), Condvar::new())), thread: None }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Slot> {
        self.slot.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Send to `target` from now on; None closes the connection.
    pub fn set_target(&mut self, target: Option<Target>) {
        let mut s = self.lock();
        if s.target != target {
            s.target = target;
            s.frame = None;
            self.slot.1.notify_one();
        }
    }

    /// Queue a frame (replacing one not yet sent), starting the thread if need be. Its sequence
    /// number is the sender's to set.
    pub fn send(&mut self, frame: Vec<u8>) {
        if self.thread.is_none() {
            let slot = self.slot.clone();
            self.thread = std::thread::Builder::new().name("chimera~ laser".into()).spawn(move || run(slot)).ok();
        }
        let mut s = self.lock();
        if s.target.is_some() {
            s.frame = Some(frame);
            self.slot.1.notify_one();
        }
    }

    /// The oldest note not yet reported.
    pub fn take_note(&self) -> Option<Note> {
        let mut s = self.lock();
        (!s.notes.is_empty()).then(|| s.notes.remove(0))
    }

    /// Frames sent so far.
    pub fn sent(&self) -> u64 {
        self.lock().sent
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        {
            self.lock().quit = true;
            self.slot.1.notify_one();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Conn {
    target: Target,
    ws: WebSocket<TcpStream>,
    seq: u32,
}

/// how long the thread waits for a frame before it reads what the bridge said
const POLL: Duration = Duration::from_millis(50);
const RETRY: Duration = Duration::from_secs(1);

fn run(slot: Arc<(Mutex<Slot>, Condvar)>) {
    let (m, cv) = &*slot;
    let mut conn: Option<Conn> = None;
    let mut last_try: Option<Instant> = None;
    // the last problem reported, so one that repeats every second is said once
    let mut last_error = String::new();
    loop {
        let (frame, target) = {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            if !s.quit && s.frame.is_none() {
                s = cv.wait_timeout(s, POLL).unwrap_or_else(|e| e.into_inner()).0;
            }
            if s.quit {
                if let Some(mut c) = conn.take() {
                    let _ = c.ws.close(None);
                    let _ = c.ws.flush();
                }
                return;
            }
            (s.frame.take(), s.target.clone())
        };
        let mut notes = Vec::new();
        if conn.as_ref().is_some_and(|c| Some(&c.target) != target.as_ref()) {
            if let Some(mut c) = conn.take() {
                let _ = c.ws.close(None);
                let _ = c.ws.flush();
            }
        }
        let mut sent = false;
        if let Some(t) = target.as_ref() {
            if conn.is_none() && frame.is_some() && last_try.is_none_or(|l| l.elapsed() >= RETRY) {
                last_try = Some(Instant::now());
                match connect(t) {
                    Ok(c) => {
                        conn = Some(c);
                        last_error.clear();
                        notes.push(Note { error: false, text: format!("laser: connected to the bridge at {}:{}", t.host, t.port) });
                    }
                    Err(e) => {
                        if e != last_error {
                            notes.push(Note { error: true, text: e.clone() });
                            last_error = e;
                        }
                    }
                }
            }
            if let Some(c) = conn.as_mut() {
                let result = match frame {
                    Some(mut f) if f.len() >= 16 => {
                        c.seq = c.seq.wrapping_add(1).max(1);
                        f[8..12].copy_from_slice(&c.seq.to_le_bytes());
                        c.ws.send(Message::Binary(f.into())).map(|_| sent = true)
                    }
                    _ => Ok(()),
                }
                .and_then(|_| read_replies(&mut c.ws, &mut notes));
                if let Err(e) = result {
                    let text = format!("laser: lost the bridge at {}:{}: {e}", t.host, t.port);
                    notes.push(Note { error: true, text: text.clone() });
                    last_error = text;
                    conn = None;
                    last_try = Some(Instant::now());
                }
            }
        } else {
            last_error.clear();
        }
        if sent || !notes.is_empty() {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            s.sent += sent as u64;
            s.notes.extend(notes);
            // a Max window nobody reads can't fill memory
            let n = s.notes.len();
            if n > 32 {
                s.notes.drain(..n - 32);
            }
        }
    }
}

fn connect(t: &Target) -> Result<Conn, String> {
    let where_ = format!("{}:{}", t.host, t.port);
    let addr = (t.host.as_str(), t.port).to_socket_addrs().map_err(|e| format!("laser: {where_}: {e}"))?.next().ok_or_else(|| format!("laser: no address for {}", t.host))?;
    let stream = TcpStream::connect_timeout(&addr, RETRY).map_err(|e| format!("laser: no bridge at {where_}: {e}"))?;
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(Some(RETRY)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(RETRY)).map_err(|e| e.to_string())?;
    let (mut ws, _) = tungstenite::client(t.url(), stream).map_err(|e| format!("laser: {where_} is not the bridge: {e}"))?;
    ws.send(Message::text(HELLO)).map_err(|e| format!("laser: {where_}: {e}"))?;
    // from here on a read only takes what has arrived
    ws.get_mut().set_read_timeout(Some(Duration::from_millis(1))).map_err(|e| e.to_string())?;
    Ok(Conn { target: t.clone(), ws, seq: 0 })
}

/// Read what the bridge has sent (its state after the hello, errors), keeping its errors.
fn read_replies(ws: &mut WebSocket<TcpStream>, notes: &mut Vec<Note>) -> Result<(), tungstenite::Error> {
    loop {
        match ws.read() {
            Ok(Message::Text(t)) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(t.as_str()) {
                    if v["type"] == "error" {
                        notes.push(Note { error: true, text: format!("laser: the bridge says: {}", v["message"].as_str().unwrap_or("?")) });
                    }
                }
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return Ok(()),
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chlf;
    use std::net::TcpListener;

    /// A stand-in bridge: accepts one connection and returns what it read (texts, then frames),
    /// after answering the first frame with `reply`.
    fn bridge(reply: Option<&'static str>, frames: usize) -> (u16, std::thread::JoinHandle<(Vec<String>, Vec<Vec<u8>>)>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let (s, _) = l.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut ws = tungstenite::accept(s).unwrap();
            let (mut texts, mut bins) = (Vec::new(), Vec::new());
            while bins.len() < frames {
                match ws.read().unwrap() {
                    Message::Text(t) => texts.push(t.as_str().to_owned()),
                    Message::Binary(b) => {
                        bins.push(b.to_vec());
                        if bins.len() == 1 {
                            if let Some(r) = reply {
                                ws.send(Message::text(r)).unwrap();
                            }
                        }
                    }
                    _ => {}
                }
            }
            (texts, bins)
        });
        (port, h)
    }

    fn wait_for(s: &Sender, what: impl Fn(&Sender) -> bool) {
        let t0 = Instant::now();
        while !what(s) && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn frames_reach_the_bridge_after_a_hello_numbered_from_one() {
        let (port, h) = bridge(Some(r#"{"type":"error","message":"another connection is sending the content"}"#), 3);
        let mut s = Sender::new();
        s.set_target(Some(Target { host: "127.0.0.1".into(), port }));
        for i in 0..3 {
            s.send(chlf::encode(&[], None, 1000));
            wait_for(&s, |s| s.sent() > i);
        }
        let (texts, bins) = h.join().unwrap();
        assert_eq!(texts, [HELLO]);
        let seqs: Vec<u32> = bins.iter().map(|b| chlf::tests::decode(b).0).collect();
        assert_eq!(seqs, [1, 2, 3]);
        wait_for(&s, |s| s.lock().notes.len() >= 2);
        let notes: Vec<Note> = std::iter::from_fn(|| s.take_note()).collect();
        assert!(!notes[0].error && notes[0].text.contains("connected"), "{notes:?}");
        assert!(notes[1].error && notes[1].text.contains("another connection"), "{notes:?}");
    }

    #[test]
    fn a_missing_bridge_is_reported_once_and_tried_again() {
        // a port nobody listens on
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut s = Sender::new();
        s.set_target(Some(Target { host: "127.0.0.1".into(), port }));
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_millis(2500) {
            s.send(chlf::encode(&[], None, 0));
            std::thread::sleep(Duration::from_millis(30));
        }
        let notes: Vec<Note> = std::iter::from_fn(|| s.take_note()).collect();
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].error && notes[0].text.contains("no bridge"), "{notes:?}");
        assert_eq!(s.sent(), 0);
    }
}
