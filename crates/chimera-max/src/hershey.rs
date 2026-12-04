//! Text as strokes, for the Jitter head: Hershey Simplex labels (as `label()` in
//! `src/ui/render/vector.ts` sets them) and the IPA vowels the font lacks, built from strokes as
//! `ipaGlyph()` builds them. Everything is in screen pixels, y down.

use crate::hershey_data::SIMPLEX;

/// A path: polylines stroked together.
pub type Path = Vec<Vec<(f32, f32)>>;

/// Hershey units per text size: Simplex caps are 21 units, about 0.7 of the size.
const UNIT: f32 = 1.0 / 30.0;

/// The stroke width of Hershey Medium at this size.
pub fn weight(size: f32) -> f32 {
    (size * 0.085).max(1.0)
}

/// A Latin letter with an accent as its base letter (Simplex is ASCII only): enough for the
/// Turkish and Finnish words `speak` writes at the lips.
fn fold(c: char) -> char {
    match c {
        'À'..='Å' => 'A',
        'à'..='å' => 'a',
        'Ç' => 'C',
        'ç' => 'c',
        'È'..='Ë' => 'E',
        'è'..='ë' => 'e',
        'Ì'..='Ï' | 'İ' => 'I',
        'ì'..='ï' | 'ı' => 'i',
        'Ñ' => 'N',
        'ñ' => 'n',
        'Ò'..='Ö' | 'Ø' => 'O',
        'ò'..='ö' | 'ø' => 'o',
        'Ù'..='Ü' => 'U',
        'ù'..='ü' => 'u',
        'Ý' | 'Ÿ' => 'Y',
        'ý' | 'ÿ' => 'y',
        'Ş' => 'S',
        'ş' => 's',
        'Ğ' => 'G',
        'ğ' => 'g',
        '’' | '‘' => '\'',
        _ => c,
    }
}

fn glyph(c: char) -> &'static [i8] {
    let i = fold(c) as u32;
    if (32..=126).contains(&i) { SIMPLEX[(i - 32) as usize] } else { SIMPLEX[('?' as u32 - 32) as usize] }
}

/// One character's strokes, its left edge at `x` and baseline at `y`, scaled by `s` (pixels per
/// unit) and raised by `rise` pixels; returns its advance.
fn put(c: char, x: f32, y: f32, s: f32, rise: f32, flip_x: bool, out: &mut Path) -> f32 {
    let g = glyph(c);
    let adv = g[0] as f32;
    let mut cur: Vec<(f32, f32)> = Vec::new();
    for pair in g[1..].chunks(2) {
        if pair[0] == -1 && pair[1] == -1 {
            if cur.len() > 1 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        let gx = if flip_x { adv - pair[0] as f32 } else { pair[0] as f32 };
        cur.push((x + gx * s, y - pair[1] as f32 * s - rise));
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    adv * s
}

/// Text at `size` px with `ls` (a fraction of the size) between letters, its baseline at `y`;
/// `align`: 0 left, 0.5 centre, 1 right of `x`. `²` and `₂` are a small raised or lowered 2.
pub fn text(s: &str, x: f32, y: f32, size: f32, ls: f32, align: f32) -> Path {
    let unit = size * UNIT;
    let track = ls * size;
    let mut out = Path::new();
    let mut pen = 0.0;
    for c in s.chars() {
        let w = match c {
            '²' => put('2', pen, 0.0, unit * 0.6, 9.0 * unit, false, &mut out),
            '₂' => put('2', pen, 0.0, unit * 0.6, -3.0 * unit, false, &mut out),
            _ => put(c, pen, 0.0, unit, 0.0, false, &mut out),
        };
        pen += w + track;
    }
    let width = (pen - track).max(0.0);
    let dx = x - width * align;
    for l in out.iter_mut() {
        for p in l.iter_mut() {
            p.0 += dx;
            p.1 += y;
        }
    }
    out
}

/// The width `text` would have.
pub fn text_width(s: &str, size: f32, ls: f32) -> f32 {
    let unit = size * UNIT;
    let mut w = 0.0;
    let mut n = 0;
    for c in s.chars() {
        let small = c == '²' || c == '₂';
        w += glyph(if small { '2' } else { c })[0] as f32 * unit * if small { 0.6 } else { 1.0 };
        n += 1;
    }
    w + ls * size * (n as f32 - 1.0).max(0.0)
}

// ------------------------------------------------------------------ IPA as strokes

fn ellipse_arc(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    let n = (((a1 - a0).abs() / std::f32::consts::TAU) * 36.0).ceil().max(4.0) as usize;
    (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| (cx + rx * a.cos(), cy + ry * a.sin())).collect()
}

/// A quadratic Bézier from `p0` through control `c` to `p1`, appended to `out` (without `p0`).
fn quad(out: &mut Vec<(f32, f32)>, p0: (f32, f32), c: (f32, f32), p1: (f32, f32)) {
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        let u = 1.0 - t;
        out.push((u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0, u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1));
    }
}

/// A run of quadratic curves: `start`, then (control, end) pairs.
fn quads(start: (f32, f32), segs: &[((f32, f32), (f32, f32))]) -> Vec<(f32, f32)> {
    let mut o = vec![start];
    let mut p = start;
    for &(c, e) in segs {
        quad(&mut o, p, c, e);
        p = e;
    }
    o
}

/// A font glyph centred on `x`, baseline `y`, through a transform of its own coordinates.
fn font_glyph(c: char, x: f32, y: f32, size: f32, tf: impl Fn(f32, f32) -> (f32, f32)) -> Path {
    let mut local = Path::new();
    let unit = size * UNIT;
    let adv = put(c, 0.0, 0.0, unit, 0.0, false, &mut local);
    local
        .into_iter()
        .map(|l| {
            l.into_iter()
                .map(|(px, py)| {
                    let (tx, ty) = tf(px - adv / 2.0, py);
                    (x + tx, y + ty)
                })
                .collect()
        })
        .collect()
}

/// An IPA symbol centred on `x`, baseline `y` (vector.ts → ipaGlyph).
pub fn ipa(sym: &str, x: f32, y: f32, size: f32) -> Path {
    let xh = size * 0.5;
    let r = xh * 0.48;
    let cy = y - xh / 2.0;
    let id = |px: f32, py: f32| (px, py);
    let mirrored = |px: f32, py: f32| (-px, py);
    let bowl = |c: f32| ellipse_arc(c, cy, r, xh / 2.0, 0.0, std::f32::consts::TAU);
    let tau = std::f32::consts::TAU;
    match sym {
        "ɑ" => {
            let c = x - 0.06 * size;
            vec![bowl(c), vec![(c + r, y - xh), (c + r, y)]]
        }
        "ɒ" => {
            let c = x + 0.06 * size;
            vec![bowl(c), vec![(c - r, y - xh), (c - r, y)]]
        }
        "ɪ" => vec![vec![(x, y - xh), (x, y)], vec![(x - xh * 0.3, y - xh), (x + xh * 0.3, y - xh)], vec![(x - xh * 0.3, y), (x + xh * 0.3, y)]],
        "ɛ" => vec![quads((x + r * 0.9, y - xh * 0.92), &[((x - r * 1.1, y - xh * 1.08), (x - r * 0.25, cy)), ((x - r * 1.3, y + xh * 0.1), (x + r * 0.95, y - xh * 0.06))])],
        "ɜ" | "ɝ" => {
            let mut p = vec![quads((x - r * 0.9, y - xh * 0.92), &[((x + r * 1.1, y - xh * 1.08), (x + r * 0.25, cy)), ((x + r * 1.3, y + xh * 0.1), (x - r * 0.95, y - xh * 0.06))])];
            if sym == "ɝ" {
                p.push(quads((x + r * 0.55, cy - xh * 0.1), &[((x + r * 1.4, cy - xh * 0.5), (x + r * 1.5, cy - xh * 0.15))]));
            }
            p
        }
        "ʊ" => vec![quads((x - r * 1.15, y - xh), &[((x - r * 0.5, y - xh * 0.9), (x - r * 0.75, cy)), ((x - r, y), (x, y)), ((x + r, y), (x + r * 0.75, cy)), ((x + r * 0.5, y - xh * 0.9), (x + r * 1.15, y - xh))])],
        "ʌ" => vec![vec![(x - r, y), (x, y - xh), (x + r, y)]],
        "ɤ" => vec![vec![(x - r, y - xh), (x, y - xh * 0.1), (x + r, y - xh)], quads((x, y - xh * 0.1), &[((x - r * 0.5, y + xh * 0.4), (x, y + xh * 0.45)), ((x + r * 0.5, y + xh * 0.4), (x, y - xh * 0.1))])],
        "ə" => {
            // the bar, then round the bottom and up the left to the top
            let mut l = vec![(x - r, cy), (x + r, cy)];
            let end = (-0.35f32 * xh).atan2(-0.75 * r) + tau; // the arc's end, past a half turn
            l.extend(ellipse_arc(x, cy, r, xh / 2.0, 0.0, end).into_iter().skip(1));
            vec![l]
        }
        "ɐ" => font_glyph('a', x, y, size, turned_about(xh)),
        "ɔ" => font_glyph('c', x, y, size, mirrored),
        "ɯ" => font_glyph('m', x, y, size, turned_about(xh)),
        "ɨ" => {
            let mut p = font_glyph('i', x, y, size, id);
            p.push(vec![(x - r * 0.8, cy), (x + r * 0.8, cy)]);
            p
        }
        "ø" => {
            let mut p = font_glyph('o', x, y, size, id);
            p.push(vec![(x - r * 1.1, y + xh * 0.1), (x + r * 1.1, y - xh * 1.1)]);
            p
        }
        // Simplex has no ligatures: the two letters, overlapped
        "æ" => {
            let mut p = font_glyph('a', x - size * 0.17, y, size, id);
            p.extend(font_glyph('e', x + size * 0.17, y, size, id));
            p
        }
        "œ" => {
            let mut p = font_glyph('o', x - size * 0.17, y, size, id);
            p.extend(font_glyph('e', x + size * 0.17, y, size, id));
            p
        }
        _ => {
            let c = sym.chars().next().unwrap_or('?');
            font_glyph(c, x, y, size, id)
        }
    }
}

/// vector.ts → `turned`: half a turn about the middle of the x-height, for a glyph centred on x
/// with its baseline on y (translate(x, cy), rotate(π), translate(0, xh/2))
fn turned_about(xh: f32) -> impl Fn(f32, f32) -> (f32, f32) {
    move |px: f32, py: f32| (-px, -py - xh)
}
