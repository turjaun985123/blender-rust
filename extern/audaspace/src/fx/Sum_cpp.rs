//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Sum.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Sum.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;

/// Conversion status of this file.
pub const STATUS: &str = "written";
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

/// Sum of several sounds mixed sample by sample.
#[derive(Clone, Debug)]
pub struct Sum { sounds: Vec<Vec<f32>>, pub specs: Specs }
impl Sum {
    pub fn new(specs: Specs) -> Self { Self { sounds: Vec::new(), specs } }
    pub fn add_sound(&mut self, data: Vec<f32>) { self.sounds.push(data); }
    pub fn len(&self) -> usize { self.sounds.len() }
    pub fn is_empty(&self) -> bool { self.sounds.is_empty() }
    /// Mixed reader data; shorter sounds are zero-padded, result clamped.
    pub fn create_reader(&self) -> Vec<f32> {
        let len = self.sounds.iter().map(|s| s.len()).max().unwrap_or(0);
        let mut out = vec![0.0f32; len];
        for sound in &self.sounds {
            for (o, &s) in out.iter_mut().zip(sound.iter()) { *o += s; }
        }
        for o in &mut out { *o = o.clamp(-1.0, 1.0); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn sums_and_clamps() {
        let mut s = Sum::new(Specs::default());
        s.add_sound(vec![0.8, 0.1]); s.add_sound(vec![0.8]);
        assert_eq!(s.create_reader(), vec![1.0, 0.1]);
    }
}
