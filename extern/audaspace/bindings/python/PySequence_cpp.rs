//! Python Sequence: a timeline sound made of scheduled entries.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PySequence.cpp` (664 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PySequence.cpp";
pub const ORIGINAL_LINES: u32 = 664;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryView { pub id: u64, pub sound_id: u64, pub begin: f64, pub end: f64,
    pub skip: f64, pub muted: bool }
/// A sequence is itself a sound: entries scheduled on a timeline, with its
/// own specs, fps (for animation data), 3D settings and mute flag.
#[derive(Debug, Clone, PartialEq)]
pub struct PySequence {
    entries: BTreeMap<u64, EntryView>,
    next_id: u64,
    pub fps: f64,
    pub muted: bool,
    pub rate: f64,
    pub channels: i32,
    pub distance_model: i32,
    pub doppler_factor: f32,
    pub speed_of_sound: f32,
    animation: BTreeMap<i32, u64>,
}
impl Default for PySequence {
    fn default() -> Self {
        Self { entries: BTreeMap::new(), next_id: 0, fps: 24.0, muted: false,
            rate: 48000.0, channels: 2, distance_model: 2, doppler_factor: 1.0,
            speed_of_sound: 343.3, animation: BTreeMap::new() }
    }
}
impl PySequence {
    pub fn new() -> Self { Self::default() }
    /// add(sound, begin, end, skip) -> the new entry's id.
    pub fn add(&mut self, sound_id: u64, begin: f64, end: f64, skip: f64) -> Result<u64, String> {
        if sound_id == 0 { return Err("cannot add an empty sound".into()); }
        if end < begin { return Err("entry end before begin".into()); }
        if skip < 0.0 { return Err("skip must be >= 0".into()); }
        self.next_id += 1;
        let id = self.next_id;
        self.entries.insert(id, EntryView { id, sound_id, begin, end, skip, muted: false });
        Ok(id)
    }
    pub fn remove(&mut self, entry_id: u64) -> bool { self.entries.remove(&entry_id).is_some() }
    pub fn entry(&self, entry_id: u64) -> Option<EntryView> { self.entries.get(&entry_id).copied() }
    pub fn set_entry_muted(&mut self, entry_id: u64, muted: bool) -> bool {
        match self.entries.get_mut(&entry_id) { Some(e) => { e.muted = muted; true } None => false }
    }
    pub fn entry_count(&self) -> usize { self.entries.len() }
    /// Sequence length: the latest entry end (0 when empty).
    pub fn length(&self) -> f64 {
        self.entries.values().map(|e| e.end).fold(0.0, f64::max)
    }
    /// Entries audible at `time`, in begin order — the render plan for a frame.
    pub fn active_at(&self, time: f64) -> Vec<EntryView> {
        if self.muted { return Vec::new(); }
        let mut out: Vec<_> = self.entries.values().copied()
            .filter(|e| !e.muted && time >= e.begin && time < e.end).collect();
        out.sort_by(|a, b| a.begin.partial_cmp(&b.begin).unwrap());
        out
    }
    pub fn set_fps(&mut self, fps: f64) -> Result<(), String> {
        if !(fps > 0.0) { return Err("fps must be > 0".into()); }
        self.fps = fps; Ok(())
    }
    /// Frame number a time falls on at the sequence fps.
    pub fn frame_at(&self, time: f64) -> i64 { (time * self.fps).floor() as i64 }
    pub fn set_animation_data(&mut self, property_type: i32, property_id: u64) {
        self.animation.insert(property_type, property_id);
    }
    pub fn animation_data(&self, property_type: i32) -> Option<u64> {
        self.animation.get(&property_type).copied()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn timeline() {
        let mut s = PySequence::new();
        let a = s.add(10, 0.0, 2.0, 0.0).unwrap();
        s.add(11, 1.0, 3.0, 0.5).unwrap();
        assert_eq!(s.length(), 3.0);
        assert_eq!(s.active_at(1.5).len(), 2);
        s.set_entry_muted(a, true);
        assert_eq!(s.active_at(1.5).len(), 1);
        assert!(s.remove(a));
        s.muted = true;
        assert!(s.active_at(1.5).is_empty());
        assert_eq!(s.frame_at(1.0), 24);
        assert!(s.add(0, 0.0, 1.0, 0.0).is_err());
    }
}
