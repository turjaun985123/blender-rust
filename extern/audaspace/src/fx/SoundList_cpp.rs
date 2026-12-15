//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/SoundList.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/SoundList.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;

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

/// List of sounds played in sequence, or in random order.
#[derive(Clone, Debug, Default)]
pub struct SoundList {
    sounds: Vec<Vec<f32>>, pub specs: Specs, random_mode: bool, seed: u64,
}
impl SoundList {
    pub fn new(specs: Specs) -> Self {
        Self { sounds: Vec::new(), specs, random_mode: false, seed: 0x2545F491 }
    }
    pub fn add_sound(&mut self, data: Vec<f32>) { self.sounds.push(data); }
    pub fn set_random_mode(&mut self, random: bool) { self.random_mode = random; }
    pub fn get_random_mode(&self) -> bool { self.random_mode }
    pub fn get_size(&self) -> usize { self.sounds.len() }
    fn next_index(&mut self, available: &[usize]) -> usize {
        // Small xorshift PRNG, as the original uses rand() for shuffling.
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        available[(self.seed % available.len() as u64) as usize]
    }
    /// Playback order of sound indices.
    pub fn order(&mut self) -> Vec<usize> {
        let mut available: Vec<usize> = (0..self.sounds.len()).collect();
        if !self.random_mode { return available; }
        let mut out = Vec::new();
        while !available.is_empty() {
            let idx = self.next_index(&available);
            available.retain(|&i| i != idx);
            out.push(idx);
        }
        out
    }
    /// Concatenated reader data in playback order.
    pub fn create_reader(&mut self) -> Vec<f32> {
        let order = self.order();
        let mut out = Vec::new();
        for i in order { out.extend_from_slice(&self.sounds[i]); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn sound_list_order() {
        let mut l = SoundList::new(Specs::default());
        l.add_sound(vec![1.0]); l.add_sound(vec![2.0]);
        assert_eq!(l.get_size(),2);
        assert_eq!(l.create_reader(), vec![1.0,2.0]);
        l.set_random_mode(true);
        let mut order = l.order(); order.sort();
        assert_eq!(order, vec![0,1]);
    }
}
