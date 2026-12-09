//! The 2D head for Jitter: the web app's side view (`src/ui/render/profile.ts`, `anatomy.ts`,
//! `readouts.ts` and `expression.ts`), drawn as glowing lines into an ARGB char image.
//!
//! Always drawn: the head and airway, the tongue, jaw, lips and soft palate in their slot
//! colours, and the airway's cross-sections lit by sound pressure. Each of the rest is a flag
//! ([`Flags`]): handles, readouts, airflow particles, turbulence, trails (afterglow), the eye's
//! gaze, and the face's expression. Left out: hover and drag highlights, the calipers, and the
//! 3D head's nod and tilt.
//!
//! It runs on Max's main thread, never the audio thread. It has its own tract model (and, for
//! the formants and the noise source's place, its own airway), so it needs nothing from the engine
//! but a telemetry snapshot.

use std::collections::VecDeque;
use std::time::Instant;

use chimera::airway::frequency::{find_peaks, transfer_function};
use chimera::anatomy::geom::Vec2;
use chimera::anatomy::human::{BodyMix, HumanArtic, HumanFrame, HumanVocalTract, N_ARTIC};
use chimera::phonetics::{planner, vowel_data};
use chimera::voice::human_airway::HumanAirway;
use chimera::voice::human_voice::{VoiceTelemetry, oversample_for};

use crate::strokes::{self, stroke as sk};
use crate::hershey::{self, Path};

type Rgb = [f32; 3];

const fn hex(c: u32) -> Rgb {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

// src/ui/colors.ts → V and TEXT
const BLUE: Rgb = hex(0x4fb6f2);
const BLUE_MID: Rgb = hex(0x3487c4);
const BLUE_DIM: Rgb = hex(0x1f5f8c);
const GREEN: Rgb = hex(0x5be381);
const RED: Rgb = hex(0xff5d40);
const PINK: Rgb = hex(0xff73cf);
const WHITE: Rgb = hex(0xeef6f8);
const AMBER: Rgb = hex(0xffb340);
const TEXT_SECONDARY: Rgb = hex(0xe2f5fc);
const STREAK: Rgb = hex(0xffe2a8);
const SPARK: Rgb = hex(0xf4fbff);
const HEAT: [(f32, Rgb); 5] = [(0.0, hex(0x3a2408)), (0.35, hex(0xc9822a)), (0.6, hex(0xffb340)), (0.82, hex(0xffe39a)), (1.0, hex(0xfff8ec))];

/// the whole head in body cm (anatomy.ts → HEAD)
const HEAD: (f64, f64, f64, f64) = (-9.4, 10.25, -4.55, 23.5);
/// dyn/cm² in one cmH₂O
const CM_H2O: f64 = 980.665;
/// expression.ts: the Mandarin-only vowels the vowel space leaves out (analysis.ts → NOT_ON_THE_MAP)
const NOT_ON_THE_MAP: [&str; 7] = ["ɿ", "ʅ", "u̠", "ʊ̠", "æ̞", "u̝", "ɑ̠"];

/// What to draw besides the head itself. Bits of the C ABI's `flags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flags(pub u32);

impl Flags {
    pub const HANDLES: u32 = 1;
    pub const READOUTS: u32 = 2;
    pub const PARTICLES: u32 = 4;
    pub const TURBULENCE: u32 = 8;
    pub const TRAILS: u32 = 16;
    pub const GAZE: u32 = 32;
    pub const EXPRESSION: u32 = 64;
    /// the words spoken at the lips
    pub const TEXT: u32 = 128;
    pub const ALL: Flags = Flags(255);
    fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }
}

/// What a stroke belongs to, for the laser: one bit each, so a mask picks what is recorded.
pub mod layer {
    /// skull, face, neck, nose, palate, larynx, skin, the airway's walls, teeth, vocal folds
    pub const HEAD: u32 = 1;
    /// tongue, jaw, lips, soft palate
    pub const MOUTH: u32 = 2;
    /// the airway's cross-sections, lit by sound pressure
    pub const AIRWAY: u32 = 4;
    /// the tongue's muscle fibres
    pub const FIBRES: u32 = 8;
    /// the words at the lips
    pub const TEXT: u32 = 16;
    /// the drag handles
    pub const HANDLES: u32 = 32;
    /// formants, the tract's numbers and the four slots
    pub const READOUTS: u32 = 64;
    /// the afterglow of the tongue, jaw and lips
    pub const TRAILS: u32 = 128;
    /// airflow streaks
    pub const PARTICLES: u32 = 256;
    /// sparks at the noise source (points)
    pub const TURBULENCE: u32 = 512;
    /// always on the screen (no attribute hides them there)
    pub const ALWAYS: u32 = HEAD | MOUTH | AIRWAY | FIBRES;

    pub fn name(bit: u32) -> &'static str {
        match bit {
            HEAD => "head",
            MOUTH => "mouth",
            AIRWAY => "airway",
            FIBRES => "fibres",
            TEXT => "text",
            HANDLES => "handles",
            READOUTS => "readouts",
            TRAILS => "trails",
            PARTICLES => "particles",
            _ => "turbulence",
        }
    }
}

/// One line the laser could draw: points in image pixels (y down), as drawn.
#[derive(Clone, Debug)]
pub struct Stroke {
    pub layer: u32,
    /// which part of the head it is: its number in [`crate::strokes::STROKES`], or
    /// [`crate::strokes::UNNAMED`]
    pub stroke: u8,
    pub color: [f32; 3],
    /// brightness 0..1 (a beam's alpha; fading words and trails are dimmer)
    pub alpha: f32,
    /// line width in image pixels
    pub width: f32,
    /// one point: a dot
    pub points: Vec<(f32, f32)>,
}

/// A named stroke for the laser outlet: its points in body cm, y up, as x y x y …
#[derive(Clone, Debug, PartialEq)]
pub struct BodyStroke {
    pub name: &'static str,
    pub color: [f32; 3],
    pub alpha: f32,
    pub xy: Vec<f64>,
}

/// What the engine was doing when the snapshot was taken.
#[derive(Clone, Debug)]
pub struct Snap {
    pub body: BodyMix,
    pub n_ph: usize,
    pub n_or: usize,
    pub sample_rate: f64,
    /// the word being spoken, with a key that changes with each new word
    pub word: Option<(u64, String)>,
}

fn mix(a: Rgb, b: Rgb, u: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u]
}

/// the whitish core of a bright beam (colors.ts → core)
fn core(c: Rgb) -> Rgb {
    mix(c, [1.0; 3], 0.55)
}

fn heat(level: f32) -> Rgb {
    let v = level.clamp(0.0, 1.0);
    for i in 1..HEAT.len() {
        if v <= HEAT[i].0 {
            return mix(HEAT[i - 1].1, HEAT[i].1, (v - HEAT[i - 1].0) / (HEAT[i].0 - HEAT[i - 1].0));
        }
    }
    HEAT[HEAT.len() - 1].1
}

fn pressure_level(rms: f64) -> f64 {
    if !(rms > 0.0) {
        return 0.0;
    }
    let (lo, hi) = (40f64.log10(), 4000f64.log10());
    ((rms.log10() - lo) / (hi - lo)).clamp(0.0, 1.0)
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// one step of x towards target with time constant tau (s)
fn follow(x: f64, target: f64, tau: f64, dt: f64) -> f64 {
    x + (target - x) * (1.0 - (-dt / tau).exp())
}

fn v(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

fn dist(a: Vec2, b: Vec2) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn rotate_about(p: Vec2, c: Vec2, ang: f64) -> Vec2 {
    let (s, co) = ang.sin_cos();
    let (dx, dy) = (p.x - c.x, p.y - c.y);
    v(c.x + dx * co - dy * s, c.y + dx * s + dy * co)
}

/// geom.ts → catmullRom
fn catmull_rom(pts: &[Vec2], per: usize) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(pts.len() * per);
    for i in 0..pts.len() - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let (p1, p2) = (pts[i], pts[i + 1]);
        let p3 = pts[(i + 2).min(pts.len() - 1)];
        for k in 0..per {
            let t = k as f64 / per as f64;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3);
            out.push(v(f(p0.x, p1.x, p2.x, p3.x), f(p0.y, p1.y, p2.y, p3.y)));
        }
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// vector.ts → chaikin (the result is closed, as there)
fn chaikin(p: &[Vec2], it: usize) -> Vec<Vec2> {
    let mut q: Vec<Vec2> = p.to_vec();
    if q.len() > 1 && q[0] == q[q.len() - 1] {
        q.pop();
    }
    for _ in 0..it {
        let mut o = Vec::with_capacity(q.len() * 2);
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            o.push(v(a.x * 0.75 + b.x * 0.25, a.y * 0.75 + b.y * 0.25));
            o.push(v(a.x * 0.25 + b.x * 0.75, a.y * 0.25 + b.y * 0.75));
        }
        q = o;
    }
    if let Some(first) = q.first().copied() {
        q.push(first);
    }
    q
}

/// profile.ts → ellipse (rotation in screen space, negated for body space)
fn ellipse(c: Vec2, rx: f64, ry: f64, rot: f64, n: usize) -> Vec<Vec2> {
    let (sr, cr) = (-rot).sin_cos();
    (0..=n)
        .map(|i| {
            let an = i as f64 / n as f64 * std::f64::consts::TAU;
            let (x, y) = (an.cos() * rx, an.sin() * ry);
            v(c.x + x * cr - y * sr, c.y + x * sr + y * cr)
        })
        .collect()
}

fn round_rect(p0: Vec2, p1: Vec2, r: f64) -> Vec<Vec2> {
    let (x0, x1, y0, y1) = (p0.x.min(p1.x), p0.x.max(p1.x), p0.y.min(p1.y), p0.y.max(p1.y));
    let rr = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
    let mut o = Vec::new();
    let mut corner = |cx: f64, cy: f64, a0: f64| {
        for i in 0..=6 {
            let an = a0 + i as f64 / 6.0 * std::f64::consts::FRAC_PI_2;
            o.push(v(cx + an.cos() * rr, cy + an.sin() * rr));
        }
    };
    let pi = std::f64::consts::PI;
    corner(x1 - rr, y1 - rr, 0.0);
    corner(x0 + rr, y1 - rr, pi / 2.0);
    corner(x0 + rr, y0 + rr, pi);
    corner(x1 - rr, y0 + rr, 1.5 * pi);
    o.push(o[0]);
    o
}

fn wall_x(y: f64) -> f64 {
    -1.2 - 0.025 * y
}

/// A small fast random source (the web view uses Math.random).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

// ------------------------------------------------------------------ the raster

/// An RGB float image that beams add light to, as the web view's "lighter" canvas does.
struct Raster {
    w: usize,
    h: usize,
    rgb: Vec<f32>,
    /// one path's coverage, so its joints and crossings don't add twice (canvas strokes a path once)
    cov: Vec<f32>,
    small: Vec<f32>,
    tmp: Vec<f32>,
    /// the layer being drawn ([`layer`])
    layer: u32,
    /// the stroke being drawn ([`crate::strokes::STROKES`]), as anatomy.ts names each line
    stroke: u8,
    /// the layers drawn into pixels, and the layers recorded as strokes
    screen: u32,
    laser: u32,
    strokes: Vec<Stroke>,
}

#[derive(Clone, Copy, Default)]
struct Beam {
    alpha: f32,
    hot: bool,
    close: bool,
}

fn beam(alpha: f32) -> Beam {
    Beam { alpha, hot: false, close: false }
}

const HOT: Beam = Beam { alpha: 1.0, hot: true, close: false };
const CLOSED: Beam = Beam { alpha: 1.0, hot: false, close: true };

fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

impl Raster {
    fn new(w: usize, h: usize) -> Raster {
        Raster { w, h, rgb: vec![0.0; w * h * 3], cov: vec![0.0; w * h], small: Vec::new(), tmp: Vec::new(), layer: layer::HEAD, stroke: strokes::UNNAMED, screen: !0, laser: 0, strokes: Vec::new() }
    }

    /// Lay a path's coverage into `cov` (round joins and caps); returns the box it touched.
    fn cover(&mut self, path: &[Vec<(f32, f32)>], width: f32, close: bool) -> Option<(usize, usize, usize, usize)> {
        let r = width / 2.0;
        // a hairline still shows, dimmer, as canvas draws it
        let thin = width.min(1.0);
        let (mut bx0, mut by0, mut bx1, mut by1) = (usize::MAX, usize::MAX, 0usize, 0usize);
        for pts in path {
            if pts.is_empty() {
                continue;
            }
            let n = if pts.len() == 1 { 2 } else { pts.len() + (close && pts.len() > 2) as usize };
            for i in 1..n {
                let (ax, ay) = pts[(i - 1) % pts.len()];
                let (cx, cy) = pts[i % pts.len()];
                if !(ax.is_finite() && ay.is_finite() && cx.is_finite() && cy.is_finite()) {
                    continue;
                }
                let fx0 = (ax.min(cx) - r - 1.0).floor();
                let fy0 = (ay.min(cy) - r - 1.0).floor();
                let fx1 = (ax.max(cx) + r + 1.0).ceil();
                let fy1 = (ay.max(cy) + r + 1.0).ceil();
                if fx1 < 0.0 || fy1 < 0.0 || fx0 >= self.w as f32 || fy0 >= self.h as f32 {
                    continue;
                }
                let (x0, y0) = (fx0.max(0.0) as usize, fy0.max(0.0) as usize);
                let (x1, y1) = ((fx1 as usize).min(self.w - 1), (fy1 as usize).min(self.h - 1));
                let (dx, dy) = (cx - ax, cy - ay);
                let len2 = (dx * dx + dy * dy).max(1e-9);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
                        let (ex, ey) = (px - (ax + t * dx), py - (ay + t * dy));
                        let c = (r + 0.5 - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0) * thin;
                        let k = y * self.w + x;
                        if c > self.cov[k] {
                            self.cov[k] = c;
                        }
                    }
                }
                bx0 = bx0.min(x0);
                by0 = by0.min(y0);
                bx1 = bx1.max(x1);
                by1 = by1.max(y1);
            }
        }
        (bx0 != usize::MAX).then_some((bx0, by0, bx1, by1))
    }

    /// Keep a path's lines for the laser: a closed one ends where it began, and a clipped one is
    /// cut into the runs inside the polygon (checked every 1.5 px).
    fn record(&mut self, path: &[Vec<(f32, f32)>], color: Rgb, width: f32, o: Beam, clip: Option<&[(f32, f32)]>) {
        for pts in path {
            if pts.is_empty() {
                continue;
            }
            let mut line = pts.clone();
            if o.close && line.len() > 2 && line.first() != line.last() {
                line.push(line[0]);
            }
            let runs = match clip {
                None => vec![line],
                Some(poly) => {
                    let mut runs: Vec<Vec<(f32, f32)>> = Vec::new();
                    let mut cur: Vec<(f32, f32)> = Vec::new();
                    let visit = |q: (f32, f32), cur: &mut Vec<(f32, f32)>, runs: &mut Vec<Vec<(f32, f32)>>| {
                        if inside(poly, q.0, q.1) {
                            cur.push(q);
                        } else if !cur.is_empty() {
                            runs.push(std::mem::take(cur));
                        }
                    };
                    visit(line[0], &mut cur, &mut runs);
                    for seg in line.windows(2) {
                        let (a, b) = (seg[0], seg[1]);
                        let n = (((b.0 - a.0).hypot(b.1 - a.1)) / 1.5).ceil().max(1.0) as usize;
                        for i in 1..=n {
                            let u = i as f32 / n as f32;
                            visit((a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u), &mut cur, &mut runs);
                        }
                    }
                    if !cur.is_empty() {
                        runs.push(cur);
                    }
                    // thin the runs back to about the path's own spacing
                    runs.into_iter().map(|r| r.iter().copied().enumerate().filter(|(i, _)| i % 4 == 0 || *i == r.len() - 1).map(|(_, q)| q).collect()).collect()
                }
            };
            for points in runs {
                if points.len() == 1 && pts.len() > 1 {
                    continue;
                }
                self.strokes.push(Stroke { layer: self.layer, stroke: self.stroke, color, alpha: o.alpha, width, points });
            }
        }
    }

    /// Stroke a path additively, as a beam (vector.ts → beam); `clip` keeps it inside a polygon.
    fn path(&mut self, path: &[Vec<(f32, f32)>], color: Rgb, width: f32, o: Beam, clip: Option<&[(f32, f32)]>) {
        if self.laser & self.layer != 0 {
            self.record(path, color, width, o, clip);
        }
        if self.screen & self.layer == 0 {
            return;
        }
        let Some((bx0, by0, bx1, by1)) = self.cover(path, width, o.close) else {
            return;
        };
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let k = y * self.w + x;
                let c = self.cov[k];
                if c <= 0.0 {
                    continue;
                }
                self.cov[k] = 0.0;
                if let Some(poly) = clip {
                    if !inside(poly, x as f32 + 0.5, y as f32 + 0.5) {
                        continue;
                    }
                }
                let a = c * o.alpha;
                for ch in 0..3 {
                    self.rgb[k * 3 + ch] += color[ch] * a;
                }
            }
        }
        if o.hot {
            // the whitish core is laid over the line, not added to it
            self.over(path, core(color), width * 0.42, o.close, 1.0);
        }
    }

    /// A source-over stroke: the beam's core, or a label's black halo (never recorded: the laser
    /// draws the line once, and black is no light).
    fn over(&mut self, path: &[Vec<(f32, f32)>], color: Rgb, width: f32, close: bool, alpha: f32) {
        if self.screen & self.layer == 0 {
            return;
        }
        let Some((bx0, by0, bx1, by1)) = self.cover(path, width, close) else {
            return;
        };
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let k = y * self.w + x;
                let c = self.cov[k] * alpha;
                if c <= 0.0 {
                    continue;
                }
                self.cov[k] = 0.0;
                for ch in 0..3 {
                    let d = &mut self.rgb[k * 3 + ch];
                    *d = d.min(1.0) * (1.0 - c) + color[ch] * c;
                }
            }
        }
    }

    /// vector.ts → dot: a filled disc, added
    fn dot(&mut self, x: f32, y: f32, r: f32, color: Rgb, alpha: f32) {
        self.path(&[vec![(x, y)]], color, 2.0 * r, beam(alpha), None);
    }

    /// The glow pass (vector.ts → Glow): the frame copied down `down` times, blurred, and screened
    /// back on top at `alpha`.
    fn glow(&mut self, sigma: f32, alpha: f32, down: usize) {
        let (sw, sh) = (self.w.div_ceil(down), self.h.div_ceil(down));
        self.small.clear();
        self.small.resize(sw * sh * 3, 0.0);
        for y in 0..self.h {
            for x in 0..self.w {
                let s = ((y / down) * sw + x / down) * 3;
                for ch in 0..3 {
                    self.small[s + ch] += self.rgb[(y * self.w + x) * 3 + ch].min(1.0);
                }
            }
        }
        let norm = 1.0 / (down * down) as f32;
        self.small.iter_mut().for_each(|x| *x *= norm);
        let sigma = sigma.max(0.3);
        let rad = (sigma * 3.0).ceil().max(1.0) as isize;
        let kern: Vec<f32> = (-rad..=rad).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
        let ksum: f32 = kern.iter().sum();
        self.tmp.clear();
        self.tmp.resize(sw * sh * 3, 0.0);
        for pass in 0..2 {
            let (src, dst) = if pass == 0 { (&self.small, &mut self.tmp) } else { (&self.tmp, &mut self.small) };
            for y in 0..sh as isize {
                for x in 0..sw as isize {
                    let mut acc = [0f32; 3];
                    for (j, kv) in kern.iter().enumerate() {
                        let o = j as isize - rad;
                        let (xx, yy) = if pass == 0 { ((x + o).clamp(0, sw as isize - 1), y) } else { (x, (y + o).clamp(0, sh as isize - 1)) };
                        let s = (yy as usize * sw + xx as usize) * 3;
                        for ch in 0..3 {
                            acc[ch] += src[s + ch] * kv;
                        }
                    }
                    let d = (y as usize * sw + x as usize) * 3;
                    for ch in 0..3 {
                        dst[d + ch] = acc[ch] / ksum;
                    }
                }
            }
        }
        for y in 0..self.h {
            let fy = ((y as f32 + 0.5) / down as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
            let (y0, ty) = (fy.floor() as usize, fy.fract());
            let y1 = (y0 + 1).min(sh - 1);
            for x in 0..self.w {
                let fx = ((x as f32 + 0.5) / down as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
                let (x0, tx) = (fx.floor() as usize, fx.fract());
                let x1 = (x0 + 1).min(sw - 1);
                for ch in 0..3 {
                    let s = |xx: usize, yy: usize| self.small[(yy * sw + xx) * 3 + ch];
                    let g = (s(x0, y0) * (1.0 - tx) + s(x1, y0) * tx) * (1.0 - ty) + (s(x0, y1) * (1.0 - tx) + s(x1, y1) * tx) * ty;
                    let d = &mut self.rgb[(y * self.w + x) * 3 + ch];
                    let a = d.min(1.0);
                    // screen, not add: the halo brightens round a line without bleaching it
                    *d = 1.0 - (1.0 - a) * (1.0 - g * alpha);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ the eye and the face

/// profile.ts → Gaze: still for a few seconds, then a dart somewhere new, now and then straight ahead.
#[derive(Default)]
struct Gaze {
    pitch: f64,
    yaw: f64,
    to_pitch: f64,
    to_yaw: f64,
    next: f64,
}

impl Gaze {
    fn update(&mut self, clock: f64, dt: f64, rng: &mut Rng) {
        if clock >= self.next {
            let centre = rng.next() < 0.35;
            self.to_pitch = if centre { 0.0 } else { (rng.next() * 2.0 - 1.0) * 0.55 };
            self.to_yaw = if centre { 0.0 } else { (rng.next() * 2.0 - 1.0) * 0.9 };
            self.next = clock + 1.2 + rng.next() * 3.5;
        }
        let ease = 1.0 - (-dt * 28.0).exp();
        self.pitch += (self.to_pitch - self.pitch) * ease;
        self.yaw += (self.to_yaw - self.yaw) * ease;
    }
}

/// expression.ts → Spring: overshoots a little, which makes the cheeks jiggle
#[derive(Default)]
struct Spring {
    x: f64,
    v: f64,
}

impl Spring {
    fn step(&mut self, target: f64, dt: f64, hz: f64, damping: f64) -> f64 {
        let w = std::f64::consts::TAU * hz;
        let n = (dt / 0.008).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            self.v += (w * w * (target - self.x) - 2.0 * damping * w * self.v) * h;
            self.x += self.v * h;
        }
        self.x
    }
}

/// expression.ts → Expression, for the side view (no nod or tilt): cheeks puff with the air held
/// behind the lips, brows follow the pitch, the eyes blink and close on a long high note.
struct Expression {
    puff: f64,
    brow: f64,
    lid: f64,
    look_up: f64,
    clock: f64,
    cheeks: Spring,
    reference: f64,
    fast: f64,
    held: f64,
    hold: f64,
    next_blink: f64,
    blink_at: f64,
    second_blink: bool,
}

impl Expression {
    fn new(rng: &mut Rng) -> Expression {
        Expression { puff: 0.0, brow: 0.0, lid: 0.0, look_up: 0.0, clock: 0.0, cheeks: Spring::default(), reference: f64::NAN, fast: f64::NAN, held: 0.0, hold: 0.0, next_blink: 1.5 + rng.next() * 2.0, blink_at: -1.0, second_blink: false }
    }

    fn update(&mut self, t: &VoiceTelemetry, n_ph: usize, dt: f64, rng: &mut Rng) {
        self.clock += dt;
        let voiced = t.voicing > 0.45 && t.gate > 0.3 && t.f0 > 30.0 && t.out_rms > 0.004;
        // cheeks: the pressure a node in from the lips' end of the oral tube
        let i = t.pressure_rms.len().wrapping_sub(3);
        let mouth = if i >= n_ph && i < t.pressure_rms.len() { t.pressure_rms[i] as f64 / CM_H2O } else { 0.0 };
        self.puff = self.cheeks.step(smoothstep(1.5, 7.0, mouth), dt, 6.5, 0.32).clamp(-0.35, 1.25);
        // brows follow the pitch above or below where it has been lately
        let mut dev = 0.0;
        if voiced {
            let l = t.f0.log2();
            if !self.reference.is_finite() || (12.0 * (l - self.reference)).abs() > 14.0 {
                self.reference = l;
                self.fast = l;
            }
            self.reference = follow(self.reference, l, 5.0, dt);
            if (12.0 * (l - self.fast)).abs() > 2.5 {
                self.fast = l;
                self.held = 0.0;
            }
            self.fast = follow(self.fast, l, 0.35, dt);
            self.held += dt;
            dev = 12.0 * (l - self.reference);
        } else {
            self.held = 0.0;
        }
        let brow_to = if voiced { (dev / 6.0).clamp(-0.7, 1.0) } else { 0.0 };
        self.brow = follow(self.brow, brow_to, if voiced { 0.12 } else { 0.45 }, dt);
        self.look_up = 0.32 * self.brow.max(0.0);
        // a long high note closes the eyes; blinks in between
        let hold_to = if voiced { 0.92 * smoothstep(0.9, 1.9, self.held) * smoothstep(0.15, 0.55, self.brow) } else { 0.0 };
        self.hold = follow(self.hold, hold_to, if hold_to > self.hold { 0.35 } else { 0.08 }, dt);
        if self.clock >= self.next_blink && self.hold < 0.2 {
            self.blink_at = self.clock;
            self.second_blink = !self.second_blink && rng.next() < 0.18;
            self.next_blink = self.clock + if self.second_blink { 0.28 } else { 2.0 + rng.next() * 4.5 };
        }
        let b = (self.clock - self.blink_at) / 0.17;
        let blink = if self.blink_at >= 0.0 && b < 1.0 { (std::f64::consts::PI * b).sin().max(0.0).powf(0.7) } else { 0.0 };
        self.lid = blink.max(self.hold);
    }
}

/// anatomy.ts → puffProfile: the face's outline round the lips swells forward with puffed cheeks
fn puff_map(f: &HumanFrame, k: f64, puff: f64) -> Option<impl Fn(Vec2) -> Vec2> {
    if puff.abs() < 0.01 || f.upper_lip.len() < 7 || f.lower_lip.len() < 7 {
        return None;
    }
    let l = v((f.upper_lip[6].x + f.lower_lip[6].x) / 2.0, (f.upper_lip[6].y + f.lower_lip[6].y) / 2.0);
    let out = 0.6 * k * puff;
    Some(move |p: Vec2| {
        let dy = (p.y - l.y).abs() / (2.6 * k);
        if dy >= 1.0 {
            return p;
        }
        let w = (1.0 - dy * dy).powi(2) * smoothstep(0.03, 0.45, dy) * smoothstep(l.x - 1.2 * k, l.x - 0.5 * k, p.x);
        v(p.x + out * w, p.y)
    })
}

// ------------------------------------------------------------------ the head

struct Particle {
    s: f64,
    u: f64,
    life: f64,
    px: f32,
    py: f32,
}

/// what the tongue, jaw and lips looked like a moment ago
struct Echo {
    t: f64,
    tongue: Vec<Vec2>,
    jaw: Vec<Vec2>,
    upper_lip: Vec<Vec2>,
    lower_lip: Vec<Vec2>,
}

const ECHO_AGES: [f64; 3] = [0.09, 0.06, 0.03];

/// mouthWords.ts: how long a word takes to fly off (s)
const WORD_FADE: f64 = 0.45;

/// A word at the lips: sounding (`left` None) or flying off since `left`.
struct TrailWord {
    key: u64,
    text: String,
    left: Option<f64>,
}

/// The six handles (anatomy.ts → HandleId), in faceHandles order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleId {
    Tongue,
    Tip,
    Jaw,
    Lips,
    Velum,
    Larynx,
}

impl HandleId {
    const ALL: [HandleId; 6] = [HandleId::Tongue, HandleId::Tip, HandleId::Jaw, HandleId::Lips, HandleId::Velum, HandleId::Larynx];
    fn label(self) -> &'static str {
        ["TONGUE BODY", "TONGUE TIP", "JAW", "LIPS", "SOFT PALATE", "LARYNX"][self as usize]
    }
    fn color(self) -> Rgb {
        [GREEN, BLUE_MID, RED, PINK, WHITE, BLUE_MID][self as usize]
    }
    fn size(self) -> f32 {
        [8.0, 5.0, 7.0, 7.0, 6.0, 5.0][self as usize]
    }
}

/// Where the last frame put things, for the mouse: image pixels ↔ body cm, and the handles.
#[derive(Clone, Copy, Debug)]
pub struct View {
    ox: f64,
    oy: f64,
    /// CSS px per cm
    scale: f64,
    dpr: f64,
    pub handles: [Vec2; 6],
}

impl View {
    /// image pixels → body cm
    pub fn to_body(&self, x: f64, y: f64) -> Vec2 {
        v((x / self.dpr - self.ox) / self.scale, (self.oy - y / self.dpr) / self.scale)
    }

    /// The handle within 22 CSS px of an image point, the nearest (AnatomyView.tsx → pick).
    pub fn pick(&self, x: f64, y: f64) -> Option<HandleId> {
        let p = self.to_body(x, y);
        let mut best = None;
        let mut bd = 22.0 / self.scale;
        for (i, h) in self.handles.iter().enumerate() {
            let d = dist(*h, p);
            if d < bd {
                bd = d;
                best = Some(HandleId::ALL[i]);
            }
        }
        best
    }
}

/// A readout under the chin (readouts.ts → Slot)
struct Slot {
    label: &'static str,
    value: String,
    unit: Option<&'static str>,
    color: Rgb,
    ipa: bool,
}

pub struct Head2d {
    raster: Raster,
    body: BodyMix,
    tract: HumanVocalTract,
    frame: HumanFrame,
    /// an airway like the engine's, for the formants and the noise source's place
    airway: Option<(BodyMix, f64, HumanAirway)>,
    freqs: Vec<f64>,
    formants: Vec<f64>,
    tick: u32,
    particles: Vec<Particle>,
    echoes: VecDeque<Echo>,
    last_echo: f64,
    clock: f64,
    last: Option<Instant>,
    gaze: Gaze,
    face: Expression,
    rng: Rng,
    /// the words at the lips (mouthWords.ts → Trail)
    trail: Vec<TrailWord>,
    /// the last frame's layout and handles
    pub view: Option<View>,
    /// frames drawn, for the laser's frame number
    frames: u64,
    /// the handle under the mouse or being dragged: drawn larger, ringed and named
    pub active: Option<HandleId>,
    /// the image, ARGB, row-major, `w * 4` bytes a row
    pub argb: Vec<u8>,
}

impl Head2d {
    pub fn new(w: usize, h: usize) -> Head2d {
        let (w, h) = (w.max(16), h.max(16));
        let mut rng = Rng(0x9e3779b97f4a7c15);
        let particles = (0..170).map(|_| Particle { s: rng.next() * 17.0, u: rng.next() * 2.0 - 1.0, life: rng.next(), px: f32::NAN, py: f32::NAN }).collect();
        let face = Expression::new(&mut rng);
        Head2d {
            raster: Raster::new(w, h),
            body: BodyMix::MALE,
            tract: HumanVocalTract::new(BodyMix::MALE.body()),
            frame: HumanFrame::default(),
            airway: None,
            freqs: (0..360).map(|i| 60.0 * (8000.0f64 / 60.0).powf(i as f64 / 359.0)).collect(),
            formants: Vec::new(),
            tick: 0,
            particles,
            echoes: VecDeque::new(),
            last_echo: -1.0,
            clock: 0.0,
            last: None,
            gaze: Gaze::default(),
            face,
            rng,
            trail: Vec::new(),
            view: None,
            frames: 0,
            active: None,
            argb: vec![0; w * h * 4],
        }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.raster.w, self.raster.h)
    }

    /// The tract's template ↔ body map, for turning a drag into articulator values.
    pub fn tract(&self) -> &HumanVocalTract {
        &self.tract
    }

    /// Draw one frame from a telemetry snapshot of the voice.
    pub fn draw(&mut self, snap: Snap, t: &VoiceTelemetry, flags: Flags) {
        let now = Instant::now();
        let elapsed = self.last.map_or(1.0 / 30.0, |l| now.duration_since(l).as_secs_f64()).min(0.5);
        self.last = Some(now);
        self.draw_dt(snap, t, flags, elapsed);
    }

    /// Record strokes for the laser from these layers ([`layer`]) on each frame; 0 records none.
    pub fn set_laser(&mut self, mask: u32) {
        self.raster.laser = mask;
    }

    /// The last frame's strokes (empty unless [`Head2d::set_laser`] picked layers).
    pub fn strokes(&self) -> &[Stroke] {
        &self.raster.strokes
    }

    /// The last frame's named strokes for the laser outlet, in body cm (y up), so they don't
    /// depend on the image's size. Nothing drawn yet: none.
    pub fn laser_strokes(&self) -> Vec<BodyStroke> {
        let Some(view) = self.view.as_ref() else {
            return Vec::new();
        };
        self.raster
            .strokes
            .iter()
            .filter_map(|s| {
                let name = strokes::name(s.stroke)?;
                let xy = s.points.iter().flat_map(|&(x, y)| {
                    let q = view.to_body(x as f64, y as f64);
                    [q.x, q.y]
                });
                Some(BodyStroke { name, color: s.color, alpha: s.alpha, xy: xy.collect() })
            })
            .collect()
    }

    /// [`Head2d::draw`] with the time since the last frame given (tests).
    pub fn draw_dt(&mut self, snap: Snap, t: &VoiceTelemetry, flags: Flags, elapsed: f64) {
        if snap.body != self.body {
            self.body = snap.body;
            self.tract = HumanVocalTract::new(snap.body.body());
            self.formants.clear();
            self.echoes.clear();
        }
        if t.artic.len() < N_ARTIC {
            return;
        }
        let vals: Vec<f64> = t.artic.iter().map(|x| *x as f64).collect();
        let a = HumanArtic::from_array(&vals);
        self.tract.compute(&a, &mut self.frame);
        let dt = elapsed.min(0.05);
        self.clock += dt;
        if flags.has(Flags::GAZE) {
            self.gaze.update(self.clock, dt, &mut self.rng);
        } else {
            self.gaze = Gaze::default();
        }
        if flags.has(Flags::EXPRESSION) {
            self.face.update(t, snap.n_ph, elapsed, &mut self.rng);
        } else {
            let (puff, brow, lid, look_up) = (0.0, 0.0, 0.0, 0.0);
            self.face.puff = puff;
            self.face.brow = brow;
            self.face.lid = lid;
            self.face.look_up = look_up;
        }
        let laser = self.raster.laser;
        if flags.has(Flags::READOUTS) || flags.has(Flags::TURBULENCE) || laser & (layer::READOUTS | layer::TURBULENCE) != 0 {
            let fs = snap.sample_rate * oversample_for(snap.sample_rate) as f64;
            if !matches!(&self.airway, Some((b, f, _)) if *b == snap.body && *f == fs) {
                self.airway = Some((snap.body, fs, HumanAirway::new(fs, snap.body.body())));
            }
        }
        if flags.has(Flags::READOUTS) || laser & layer::READOUTS != 0 {
            self.tick = self.tick.wrapping_add(1);
            if self.tick % 4 == 0 || self.formants.is_empty() {
                if let Some((_, _, air)) = self.airway.as_mut() {
                    air.apply(&a, 0.0);
                    let el = air.net.linear_elements();
                    let h = transfer_function(&el, air.pharynx.first_node(), &self.freqs, &[air.glottis_port]);
                    self.formants = find_peaks(&self.freqs, &h.mag, 150.0).iter().map(|p| p.freq).take(5).collect();
                }
            }
        }
        for x in self.raster.rgb.iter_mut() {
            *x = 0.0;
        }
        // what goes into the pixels: the head always, the rest as the flags say
        let shown = [(Flags::HANDLES, layer::HANDLES), (Flags::READOUTS, layer::READOUTS), (Flags::PARTICLES, layer::PARTICLES), (Flags::TURBULENCE, layer::TURBULENCE), (Flags::TRAILS, layer::TRAILS), (Flags::TEXT, layer::TEXT)];
        self.raster.screen = shown.iter().filter(|(f, _)| flags.has(*f)).fold(layer::ALWAYS, |m, (_, l)| m | l);
        self.raster.strokes.clear();
        self.raster.stroke = strokes::UNNAMED;
        self.frames += 1;
        self.paint(&a, snap, t, flags, dt);
        let (w, h) = (self.raster.w, self.raster.h);
        let dpr = Self::dpr(w, h);
        self.raster.glow(2.0 * dpr / 4.0, 0.75, 4);
        for i in 0..w * h {
            self.argb[i * 4] = 255;
            for ch in 0..3 {
                self.argb[i * 4 + 1 + ch] = (self.raster.rgb[i * 3 + ch].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }

    /// Image pixels per CSS pixel: the web view's look at 640 × 480, scaled up or down.
    fn dpr(w: usize, h: usize) -> f32 {
        (w as f32 / 640.0).min(h as f32 / 480.0).max(0.5)
    }

    fn paint(&mut self, a: &HumanArtic, snap: Snap, t: &VoiceTelemetry, flags: Flags, dt: f64) {
        let f = &self.frame;
        let tr = &self.tract;
        let k = tr.scale();
        let ph = self.body.body().pharynx;
        let dpr = Self::dpr(self.raster.w, self.raster.h);
        // the canvas in CSS pixels (anatomy.ts → resize)
        let (w, h) = (self.raster.w as f64 / dpr as f64, self.raster.h as f64 / dpr as f64);
        // the layout leaves room for the readouts only when the screen shows them
        let readouts = flags.has(Flags::READOUTS);
        let wants = |bit: u32| self.raster.screen & bit != 0 || self.raster.laser & bit != 0;
        let (want_particles, want_trails, want_turbulence, want_handles, want_text, want_readouts) = (wants(layer::PARTICLES), wants(layer::TRAILS), wants(layer::TURBULENCE), wants(layer::HANDLES), wants(layer::TEXT), wants(layer::READOUTS));
        let compact = w < 560.0;
        let (pad_x, pad_t, pad_b) = (12.0, if compact && readouts { 62.0 } else { 10.0 }, if compact && readouts { 92.0 } else { 8.0 });
        let (hw, hh) = (HEAD.1 - HEAD.0, HEAD.3 - HEAD.2);
        let scale = ((w - 2.0 * pad_x) / hw).min((h - pad_t - pad_b) / hh).max(1.0);
        let spare = w - 2.0 * pad_x - hw * scale;
        let ox = pad_x + if compact || !readouts { spare / 2.0 } else { (spare / 2.0).min((spare - 220.0).max(0.0)) } - HEAD.0 * scale;
        let oy = pad_t + ((h - pad_t - pad_b - hh * scale) / 2.0).max(0.0) + HEAD.3 * scale;
        let d = dpr;
        let css = |p: Vec2| (ox + p.x * scale, oy - p.y * scale);
        let px = |p: &Vec2| (((ox + p.x * scale) as f32) * d, ((oy - p.y * scale) as f32) * d);
        let pts = |v: &[Vec2]| v.iter().map(px).collect::<Vec<_>>();

        let p = |x: f64, y: f64| tr.p(x, y);
        let b = |x: f64, y: f64| v(x * k, (if y < 7.0 { 7.0 - (7.0 - y) * ph } else { y }) * k);
        let condyle = p(-2.5, 10.5);
        let phi = -a.jaw.clamp(-0.2, 3.0) * k / dist(p(-2.5, 10.5), p(6.95, 7.75));
        let j = |x: f64, y: f64| rotate_about(p(x, y), condyle, phi);
        let lar = a.larynx * k;
        let g = f.glottis;

        // ---- profile.ts → buildProfile
        let ul_out = &f.upper_lip[7.min(f.upper_lip.len())..];
        let ll_out = &f.lower_lip[7.min(f.lower_lip.len())..];
        let neck_front = catmull_rom(&[b(2.3, -4.6), b(2.38, -1.5), b(2.52, 0.4), b(3.0, 1.7), j(5.3, 3.0), j(7.25, 3.35), j(7.95, 4.6), j(7.55, 5.7)], 4);
        let face_start = ul_out.last().copied().unwrap_or(b(7.0, 10.0));
        let face = catmull_rom(&[face_start, b(7.05, 10.6), b(7.75, 10.78), b(8.75, 11.05), b(9.25, 11.65), b(8.95, 12.6), b(8.35, 13.9), b(7.7, 15.0), b(7.95, 16.1), b(7.9, 18.1), b(6.9, 20.5)], 4);
        let cranium = catmull_rom(&[b(6.9, 20.5), b(3.0, 22.9), b(-2.2, 22.7), b(-6.9, 19.6), b(-8.7, 15.4), b(-8.3, 11.9), b(-7.4, 8.9), b(-6.8, 4.8), b(-6.6, 0.0), b(-6.6, -4.6)], 4);
        let mut skin_lower = neck_front.clone();
        skin_lower.extend(ll_out.iter().rev());
        let mut skin_upper: Vec<Vec2> = ul_out.to_vec();
        skin_upper.extend(&face[1..]);
        skin_upper.extend(&cranium[1..]);
        let inset = catmull_rom(
            &[b(1.85, -4.6), b(1.9, -0.8), b(2.3, 1.6), j(5.2, 3.6), j(6.9, 3.9), j(7.4, 4.9), j(7.2, 5.9), b(6.6, 9.9), b(7.6, 10.9), b(8.55, 11.5), b(8.1, 13.4), b(7.25, 15.2), b(7.45, 18.0), b(3.0, 22.2), b(-2.0, 22.0), b(-6.3, 19.2), b(-7.9, 15.3), b(-7.6, 12.0), b(-6.7, 8.7), b(-6.1, 4.6), b(-6.0, -4.6)],
            3,
        );
        let skull = catmull_rom(&[b(7.0, 16.2), b(7.3, 18.5), b(6.0, 20.7), b(3.0, 22.1), b(-2.0, 22.0), b(-6.3, 19.2), b(-7.9, 15.3), b(-7.4, 12.6), b(-4.6, 12.2), b(-2.2, 13.3), b(1.0, 13.7), b(4.1, 14.1), b(6.2, 14.9)], 4);
        let brain = catmull_rom(&[b(6.55, 16.3), b(6.75, 18.4), b(5.5, 20.1), b(2.8, 21.4), b(-1.9, 21.3), b(-5.8, 18.8), b(-7.1, 15.4), b(-6.7, 13.1), b(-4.4, 12.8), b(-2.1, 13.9), b(1.0, 14.3), b(4.0, 14.7), b(5.9, 15.4)], 4);
        let sulcus = catmull_rom(&[b(5.4, 19.4), b(2.4, 20.5), b(-1.4, 20.4), b(-4.8, 18.4)], 4);
        let eye_c = b(6.5, 15.4);
        let eye = ellipse(eye_c, 1.1 * k, 0.95 * k, 0.0, 40);
        let mut vertebrae = Vec::new();
        for i in 0..9 {
            let y0 = -4.4 + i as f64 * 1.75;
            if y0 > 10.5 {
                break;
            }
            let x0 = wall_x(y0) - 2.25;
            vertebrae.push(round_rect(p(x0, y0 + 1.4), p(x0 + 1.6, y0), 0.32 * k));
        }
        let cords = [vec![p(-5.3, -4.6), p(-4.5, -4.6), p(-4.5, 11.8), p(-5.1, 12.4), p(-5.6, 11.6)], vec![p(-5.1, -4.6), p(-4.7, -4.6), p(-4.72, 11.4), p(-5.15, 11.6)]];
        let nasal = catmull_rom(&[b(0.3, 11.2), b(1.1, 10.25), b(2.7, 10.75), b(4.6, 10.85), b(6.4, 10.65), b(7.6, 10.85), b(8.45, 11.3), b(8.0, 12.2), b(6.7, 13.4), b(4.4, 13.9), b(1.8, 13.6), b(0.2, 12.6)], 4);
        let turbinates: Vec<Vec<Vec2>> = [(3.0, 11.45, 2.1, 0.32), (3.5, 12.45, 1.9, 0.3), (4.0, 13.3, 1.45, 0.22)].iter().map(|&(cx, cy, rx, ry)| ellipse(b(cx, cy), rx * k, ry * k, -0.04, 40)).collect();
        let pal_raw = [(1.0, 9.6), (1.8, 9.92), (2.7, 10.18), (3.6, 10.3), (4.4, 10.25), (5.1, 10.05), (5.7, 9.72), (6.15, 9.36), (6.55, 9.15), (7.0, 9.6)];
        let pal_oral: Vec<Vec2> = pal_raw.iter().map(|&(x, y)| p(x, y)).collect();
        let pal_nasal: Vec<Vec2> = pal_oral.iter().map(|q| v(q.x, q.y + 0.55 * k)).collect();
        let jaw_lower: Vec<Vec2> = f.jaw_bone.iter().copied().filter(|q| q.x > 0.8 * k).collect();
        let jaw_upper: Vec<Vec2> = jaw_lower.iter().map(|q| v(q.x, q.y + 0.75 * k)).collect();
        let hy = v(p(1.6, 0.0).x, p(0.0, 2.9).y + 0.6 * lar);
        let hyoid = ellipse(hy, 0.5 * k, 0.28 * k, 0.3, 28);
        let thyroid: Vec<Vec2> = [(0.75, -1.6), (1.75, -0.6), (1.95, 1.2), (1.45, 1.9), (1.15, 1.1), (1.3, -0.4), (0.75, -1.6)].iter().map(|&(dx, dy)| v(g.x + dx * k, g.y + dy * k)).collect();
        let trachea = [vec![v(g.x - 0.65 * k, g.y), v(g.x - 0.75 * k, -4.8)], vec![v(g.x + 0.75 * k, g.y), v(g.x + 0.95 * k, -4.8)]];
        let mut rings = Vec::new();
        for i in 0..4 {
            let y = g.y - (0.9 + i as f64) * k;
            if y < -4.4 {
                break;
            }
            rings.push(vec![v(g.x + 0.8 * k, y), v(g.x + 1.05 * k, y - 0.05), v(g.x + 1.05 * k, y - 0.5 * k), v(g.x + 0.82 * k, y - 0.45 * k), v(g.x + 0.8 * k, y)]);
        }
        let origin = j(6.0, 5.45);
        let tc = f.tongue_center;
        let fibres: Vec<Vec<Vec2>> = (0..=16)
            .map(|i| {
                let ang = std::f64::consts::PI * (0.18 + 0.9 * i as f64 / 16.0);
                let end = v(tc.x + ang.cos() * f.tongue_radius * 1.25, tc.y + ang.sin() * f.tongue_radius * 1.25);
                let ctrl = v(tc.x, (tc.y + origin.y) / 2.0);
                (0..=12)
                    .map(|jj| {
                        let u = jj as f64 / 12.0;
                        let q = |o: f64, c: f64, e: f64| (1.0 - u) * (1.0 - u) * o + 2.0 * (1.0 - u) * u * c + u * u * e;
                        v(q(origin.x, ctrl.x, end.x), q(origin.y, ctrl.y, end.y))
                    })
                    .collect()
            })
            .collect();
        let wall_at_glottis = v(wall_x(g.y / k) * k, g.y);
        let outer_wall: Vec<Vec2> = f.outer.iter().copied().filter(|q| q.y > g.y || q.x > 0.0).collect();
        let glottis_wall = [wall_at_glottis, f.outer.iter().copied().find(|q| q.y > g.y).unwrap_or(wall_at_glottis)];
        let folds = [
            vec![v(g.x - 0.62 * k, g.y + 0.05), v(g.x - 0.1, g.y + 0.12 * k), v(g.x - 0.62 * k, g.y + 0.32 * k), v(g.x - 0.62 * k, g.y + 0.05)],
            vec![v(g.x + 0.72 * k, g.y + 0.05), v(g.x + 0.12, g.y + 0.12 * k), v(g.x + 0.72 * k, g.y + 0.32 * k), v(g.x + 0.72 * k, g.y + 0.05)],
        ];
        let mut lower_teeth = f.lower_teeth.clone();
        lower_teeth.extend([j(6.8, 6.0), j(6.4, 6.2)]);
        if let Some(first) = f.lower_teeth.first() {
            lower_teeth.push(*first);
        }
        let bulge = puff_map(f, k, self.face.puff);
        let puffed = |s: &[Vec2]| -> Vec<Vec2> {
            match &bulge {
                Some(m) => s.iter().map(|q| m(*q)).collect(),
                None => s.to_vec(),
            }
        };

        // ---- anatomy.ts → draw
        let r = &mut self.raster;
        r.layer = layer::HEAD;
        // widths are CSS pixels
        let mut line = |id: u8, s: &[Vec2], c: Rgb, width: f32, o: Beam| {
            r.stroke = id;
            r.path(&[pts(s)], c, width * d, o, None)
        };
        line(sk("inset"), &inset, BLUE_DIM, 0.9, beam(0.9));
        line(sk("skull"), &skull, BLUE_DIM, 0.9, CLOSED);
        line(sk("brain"), &brain, BLUE_MID, 1.1, CLOSED);
        line(sk("sulcus"), &sulcus, BLUE_DIM, 0.9, beam(1.0));
        line(sk("eye"), &eye, BLUE_MID, 1.1, beam(1.0));
        // the lens, moved by the gaze (anatomy.ts → lens)
        let gz = &self.gaze;
        let off = 0.85 * k * gz.yaw.cos();
        let pitch = gz.pitch + self.face.look_up;
        let (sp, cp) = pitch.sin_cos();
        let lc = v(eye_c.x + off * cp, eye_c.y + off * sp);
        let (lrx, lry) = ((0.18 + 0.2 * gz.yaw.sin().abs()) * k, 0.42 * k);
        let lens: Vec<Vec2> = (0..=20)
            .map(|i| {
                let an = i as f64 / 20.0 * std::f64::consts::TAU;
                let (x, y) = (an.cos() * lrx, an.sin() * lry);
                v(lc.x + x * cp - y * sp, lc.y + x * sp + y * cp)
            })
            .collect();
        line(sk("lens"), &lens, BLUE_DIM, 0.9, beam((1.0 - smoothstep(0.45, 0.9, self.face.lid)) as f32));
        // lids and brow (anatomy.ts → eyeFeatures)
        let deg = std::f64::consts::PI / 180.0;
        let arc = |a0: f64, a1: f64| -> Vec<Vec2> { (0..=14).map(|i| a0 + (a1 - a0) * i as f64 / 14.0).map(|an| v(eye_c.x + 1.22 * k * an.cos(), eye_c.y + 1.08 * k * an.sin())).collect() };
        let wide = self.face.brow.max(0.0);
        let up_end = 30.0 * deg + 14.0 * deg * wide;
        let lo = -32.0 * deg;
        let up = up_end + (lo - up_end) * self.face.lid;
        line(sk("lids"), &arc(100.0 * deg, up), BLUE, 1.15, beam(0.9));
        line(sk("lids"), &arc(-78.0 * deg, lo), BLUE, 1.0, beam(0.75));
        let raise = 0.42 * k * self.face.brow;
        let knit = 0.3 * k * (-self.face.brow).max(0.0);
        let brow: Vec<Vec2> = (0..=12)
            .map(|i| {
                let u = -1.0 + i as f64 / 6.0;
                let front = (1.0 + u) / 2.0;
                v(eye_c.x + 0.1 * k + 0.9 * k * u, eye_c.y + 1.4 * k + 0.2 * k * (1.0 - u * u) + raise - knit * front)
            })
            .collect();
        line(sk("brow"), &brow, BLUE, 1.4, beam(0.85));
        for vt in &vertebrae {
            line(sk("vertebrae"), vt, BLUE_DIM, 1.0, beam(1.0));
        }
        line(sk("cords"), &cords[0], BLUE_DIM, 0.8, beam(0.8));
        line(sk("cords"), &cords[1], BLUE_DIM, 0.8, beam(0.6));
        line(sk("nasal"), &nasal, BLUE_MID, 1.0, CLOSED);
        for tb in &turbinates {
            line(sk("turbinates"), tb, BLUE_DIM, 0.9, beam(1.0));
        }
        line(sk("palateOral"), &pal_oral, BLUE_MID, 1.1, beam(1.0));
        line(sk("palateNasal"), &pal_nasal, BLUE_MID, 1.1, beam(1.0));
        line(sk("hyoid"), &hyoid, BLUE_DIM, 1.0, beam(1.0));
        line(sk("thyroid"), &thyroid, BLUE_DIM, 1.0, beam(1.0));
        for tr in &trachea {
            line(sk("trachea"), tr, BLUE_MID, 1.0, beam(1.0));
        }
        for rg in &rings {
            line(sk("rings"), rg, BLUE_DIM, 0.9, beam(1.0));
        }

        // the airway's cross-sections: lit by sound pressure, else a dim grid
        drop(line);
        r.layer = layer::AIRWAY;
        let mut line = |id: u8, s: &[Vec2], c: Rgb, width: f32, o: Beam| {
            r.stroke = id;
            r.path(&[pts(s)], c, width * d, o, None)
        };
        let n_t = t.pressure_rms.len();
        let (n_ph, n_or) = (snap.n_ph, n_t.saturating_sub(snap.n_ph));
        let tele_ok = n_ph > 0 && n_or > 0;
        // analysis.ts → nodeS, the nearest node to s
        let node = |s: f64| -> usize {
            if s <= t.ph_len {
                ((s / t.ph_len.max(1e-6)) * n_ph as f64 - 0.5).round().clamp(0.0, (n_ph - 1) as f64) as usize
            } else {
                n_ph + (((s - t.ph_len) / t.or_len.max(1e-6)) * n_or as f64 - 0.5).round().clamp(0.0, (n_or - 1) as f64) as usize
            }
        };
        for gs in &f.grid {
            if tele_ok {
                let lvl = pressure_level(t.pressure_rms[node(gs.s)] as f64).powf(0.85) as f32;
                line(sk("pressure"), &[gs.inner, gs.outer], heat(lvl), 1.15, beam(0.35 + 0.65 * lvl));
            } else {
                line(sk("grid"), &[gs.inner, gs.outer], BLUE_DIM, 0.9, beam(0.7));
            }
        }
        drop(line);

        // airflow: streaks moving at the local particle velocity u = U/A (anatomy.ts → drawParticles)
        // anatomy.ts → gridPoint: a point across the airway at s (cm from the glottis), u −1..1
        let grid_point = |s: f64, u: f64| -> Option<Vec2> {
            let gr = &f.grid;
            if gr.len() < 2 {
                return None;
            }
            if s <= gr[0].s {
                let tt = (s / gr[0].s.max(0.01)).max(0.0);
                let mid = v((gr[0].inner.x + gr[0].outer.x) / 2.0, (gr[0].inner.y + gr[0].outer.y) / 2.0);
                return Some(v(g.x + (mid.x - g.x) * tt + u * 0.35 * 0.5, g.y + (mid.y - g.y) * tt));
            }
            let last = gr.len() - 1;
            if s >= gr[last].s {
                return None;
            }
            let hi = gr.partition_point(|q| q.s <= s).min(last).max(1);
            let lo = hi - 1;
            let tt = (s - gr[lo].s) / (gr[hi].s - gr[lo].s).max(1e-6);
            let ix = gr[lo].inner.x + (gr[hi].inner.x - gr[lo].inner.x) * tt;
            let iy = gr[lo].inner.y + (gr[hi].inner.y - gr[lo].inner.y) * tt;
            let ox2 = gr[lo].outer.x + (gr[hi].outer.x - gr[lo].outer.x) * tt;
            let oy2 = gr[lo].outer.y + (gr[hi].outer.y - gr[lo].outer.y) * tt;
            let wgt = 0.5 + 0.5 * u * 0.82;
            Some(v(ix + (ox2 - ix) * wgt, iy + (oy2 - iy) * wgt))
        };
        r.layer = layer::PARTICLES;
        r.stroke = strokes::UNNAMED;
        if want_particles && tele_ok && t.flow.len() >= n_t && t.ph_areas.len() + t.or_areas.len() >= n_t {
            let area = |i: usize| if i < t.ph_areas.len() { t.ph_areas[i] } else { t.or_areas[i - t.ph_areas.len()] } as f64;
            let lip_s = f.lip_s;
            let mut band: [Path; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for q in self.particles.iter_mut() {
                let i = node(q.s);
                let uu = t.flow[i] as f64 / area(i).max(0.05);
                let vis = uu.signum() * 2.2 * (uu.abs() / 30.0).ln_1p();
                q.s += vis * dt;
                q.life -= dt * 0.25;
                if (q.s > lip_s || q.s < 0.0 || q.life <= 0.0 || uu.abs() < 3.0) && !(uu.abs() < 3.0 && q.life > 0.0) {
                    q.s = self.rng.next() * 0.8;
                    q.u = self.rng.next() * 2.0 - 1.0;
                    q.life = 0.6 + self.rng.next() * 0.8;
                    q.px = f32::NAN;
                    continue;
                }
                let Some(pos) = grid_point(q.s, q.u) else {
                    continue;
                };
                let (x, y) = px(&pos);
                if q.px.is_finite() {
                    let bi = ((vis.abs() / 6.0).min(1.0) * q.life.min(1.0) * 3.0).floor().clamp(0.0, 2.0) as usize;
                    band[bi].push(vec![(q.px, q.py), (x, y)]);
                }
                q.px = x;
                q.py = y;
            }
            for (i, pa) in band.iter().enumerate() {
                r.path(pa, STREAK, 1.1 * d, beam(0.16 + 0.2 * i as f32), None);
            }
        }

        // afterglow: where the tongue, jaw and lips were a moment ago
        r.layer = layer::TRAILS;
        r.stroke = sk("echoes");
        if want_trails {
            if self.clock - self.last_echo >= 0.028 {
                self.last_echo = self.clock;
                self.echoes.push_back(Echo { t: self.clock, tongue: f.tongue.clone(), jaw: jaw_lower.clone(), upper_lip: chaikin(&puffed(&f.upper_lip), 2), lower_lip: chaikin(&puffed(&f.lower_lip), 2) });
                while self.echoes.front().is_some_and(|e| self.clock - e.t > 0.12) {
                    self.echoes.pop_front();
                }
            }
            for (i, age) in ECHO_AGES.iter().enumerate() {
                let want = self.clock - age;
                let Some(e) = self.echoes.iter().filter(|e| (e.t - want).abs() < 0.016).min_by(|x, y| (x.t - want).abs().total_cmp(&(y.t - want).abs())) else {
                    continue;
                };
                let o = 0.1 + 0.07 * i as f32;
                r.path(&[pts(&e.tongue)], GREEN, d, beam(o), None);
                r.path(&[pts(&e.jaw)], RED, d, beam(o * 0.9), None);
                r.path(&[pts(&e.upper_lip)], PINK, d, beam(o * 0.9), None);
                r.path(&[pts(&e.lower_lip)], PINK, d, beam(o * 0.9), None);
            }
        } else {
            self.echoes.clear();
        }

        // skin, airway walls, teeth, folds
        r.layer = layer::HEAD;
        let mut line = |id: u8, s: &[Vec2], c: Rgb, width: f32, o: Beam| {
            r.stroke = id;
            r.path(&[pts(s)], c, width * d, o, None)
        };
        line(sk("skinLower"), &puffed(&skin_lower), BLUE, 1.7, HOT);
        line(sk("skinUpper"), &puffed(&skin_upper), BLUE, 1.7, HOT);
        line(sk("outerWall"), &outer_wall, BLUE, 1.4, HOT);
        line(sk("innerWall"), &f.inner, BLUE, 1.3, beam(0.9));
        line(sk("glottisWall"), &glottis_wall, BLUE, 1.2, beam(0.8));
        line(sk("epiglottis"), &f.epiglottis[..3.min(f.epiglottis.len())], BLUE, 2.2, beam(0.85));
        line(sk("upperTeeth"), &f.upper_teeth, BLUE_MID, 1.1, CLOSED);
        line(sk("lowerTeeth"), &lower_teeth, BLUE_MID, 1.1, beam(1.0));
        for fo in &folds {
            line(sk("folds"), fo, BLUE, 1.0, beam(1.0));
        }
        drop(line);

        // the four handled articulators in their slot colours
        let tongue = pts(&f.tongue);
        let fib: Path = fibres.iter().map(|fb| pts(fb)).collect();
        r.layer = layer::FIBRES;
        r.stroke = sk("fibres");
        r.path(&fib, GREEN, 0.8 * d, beam(0.32), Some(&tongue));
        r.layer = layer::MOUTH;
        r.stroke = sk("tongue");
        r.path(&[tongue.clone()], GREEN, 1.6 * d, HOT, None);
        r.stroke = sk("jawLower");
        r.path(&[pts(&jaw_lower)], RED, 1.5 * d, HOT, None);
        r.stroke = sk("jawUpper");
        r.path(&[pts(&jaw_upper)], RED, 1.0 * d, beam(0.45), None);
        r.stroke = sk("upperLip");
        r.path(&[pts(&chaikin(&puffed(&f.upper_lip), 2))], PINK, 1.5 * d, HOT, None);
        r.stroke = sk("lowerLip");
        r.path(&[pts(&chaikin(&puffed(&f.lower_lip), 2))], PINK, 1.5 * d, HOT, None);
        r.stroke = sk("velum");
        r.path(&[pts(&chaikin(&f.velum, 3))], WHITE, 1.25 * d, beam(0.92), None);

        // turbulence: white sparks just past the noise source (anatomy.ts → drawTurbulence)
        r.layer = layer::TURBULENCE;
        r.stroke = strokes::UNNAMED;
        if want_turbulence && t.noise_level > 1.0 && t.noise_node >= 0 {
            if let Some((_, _, air)) = self.airway.as_ref() {
                let br = t.noise_node as usize;
                let (pb, pn, ob, on) = (air.pharynx.branch_base, air.pharynx.n, air.oral.branch_base, air.oral.n);
                let s = if br >= pb && br + 1 < pb + pn {
                    (br - pb + 1) as f64 / pn as f64 * t.ph_len
                } else if br >= ob && br + 1 < ob + on {
                    t.ph_len + (br - ob + 1) as f64 / on as f64 * t.or_len
                } else if br == air.glottis_port {
                    0.2
                } else {
                    -1.0
                };
                let intensity = (t.noise_level.log10() / 3.2).min(1.0);
                if s >= 0.0 && intensity > 0.05 {
                    for _ in 0..30 {
                        let (ra, rb, rc, rd) = (self.rng.next(), self.rng.next(), self.rng.next(), self.rng.next());
                        if let Some(pos) = grid_point(s + 0.2 + ra * 1.2, rb * 2.0 - 1.0) {
                            let (x, y) = px(&pos);
                            r.dot(x, y, (0.6 + rc * 1.4) as f32 * d, SPARK, (0.15 + 0.7 * intensity * rd) as f32);
                        }
                    }
                }
            }
        }

        // handles: rings with crosshair ticks (anatomy.ts → faceHandles, drawHandles; vector.ts → handle)
        let mut hpos = [v(0.0, 0.0); 6];
        if f.upper_lip.len() > 6 && f.lower_lip.len() > 6 && !f.velum.is_empty() {
            let lips = v((f.upper_lip[6].x + f.lower_lip[6].x) / 2.0 + 0.15, (f.upper_lip[6].y + f.lower_lip[6].y) / 2.0);
            hpos = [f.tongue_center, f.tip, j(7.5, 4.9), lips, f.velum[f.velum.len() / 2], v(g.x + 1.2 * k, g.y)];
            r.layer = layer::HANDLES;
            if want_handles {
                for (i, id) in HandleId::ALL.iter().enumerate() {
                    let (x, y) = px(&hpos[i]);
                    let on = self.active == Some(*id);
                    let col = id.color();
                    let (rr, tk) = ((id.size() + if on { 2.0 } else { 0.0 }) * d, 4.0 * d);
                    let circle = |rad: f32| -> Vec<(f32, f32)> { (0..=40).map(|i| i as f32 / 40.0 * std::f32::consts::TAU).map(|an| (x + rad * an.cos(), y + rad * an.sin())).collect() };
                    let path = vec![circle(rr), vec![(x - rr - tk, y), (x - rr + 2.0 * d, y)], vec![(x + rr - 2.0 * d, y), (x + rr + tk, y)], vec![(x, y - rr - tk), (x, y - rr + 2.0 * d)], vec![(x, y + rr - 2.0 * d), (x, y + rr + tk)]];
                    r.path(&path, col, 1.25 * d, beam(if on { 1.0 } else { 0.9 }), None);
                    if on {
                        r.path(&[circle(28.0 * d)], col, d, beam(0.75), None);
                        label(r, d, id.label(), x / d + 32.0, y / d - 18.0, 12.0, col, 0.0, 0.18, true);
                    }
                }
            }
        }
        self.view = Some(View { ox, oy, scale, dpr: dpr as f64, handles: hpos });

        // words at the lips (mouthWords.ts): the word being said written in front of the mouth;
        // when the next starts it shrinks, dims and flies up and away
        {
            let clock = self.clock;
            let e = &mut self.trail;
            let word = snap.word.clone();
            let top_matches = matches!((e.last(), &word), (Some(top), Some((k, _))) if top.key == *k);
            if top_matches {
                if let Some(top) = e.last_mut() {
                    top.left = None;
                }
            } else {
                if let Some(top) = e.last_mut() {
                    if top.left.is_none() {
                        top.left = Some(clock);
                    }
                }
                if let Some((key, text)) = word {
                    e.push(TrailWord { key, text, left: None });
                }
            }
            while !e.is_empty() && (e.len() > 8 || e[0].left.is_some_and(|l| clock - l > WORD_FADE)) {
                e.remove(0);
            }
        }
        let r = &mut self.raster;
        r.layer = layer::TEXT;
        if want_text && !self.trail.is_empty() && hpos[3] != v(0.0, 0.0) {
            let (lx, ly) = css(hpos[3]);
            let (lx, ly, w, h) = (lx as f32, ly as f32, w as f32, h as f32);
            let ppc = scale as f32;
            let x0 = lx + ppc * 1.2;
            let ahead = w - x0 - 14.0;
            // no room in front of the mouth: the words go under the chin and fall away downwards
            let below = ahead < 60.0;
            let base = (ppc * 1.7).clamp(26.0, 64.0);
            let by = (h - 14.0).min(ly + ppc * 18.0);
            let mut newest_under = below;
            let n = self.trail.len();
            for (i, tw) in self.trail.iter().enumerate() {
                let age = tw.left.map_or(0.0, |l| self.clock - l) as f32;
                let u = (age / WORD_FADE as f32).min(1.0);
                let text = tw.text.to_uppercase();
                let wide = hershey::text_width(&text, base, 0.05) * 1.08;
                let under = below || wide * 11.0 / base > ahead;
                let room = if under { w - 16.0 } else { ahead };
                let size = if wide > room { base * room / wide } else { base } * (1.0 - 0.55 * u);
                let alpha = if tw.left.is_none() { 1.0 } else { 0.75 * (1.0 - u).powf(1.5) };
                if i == n - 1 && tw.left.is_none() {
                    newest_under = under;
                }
                if under {
                    let half = hershey::text_width(&text, size.max(11.0), 0.05) / 2.0;
                    let cx = lx.max(8.0 + half).min(w - 8.0 - half);
                    label_alpha(r, d, &text, cx, by + age * 120.0, size, WHITE, 0.5, 0.05, true, alpha);
                } else {
                    label_alpha(r, d, &text, x0 + age * 240.0, ly + size * 0.36 - age * 200.0, size, WHITE, 0.0, 0.05, true, alpha);
                }
            }
            // a dotted line from the lips to the word being said
            if !newest_under && self.trail.last().is_some_and(|t| t.left.is_none()) {
                let (a, b) = (lx + 10.0, x0 - 10.0);
                let mut dashes = Vec::new();
                let mut x = a;
                while x < b {
                    dashes.push(vec![(x * d, ly * d), ((x + 2.0).min(b) * d, ly * d)]);
                    x += 7.0;
                }
                r.path(&dashes, WHITE, d, beam(0.7), None);
            }
        }

        // readouts: formants, the tract's numbers, and the four slots (readouts.ts)
        r.layer = layer::READOUTS;
        if want_readouts {
            let mut info = vec![format!("TRACT {:.1} CM", f.length), format!("MOUTH {:.1} CM²", f.lip_area)];
            if tele_ok {
                info.push(format!("F0 {:.1} HZ", t.f0));
                info.push(format!("LUNGS {:.1} CMH₂O", t.p_lung));
            }
            let fm = &self.formants;
            let tongue_slot = if fm.len() >= 2 {
                match nearest_vowel(self.body, fm[0], fm[1]) {
                    Some(ipa) => Slot { label: "TONGUE", value: ipa, unit: None, color: GREEN, ipa: true },
                    None => Slot { label: "TONGUE", value: "-".into(), unit: None, color: GREEN, ipa: false },
                }
            } else {
                Slot { label: "TONGUE", value: "-".into(), unit: None, color: GREEN, ipa: false }
            };
            let slots = [
                tongue_slot,
                Slot { label: "JAW", value: format!("{:.1}", a.jaw), unit: Some("CM"), color: RED, ipa: false },
                Slot { label: "LIPS", value: format!("{:.1}", a.lip_ap), unit: Some("CM"), color: PINK, ipa: false },
                if f.velum_port > 0.02 { Slot { label: "SOFT PALATE", value: format!("{:.2}", f.velum_port), unit: Some("CM²"), color: WHITE, ipa: false } } else { Slot { label: "SOFT PALATE", value: "SHUT".into(), unit: None, color: WHITE, ipa: false } },
            ];
            let slot_origin = (css(v(3.35, 0.0)).0, css(v(0.0, 2.05)).1);
            draw_readouts(r, d, w as f32, h as f32, compact, (slot_origin.0 as f32, slot_origin.1 as f32), fm, &info, &slots);
        }
    }
}

/// The calibrated vowel nearest (F1, F2) for this body (AnatomyView.tsx → nearestVowel).
fn nearest_vowel(body: BodyMix, f1: f64, f2: f64) -> Option<String> {
    let name = if body.child >= 0.5 {
        "child"
    } else if body.female >= 0.5 {
        "female"
    } else {
        "male"
    };
    let table = planner::vowel_table().get(name)?;
    let mut best: Option<(&str, f64)> = None;
    for vr in vowel_data::VOWELS.iter() {
        if NOT_ON_THE_MAP.contains(&vr.ipa) {
            continue;
        }
        let Some(t) = table.get(vr.ipa) else {
            continue;
        };
        if t.formants.len() < 2 {
            continue;
        }
        let dd = ((f1 / t.formants[0]).ln() * 2.2).hypot((f2 / t.formants[1]).ln());
        if best.is_none_or(|(_, bd)| dd < bd) {
            best = Some((vr.ipa, dd));
        }
    }
    best.map(|(s, _)| s.to_string())
}

/// vector.ts → label: Hershey text on a thin black halo. Sizes are CSS pixels; `light` is the
/// hairline weight the web uses from 20 px up.
fn label(r: &mut Raster, d: f32, s: &str, x: f32, y: f32, size: f32, color: Rgb, align: f32, ls: f32, medium: bool) {
    label_alpha(r, d, s, x, y, size, color, align, ls, medium, 1.0);
}

/// [`label`] faded by `alpha` (a word flying off the lips).
#[allow(clippy::too_many_arguments)]
fn label_alpha(r: &mut Raster, d: f32, s: &str, x: f32, y: f32, size: f32, color: Rgb, align: f32, ls: f32, medium: bool, alpha: f32) {
    let size = size.max(11.0);
    let ls = if size < 20.0 { ls.min(0.1) } else { ls };
    let path = hershey::text(s, x * d, y * d, size * d, ls, align);
    let sw = if size >= 20.0 && !medium { (size * 0.045).max(1.0) } else { hershey::weight(size) } * d;
    let halo = (size * 0.22).clamp(3.0, 4.0) * d;
    r.over(&path, [0.0; 3], sw + halo, false, alpha);
    r.path(&path, color, sw, beam(alpha), None);
}

#[allow(clippy::too_many_arguments)]
fn draw_readouts(r: &mut Raster, d: f32, w: f32, h: f32, compact: bool, slot_at: (f32, f32), formants: &[f64], info: &[String], slots: &[Slot]) {
    let ipa = |r: &mut Raster, s: &str, x: f32, y: f32, size: f32, c: Rgb| {
        let path = hershey::ipa(s, x * d, y * d, size * d);
        r.path(&path, c, (size * 0.07).max(0.9) * d, beam(1.0), None);
    };
    if compact {
        if formants.len() >= 3 {
            let cw = (w - 24.0) / 3.0;
            for (i, lab) in ["F1", "F2", "F3"].iter().enumerate() {
                label(r, d, lab, 12.0 + i as f32 * cw, 18.0, 11.0, AMBER, 0.0, 0.12, true);
                label(r, d, &format!("{}", formants[i].round()), 12.0 + i as f32 * cw + 26.0, 18.0, 13.0, AMBER, 0.0, 0.06, true);
            }
        }
        label(r, d, &info.iter().take(2).cloned().collect::<Vec<_>>().join("   "), 12.0, 36.0, 11.0, TEXT_SECONDARY, 0.0, 0.12, true);
        if info.len() > 2 {
            label(r, d, &info[2..].join("   "), 12.0, 50.0, 11.0, TEXT_SECONDARY, 0.0, 0.12, true);
        }
        let n = slots.len().min(4) as f32;
        let cw = (w - 24.0) / n;
        let y0 = h - 82.0;
        let big = (cw * 0.28).clamp(16.0, 30.0);
        for (i, s) in slots.iter().take(4).enumerate() {
            let cx = 12.0 + i as f32 * cw;
            r.dot((cx + 4.0) * d, y0 * d, 3.0 * d, s.color, 1.0);
            label(r, d, s.label, cx + 12.0, y0 + 3.0, 11.0, s.color, 0.0, 0.14, true);
            let by = y0 + 18.0 + big;
            if s.ipa {
                ipa(r, &s.value, cx + big * 0.5, by, big * 1.4, s.color);
            } else {
                label(r, d, &s.value, cx, by, if s.value.chars().count() > 3 { big * 0.62 } else { big }, s.color, 0.0, 0.02, true);
            }
            if let Some(u) = s.unit {
                label(r, d, u, cx, by + 16.0, 11.0, s.color, 0.0, 0.14, true);
            }
        }
        return;
    }
    let fx = w - 18.0;
    let mut y = 26.0;
    if formants.len() >= 3 {
        for (i, lab) in ["F1", "F2", "F3"].iter().enumerate() {
            label(r, d, lab, fx - 78.0, y + i as f32 * 22.0, 12.0, AMBER, 0.0, 0.12, true);
            label(r, d, &format!("{}", formants[i].round()), fx, y + i as f32 * 22.0, 15.0, AMBER, 1.0, 0.08, true);
        }
        label(r, d, "HZ", fx, y + 64.0, 11.0, AMBER, 1.0, 0.06, true);
        y += 110.0;
    }
    for s in info {
        label(r, d, s, fx, y, 11.0, TEXT_SECONDARY, 1.0, 0.14, true);
        y += 16.0;
    }
    let (gx0, gy0) = slot_at;
    let cell_w = ((w - 14.0 - gx0) / 2.0).max(60.0);
    let cell_h = ((h - 8.0 - gy0) / 2.0).clamp(56.0, 112.0);
    let big = (cell_h * 0.4).min(cell_w * 0.32).clamp(22.0, 44.0);
    for (i, s) in slots.iter().take(4).enumerate() {
        let cx = gx0 + (i % 2) as f32 * cell_w;
        let cy = gy0 + (i / 2) as f32 * cell_h;
        r.dot((cx + 6.0) * d, (cy + 4.0) * d, 4.0 * d, s.color, 1.0);
        label(r, d, s.label, cx + 16.0, cy + 8.0, 11.0, s.color, 0.0, 0.2, true);
        let by = cy + 18.0 + big * 1.1;
        let long = s.value.chars().count() > 3;
        if s.ipa {
            ipa(r, &s.value, cx + big * 0.6, by, big * 1.45, s.color);
        } else {
            label(r, d, &s.value, cx, by, if long { big * 0.82 } else { big }, s.color, 0.0, 0.04, true);
        }
        if let Some(u) = s.unit {
            let ux = if s.ipa { cx + big * 1.5 } else if long { cx } else { cx + big * 1.64 };
            let uy = if s.ipa || !long { by } else { by + 18.0 };
            label(r, d, u, ux, uy, 11.0, s.color, 0.0, 0.16, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chimera;

    fn lit(head: &Head2d) -> usize {
        head.argb.chunks(4).filter(|p| p[1] as u32 + p[2] as u32 + p[3] as u32 > 60).count()
    }

    #[test]
    fn the_head_draws_lit_pixels_in_every_slot_colour() {
        let c = Chimera::new(48000.0);
        c.message("vowel", &[f64::NAN], "a").unwrap();
        c.message("gate", &[1.0], "").unwrap();
        let mut buf = vec![0f32; 4800];
        c.render(&mut buf);
        let mut t = VoiceTelemetry::default();
        let snap = c.snapshot_into(&mut t);
        let mut head = Head2d::new(640, 480);
        head.draw_dt(snap, &t, Flags::ALL, 1.0 / 30.0);
        assert!(lit(&head) > 2000, "lit pixels: {}", lit(&head));
        let greenish = head.argb.chunks(4).filter(|p| p[2] > 150 && p[1] < 140 && p[3] < 170).count();
        let reddish = head.argb.chunks(4).filter(|p| p[1] > 180 && p[2] < 140 && p[3] < 120).count();
        assert!(greenish > 20 && reddish > 20, "green {greenish}, red {reddish}");
    }

    #[test]
    fn each_flag_changes_the_picture_and_none_breaks_it() {
        let c = Chimera::new(48000.0);
        c.message("vowel", &[f64::NAN], "a").unwrap();
        c.message("gate", &[1.0], "").unwrap();
        let mut buf = vec![0f32; 4800];
        let mut t = VoiceTelemetry::default();
        // the same voice drawn with all on, then each one off
        let frame = |flags: Flags| {
            let c2 = Chimera::new(48000.0);
            c2.message("vowel", &[f64::NAN], "a").unwrap();
            c2.message("gate", &[1.0], "").unwrap();
            let mut head = Head2d::new(640, 480);
            let mut b = vec![0f32; 1600];
            let mut t = VoiceTelemetry::default();
            for _ in 0..20 {
                c2.render(&mut b);
                let snap = c2.snapshot_into(&mut t);
                head.draw_dt(snap, &t, flags, 1.0 / 30.0);
            }
            head.argb
        };
        c.render(&mut buf);
        c.snapshot_into(&mut t);
        let all = frame(Flags::ALL);
        for bit in [Flags::HANDLES, Flags::READOUTS, Flags::PARTICLES, Flags::TRAILS] {
            let without = frame(Flags(Flags::ALL.0 & !bit));
            let differ = all.iter().zip(&without).filter(|(a, b)| a != b).count();
            assert!(differ > 50, "flag {bit}: {differ} bytes differ");
        }
        let none = frame(Flags(0));
        assert!(none.chunks(4).filter(|p| p[1] as u32 + p[2] as u32 + p[3] as u32 > 60).count() > 2000);
    }

    /// The voice saying "ah" with the gate open, drawn `frames` times with these flags and laser layers.
    fn laser_frames(flags: Flags, laser: u32, frames: usize) -> Head2d {
        let c = Chimera::new(48000.0);
        c.message("vowel", &[f64::NAN], "a").unwrap();
        c.message("gate", &[1.0], "").unwrap();
        let mut head = Head2d::new(640, 480);
        head.set_laser(laser);
        let mut b = vec![0f32; 1600];
        let mut t = VoiceTelemetry::default();
        for _ in 0..frames {
            c.render(&mut b);
            let snap = c.snapshot_into(&mut t);
            head.draw_dt(snap, &t, flags, 1.0 / 30.0);
        }
        head
    }

    #[test]
    fn the_laser_records_only_its_layers_and_never_changes_the_picture() {
        let plain = laser_frames(Flags::ALL, 0, 12);
        assert!(plain.strokes().is_empty());
        let all = (1u32 << 10) - 1;
        let lit = laser_frames(Flags::ALL, all, 12);
        assert_eq!(plain.argb, lit.argb, "recording strokes changed the pixels");
        let layers = |h: &Head2d| h.strokes().iter().fold(0u32, |m, s| m | s.layer);
        for bit in [layer::HEAD, layer::MOUTH, layer::AIRWAY, layer::FIBRES, layer::HANDLES, layer::READOUTS, layer::TRAILS, layer::PARTICLES] {
            assert!(layers(&lit) & bit != 0, "nothing recorded for {}", layer::name(bit));
        }
        let mouth = laser_frames(Flags::ALL, layer::MOUTH, 12);
        assert!(!mouth.strokes().is_empty() && mouth.strokes().iter().all(|s| s.layer == layer::MOUTH));
        // the tongue, jaw, two lips and the soft palate, each drawn once
        assert_eq!(mouth.strokes().len(), 6, "{:?}", mouth.strokes().iter().map(|s| s.points.len()).collect::<Vec<_>>());
    }

    #[test]
    fn a_layer_hidden_on_screen_can_still_go_to_the_laser() {
        let no_particles = Flags(Flags::ALL.0 & !Flags::PARTICLES);
        let screen_only = laser_frames(no_particles, 0, 12);
        let both = laser_frames(no_particles, layer::PARTICLES, 12);
        assert!(both.strokes().iter().any(|s| s.layer == layer::PARTICLES));
        assert_eq!(screen_only.argb, both.argb, "the hidden particles reached the pixels");
    }

    #[test]
    fn the_tongue_fibres_go_to_the_laser_clipped_to_the_tongue() {
        let h = laser_frames(Flags::ALL, layer::FIBRES | layer::MOUTH, 6);
        let tongue = &h.strokes().iter().find(|s| s.layer == layer::MOUTH).unwrap().points;
        let fibres: Vec<&Stroke> = h.strokes().iter().filter(|s| s.layer == layer::FIBRES).collect();
        assert!(fibres.len() >= 10, "{} fibre runs", fibres.len());
        for f in fibres {
            for &(x, y) in &f.points {
                assert!(inside(tongue, x, y), "a fibre point outside the tongue: {x} {y}");
            }
        }
    }

    #[test]
    fn the_laser_strokes_are_the_heads_named_lines_in_body_cm() {
        use crate::strokes::STROKES;
        // the effects: drawn under their names too, but not part of the head itself
        let effects = ["pressure", "grid", "echoes", "calipers"];
        let h = laser_frames(Flags::ALL, (1u32 << 10) - 1, 8);
        let out = h.laser_strokes();
        let names: std::collections::BTreeSet<&str> = out.iter().map(|s| s.name).filter(|n| !effects.contains(n)).collect();
        // every stroke of the head itself (the eye's lens and lids, the folds, the fibres...)
        let want: std::collections::BTreeSet<&str> = STROKES.iter().copied().filter(|n| !effects.contains(n)).collect();
        assert_eq!(names, want);
        let mut top = f64::MIN;
        for s in &out {
            assert!(s.xy.len() >= 2 && s.xy.len() % 2 == 0, "{}: {} numbers", s.name, s.xy.len());
            assert!(s.color.iter().any(|&c| c > 0.0), "{} is black", s.name);
            if s.name == "skull" {
                top = s.xy.chunks(2).map(|q| q[1]).fold(top, f64::max);
            }
        }
        // y up, in cm: the crown near the top of the head's box (anatomy.ts → HEAD: y to 23.5)
        assert!((18.0..24.0).contains(&top), "the skull's highest point {top}");
        eprintln!("laser strokes: {} lines, {} points", out.len(), out.iter().map(|s| s.xy.len() / 2).sum::<usize>());
    }

    #[test]
    fn the_laser_strokes_do_not_depend_on_the_image_size() {
        let mut tops = Vec::new();
        for (w, h) in [(640, 480), (320, 480), (1280, 720)] {
            let c = Chimera::new(48000.0);
            c.message("vowel", &[f64::NAN], "a").unwrap();
            let mut head = Head2d::new(w, h);
            head.set_laser(layer::HEAD);
            let mut b = vec![0f32; 1600];
            let mut t = VoiceTelemetry::default();
            c.render(&mut b);
            let snap = c.snapshot_into(&mut t);
            head.draw_dt(snap, &t, Flags(0), 1.0 / 30.0);
            // the skull's highest point, cm
            let skull = head.laser_strokes().iter().filter(|s| s.name == "skull").flat_map(|s| s.xy.chunks(2).map(|q| q[1]).collect::<Vec<_>>()).fold(f64::MIN, f64::max);
            tops.push(skull);
        }
        for t in &tops[1..] {
            assert!((t - tops[0]).abs() < 0.1, "{tops:?}");
        }
    }

    #[test]
    fn spoken_words_are_written_at_the_lips_only_with_rendertext() {
        let draw = |flags: Flags| {
            let c = Chimera::new(48000.0);
            c.message_full("speak", &[f64::NAN, f64::NAN], "hello there", "hello there").unwrap();
            let mut head = Head2d::new(640, 480);
            let mut b = vec![0f32; 1600];
            let mut t = VoiceTelemetry::default();
            let mut words = 0;
            for _ in 0..12 {
                c.render(&mut b);
                c.poll();
                let snap = c.snapshot_into(&mut t);
                words += snap.word.is_some() as usize;
                head.draw_dt(snap, &t, flags, 1.0 / 30.0);
            }
            assert!(words > 0, "no word was being said");
            head.argb
        };
        let with = draw(Flags::ALL);
        let without = draw(Flags(Flags::ALL.0 & !Flags::TEXT));
        // white text: all three channels bright
        let white = |a: &[u8]| a.chunks(4).filter(|p| p[1] > 200 && p[2] > 200 && p[3] > 200).count();
        assert!(white(&with) > white(&without) + 100, "white with {}, without {}", white(&with), white(&without));
    }
}
