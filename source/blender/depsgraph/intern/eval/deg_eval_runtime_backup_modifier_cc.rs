//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_modifier.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_modifier.cc";
pub const ORIGINAL_LINES: usize = 20;
pub const STATUS: &str = "written";

pub type RuntimeHandle = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierData {
    pub persistent_uid: u64,
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}

/// Constructed from a modifier: records its type and runtime pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifierDataBackup {
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}
impl ModifierDataBackup {
    pub fn from_modifier(modifier_data: &ModifierData) -> Self {
        Self {
            modifier_type: modifier_data.modifier_type,
            runtime: modifier_data.runtime,
        }
    }
    /// Restore into a (possibly new) modifier instance.
    pub fn restore_to(&self, modifier_data: &mut ModifierData) {
        modifier_data.runtime = self.runtime;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let modifier = ModifierData { persistent_uid: 1, modifier_type: 40, runtime: Some(3) };
        let backup = ModifierDataBackup::from_modifier(&modifier);
        let mut fresh = ModifierData { persistent_uid: 1, modifier_type: 40, runtime: None };
        backup.restore_to(&mut fresh);
        assert_eq!(fresh.runtime, Some(3));
    }
}
