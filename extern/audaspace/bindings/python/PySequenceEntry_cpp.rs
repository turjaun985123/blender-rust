//! Python SequenceEntry: one scheduled sound inside a sequence, with animation data.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PySequenceEntry.cpp` (740 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PySequenceEntry.cpp";
pub const ORIGINAL_LINES: u32 = 740;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
/// Animatable property kinds an entry can carry animation data for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum AnimateablePropertyType { Volume=0, Panning=1, Pitch=2, Location=3,
    Orientation=4, TimeStretch=5, PitchScale=6 }
impl AnimateablePropertyType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 0=>Self::Volume,1=>Self::Panning,2=>Self::Pitch,3=>Self::Location,
            4=>Self::Orientation,5=>Self::TimeStretch,6=>Self::PitchScale,_=>return None })
    }
    pub fn component_count(self) -> usize {
        match self { Self::Location => 3, Self::Orientation => 4, _ => 1 }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PySequenceEntry {
    pub sound_id: u64,
    begin: f64, end: f64, skip: f64,
    pub muted: bool,
    pub relative: bool,
    pub volume_minimum: f32, pub volume_maximum: f32,
    pub distance_reference: f32, pub distance_maximum: f32, pub attenuation: f32,
    pub cone_angle_inner: f32, pub cone_angle_outer: f32, pub cone_volume_outer: f32,
    animation: BTreeMap<AnimateablePropertyType, u64>,
}
impl PySequenceEntry {
    pub fn new(sound_id: u64, begin: f64, end: f64, skip: f64) -> Result<Self, String> {
        if sound_id == 0 { return Err("entry sound is empty".into()); }
        if end < begin { return Err("entry end before begin".into()); }
        if skip < 0.0 { return Err("skip must be >= 0".into()); }
        Ok(Self { sound_id, begin, end, skip, muted: false, relative: false,
            volume_minimum: 0.0, volume_maximum: 1.0, distance_reference: 1.0,
            distance_maximum: f32::MAX, attenuation: 1.0, cone_angle_inner: 360.0,
            cone_angle_outer: 360.0, cone_volume_outer: 0.0, animation: BTreeMap::new() })
    }
    pub fn begin(&self) -> f64 { self.begin }
    pub fn end(&self) -> f64 { self.end }
    pub fn skip(&self) -> f64 { self.skip }
    pub fn duration(&self) -> f64 { self.end - self.begin }
    /// move(begin, end, skip): reschedule, keeping the same validation.
    pub fn move_to(&mut self, begin: f64, end: f64, skip: f64) -> Result<(), String> {
        if end < begin { return Err("entry end before begin".into()); }
        if skip < 0.0 { return Err("skip must be >= 0".into()); }
        self.begin = begin; self.end = end; self.skip = skip;
        Ok(())
    }
    pub fn is_active_at(&self, time: f64) -> bool {
        !self.muted && time >= self.begin && time < self.end
    }
    /// Position inside the entry's sound at sequence time `time`.
    pub fn sound_position_at(&self, time: f64) -> Option<f64> {
        self.is_active_at(time).then_some(self.skip + (time - self.begin))
    }
    pub fn progress_at(&self, time: f64) -> f64 {
        if self.duration() <= 0.0 { return 0.0; }
        ((time - self.begin) / self.duration()).clamp(0.0, 1.0)
    }
    pub fn set_animation_data(&mut self, property: AnimateablePropertyType, property_id: u64) {
        self.animation.insert(property, property_id);
    }
    pub fn animation_data(&self, property: AnimateablePropertyType) -> Option<u64> {
        self.animation.get(&property).copied()
    }
    pub fn animated_properties(&self) -> Vec<AnimateablePropertyType> {
        self.animation.keys().copied().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scheduling() {
        let mut e = PySequenceEntry::new(7, 1.0, 3.0, 0.5).unwrap();
        assert!(e.is_active_at(2.0));
        assert_eq!(e.sound_position_at(2.0), Some(1.5));
        assert_eq!(e.progress_at(2.0), 0.5);
        e.muted = true;
        assert!(!e.is_active_at(2.0));
        e.move_to(5.0, 6.0, 0.0).unwrap();
        assert_eq!(e.begin(), 5.0);
        assert!(e.move_to(6.0, 5.0, 0.0).is_err());
        e.set_animation_data(AnimateablePropertyType::Volume, 42);
        assert_eq!(e.animation_data(AnimateablePropertyType::Volume), Some(42));
    }
}
