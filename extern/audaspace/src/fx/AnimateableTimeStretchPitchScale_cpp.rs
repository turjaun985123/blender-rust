//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/AnimateableTimeStretchPitchScale.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/AnimateableTimeStretchPitchScale.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: phase-vocoder backend not ported; animated properties, fps and quality options ported";
/// Keyframed property with linear interpolation.
#[derive(Clone, Debug, Default)]
pub struct AnimProperty { pub keys: Vec<(f32, f32)> }
impl AnimProperty {
    pub fn add_key(&mut self, time: f32, value: f32) {
        self.keys.push((time, value));
        self.keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    }
    pub fn value_at(&self, time: f32) -> f32 {
        if self.keys.is_empty() { return 1.0; }
        if time <= self.keys[0].0 { return self.keys[0].1; }
        for pair in self.keys.windows(2) {
            if time <= pair[1].0 {
                let t = (time - pair[0].0) / (pair[1].0 - pair[0].0).max(1e-9);
                return pair[0].1 + t * (pair[1].1 - pair[0].1);
            }
        }
        self.keys.last().unwrap().1
    }
}
#[derive(Clone, Debug)]
pub struct AnimateableTimeStretchPitchScale {
    pub time_ratio: AnimProperty, pub pitch_scale: AnimProperty,
    preserve_formant: bool, stretcher_quality: i32, fps: f32,
}
impl AnimateableTimeStretchPitchScale {
    pub fn new(fps: f32) -> Self {
        Self { time_ratio: AnimProperty::default(),
               pitch_scale: AnimProperty::default(),
               preserve_formant: false, stretcher_quality: 0, fps }
    }
    pub fn get_preserve_formant(&self) -> bool { self.preserve_formant }
    pub fn set_preserve_formant(&mut self, v: bool) { self.preserve_formant = v; }
    pub fn get_stretcher_quality(&self) -> i32 { self.stretcher_quality }
    pub fn set_stretcher_quality(&mut self, q: i32) { self.stretcher_quality = q; }
    pub fn get_fps(&self) -> f32 { self.fps }
    pub fn set_fps(&mut self, fps: f32) { if fps > 0.0 { self.fps = fps; } }
    /// Property by name ("time_ratio" / "pitch_scale").
    pub fn get_anim_property(&self, name: &str) -> Option<&AnimProperty> {
        match name { "time_ratio" => Some(&self.time_ratio),
                     "pitch_scale" => Some(&self.pitch_scale), _ => None }
    }
    pub fn create_reader(&self, frames: usize) -> usize {
        // Output frames from the mean ratio sampled per frame at fps.
        let seconds = frames as f32 / self.fps.max(1.0);
        (frames as f32 * self.time_ratio.value_at(seconds / 2.0)) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn animateable_tsps() {
        let mut e = AnimateableTimeStretchPitchScale::new(24.0);
        e.time_ratio.add_key(0.0, 2.0);
        assert_eq!(e.get_fps(), 24.0);
        assert!(e.get_anim_property("pitch_scale").is_some());
        assert_eq!(e.create_reader(100), 200);
    }
}
