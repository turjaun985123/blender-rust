//! Python DynamicMusic: scenes, transitions and crossfading playback.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyDynamicMusic.cpp` (470 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyDynamicMusic.cpp";
pub const ORIGINAL_LINES: u32 = 470;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicStatus { Invalid, Playing, Paused, Stopped }
/// Scene-based adaptive music. Scene 0 is silence; scenes are added in order
/// and transitions may play a stinger sound between two scenes.
#[derive(Debug, Clone, PartialEq)]
pub struct PyDynamicMusic {
    scenes: Vec<u64>,                       // sound ids, index+1 = scene number
    transitions: BTreeMap<(i32, i32), u64>,
    scene: i32,
    fade_from: Option<i32>,
    fade_progress: f64,
    pub fade_time: f64,
    volume: f32,
    position: f64,
    status: MusicStatus,
}
impl PyDynamicMusic {
    pub fn new(_device_id: u64) -> Self {
        Self { scenes: Vec::new(), transitions: BTreeMap::new(), scene: 0,
            fade_from: None, fade_progress: 1.0, fade_time: 1.0, volume: 1.0,
            position: 0.0, status: MusicStatus::Stopped }
    }
    pub fn add_scene(&mut self, sound_id: u64) -> Result<i32, String> {
        if sound_id == 0 { return Err("cannot add an empty sound as scene".into()); }
        self.scenes.push(sound_id);
        Ok(self.scenes.len() as i32)
    }
    pub fn add_transition(&mut self, from: i32, to: i32, sound_id: u64) -> Result<(), String> {
        let valid = |s: i32| s >= 0 && (s as usize) <= self.scenes.len();
        if !valid(from) || !valid(to) { return Err("transition scene out of range".into()); }
        self.transitions.insert((from, to), sound_id);
        Ok(())
    }
    pub fn transition_for(&self, from: i32, to: i32) -> Option<u64> {
        self.transitions.get(&(from, to)).copied()
    }
    pub fn scene(&self) -> i32 { self.scene }
    pub fn set_scene(&mut self, scene: i32) -> Result<Option<u64>, String> {
        if scene < 0 || scene as usize > self.scenes.len() {
            return Err(format!("scene {scene} does not exist"));
        }
        let stinger = self.transition_for(self.scene, scene);
        if scene != self.scene {
            self.fade_from = Some(self.scene);
            self.fade_progress = 0.0;
            self.scene = scene;
            self.position = 0.0;
            self.status = if scene == 0 { MusicStatus::Stopped } else { MusicStatus::Playing };
        }
        Ok(stinger)
    }
    pub fn set_fade_time(&mut self, t: f64) { if t.is_finite() { self.fade_time = t.max(0.0); } }
    pub fn volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { if v.is_finite() { self.volume = v.max(0.0); } }
    pub fn position(&self) -> f64 { self.position }
    pub fn status(&self) -> MusicStatus { self.status }
    pub fn pause(&mut self) { if self.status == MusicStatus::Playing { self.status = MusicStatus::Paused; } }
    pub fn resume(&mut self) { if self.status == MusicStatus::Paused { self.status = MusicStatus::Playing; } }
    pub fn stop(&mut self) {
        self.scene = 0; self.fade_from = None; self.fade_progress = 1.0;
        self.position = 0.0; self.status = MusicStatus::Stopped;
    }
    /// Advance time; returns (outgoing gain, incoming gain) for the crossfade.
    pub fn advance(&mut self, dt: f64) -> (f32, f32) {
        if self.status == MusicStatus::Playing { self.position += dt.max(0.0); }
        if self.fade_from.is_some() {
            self.fade_progress = if self.fade_time <= 0.0 { 1.0 }
                else { (self.fade_progress + dt.max(0.0) / self.fade_time).min(1.0) };
            if self.fade_progress >= 1.0 { self.fade_from = None; }
        }
        let t = self.fade_progress as f32;
        // Equal-power crossfade.
        ((1.0 - t).sqrt() * self.volume, t.sqrt() * self.volume)
    }
    pub fn scene_count(&self) -> usize { self.scenes.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scenes_and_fade() {
        let mut m = PyDynamicMusic::new(1);
        assert_eq!(m.add_scene(10).unwrap(), 1);
        assert_eq!(m.add_scene(11).unwrap(), 2);
        m.add_transition(1, 2, 99).unwrap();
        m.set_fade_time(2.0);
        m.set_scene(1).unwrap();
        let (out, inn) = m.advance(1.0);
        assert!((out - inn).abs() < 1e-6);
        assert_eq!(m.set_scene(2).unwrap(), Some(99));
        assert!(m.set_scene(3).is_err());
        m.pause(); assert_eq!(m.status(), MusicStatus::Paused);
        m.stop(); assert_eq!(m.scene(), 0);
    }
}
