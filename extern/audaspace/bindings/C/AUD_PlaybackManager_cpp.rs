//! Rust counterpart of audaspace `AUD_PlaybackManager.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! The C++ body forwards to `aud::PlaybackManager`: create on a
//! device, play sounds into categories, pause/resume/stop/volume
//! per category, add categories, and clean finished handles. Here
//! handles are lightweight records (sound id + status + volume);
//! the category bookkeeping — key allocation, fallback to the
//! default category, bulk transport, cleanup — is the real logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_PlaybackManager.cpp";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str =
    "written-partial: aud::PlaybackManager device playback (real IHandle mixing) not ported; category/handle bookkeeping provided";

pub type CategoryKey = u32;
pub const DEFAULT_CATEGORY: CategoryKey = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Paused,
    Stopped,
}

/// One sound playing (or kept) in a category.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ManagedHandle {
    pub sound_id: u64,
    pub status: Status,
    pub volume: f32,
    /// Kept handles survive `clean` even when stopped.
    pub keep: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Category {
    volume: f32,
    handles: Vec<ManagedHandle>,
}

/// `AUD_PlaybackManager` object.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackManager {
    categories: Vec<(CategoryKey, Category)>,
    next_key: CategoryKey,
}

impl Default for PlaybackManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaybackManager {
    /// `AUD_PlaybackManager_create` (device binding omitted; see STATUS).
    pub fn new() -> Self {
        Self {
            categories: vec![(DEFAULT_CATEGORY, Category { volume: 1.0, handles: Vec::new() })],
            next_key: 1,
        }
    }

    fn category_mut(&mut self, key: CategoryKey) -> &mut Category {
        let idx = self
            .categories
            .iter()
            .position(|(k, _)| *k == key)
            .unwrap_or(0); // unknown key -> default category
        &mut self.categories[idx].1
    }

    fn category(&self, key: CategoryKey) -> &Category {
        self.categories
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, c)| c)
            .unwrap_or(&self.categories[0].1)
    }

    /// `AUD_PlaybackManager_addCategory`: keys increase monotonically
    /// and are never reused, so a stale key cannot alias a new
    /// category. Invalid volumes become 1.0 rather than NaN-muting.
    pub fn add_category(&mut self, volume: f32) -> CategoryKey {
        let key = self.next_key;
        self.next_key += 1;
        let volume = if volume.is_finite() && volume >= 0.0 { volume } else { 1.0 };
        self.categories.push((key, Category { volume, handles: Vec::new() }));
        key
    }

    /// `AUD_PlaybackManager_play`.
    pub fn play(&mut self, sound_id: u64, key: CategoryKey) {
        self.category_mut(key).handles.push(ManagedHandle {
            sound_id,
            status: Status::Playing,
            volume: 1.0,
            keep: false,
        });
    }

    fn set_status(&mut self, key: CategoryKey, from: &[Status], to: Status) -> bool {
        let mut changed = false;
        for h in self.category_mut(key).handles.iter_mut() {
            if from.contains(&h.status) {
                h.status = to;
                changed = true;
            }
        }
        changed
    }

    /// `AUD_PlaybackManager_resume` — only paused handles resume.
    pub fn resume(&mut self, key: CategoryKey) -> bool {
        self.set_status(key, &[Status::Paused], Status::Playing)
    }

    /// `AUD_PlaybackManager_pause` — only playing handles pause.
    pub fn pause(&mut self, key: CategoryKey) -> bool {
        self.set_status(key, &[Status::Playing], Status::Paused)
    }

    /// `AUD_PlaybackManager_stop`.
    pub fn stop(&mut self, key: CategoryKey) -> bool {
        self.set_status(key, &[Status::Playing, Status::Paused], Status::Stopped)
    }

    pub fn volume(&self, key: CategoryKey) -> f32 {
        self.category(key).volume
    }

    /// `AUD_PlaybackManager_setVolume`; false for invalid volume or
    /// an unknown key (the C++ manager reports failure there, unlike
    /// play which falls back).
    pub fn set_volume(&mut self, volume: f32, key: CategoryKey) -> bool {
        if !volume.is_finite() || volume < 0.0 {
            return false;
        }
        match self.categories.iter_mut().find(|(k, _)| *k == key) {
            Some((_, c)) => {
                c.volume = volume;
                true
            }
            None => false,
        }
    }

    /// `AUD_PlaybackManager_clean`: drop stopped, non-kept handles
    /// from every category.
    pub fn clean(&mut self) {
        for (_, c) in self.categories.iter_mut() {
            c.handles.retain(|h| h.status != Status::Stopped || h.keep);
        }
    }

    pub fn handles(&self, key: CategoryKey) -> &[ManagedHandle] {
        &self.category(key).handles
    }

    /// Effective gain of a handle: category volume × handle volume.
    pub fn effective_gain(&self, key: CategoryKey, handle: &ManagedHandle) -> f32 {
        self.volume(key) * handle.volume
    }

    pub fn category_keys(&self) -> Vec<CategoryKey> {
        self.categories.iter().map(|(k, _)| *k).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_get_fresh_keys_and_volumes() {
        let mut m = PlaybackManager::new();
        let ui = m.add_category(0.5);
        let music = m.add_category(f32::NAN);
        assert_ne!(ui, music);
        assert_eq!(m.volume(ui), 0.5);
        assert_eq!(m.volume(music), 1.0);
        assert!(m.set_volume(0.25, ui));
        assert!(!m.set_volume(-1.0, ui));
        assert!(!m.set_volume(0.5, 999));
    }

    #[test]
    fn bulk_transport_and_clean() {
        let mut m = PlaybackManager::new();
        let cat = m.add_category(1.0);
        m.play(1, cat);
        m.play(2, cat);
        m.play(3, DEFAULT_CATEGORY);
        assert!(m.pause(cat));
        assert!(m.handles(cat).iter().all(|h| h.status == Status::Paused));
        assert_eq!(m.handles(DEFAULT_CATEGORY)[0].status, Status::Playing);
        assert!(m.resume(cat));
        assert!(m.stop(cat));
        assert!(!m.stop(cat)); // nothing left to stop
        m.clean();
        assert!(m.handles(cat).is_empty());
        assert_eq!(m.handles(DEFAULT_CATEGORY).len(), 1);
    }

    #[test]
    fn unknown_key_plays_into_default() {
        let mut m = PlaybackManager::new();
        m.play(42, 777);
        assert_eq!(m.handles(DEFAULT_CATEGORY).len(), 1);
        assert_eq!(m.volume(777), 1.0);
    }
}
