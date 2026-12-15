//! Base builder implementation: visibility/animation queries,
//! B-Bone detection, scene-camera RNA path handling, and the
//! build finalizer that re-tags IDs whose state changed.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder.cc";
pub const ORIGINAL_LINES: usize = 261;
pub const STATUS: &str = "written-partial: RNA property resolution, pose-channel lookup, copy-on-eval expansion check and collection cache freeing modelled as local records/callbacks; decision logic implemented in full";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum EvaluationMode {
    #[default]
    Viewport = 0,
    Render = 1,
}

pub const BASE_ENABLED_VIEWPORT: i32 = 1 << 6;
pub const BASE_ENABLED_RENDER: i32 = 1 << 7;
pub const OB_ARMATURE: i16 = 25;

// ID recalc flags (DNA_ID.h).
pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
pub const ID_RECALC_SEQUENCER_STRIPS: u32 = 1 << 14;
pub const ID_RECALC_AUDIO: u32 = 1 << 20;
pub const ID_RECALC_NTREE_OUTPUT: u32 = 1 << 25;
pub const ID_RECALC_COMPOSITOR: u32 = 1 << 27;
pub const ID_RECALC_DYNAMIC_OVERRIDE: u32 = 1 << 28;

// ID types as two-char codes packed like upstream (ID_OB etc. are
// compared by identity here, values are the DNA type codes).
pub const ID_OB: i16 = (b'B' as i16) << 8 | b'O' as i16;
pub const ID_GR: i16 = (b'R' as i16) << 8 | b'G' as i16;
pub const ID_NT: i16 = (b'T' as i16) << 8 | b'N' as i16;
pub const ID_SCE: i16 = (b'C' as i16) << 8 | b'S' as i16;

#[derive(Clone, Debug, Default)]
pub struct Base {
    pub object: u64,
    pub object_data: usize,
    pub flag: i32,
    pub base_orig_object: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ObjectInfo {
    pub id: u64,
    pub data: usize,
    pub object_type: i16,
    pub armature_id: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ModifierInfo {
    pub data: usize,
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannelInfo {
    pub name: String,
    pub bone: Option<BoneInfo>,
}
#[derive(Clone, Debug, Default)]
pub struct BoneInfo {
    pub data: usize,
    pub segments: i32,
}

pub trait AnimatedPropertyCache {
    fn is_property_animated(&mut self, owner_id: u64, data: usize, property: &str) -> bool;
}
#[derive(Clone, Debug, Default)]
pub struct SimpleCache {
    pub animated: HashSet<(u64, usize, String)>,
}
impl AnimatedPropertyCache for SimpleCache {
    fn is_property_animated(&mut self, owner_id: u64, data: usize, property: &str) -> bool {
        self.animated.contains(&(owner_id, data, property.to_string()))
    }
}

#[derive(Clone, Debug, Default)]
pub struct GraphState {
    pub mode: EvaluationMode,
    pub use_visibility_optimization: bool,
    pub is_active: bool,
    pub id_nodes: HashMap<u64, bool>,
}

pub fn check_id_in_depsgraph(graph: &GraphState, id_orig: u64) -> bool {
    graph.id_nodes.contains_key(&id_orig)
}
pub fn check_base_in_depsgraph(graph: &GraphState, base: &Base) -> bool {
    graph.id_nodes.get(&base.base_orig_object).copied().unwrap_or(false)
}

pub struct DepsgraphBuilder<C: AnimatedPropertyCache> {
    pub main_id: u64,
    pub graph: GraphState,
    pub cache: C,
}

impl<C: AnimatedPropertyCache> DepsgraphBuilder<C> {
    pub fn new(main_id: u64, graph: GraphState, cache: C) -> Self {
        Self { main_id, graph, cache }
    }

    pub fn need_pull_base_into_graph(&mut self, base: &Base) -> bool {
        let base_flag = match self.graph.mode {
            EvaluationMode::Viewport => BASE_ENABLED_VIEWPORT,
            EvaluationMode::Render => BASE_ENABLED_RENDER,
        };
        if !self.graph.use_visibility_optimization || base.flag & base_flag != 0 {
            return true;
        }
        // Topology cannot change dynamically, so objects whose
        // visibility is animated must be pulled in regardless.
        let object = ObjectInfo { id: base.object, data: base.object_data, ..Default::default() };
        self.is_object_visibility_animated(&object)
    }

    pub fn is_object_visibility_animated(&mut self, object: &ObjectInfo) -> bool {
        let property = match self.graph.mode {
            EvaluationMode::Viewport => "hide_viewport",
            EvaluationMode::Render => "hide_render",
        };
        self.cache.is_property_animated(object.id, object.data, property)
    }

    pub fn is_modifier_visibility_animated(
        &mut self,
        object: &ObjectInfo,
        modifier: &ModifierInfo,
    ) -> bool {
        let property = match self.graph.mode {
            EvaluationMode::Viewport => "show_viewport",
            EvaluationMode::Render => "show_render",
        };
        self.cache.is_property_animated(object.id, modifier.data, property)
    }

    pub fn check_pchan_has_bbone(
        &mut self,
        object: &ObjectInfo,
        pchan: Option<&PoseChannelInfo>,
    ) -> bool {
        debug_assert_eq!(object.object_type, OB_ARMATURE);
        let Some(pchan) = pchan else { return false };
        let Some(bone) = &pchan.bone else { return false };
        if bone.segments > 1 {
            return true;
        }
        // Drivers may live on either the object or the armature.
        self.cache.is_property_animated(object.id, bone.data, "bbone_segments")
            || self.cache.is_property_animated(object.armature_id, bone.data, "bbone_segments")
    }

    pub fn check_pchan_has_bbone_segments(
        &mut self,
        object: &ObjectInfo,
        pchan: Option<&PoseChannelInfo>,
    ) -> bool {
        self.check_pchan_has_bbone(object, pchan)
    }

    pub fn check_pchan_has_bbone_segments_by_name(
        &mut self,
        object: &ObjectInfo,
        channels: &[PoseChannelInfo],
        bone_name: &str,
    ) -> bool {
        let pchan = channels.iter().find(|c| c.name == bone_name);
        self.check_pchan_has_bbone_segments(object, pchan)
    }
}

/// If the target is the scene and the path goes through
/// `scene.camera`, return the part relative to the camera.
pub fn get_rna_path_relative_to_scene_camera<'a>(
    scene_data: usize,
    target_data: usize,
    target_is_scene_type: bool,
    rna_path: Option<&'a str>,
) -> Option<&'a str> {
    let rna_path = rna_path?;
    if target_data != scene_data || !target_is_scene_type || !rna_path.starts_with("camera") {
        return None;
    }
    match rna_path.as_bytes().get(6) {
        Some(b'.') => Some(&rna_path[7..]),
        Some(b'[') => Some(&rna_path[6..]),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}

#[derive(Clone, Debug)]
pub struct FinalizeIdNode {
    pub id_orig: u64,
    pub id_type: i16,
    pub eval_flags: u32,
    pub previous_eval_flags: u32,
    pub customdata_masks: CustomDataMeshMasks,
    pub previous_customdata_masks: CustomDataMeshMasks,
    pub is_expanded: bool,
    pub orig_recalc: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FinalizeResult {
    /// (id, recalc flags) to tag, in node order.
    pub tags: Vec<(u64, u32)>,
    /// Collections whose object cache must be freed.
    pub collections_to_free_cache: Vec<u64>,
}

/// Re-tag IDs whose eval flags/masks changed or which are newly
/// added, restoring original recalc flags for active graphs (and
/// for first evaluation in inactive ones).
pub fn graph_build_finalize(is_active: bool, nodes: &[FinalizeIdNode]) -> FinalizeResult {
    let mut result = FinalizeResult::default();
    for node in nodes {
        let mut flag = 0u32;
        if node.eval_flags != node.previous_eval_flags {
            flag |= ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY;
        }
        if node.customdata_masks != node.previous_customdata_masks {
            flag |= ID_RECALC_GEOMETRY;
        }
        if !node.is_expanded {
            flag |= ID_RECALC_SYNC_TO_EVAL | ID_RECALC_DYNAMIC_OVERRIDE;
            if node.id_type == ID_OB {
                flag |= ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY;
            }
            if node.id_type == ID_NT {
                flag |= ID_RECALC_NTREE_OUTPUT;
            }
            if node.id_type == ID_SCE {
                flag |= ID_RECALC_COMPOSITOR;
            }
        } else if node.id_type == ID_GR {
            result.collections_to_free_cache.push(node.id_orig);
        } else if node.id_type == ID_SCE {
            flag |= ID_RECALC_AUDIO | ID_RECALC_SEQUENCER_STRIPS;
        }
        if is_active || !node.is_expanded {
            flag |= node.orig_recalc;
        }
        if flag != 0 {
            result.tags.push((node.id_orig, flag));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builder(mode: EvaluationMode, optimize: bool) -> DepsgraphBuilder<SimpleCache> {
        DepsgraphBuilder::new(
            1,
            GraphState { mode, use_visibility_optimization: optimize, ..Default::default() },
            SimpleCache::default(),
        )
    }

    #[test]
    fn pull_base_rules() {
        let mut b = builder(EvaluationMode::Viewport, true);
        let enabled = Base { object: 10, flag: BASE_ENABLED_VIEWPORT, ..Default::default() };
        assert!(b.need_pull_base_into_graph(&enabled));
        let disabled = Base { object: 10, object_data: 16, flag: 0, ..Default::default() };
        assert!(!b.need_pull_base_into_graph(&disabled));
        b.cache.animated.insert((10, 16, "hide_viewport".into()));
        assert!(b.need_pull_base_into_graph(&disabled));
        let mut no_opt = builder(EvaluationMode::Render, false);
        assert!(no_opt.need_pull_base_into_graph(&disabled));
    }

    #[test]
    fn modifier_and_bbone_animation() {
        let mut b = builder(EvaluationMode::Render, true);
        let object = ObjectInfo {
            id: 10,
            data: 16,
            object_type: OB_ARMATURE,
            armature_id: 11,
        };
        let modifier = ModifierInfo { data: 32 };
        assert!(!b.is_modifier_visibility_animated(&object, &modifier));
        b.cache.animated.insert((10, 32, "show_render".into()));
        assert!(b.is_modifier_visibility_animated(&object, &modifier));

        let segmented = PoseChannelInfo {
            name: "spine".into(),
            bone: Some(BoneInfo { data: 48, segments: 3 }),
        };
        assert!(b.check_pchan_has_bbone(&object, Some(&segmented)));
        let plain = PoseChannelInfo {
            name: "arm".into(),
            bone: Some(BoneInfo { data: 64, segments: 1 }),
        };
        assert!(!b.check_pchan_has_bbone(&object, Some(&plain)));
        b.cache.animated.insert((11, 64, "bbone_segments".into()));
        assert!(b.check_pchan_has_bbone_segments_by_name(&object, &[plain], "arm"));
        assert!(!b.check_pchan_has_bbone(&object, None));
    }

    #[test]
    fn scene_camera_path() {
        assert_eq!(
            get_rna_path_relative_to_scene_camera(16, 16, true, Some("camera.location")),
            Some("location")
        );
        assert_eq!(
            get_rna_path_relative_to_scene_camera(16, 16, true, Some("camera[\"x\"]")),
            Some("[\"x\"]")
        );
        assert_eq!(
            get_rna_path_relative_to_scene_camera(16, 16, true, Some("cameras")),
            None
        );
        assert_eq!(
            get_rna_path_relative_to_scene_camera(16, 32, true, Some("camera.location")),
            None
        );
        assert_eq!(get_rna_path_relative_to_scene_camera(16, 16, true, None), None);
    }

    #[test]
    fn finalize_tagging() {
        let new_object = FinalizeIdNode {
            id_orig: 1,
            id_type: ID_OB,
            eval_flags: 0,
            previous_eval_flags: 0,
            customdata_masks: CustomDataMeshMasks::default(),
            previous_customdata_masks: CustomDataMeshMasks::default(),
            is_expanded: false,
            orig_recalc: 0,
        };
        let expanded_scene = FinalizeIdNode {
            id_orig: 2,
            id_type: ID_SCE,
            is_expanded: true,
            orig_recalc: ID_RECALC_GEOMETRY,
            ..new_object.clone()
        };
        let expanded_collection = FinalizeIdNode {
            id_orig: 3,
            id_type: ID_GR,
            is_expanded: true,
            orig_recalc: 0,
            ..new_object.clone()
        };
        // Inactive graph: expanded scene does not inherit orig recalc.
        let result = graph_build_finalize(
            false,
            &[new_object, expanded_scene, expanded_collection],
        );
        assert_eq!(result.collections_to_free_cache, vec![3]);
        let scene_flags = result.tags.iter().find(|(id, _)| *id == 2).unwrap().1;
        assert_ne!(scene_flags & ID_RECALC_AUDIO, 0);
        assert_eq!(scene_flags & ID_RECALC_GEOMETRY, 0);
        let object_flags = result.tags.iter().find(|(id, _)| *id == 1).unwrap().1;
        assert_ne!(object_flags & ID_RECALC_SYNC_TO_EVAL, 0);
        assert_ne!(object_flags & ID_RECALC_TRANSFORM, 0);
    }
}
