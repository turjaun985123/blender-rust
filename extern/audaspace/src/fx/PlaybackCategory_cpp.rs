//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/PlaybackCategory.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/PlaybackCategory.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 144;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: device handles not ported; category volume, handle bookkeeping and cleanup logic ported";
/// One playing handle inside a category.
#[derive(Clone, Debug)]
pub struct HandleData {
    pub id: usize, pub volume: f32, pub playing: bool, pub finished: bool,
}
/// A group of sounds sharing a volume (music, effects, voice...).
#[derive(Clone, Debug)]
pub struct PlaybackCategory {
    pub name: String, volume: f32, handles: Vec<HandleData>, next_id: usize,
}
impl PlaybackCategory {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), volume: 1.0, handles: Vec::new(), next_id: 0 }
    }
    pub fn play(&mut self, volume: f32) -> usize {
        let id = self.next_id; self.next_id += 1;
        self.handles.push(HandleData { id, volume, playing: true, finished: false });
        id
    }
    pub fn pause(&mut self) { for h in &mut self.handles { h.playing = false; } }
    pub fn resume(&mut self) {
        for h in &mut self.handles { if !h.finished { h.playing = true; } }
    }
    pub fn stop(&mut self) {
        for h in &mut self.handles { h.playing = false; h.finished = true; }
        self.clean_handles();
    }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    /// Volume shared by all handles: category volume times handle volume.
    pub fn get_shared_volume(&self, id: usize) -> Option<f32> {
        self.handles.iter().find(|h| h.id == id).map(|h| self.volume * h.volume)
    }
    pub fn mark_finished(&mut self, id: usize) {
        if let Some(h) = self.handles.iter_mut().find(|h| h.id == id) {
            h.finished = true; h.playing = false;
        }
    }
    /// Drop finished handles; returns how many were removed.
    pub fn clean_handles(&mut self) -> usize {
        let before = self.handles.len();
        self.handles.retain(|h| !h.finished);
        before - self.handles.len()
    }
    pub fn clean_handle_callback(&mut self, id: usize) {
        self.mark_finished(id); self.clean_handles();
    }
    pub fn handle_count(&self) -> usize { self.handles.len() }
    pub fn playing_count(&self) -> usize { self.handles.iter().filter(|h| h.playing).count() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn category_volumes_and_cleanup() {
        let mut c = PlaybackCategory::new("music");
        let a = c.play(0.5); let b = c.play(1.0);
        c.set_volume(0.8);
        assert_eq!(c.get_shared_volume(a), Some(0.4));
        c.mark_finished(b);
        assert_eq!(c.clean_handles(), 1);
        assert_eq!(c.playing_count(), 1);
    }
}
