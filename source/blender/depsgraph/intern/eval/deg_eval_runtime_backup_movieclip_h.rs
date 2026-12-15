//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_movieclip.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_movieclip.h";
pub const ORIGINAL_LINES: usize = 36;
pub const STATUS: &str = "written";

pub type AnimHandle = u64;
pub type CacheHandle = u64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieClip {
    pub anim: Option<AnimHandle>,
    pub cache: Option<CacheHandle>,
}

/// Movie clip runtime backup: reader and cache handles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieClipBackup {
    pub anim: Option<AnimHandle>,
    pub cache: Option<CacheHandle>,
}
impl MovieClipBackup {
    pub fn new() -> Self {
        let mut backup = Self::default();
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {
        self.anim = None;
        self.cache = None;
    }
    pub fn is_empty(&self) -> bool { self.anim.is_none() && self.cache.is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_clears() {
        let mut backup = MovieClipBackup { anim: Some(1), cache: Some(2) };
        backup.reset();
        assert!(backup.is_empty());
    }
}
