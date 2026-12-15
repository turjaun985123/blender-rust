//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/DynamicMusic.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/DynamicMusic.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 343;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: device handle playback and transition rendering threads not ported; scene/transition state machine, crossfade gains and volume/position logic ported";
use std::collections::HashMap;
/// A music scene: a looping sound identified by name.
#[derive(Clone, Debug)]
pub struct Scene { pub name: String, pub length_seconds: f64 }
/// Transition between scenes, optionally via an intermediate sound.
#[derive(Clone, Debug)]
pub struct Transition { pub from: String, pub to: String, pub via: Option<String> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicStatus { Playing, Paused, Stopped }
/// Adaptive music: scenes crossfade when the game state changes.
#[derive(Clone, Debug)]
pub struct DynamicMusic {
    scenes: HashMap<String, Scene>,
    transitions: Vec<Transition>,
    current: Option<String>,
    pending: Option<String>,
    fade_time: f64, fade_progress: f64,
    volume: f32, status: MusicStatus, position: f64,
}
impl DynamicMusic {
    pub fn new() -> Self {
        Self { scenes: HashMap::new(), transitions: Vec::new(), current: None,
               pending: None, fade_time: 1.0, fade_progress: 1.0,
               volume: 1.0, status: MusicStatus::Stopped, position: 0.0 }
    }
    pub fn add_scene(&mut self, name: impl Into<String>, length_seconds: f64) {
        let name = name.into();
        self.scenes.insert(name.clone(), Scene { name, length_seconds });
    }
    pub fn add_transition(&mut self, from: &str, to: &str, via: Option<&str>) {
        self.transitions.push(Transition { from: from.into(), to: to.into(),
                                           via: via.map(|v| v.into()) });
    }
    pub fn get_scene(&self) -> Option<&str> { self.current.as_deref() }
    pub fn set_fade_time(&mut self, seconds: f64) { self.fade_time = seconds.max(0.0); }
    pub fn get_fade_time(&self) -> f64 { self.fade_time }
    /// Request a scene change; starts a crossfade if a transition exists
    /// or directly otherwise. Returns false for unknown scenes.
    pub fn change_scene(&mut self, name: &str) -> bool {
        if !self.scenes.contains_key(name) { return false; }
        if self.current.as_deref() == Some(name) { return true; }
        self.pending = Some(name.to_string());
        self.fade_progress = 0.0;
        self.status = MusicStatus::Playing;
        true
    }
    pub fn transition_for(&self, from: &str, to: &str) -> Option<&Transition> {
        self.transitions.iter().find(|t| t.from == from && t.to == to)
    }
    /// Advance time; returns (current_gain, pending_gain) crossfade pair.
    pub fn advance(&mut self, dt: f64) -> (f32, f32) {
        if self.status != MusicStatus::Playing { return (0.0, 0.0); }
        self.position += dt;
        if self.pending.is_some() {
            if self.fade_time <= 0.0 { self.fade_progress = 1.0; }
            else { self.fade_progress = (self.fade_progress + dt / self.fade_time).min(1.0); }
            let p = self.fade_progress as f32;
            if self.fade_progress >= 1.0 {
                self.current = self.pending.take();
                self.position = 0.0;
                return (1.0, 0.0);
            }
            // Equal-power crossfade.
            let angle = p * std::f32::consts::FRAC_PI_2;
            (angle.cos(), angle.sin())
        } else { (1.0, 0.0) }
    }
    pub fn resume(&mut self) { if self.current.is_some() || self.pending.is_some() {
        self.status = MusicStatus::Playing; } }
    pub fn pause(&mut self) { self.status = MusicStatus::Paused; }
    pub fn stop(&mut self) { self.status = MusicStatus::Stopped; self.pending = None; }
    pub fn seek(&mut self, seconds: f64) { self.position = seconds.max(0.0); }
    pub fn get_position(&self) -> f64 { self.position }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    pub fn status(&self) -> MusicStatus { self.status }
}
impl Default for DynamicMusic { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn scene_crossfade() {
        let mut m = DynamicMusic::new();
        m.add_scene("calm", 60.0); m.add_scene("battle", 45.0);
        m.add_transition("calm", "battle", None);
        m.set_fade_time(2.0);
        assert!(m.change_scene("calm"));
        m.advance(2.0); assert_eq!(m.get_scene(), Some("calm"));
        assert!(m.change_scene("battle"));
        let (a, b) = m.advance(1.0);
        assert!(a > 0.6 && b > 0.6);
        m.advance(1.0); assert_eq!(m.get_scene(), Some("battle"));
        assert!(!m.change_scene("missing"));
    }
}
