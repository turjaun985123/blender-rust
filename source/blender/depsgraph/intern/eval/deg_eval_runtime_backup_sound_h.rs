//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sound.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sound.h";
pub const ORIGINAL_LINES: usize = 37;
pub const STATUS: &str = "written";

pub type SoundHandle = u64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sound {
    pub cache: Option<SoundHandle>,
    pub playback_handle: Option<SoundHandle>,
    pub waveform: Option<Vec<f32>>,
}

/// Sound runtime backup: cache, playback handle and waveform.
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
    pub fn is_empty(&self) -> bool {
        self.cache.is_none() && self.playback_handle.is_none() && self.waveform.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_clears_all() {
        let mut backup = SoundBackup {
            cache: Some(1),
            playback_handle: Some(2),
            waveform: Some(vec![0.5]),
        };
        backup.reset();
        assert!(backup.is_empty());
    }
}
