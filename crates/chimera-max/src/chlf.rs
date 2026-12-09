//! The head as the laser bridge's content frame ("CHLF"): the format of laser-chimera's
//! `crates/chimera-laser/src/wire.rs` (`docs/laser.md` → Wire protocol), which the browser's
//! `src/laser/capture2d.ts` also sends. Only drawing data goes out: each line's points, colour,
//! and which part of the head it is (its stroke's priority and layer). Placement, brightness,
//! point budgets and which projector draws what are the bridge's.
//!
//! Points are fitted to the head's fixed box ([`HEAD`], anatomy.ts → HEAD), not to the image or
//! the drawing, so the head neither jitters as the tongue moves nor changes with the jit.matrix's
//! size: the box's centre is 0,0, half its longer side is 1, y up. What falls outside the box is
//! cut off, as the browser does.
//!
//! All little-endian:
//! ```text
//! u32 magic 0x464C4843 ("CHLF")  u16 version 1  u16 flags (bit 0: blackout)  u32 seq  u32 npaths
//! per path: u16 npts  u8 flags (bit 0: closed; bits 1-7: density, 0 = the projector's own)
//!           u8 r, g, b (brightness multiplied in)  u8 priority  u8 layer  npts × (f32 x, f32 y)
//! ```

use crate::head2d::{Stroke, View};

pub const MAGIC: u32 = 0x464C_4843;
pub const VERSION: u16 = 1;
/// the bridge's port (`wire.rs` → DEFAULT_PORT)
pub const DEFAULT_PORT: u16 = 8650;

/// the whole head in body cm: x0, x1, y0, y1 (anatomy.ts → HEAD; head2d.rs draws in the same)
pub const HEAD: (f64, f64, f64, f64) = (-9.4, 10.25, -4.55, 23.5);

/// laserPriority.ts → LASER_PRIORITY
pub mod priority {
    pub const ARTICULATORS: u8 = 240;
    pub const OUTLINE: u8 = 200;
    pub const AIRWAY: u8 = 160;
    pub const SHELL: u8 = 120;
    pub const BRAIN: u8 = 90;
    pub const SPINE: u8 = 60;
    pub const EFFECTS: u8 = 30;
}

/// A priority's layer byte (laserPriority.ts → LASER_LAYERS, laserLayerOf): 0 is "other".
pub fn layer_of(priority: u8) -> u8 {
    use priority::*;
    match priority {
        ARTICULATORS => 1,
        OUTLINE => 2,
        AIRWAY => 3,
        SHELL => 4,
        BRAIN => 5,
        SPINE => 6,
        EFFECTS => 7,
        _ => 0,
    }
}

/// The flat head's strokes, by name and in this order: laserStrokes.ts → FLAT_STROKES. A stroke's
/// number is its place here, as the browser numbers it; its priority gives its layer.
pub const STROKES: [(&str, u8); 38] = {
    use priority::*;
    [
        ("inset", SHELL),
        ("skull", SHELL),
        ("brain", BRAIN),
        ("sulcus", BRAIN),
        ("eye", OUTLINE),
        ("lens", OUTLINE),
        ("lids", OUTLINE),
        ("brow", OUTLINE),
        ("vertebrae", SPINE),
        ("cords", SPINE),
        ("nasal", BRAIN),
        ("turbinates", BRAIN),
        ("palateOral", BRAIN),
        ("palateNasal", BRAIN),
        ("hyoid", AIRWAY),
        ("thyroid", AIRWAY),
        ("trachea", AIRWAY),
        ("rings", AIRWAY),
        ("pressure", EFFECTS),
        ("grid", EFFECTS),
        ("echoes", EFFECTS),
        ("skinLower", OUTLINE),
        ("skinUpper", OUTLINE),
        ("outerWall", AIRWAY),
        ("innerWall", AIRWAY),
        ("glottisWall", AIRWAY),
        ("epiglottis", AIRWAY),
        ("upperTeeth", AIRWAY),
        ("lowerTeeth", AIRWAY),
        ("folds", AIRWAY),
        ("fibres", ARTICULATORS),
        ("tongue", ARTICULATORS),
        ("jawLower", ARTICULATORS),
        ("jawUpper", ARTICULATORS),
        ("upperLip", ARTICULATORS),
        ("lowerLip", ARTICULATORS),
        ("velum", ARTICULATORS),
        ("calipers", EFFECTS),
    ]
};

/// A stroke's number by name (tests, and head2d.rs's tags).
pub const fn stroke(name: &str) -> u8 {
    let mut i = 0;
    while i < STROKES.len() {
        if eq(STROKES[i].0.as_bytes(), name.as_bytes()) {
            return i as u8;
        }
        i += 1;
    }
    panic!("no such stroke");
}

const fn eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A line that is no named stroke: never sent.
pub const UNNAMED: u8 = u8::MAX;

/// The strokes that are the head itself: the effects (sound pressure, the grid, the afterglow,
/// the calipers) are left out.
pub fn is_head(stroke: u8) -> bool {
    STROKES.get(stroke as usize).is_some_and(|s| s.1 != priority::EFFECTS)
}

fn color_byte(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// One frame: the head's named strokes, in image pixels as `view` laid them out, fitted to
/// [`HEAD`] (see the module's notes). No view (nothing drawn yet): an empty frame.
pub fn encode(strokes: &[Stroke], view: Option<&View>, seq: u32) -> Vec<u8> {
    let (x0, x1, y0, y1) = HEAD;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let half = (x1 - x0).max(y1 - y0) / 2.0;
    let mut paths: Vec<(&Stroke, Vec<[f32; 2]>)> = Vec::new();
    if let Some(view) = view {
        for st in strokes.iter().filter(|s| is_head(s.stroke)) {
            let mut run: Vec<[f32; 2]> = Vec::new();
            for &(px, py) in &st.points {
                let q = view.to_body(px as f64, py as f64);
                if !(q.x >= x0 && q.x <= x1 && q.y >= y0 && q.y <= y1) {
                    // outside the head's box: the path breaks here
                    if !run.is_empty() {
                        paths.push((st, std::mem::take(&mut run)));
                    }
                    continue;
                }
                run.push([((q.x - cx) / half) as f32, ((q.y - cy) / half) as f32]);
            }
            if !run.is_empty() {
                paths.push((st, run));
            }
        }
    }
    let mut o = Vec::with_capacity(16 + paths.iter().map(|(_, p)| 8 + 8 * p.len()).sum::<usize>());
    o.extend(MAGIC.to_le_bytes());
    o.extend(VERSION.to_le_bytes());
    o.extend(0u16.to_le_bytes());
    o.extend(seq.to_le_bytes());
    o.extend((paths.len() as u32).to_le_bytes());
    for (st, pts) in &paths {
        let n = pts.len().min(u16::MAX as usize);
        let p = STROKES[st.stroke as usize].1;
        o.extend((n as u16).to_le_bytes());
        // open, at the projector's own density (a closed line already ends where it began)
        o.push(0);
        o.extend(st.color.map(|c| color_byte(c * st.alpha)));
        o.extend([p, layer_of(p)]);
        for q in &pts[..n] {
            o.extend(q[0].to_le_bytes());
            o.extend(q[1].to_le_bytes());
        }
    }
    o
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A frame read back: (seq, blackout, paths as (closed, rgb, priority, layer, points)).
    pub(crate) type Path = (bool, [u8; 3], u8, u8, Vec<[f32; 2]>);

    /// The bridge's reading of a frame (wire.rs → decode_frame), strict: any leftover byte fails.
    pub(crate) fn decode(b: &[u8]) -> (u32, bool, Vec<Path>) {
        let mut i = 0;
        let mut take = |n: usize| {
            let s = &b[i..i + n];
            i += n;
            s.to_vec()
        };
        let u16_ = |s: Vec<u8>| u16::from_le_bytes([s[0], s[1]]);
        let u32_ = |s: Vec<u8>| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
        assert_eq!(u32_(take(4)), MAGIC);
        assert_eq!(u16_(take(2)), VERSION);
        let flags = u16_(take(2));
        let seq = u32_(take(4));
        let n = u32_(take(4));
        let mut paths = Vec::new();
        for _ in 0..n {
            let np = u16_(take(2)) as usize;
            let h = take(6);
            let pts = (0..np)
                .map(|_| {
                    let x = f32::from_le_bytes(take(4).try_into().unwrap());
                    let y = f32::from_le_bytes(take(4).try_into().unwrap());
                    [x, y]
                })
                .collect();
            paths.push((h[0] & 1 != 0, [h[1], h[2], h[3]], h[4], h[5], pts));
        }
        assert_eq!(i, b.len(), "bytes left over");
        (seq, flags & 1 != 0, paths)
    }

    #[test]
    fn the_stroke_table_matches_the_browsers_layers() {
        // laserStrokes.ts: 38 strokes; the tongue is an articulator (layer 1), the skull the shell (4)
        assert_eq!(STROKES.len(), 38);
        assert_eq!(layer_of(STROKES[stroke("tongue") as usize].1), 1);
        assert_eq!(layer_of(STROKES[stroke("skull") as usize].1), 4);
        assert_eq!(layer_of(STROKES[stroke("vertebrae") as usize].1), 6);
        assert!(!is_head(stroke("echoes")) && !is_head(stroke("grid")) && !is_head(UNNAMED));
    }

    #[test]
    fn an_empty_frame_is_a_valid_frame() {
        let f = encode(&[], None, 7);
        assert_eq!(f.len(), 16);
        assert_eq!(decode(&f), (7, false, Vec::new()));
    }
}
