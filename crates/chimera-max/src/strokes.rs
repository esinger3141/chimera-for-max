//! The head's strokes by name: each line chimera~ draws is one of these (anatomy.ts names each
//! line so; this is laserStrokes.ts → FLAT_STROKES, in its order). The laser outlet sends each
//! line under its name, and chimera2laser~ (chimera2laser-for-max) gives the names their meaning
//! for the lasers: priorities, layers, what is the head and what an effect.

/// The strokes, in FLAT_STROKES's order: a stroke's number is its place here.
pub const STROKES: [&str; 38] = [
    "inset",
    "skull",
    "brain",
    "sulcus",
    "eye",
    "lens",
    "lids",
    "brow",
    "vertebrae",
    "cords",
    "nasal",
    "turbinates",
    "palateOral",
    "palateNasal",
    "hyoid",
    "thyroid",
    "trachea",
    "rings",
    "pressure",
    "grid",
    "echoes",
    "skinLower",
    "skinUpper",
    "outerWall",
    "innerWall",
    "glottisWall",
    "epiglottis",
    "upperTeeth",
    "lowerTeeth",
    "folds",
    "fibres",
    "tongue",
    "jawLower",
    "jawUpper",
    "upperLip",
    "lowerLip",
    "velum",
    "calipers",
];

/// A stroke's number by name (head2d.rs's tags).
pub const fn stroke(name: &str) -> u8 {
    let mut i = 0;
    while i < STROKES.len() {
        if eq(STROKES[i].as_bytes(), name.as_bytes()) {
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

/// A stroke's name, if it is one.
pub fn name(stroke: u8) -> Option<&'static str> {
    STROKES.get(stroke as usize).copied()
}
