//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_volume.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_volume.cc";
pub const ORIGINAL_LINES: usize = 40;
pub const STATUS: &str = "written";

pub type GridsHandle = u64;
pub const FILEPATH_MAX: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Volume {
    pub filepath: String,
    pub grids: Option<GridsHandle>,
    pub grids_restored_from: Option<String>,
}
impl Volume {
    /// Restore backed-up grids, noting the filepath they belong to.
    pub fn grids_backup_restore(&mut self, grids: GridsHandle, filepath: &str) {
        self.grids = Some(grids);
        self.grids_restored_from = Some(filepath.to_string());
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VolumeBackup {
    pub grids: Option<GridsHandle>,
    pub filepath: String,
}
impl VolumeBackup {
    pub fn new() -> Self { Self::default() }
    pub fn init_from_volume(&mut self, volume: &mut Volume) {
        self.filepath = volume.filepath.chars().take(FILEPATH_MAX - 1).collect();
        self.grids = volume.grids.take();
    }
    pub fn restore_to_volume(&mut self, volume: &mut Volume) {
        if let Some(grids) = self.grids.take() {
            let filepath = self.filepath.clone();
            volume.grids_backup_restore(grids, &filepath);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut volume = Volume {
            filepath: "/tmp/smoke.vdb".into(),
            grids: Some(9),
            grids_restored_from: None,
        };
        let mut backup = VolumeBackup::new();
        backup.init_from_volume(&mut volume);
        assert_eq!(volume.grids, None);
        backup.restore_to_volume(&mut volume);
        assert_eq!(volume.grids, Some(9));
        assert_eq!(volume.grids_restored_from.as_deref(), Some("/tmp/smoke.vdb"));
        // Second restore does nothing.
        backup.restore_to_volume(&mut volume);
        assert_eq!(volume.grids, Some(9));
    }
}
