//! Rust counterpart of audaspace C-binding header
//! `AUD_PlaybackManager.h`. Audaspace © Jörg Müller, Apache-2.0.
//!
//! A playback manager groups playing sounds into *categories*, each
//! with its own volume, so e.g. all UI sounds can be paused, stopped
//! or turned down together. Categories are identified by an unsigned
//! key returned from `AUD_PlaybackManager_addCategory`; key 0 is the
//! implicit default category. Most C calls return `int` success.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_PlaybackManager.h";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written";

/// Opaque sound/device handles (`AUD_Sound*` / `AUD_Device*` in C).
pub trait SoundRef {}
pub trait DeviceRef {}

/// Category key (`unsigned int catKey` in C). 0 = default category.
pub type CategoryKey = u32;
pub const DEFAULT_CATEGORY: CategoryKey = 0;

/// The full `AUD_PlaybackManager_*` surface.
pub trait PlaybackManager {
    type Sound: SoundRef;
    type Device: DeviceRef;

    /// `AUD_PlaybackManager_create` — plays through `device`.
    fn create(device: &Self::Device) -> Self
    where
        Self: Sized;

    /// `AUD_PlaybackManager_play` — start `sound` in category `key`.
    /// Unknown keys fall back to the default category in C; see
    /// [`resolve_category`].
    fn play(&mut self, sound: Self::Sound, key: CategoryKey);

    /// Resume/pause/stop every handle in a category.
    fn resume(&mut self, key: CategoryKey) -> bool;
    fn pause(&mut self, key: CategoryKey) -> bool;
    fn stop(&mut self, key: CategoryKey) -> bool;

    /// `AUD_PlaybackManager_addCategory` — new category at `volume`,
    /// returns its key.
    fn add_category(&mut self, volume: f32) -> CategoryKey;

    fn volume(&self, key: CategoryKey) -> f32;
    fn set_volume(&mut self, volume: f32, key: CategoryKey) -> bool;

    /// `AUD_PlaybackManager_clean` — drop handles that have finished
    /// or been stopped and are not kept.
    fn clean(&mut self);
}

/// Category volumes: finite and non-negative (above 1 amplifies).
/// Invalid input is rejected rather than clamped so a NaN from a
/// caller cannot silently mute or blast a whole category.
pub fn valid_category_volume(volume: f32) -> bool {
    volume.is_finite() && volume >= 0.0
}

/// Effective gain of a sound: category volume times its own volume.
pub fn effective_gain(category_volume: f32, sound_volume: f32) -> f32 {
    let c = if valid_category_volume(category_volume) { category_volume } else { 0.0 };
    let s = if valid_category_volume(sound_volume) { sound_volume } else { 0.0 };
    c * s
}

/// Resolve a caller-supplied key against the known categories:
/// unknown keys mean the default category, matching the C++ manager
/// which looks the key up and falls back instead of failing.
pub fn resolve_category(key: CategoryKey, known: &[CategoryKey]) -> CategoryKey {
    if key == DEFAULT_CATEGORY || known.contains(&key) {
        key
    } else {
        DEFAULT_CATEGORY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_category_falls_back_to_default() {
        assert_eq!(resolve_category(7, &[1, 2, 3]), DEFAULT_CATEGORY);
        assert_eq!(resolve_category(2, &[1, 2, 3]), 2);
        assert_eq!(resolve_category(0, &[]), 0);
    }

    #[test]
    fn gain_multiplies_and_rejects_nan() {
        assert_eq!(effective_gain(0.5, 0.8), 0.4);
        assert_eq!(effective_gain(f32::NAN, 1.0), 0.0);
        assert_eq!(effective_gain(1.0, -1.0), 0.0);
        assert!(valid_category_volume(2.0));
        assert!(!valid_category_volume(f32::INFINITY));
    }
}
