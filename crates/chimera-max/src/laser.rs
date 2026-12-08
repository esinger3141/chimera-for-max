//! Sending the laser frames (`head2d::Head2d::laser_json`) to a host and port, off Max's threads:
//! the newest frame waits in a slot, and a sender thread takes it; a frame not yet sent when the
//! next arrives is dropped, so a slow or absent receiver never holds Max up.
//!
//! UDP: one datagram a frame (at most 65 507 bytes). TCP: each frame followed by a newline,
//! reconnecting at most once a second while the receiver is away.

use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Where frames go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub tcp: bool,
}

#[derive(Default)]
struct Slot {
    frame: Option<Vec<u8>>,
    target: Option<Target>,
    quit: bool,
    /// the last problem, not yet reported
    error: Option<String>,
    /// frames sent and dropped (tests, diagnostics)
    sent: u64,
}

/// The sender: a thread, started on first use, stopped on drop.
pub struct Sender {
    slot: Arc<(Mutex<Slot>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

/// The largest UDP payload.
const UDP_MAX: usize = 65_507;

impl Default for Sender {
    fn default() -> Self {
        Self::new()
    }
}

impl Sender {
    pub fn new() -> Sender {
        Sender { slot: Arc::new((Mutex::new(Slot::default()), Condvar::new())), thread: None }
    }

    /// Send to `target` from now on; None stops sending.
    pub fn set_target(&mut self, target: Option<Target>) {
        let (m, cv) = &*self.slot;
        let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
        if s.target != target {
            s.target = target;
            s.frame = None;
            cv.notify_one();
        }
    }

    /// Queue a frame (replacing one not yet sent), starting the thread if need be.
    pub fn send(&mut self, frame: &str) {
        if self.thread.is_none() {
            let slot = self.slot.clone();
            self.thread = std::thread::Builder::new().name("chimera~ laser".into()).spawn(move || run(slot)).ok();
        }
        let (m, cv) = &*self.slot;
        let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
        if s.target.is_some() {
            s.frame = Some(frame.as_bytes().to_vec());
            cv.notify_one();
        }
    }

    /// The last problem since the last call, if any.
    pub fn take_error(&self) -> Option<String> {
        self.slot.0.lock().unwrap_or_else(|e| e.into_inner()).error.take()
    }

    /// Frames sent so far.
    pub fn sent(&self) -> u64 {
        self.slot.0.lock().unwrap_or_else(|e| e.into_inner()).sent
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        {
            let (m, cv) = &*self.slot;
            m.lock().unwrap_or_else(|e| e.into_inner()).quit = true;
            cv.notify_one();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run(slot: Arc<(Mutex<Slot>, Condvar)>) {
    let (m, cv) = &*slot;
    let mut udp: Option<UdpSocket> = None;
    let mut tcp: Option<(Target, TcpStream)> = None;
    let mut last_try: Option<Instant> = None;
    loop {
        let (frame, target) = {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            while !s.quit && s.frame.is_none() {
                s = cv.wait(s).unwrap_or_else(|e| e.into_inner());
            }
            if s.quit {
                return;
            }
            (s.frame.take().unwrap_or_default(), s.target.clone())
        };
        let Some(target) = target else {
            continue;
        };
        let result = if target.tcp {
            send_tcp(&target, &frame, &mut tcp, &mut last_try)
        } else {
            tcp = None;
            send_udp(&target, &frame, &mut udp)
        };
        let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
        match result {
            Ok(true) => s.sent += 1,
            Ok(false) => {}
            Err(e) => s.error = Some(e),
        }
    }
}

fn send_udp(t: &Target, frame: &[u8], sock: &mut Option<UdpSocket>) -> Result<bool, String> {
    if frame.len() > UDP_MAX {
        return Err(format!("laser: a frame of {} bytes is too big for UDP (65507 at most): use @laserproto tcp, or fewer laser layers", frame.len()));
    }
    let addr = (t.host.as_str(), t.port).to_socket_addrs().map_err(|e| format!("laser: {}:{}: {e}", t.host, t.port))?.next().ok_or_else(|| format!("laser: no address for {}", t.host))?;
    if sock.as_ref().is_none_or(|s| s.local_addr().map(|a| a.is_ipv4() != addr.is_ipv4()).unwrap_or(true)) {
        let any = if addr.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
        let u = UdpSocket::bind(any).map_err(|e| format!("laser: UDP: {e}"))?;
        // macOS caps a datagram at its send buffer (9216 bytes by default): make room for the
        // largest, or every frame of the head (about 30 KB) fails as "Message too long"
        socket2::SockRef::from(&u).set_send_buffer_size(UDP_MAX + 4096).map_err(|e| format!("laser: UDP buffer: {e}"))?;
        *sock = Some(u);
    }
    let s = sock.as_ref().ok_or("laser: no UDP socket")?;
    s.send_to(frame, addr).map_err(|e| format!("laser: sending to {}:{}: {e}", t.host, t.port))?;
    Ok(true)
}

fn send_tcp(t: &Target, frame: &[u8], conn: &mut Option<(Target, TcpStream)>, last_try: &mut Option<Instant>) -> Result<bool, String> {
    if conn.as_ref().is_some_and(|(ct, _)| ct != t) {
        *conn = None;
    }
    if conn.is_none() {
        // the receiver is away: try again at most once a second, dropping frames meanwhile
        if last_try.is_some_and(|l| l.elapsed() < Duration::from_secs(1)) {
            return Ok(false);
        }
        *last_try = Some(Instant::now());
        let addr = (t.host.as_str(), t.port).to_socket_addrs().map_err(|e| format!("laser: {}:{}: {e}", t.host, t.port))?.next().ok_or_else(|| format!("laser: no address for {}", t.host))?;
        let s = TcpStream::connect_timeout(&addr, Duration::from_secs(1)).map_err(|e| format!("laser: connecting to {}:{}: {e}", t.host, t.port))?;
        let _ = s.set_nodelay(true);
        let _ = s.set_write_timeout(Some(Duration::from_secs(1)));
        *conn = Some((t.clone(), s));
    }
    let Some((_, s)) = conn.as_mut() else {
        return Ok(false);
    };
    if let Err(e) = s.write_all(frame).and_then(|_| s.write_all(b"\n")) {
        *conn = None;
        return Err(format!("laser: sending to {}:{}: {e}", t.host, t.port));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    #[test]
    fn frames_arrive_over_udp_and_tcp() {
        // UDP
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let port = rx.local_addr().unwrap().port();
        let mut s = Sender::new();
        s.set_target(Some(Target { host: "127.0.0.1".into(), port, tcp: false }));
        s.send("{\"frame\":1}");
        let mut buf = vec![0u8; 65_536];
        let n = rx.recv(&mut buf).unwrap();
        assert_eq!(&buf[..n], b"{\"frame\":1}");
        // a frame the size of the head's (macOS's default limit is 9216 bytes)
        let big = format!("{{\"pad\":\"{}\"}}", "x".repeat(60_000));
        s.send(&big);
        let n = rx.recv(&mut buf).unwrap();
        assert_eq!(n, big.len());

        // TCP, newline after each frame
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        s.set_target(Some(Target { host: "127.0.0.1".into(), port, tcp: true }));
        s.send("{\"frame\":2}");
        let (conn, _) = l.accept().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut line = String::new();
        BufReader::new(conn).read_line(&mut line).unwrap();
        assert_eq!(line, "{\"frame\":2}\n");
        assert!(s.take_error().is_none());
    }

    #[test]
    fn a_frame_too_big_for_udp_is_reported_not_sent() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = rx.local_addr().unwrap().port();
        let mut s = Sender::new();
        s.set_target(Some(Target { host: "127.0.0.1".into(), port, tcp: false }));
        s.send(&"x".repeat(70_000));
        let t0 = Instant::now();
        let mut err = None;
        while err.is_none() && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
            err = s.take_error();
        }
        assert!(err.is_some_and(|e| e.contains("too big for UDP")));
    }
}
