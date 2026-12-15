//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/HRTFLoaderWindows.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/HRTFLoaderWindows.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: filesystem/registry search for HRTF data not ported; text parsing and left/right split ported";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

/// Windows HRTF loader: parses the plain-text impulse-response format
/// (one float per line, blank line between directions).
pub fn parse_hrtf_text(text: &str) -> Vec<Vec<f32>> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !current.is_empty() { out.push(std::mem::take(&mut current)); }
        } else if let Ok(v) = line.parse::<f32>() {
            current.push(v);
        }
    }
    if !current.is_empty() { out.push(current); }
    out
}
/// Split a combined set into left/right ear responses (alternating blocks).
pub fn load_hrtfs(text: &str) -> (Vec<Vec<f32>>, Vec<Vec<f32>>) {
    let blocks = parse_hrtf_text(text);
    let mut left = Vec::new(); let mut right = Vec::new();
    for (i, b) in blocks.into_iter().enumerate() {
        if i % 2 == 0 { left.push(b); } else { right.push(b); }
    }
    (left, right)
}
pub fn load_left_hrtfs(text: &str) -> Vec<Vec<f32>> { load_hrtfs(text).0 }
pub fn load_right_hrtfs(text: &str) -> Vec<Vec<f32>> { load_hrtfs(text).1 }
/// Default search path element for HRTF data on Windows.
pub fn hrtf_search_path() -> &'static str {
    "%APPDATA%\\audaspace\\hrtf"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn parses_blocks() {
        let (l, r) = load_hrtfs("1.0\n0.5\n\n0.25\n");
        assert_eq!(l, vec![vec![1.0, 0.5]]);
        assert_eq!(r, vec![vec![0.25]]);
    }
}
