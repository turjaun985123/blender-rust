//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_animation.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_animation.h";
pub const ORIGINAL_LINES: usize = 54;
pub const STATUS: &str = "written";

/// One animated property value backed up across copy-on-eval.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationValueBackup {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}
impl AnimationValueBackup {
    pub fn new(rna_path: impl Into<String>, array_index: i32, value: f32) -> Self {
        Self { rna_path: rna_path.into(), array_index, value }
    }
}

/// Animation value backup. Upstream currently disables the actual
/// backup/restore (early return) because preserving animated values
/// blocks user edits to animated properties; the storage and the
/// need flag are kept.
#[derive(Debug, Clone, Default)]
pub struct AnimationBackup {
    /// True when the graph is not the active one. (Upstream field name
    /// is spelled `meed_value_backup`.)
    pub need_value_backup: bool,
    pub values_backup: Vec<AnimationValueBackup>,
}
impl AnimationBackup {
    pub fn new(graph_is_active: bool) -> Self {
        Self { need_value_backup: !graph_is_active, values_backup: Vec::new() }
    }
    pub fn reset(&mut self) {}
    pub fn is_empty(&self) -> bool { self.values_backup.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn need_flag_from_active() {
        assert!(!AnimationBackup::new(true).need_value_backup);
        assert!(AnimationBackup::new(false).need_value_backup);
        let v = AnimationValueBackup::new("location", 0, 1.5);
        assert_eq!(v.value, 1.5);
    }
}
