//! tool-elden-ring-nightreign-2026 weights table (build rfs2-1aff81).

pub const BUILD: &str = "rfs2-1aff81";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 3),
    ("misc", 7),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// aefw-47e6
