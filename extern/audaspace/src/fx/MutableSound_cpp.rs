//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/MutableSound.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/MutableSound.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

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

/// Sound whose source can be replaced while readers exist.
#[derive(Clone, Debug)]
pub struct MutableSound { data: Vec<f32>, pub specs: Specs, generation: u64 }
impl MutableSound {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, specs, generation: 0 }
    }
    pub fn set_sound(&mut self, data: Vec<f32>) {
        self.data = data; self.generation += 1;
    }
    pub fn generation(&self) -> u64 { self.generation }
    pub fn create_reader(&self) -> Vec<f32> { self.data.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mutable_sound() {
        let mut m = MutableSound::new(vec![1.0], Specs::default());
        m.set_sound(vec![2.0,3.0]);
        assert_eq!(m.generation(),1);
        assert_eq!(m.create_reader(), vec![2.0,3.0]);
    }
}
