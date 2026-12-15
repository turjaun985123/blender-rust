//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/PlaybackManager.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/PlaybackManager.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 186;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: device ownership/playback not ported; category registry, global volume and clean logic ported";
use std::collections::HashMap;
#[derive(Clone, Debug)]
pub struct Category { pub volume: f32, pub playing: usize, pub paused: bool }
/// Manages playback categories over one device with a master volume.
#[derive(Clone, Debug)]
pub struct PlaybackManager {
    categories: HashMap<String, Category>,
    volume: f32, device_name: String,
}
impl PlaybackManager {
    pub fn new(device_name: impl Into<String>) -> Self {
        Self { categories: HashMap::new(), volume: 1.0, device_name: device_name.into() }
    }
    pub fn get_device(&self) -> &str { &self.device_name }
    pub fn add_category(&mut self, name: impl Into<String>) {
        self.categories.entry(name.into())
            .or_insert(Category { volume: 1.0, playing: 0, paused: false });
    }
    pub fn play(&mut self, category: &str) -> bool {
        match self.categories.get_mut(category) {
            Some(c) => { c.playing += 1; true } None => false,
        }
    }
    pub fn pause(&mut self, category: Option<&str>) {
        match category {
            Some(name) => if let Some(c) = self.categories.get_mut(name) { c.paused = true; },
            None => for c in self.categories.values_mut() { c.paused = true; },
        }
    }
    pub fn resume(&mut self, category: Option<&str>) {
        match category {
            Some(name) => if let Some(c) = self.categories.get_mut(name) { c.paused = false; },
            None => for c in self.categories.values_mut() { c.paused = false; },
        }
    }
    pub fn stop(&mut self, category: Option<&str>) {
        match category {
            Some(name) => if let Some(c) = self.categories.get_mut(name) { c.playing = 0; },
            None => for c in self.categories.values_mut() { c.playing = 0; },
        }
    }
    pub fn get_volume(&self, category: Option<&str>) -> f32 {
        match category {
            Some(name) => self.categories.get(name)
                .map(|c| self.volume * c.volume).unwrap_or(0.0),
            None => self.volume,
        }
    }
    pub fn set_volume(&mut self, volume: f32, category: Option<&str>) {
        match category {
            Some(name) => if let Some(c) = self.categories.get_mut(name) {
                c.volume = volume.max(0.0); },
            None => self.volume = volume.max(0.0),
        }
    }
    /// Remove categories with nothing playing; returns count removed.
    pub fn clean(&mut self) -> usize {
        let before = self.categories.len();
        self.categories.retain(|_, c| c.playing > 0);
        before - self.categories.len()
    }
    pub fn category_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.categories.keys().cloned().collect();
        names.sort(); names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn manager_categories() {
        let mut m = PlaybackManager::new("SDL");
        m.add_category("music"); m.add_category("fx");
        assert!(m.play("music")); assert!(!m.play("voice"));
        m.set_volume(0.5, None); m.set_volume(0.5, Some("music"));
        assert_eq!(m.get_volume(Some("music")), 0.25);
        m.stop(Some("music"));
        assert_eq!(m.clean(), 2);
    }
}
