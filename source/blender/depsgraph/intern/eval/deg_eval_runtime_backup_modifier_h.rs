//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_modifier.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_modifier.h";
pub const ORIGINAL_LINES: usize = 28;
pub const STATUS: &str = "written";

pub type RuntimeHandle = u64;

/// Backup of one modifier's runtime data pointer, tagged with the
/// modifier type so leftover data can be freed correctly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifierDataBackup {
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}
impl ModifierDataBackup {
    pub fn new(modifier_type: i32, runtime: Option<RuntimeHandle>) -> Self {
        Self { modifier_type, runtime }
    }
    pub fn is_empty(&self) -> bool { self.runtime.is_none() }
    /// Take the runtime handle out, leaving the backup empty.
    pub fn take_runtime(&mut self) -> Option<RuntimeHandle> {
        self.runtime.take()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierData {
    pub persistent_uid: u64,
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}
impl ModifierData {
    pub fn backup(&self) -> ModifierDataBackup {
        ModifierDataBackup::new(self.modifier_type, self.runtime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_captures_type_and_runtime() {
        let modifier = ModifierData { persistent_uid: 5, modifier_type: 23, runtime: Some(9) };
        let mut backup = modifier.backup();
        assert_eq!(backup.modifier_type, 23);
        assert_eq!(backup.take_runtime(), Some(9));
        assert!(backup.is_empty());
    }
}
