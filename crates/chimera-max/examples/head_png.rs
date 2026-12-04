//! Draw the Jitter head to a PPM file, to look at it without Max:
//! `cargo run -p chimera-max --example head_png -- out.ppm [vowel] [flags]` (then `sips -s format png`).
//! A "vowel" of `speak:some words` speaks them instead, and `CHIMERA_FRAMES=n` draws n frames first.
use chimera_max::head2d::Head2d;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("head.ppm");
    let c = chimera_max::Chimera::new(48000.0);
    let speak = args.get(2).and_then(|a| a.strip_prefix("speak:"));
    if let Some(words) = speak {
        c.message_full("speak", &[], words, words).unwrap();
    } else {
        if let Some(vw) = args.get(2) {
            c.message("vowel", &[f64::NAN], vw).unwrap();
        }
        c.message("gate", &[1.0], "").unwrap();
    }
    let mut buf = vec![0f32; 24000];
    if speak.is_none() {
        c.render(&mut buf);
    }
    let (w, h) = (640, 480);
    let mut head = Head2d::new(w, h);
    let flags = args.get(3).and_then(|f| f.parse().ok()).unwrap_or(127);
    // a few frames, so the trails, particles and formants have something to show
    let mut t = Default::default();
    let frames = std::env::var("CHIMERA_FRAMES").ok().and_then(|n| n.parse().ok()).unwrap_or(30);
    for _ in 0..frames {
        c.render(&mut buf[..1600]);
        c.poll();
        let snap = c.snapshot_into(&mut t);
        head.draw_dt(snap, &t, chimera_max::head2d::Flags(flags), 1.0 / 30.0);
    }
    // how long a frame takes with these flags
    let t0 = std::time::Instant::now();
    for _ in 0..30 {
        let snap = c.snapshot_into(&mut t);
        head.draw_dt(snap, &t, chimera_max::head2d::Flags(flags), 1.0 / 30.0);
    }
    eprintln!("{w}x{h}, flags {flags}: {:.1} ms a frame", t0.elapsed().as_secs_f64() * 1000.0 / 30.0);
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    let rgb: Vec<u8> = head.argb.chunks(4).flat_map(|p| [p[1], p[2], p[3]]).collect();
    f.write_all(&rgb).unwrap();
}

