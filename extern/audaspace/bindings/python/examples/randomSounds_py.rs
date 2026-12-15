//! Example: a random list sound, made mutable, looped twice.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/randomSounds.py` (21 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/randomSounds.py";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

pub const LOOP_COUNT: i32 = 2;
pub const SOUND_COUNT: usize = 4;
/// Deterministic stand-in for the list's random pick (xorshift), so the
/// example's behaviour can be tested without the audio engine.
#[derive(Debug, Clone)]
pub struct RandomPicker { state: u64, pub count: usize }
impl RandomPicker {
    pub fn new(seed: u64, count: usize) -> Self {
        Self { state: seed.max(1), count: count.max(1) }
    }
    pub fn next_index(&mut self) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state % self.count as u64) as usize
    }
    /// Total plays: the first pass plus LOOP_COUNT repeats.
    pub fn total_plays(&self) -> i32 { LOOP_COUNT + 1 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn picks_in_range() {
        let mut p = RandomPicker::new(42, SOUND_COUNT);
        for _ in 0..100 { assert!(p.next_index() < SOUND_COUNT); }
        assert_eq!(p.total_plays(), 3);
    }
}
