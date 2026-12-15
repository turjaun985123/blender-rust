//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_object.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_object.h";
pub const ORIGINAL_LINES: usize = 56;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type IdIndex = usize;
pub type RuntimeHandle = u64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LightLinkingRuntime {
    pub light_set_membership: u64,
    pub shadow_set_membership: u64,
    pub receiver_light_set: u64,
    pub blocker_shadow_set: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjectRuntime {
    pub data_orig: Option<IdIndex>,
    pub data_eval: Option<IdIndex>,
    pub bounds_eval: Option<([f32; 3], [f32; 3])>,
    pub sculpt_session: Option<RuntimeHandle>,
    pub geometry_set_eval: Option<RuntimeHandle>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierData {
    pub persistent_uid: u64,
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoseChannel {
    pub session_uid: u64,
    pub runtime_data: Option<RuntimeHandle>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Object {
    pub object_type: i32,
    pub data: Option<IdIndex>,
    pub data_code: &'static str,
    pub recalc: u32,
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub runtime: ObjectRuntime,
    pub light_linking_runtime: Option<LightLinkingRuntime>,
    pub modifiers: Vec<ModifierData>,
    pub pose_channels: Vec<PoseChannel>,
    pub derived_caches_freed: usize,
    pub mesh_edit_pointer: Option<RuntimeHandle>,
    pub subsurf_runtime_data: Option<RuntimeHandle>,
}
pub mod object_type {
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const FONT: i32 = 4;
    pub const LATTICE: i32 = 22;
    pub const CURVES: i32 = 27;
    pub const POINTCLOUD: i32 = 28;
    pub const VOLUME: i32 = 29;
    pub const GREASE_PENCIL: i32 = 30;
}
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const MODIFIER_TYPE_SUBSURF: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifierDataBackup {
    pub modifier_type: i32,
    pub runtime: Option<RuntimeHandle>,
}

/// Object runtime backup: whole runtime struct, light-linking runtime,
/// base flags, per-modifier and per-pose-channel runtime data.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjectRuntimeBackup {
    pub runtime: ObjectRuntime,
    pub light_linking_runtime: Option<LightLinkingRuntime>,
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub modifier_runtime_data: HashMap<u64, ModifierDataBackup>,
    pub pose_channel_runtime_data: HashMap<u64, Option<RuntimeHandle>>,
}
impl ObjectRuntimeBackup {
    pub fn new() -> Self {
        Self { base_flag: 0, base_local_view_bits: 0, ..Self::default() }
    }
    pub fn is_empty(&self) -> bool {
        self.modifier_runtime_data.is_empty() && self.pose_channel_runtime_data.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let backup = ObjectRuntimeBackup::new();
        assert_eq!(backup.base_flag, 0);
        assert!(backup.is_empty());
        assert_eq!(backup.runtime, ObjectRuntime::default());
    }
}
