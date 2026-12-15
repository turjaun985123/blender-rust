//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_volume.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_volume.h";
pub const ORIGINAL_LINES: usize = 33;
pub const STATUS: &str = "written";

pub type GridsHandle = u64;
pub const FILEPATH_MAX: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Volume {
    pub filepath: String,
    pub grids: Option<GridsHandle>,
}

/// Volume runtime backup: grids handle plus the filepath they came
/// from, so restore can tell whether the file changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VolumeBackup {
    pub grids: Option<GridsHandle>,
    pub filepath: String,
}
impl VolumeBackup {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.grids.is_none() }
    /// Filepath truncated to the fixed upstream buffer size.
    pub fn set_filepath(&mut self, filepath: &str) {
        self.filepath = filepath.chars().take(FILEPATH_MAX - 1).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filepath_truncation() {
        let mut backup = VolumeBackup::new();
        backup.set_filepath(&"a".repeat(2000));
        assert_eq!(backup.filepath.len(), FILEPATH_MAX - 1);
        assert!(backup.is_empty());
    }
}
