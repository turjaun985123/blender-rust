//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_movieclip.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_movieclip.cc";
pub const ORIGINAL_LINES: usize = 44;
pub const STATUS: &str = "written";

pub type AnimHandle = u64;
pub type CacheHandle = u64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieClip {
    pub anim: Option<AnimHandle>,
    pub cache: Option<CacheHandle>,
}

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
    /// Take reader/cache out of the clip so freeing the evaluated copy
    /// does not free them.
    pub fn init_from_movieclip(&mut self, movieclip: &mut MovieClip) {
        self.anim = movieclip.anim.take();
        self.cache = movieclip.cache.take();
    }
    pub fn restore_to_movieclip(&mut self, movieclip: &mut MovieClip) {
        movieclip.anim = self.anim;
        movieclip.cache = self.cache;
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_clears_and_restore_puts_back() {
        let mut clip = MovieClip { anim: Some(1), cache: Some(2) };
        let mut backup = MovieClipBackup::new();
        backup.init_from_movieclip(&mut clip);
        assert_eq!(clip, MovieClip::default());
        backup.restore_to_movieclip(&mut clip);
        assert_eq!(clip, MovieClip { anim: Some(1), cache: Some(2) });
        assert_eq!(backup, MovieClipBackup::default());
    }
}
