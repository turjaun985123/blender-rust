//! Python PlaybackManager: categorized playback with per-category control.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyPlaybackManager.cpp` (393 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyPlaybackManager.cpp";
pub const ORIGINAL_LINES: u32 = 393;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryState { Playing, Paused, Stopped }
#[derive(Debug, Clone, PartialEq)]
struct Category { volume: f32, state: CategoryState, handles: Vec<u64> }
/// Plays sounds into numbered categories (e.g. music / effects / voice) that
/// can be paused, stopped and volume-controlled together.
#[derive(Debug, Clone, PartialEq)]
pub struct PyPlaybackManager {
    categories: BTreeMap<i32, Category>,
    next_handle: u64,
}
impl PyPlaybackManager {
    pub fn new(_device_id: u64) -> Self {
        Self { categories: BTreeMap::new(), next_handle: 0 }
    }
    pub fn add_category(&mut self, category: i32) {
        self.categories.entry(category).or_insert(Category {
            volume: 1.0, state: CategoryState::Playing, handles: Vec::new() });
    }
    fn category_mut(&mut self, category: i32) -> &mut Category {
        self.add_category(category);
        self.categories.get_mut(&category).unwrap()
    }
    pub fn play(&mut self, sound_id: u64, category: i32) -> Result<u64, String> {
        if sound_id == 0 { return Err("cannot play an empty sound".into()); }
        self.next_handle += 1;
        let handle = self.next_handle;
        let cat = self.category_mut(category);
        cat.handles.push(handle);
        if cat.state == CategoryState::Stopped { cat.state = CategoryState::Playing; }
        Ok(handle)
    }
    pub fn set_volume(&mut self, volume: f32, category: i32) {
        if volume.is_finite() { self.category_mut(category).volume = volume.max(0.0); }
    }
    pub fn get_volume(&self, category: i32) -> f32 {
        self.categories.get(&category).map(|c| c.volume).unwrap_or(1.0)
    }
    pub fn pause(&mut self, category: i32) { self.category_mut(category).state = CategoryState::Paused; }
    pub fn resume(&mut self, category: i32) { self.category_mut(category).state = CategoryState::Playing; }
    pub fn stop(&mut self, category: i32) {
        let cat = self.category_mut(category);
        cat.state = CategoryState::Stopped;
        cat.handles.clear();
    }
    pub fn state(&self, category: i32) -> Option<CategoryState> {
        self.categories.get(&category).map(|c| c.state)
    }
    pub fn playing_in(&self, category: i32) -> usize {
        self.categories.get(&category).map(|c| c.handles.len()).unwrap_or(0)
    }
    /// clean(): drop handles that have finished (`finished` reports them).
    pub fn clean(&mut self, finished: &dyn Fn(u64) -> bool) -> usize {
        let mut removed = 0;
        for cat in self.categories.values_mut() {
            let before = cat.handles.len();
            cat.handles.retain(|h| !finished(*h));
            removed += before - cat.handles.len();
        }
        removed
    }
    pub fn category_count(&self) -> usize { self.categories.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn categories() {
        let mut m = PyPlaybackManager::new(1);
        let a = m.play(10, 0).unwrap();
        m.play(11, 0).unwrap();
        m.play(12, 1).unwrap();
        m.set_volume(0.2, 0);
        assert_eq!(m.get_volume(0), 0.2);
        assert_eq!(m.get_volume(9), 1.0);
        m.pause(0); assert_eq!(m.state(0), Some(CategoryState::Paused));
        m.stop(1); assert_eq!(m.playing_in(1), 0);
        assert_eq!(m.clean(&|h| h == a), 1);
        assert_eq!(m.playing_in(0), 1);
    }
}
