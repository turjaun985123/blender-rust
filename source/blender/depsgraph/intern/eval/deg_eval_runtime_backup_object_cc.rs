//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_object.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_object.cc";
pub const ORIGINAL_LINES: usize = 192;
pub const STATUS: &str = "written-partial: derived-cache freeing and light-linking allocation recorded on the object model";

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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjectRuntimeBackup {
    pub runtime: ObjectRuntime,
    pub light_linking_runtime: Option<LightLinkingRuntime>,
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub modifier_runtime_data: HashMap<u64, ModifierDataBackup>,
    pub pose_channel_runtime_data: HashMap<u64, Option<RuntimeHandle>>,
    /// Runtime handles freed because their modifier/channel vanished.
    pub freed_runtimes: Vec<RuntimeHandle>,
}
impl ObjectRuntimeBackup {
    pub fn new() -> Self {
        Self { base_flag: 0, base_local_view_bits: 0, ..Self::default() }
    }

    pub fn init_from_object(&mut self, object: &mut Object) {
        self.runtime = object.runtime.clone();
        self.light_linking_runtime = object.light_linking_runtime;
        // Reset runtime, keeping bounds; data back to original so the
        // evaluated copy can be freed safely.
        let bounds = self.runtime.bounds_eval;
        object.runtime = ObjectRuntime { bounds_eval: bounds, ..ObjectRuntime::default() };
        object.data = self.runtime.data_orig;
        self.base_flag = object.base_flag;
        self.base_local_view_bits = object.base_local_view_bits;
        self.backup_modifier_runtime_data(object);
        self.backup_pose_channel_runtime_data(object);
    }
    pub fn backup_modifier_runtime_data(&mut self, object: &mut Object) {
        for modifier in &mut object.modifiers {
            if modifier.runtime.is_none() {
                continue;
            }
            self.modifier_runtime_data.insert(
                modifier.persistent_uid,
                ModifierDataBackup {
                    modifier_type: modifier.modifier_type,
                    runtime: modifier.runtime,
                },
            );
            modifier.runtime = None;
        }
    }
    pub fn backup_pose_channel_runtime_data(&mut self, object: &mut Object) {
        for channel in &mut object.pose_channels {
            assert_ne!(channel.session_uid, 0);
            self.pose_channel_runtime_data
                .insert(channel.session_uid, channel.runtime_data);
            channel.runtime_data = None;
        }
    }

    pub fn restore_to_object(&mut self, object: &mut Object, data_eval_code: &'static str) {
        let data_orig = object.runtime.data_orig;
        let data_eval = self.runtime.data_eval;
        let bounds = object.runtime.bounds_eval;
        let sculpt = object.runtime.sculpt_session;
        object.runtime = self.runtime.clone();
        object.runtime.data_orig = data_orig;
        object.runtime.bounds_eval = bounds;
        object.runtime.sculpt_session = sculpt;

        let geometry_recalc = object.recalc & ID_RECALC_GEOMETRY != 0;
        if matches!(object.object_type,
                    object_type::MESH | object_type::LATTICE
                    | object_type::CURVES_LEGACY | object_type::FONT)
            && data_eval.is_some()
        {
            if geometry_recalc {
                object.data = data_orig;
                object.derived_caches_freed += 1;
            } else {
                if object.data_code == data_eval_code {
                    object.data = data_eval;
                }
                // Edit-mesh pointer is refreshed from the original by
                // the caller through `mesh_edit_pointer`.
            }
        } else if matches!(object.object_type,
                           object_type::CURVES | object_type::POINTCLOUD
                           | object_type::VOLUME | object_type::GREASE_PENCIL)
        {
            if geometry_recalc {
                object.data = data_orig;
                object.derived_caches_freed += 1;
            } else {
                object.data = object.runtime.data_eval;
            }
        }

        if let Some(runtime) = self.light_linking_runtime {
            object.light_linking_runtime = Some(runtime);
        }
        object.base_flag = self.base_flag;
        object.base_local_view_bits = self.base_local_view_bits;
        self.restore_modifier_runtime_data(object);
        self.restore_pose_channel_runtime_data(object);
    }
    pub fn restore_modifier_runtime_data(&mut self, object: &mut Object) {
        for modifier in &mut object.modifiers {
            if let Some(backup) = self.modifier_runtime_data.remove(&modifier.persistent_uid) {
                modifier.runtime = backup.runtime;
            }
        }
        // Leftovers belong to removed modifiers: free them, and clear a
        // dangling subsurf pointer on the mesh.
        for (_, backup) in self.modifier_runtime_data.drain() {
            if let Some(runtime) = backup.runtime {
                self.freed_runtimes.push(runtime);
                if backup.modifier_type == MODIFIER_TYPE_SUBSURF
                    && object.object_type == object_type::MESH
                    && object.subsurf_runtime_data == Some(runtime)
                {
                    object.subsurf_runtime_data = None;
                }
            }
        }
    }
    pub fn restore_pose_channel_runtime_data(&mut self, object: &mut Object) {
        for channel in &mut object.pose_channels {
            if let Some(runtime) = self.pose_channel_runtime_data.remove(&channel.session_uid) {
                channel.runtime_data = runtime;
            }
        }
        for (_, runtime) in self.pose_channel_runtime_data.drain() {
            if let Some(runtime) = runtime {
                self.freed_runtimes.push(runtime);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_object() -> Object {
        Object {
            object_type: object_type::MESH,
            data: Some(102),
            data_code: "ID_ME",
            recalc: 0,
            base_flag: 3,
            base_local_view_bits: 1,
            runtime: ObjectRuntime {
                data_orig: Some(2),
                data_eval: Some(102),
                bounds_eval: Some(([0.0; 3], [1.0; 3])),
                sculpt_session: None,
                geometry_set_eval: Some(9),
            },
            light_linking_runtime: Some(LightLinkingRuntime::default()),
            modifiers: vec![ModifierData {
                persistent_uid: 5, modifier_type: 23, runtime: Some(50),
            }],
            pose_channels: vec![PoseChannel { session_uid: 6, runtime_data: Some(60) }],
            ..Object::default()
        }
    }
    #[test]
    fn init_clears_and_restore_puts_back() {
        let mut object = sample_object();
        let mut backup = ObjectRuntimeBackup::new();
        backup.init_from_object(&mut object);
        assert_eq!(object.data, Some(2));
        assert_eq!(object.modifiers[0].runtime, None);
        assert_eq!(object.pose_channels[0].runtime_data, None);
        assert!(object.runtime.bounds_eval.is_some());
        // Simulate fresh copy: runtime data_orig set by copy-on-eval.
        object.runtime.data_orig = Some(2);
        backup.restore_to_object(&mut object, "ID_ME");
        assert_eq!(object.data, Some(102));
        assert_eq!(object.modifiers[0].runtime, Some(50));
        assert_eq!(object.pose_channels[0].runtime_data, Some(60));
        assert_eq!(object.base_flag, 3);
    }
    #[test]
    fn geometry_recalc_invalidates_eval_data() {
        let mut object = sample_object();
        let mut backup = ObjectRuntimeBackup::new();
        backup.init_from_object(&mut object);
        object.runtime.data_orig = Some(2);
        object.recalc = ID_RECALC_GEOMETRY;
        backup.restore_to_object(&mut object, "ID_ME");
        assert_eq!(object.data, Some(2));
        assert_eq!(object.derived_caches_freed, 1);
    }
    #[test]
    fn removed_modifier_runtime_freed() {
        let mut object = sample_object();
        object.modifiers[0].modifier_type = MODIFIER_TYPE_SUBSURF;
        object.subsurf_runtime_data = Some(50);
        let mut backup = ObjectRuntimeBackup::new();
        backup.init_from_object(&mut object);
        object.modifiers.clear();
        object.runtime.data_orig = Some(2);
        backup.restore_to_object(&mut object, "ID_ME");
        assert_eq!(backup.freed_runtimes, vec![50]);
        assert_eq!(object.subsurf_runtime_data, None);
    }
}
