//! tool-elden-ring-nightreign-2026 weights table (build rfs2-1aff81).

pub const BUILD: &str = "rfs2-1aff81";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 4),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// s8s7-9d7f
