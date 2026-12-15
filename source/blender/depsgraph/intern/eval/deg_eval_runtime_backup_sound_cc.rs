//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sound.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sound.cc";
pub const ORIGINAL_LINES: usize = 39;
pub const STATUS: &str = "written";

pub type SoundHandle = u64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sound {
    pub cache: Option<SoundHandle>,
    pub playback_handle: Option<SoundHandle>,
    pub waveform: Option<Vec<f32>>,
}
impl Sound {
    /// Take runtime state out, leaving the sound clean for freeing.
    pub fn runtime_state_get_and_clear(
        &mut self,
    ) -> (Option<SoundHandle>, Option<SoundHandle>, Option<Vec<f32>>) {
        (
            self.cache.take(),
            self.playback_handle.take(),
            self.waveform.take(),
        )
    }
    pub fn runtime_state_set(
        &mut self,
        cache: Option<SoundHandle>,
        playback_handle: Option<SoundHandle>,
        waveform: Option<Vec<f32>>,
    ) {
        self.cache = cache;
        self.playback_handle = playback_handle;
        self.waveform = waveform;
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoundBackup {
    pub cache: Option<SoundHandle>,
    pub playback_handle: Option<SoundHandle>,
    pub waveform: Option<Vec<f32>>,
}
impl SoundBackup {
    pub fn new() -> Self {
        let mut backup = Self::default();
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {
        self.cache = None;
        self.waveform = None;
        self.playback_handle = None;
    }
    pub fn init_from_sound(&mut self, sound: &mut Sound) {
        let (cache, playback_handle, waveform) = sound.runtime_state_get_and_clear();
        self.cache = cache;
        self.playback_handle = playback_handle;
        self.waveform = waveform;
    }
    pub fn restore_to_sound(&mut self, sound: &mut Sound) {
        sound.runtime_state_set(
            self.cache,
            self.playback_handle,
            self.waveform.take(),
        );
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut sound = Sound {
            cache: Some(1),
            playback_handle: Some(2),
            waveform: Some(vec![0.1, -0.2]),
        };
        let mut backup = SoundBackup::new();
        backup.init_from_sound(&mut sound);
        assert_eq!(sound, Sound::default());
        backup.restore_to_sound(&mut sound);
        assert_eq!(sound.cache, Some(1));
        assert_eq!(sound.waveform.as_deref(), Some(&[0.1, -0.2][..]));
        assert_eq!(backup, SoundBackup::default());
    }
}
