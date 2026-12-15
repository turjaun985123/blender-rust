//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_tag.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_tag.hh";
pub const ORIGINAL_LINES: usize = 35;
pub const STATUS: &str = "written";

/// ID recalc flags. Values verified against DNA_ID.h.
pub mod id_recalc {
    pub const TRANSFORM: u32 = 1 << 0;
    pub const GEOMETRY: u32 = 1 << 1;
    pub const ANIMATION: u32 = 1 << 2;
    pub const PSYS_REDO: u32 = 1 << 3;
    pub const PSYS_RESET: u32 = 1 << 4;
    pub const PSYS_CHILD: u32 = 1 << 5;
    pub const PSYS_PHYS: u32 = 1 << 6;
    pub const SHADING: u32 = 1 << 7;
    pub const SELECT: u32 = 1 << 9;
    pub const BASE_FLAGS: u32 = 1 << 10;
    pub const POINT_CACHE: u32 = 1 << 11;
    pub const EDITORS: u32 = 1 << 12;
    pub const SYNC_TO_EVAL: u32 = 1 << 13;
    pub const SEQUENCER_STRIPS: u32 = 1 << 14;
    pub const FRAME_CHANGE: u32 = 1 << 15;
    pub const AUDIO_FPS: u32 = 1 << 16;
    pub const AUDIO_VOLUME: u32 = 1 << 17;
    pub const AUDIO_MUTE: u32 = 1 << 18;
    pub const AUDIO_LISTENER: u32 = 1 << 19;
    pub const AUDIO: u32 = 1 << 20;
    pub const PARAMETERS: u32 = 1 << 21;
    pub const SOURCE: u32 = 1 << 23;
    pub const TAG_FOR_UNDO: u32 = 1 << 24;
    pub const NTREE_OUTPUT: u32 = 1 << 25;
    pub const HIERARCHY: u32 = 1 << 26;
    pub const COMPOSITOR: u32 = 1 << 27;
    pub const DYNAMIC_OVERRIDE: u32 = 1 << 28;
    pub const PROVISION_29: u32 = 1 << 29;
    pub const PROVISION_30: u32 = 1 << 30;
    pub const PROVISION_31: u32 = 1 << 31;
    pub const ANIMATION_NO_FLUSH: u32 = SYNC_TO_EVAL;
    pub const GEOMETRY_ALL_MODES: u32 = GEOMETRY | SYNC_TO_EVAL;
    pub const ALL: u32 = 0xffff_ffff;
    pub const PSYS_ALL: u32 = PSYS_REDO | PSYS_RESET | PSYS_CHILD | PSYS_PHYS;
}
pub mod update_source {
    pub const TIME: i32 = 1 << 0;
    pub const USER_EDIT: i32 = 1 << 1;
    pub const RELATIONS: i32 = 1 << 2;
    pub const VISIBILITY: i32 = 1 << 3;
    pub const SIDE_EFFECT_REQUEST: i32 = 1 << 4;
}
/// Node type indices (declaration order).
pub mod node_type {
    pub const UNDEFINED: i32 = 0;
    pub const ID_REF: i32 = 3;
    pub const PARAMETERS: i32 = 4;
    pub const ANIMATION: i32 = 5;
    pub const TRANSFORM: i32 = 6;
    pub const GEOMETRY: i32 = 7;
    pub const SEQUENCER: i32 = 8;
    pub const COMPOSITOR: i32 = 9;
    pub const LAYER_COLLECTIONS: i32 = 10;
    pub const COPY_ON_EVAL: i32 = 11;
    pub const OBJECT_FROM_LAYER: i32 = 12;
    pub const HIERARCHY: i32 = 13;
    pub const AUDIO: i32 = 14;
    pub const EVAL_POSE: i32 = 19;
    pub const BATCH_CACHE: i32 = 27;
    pub const PARTICLE_SYSTEM: i32 = 21;
    pub const PARTICLE_SETTINGS: i32 = 22;
    pub const SHADING: i32 = 23;
    pub const POINT_CACHE: i32 = 24;
    pub const NTREE_OUTPUT: i32 = 30;
}

pub type IdIndex = usize;

/// ID slice needed to decide which component a geometry tag hits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdInfo {
    pub index: IdIndex,
    /// Two-letter ID code, e.g. "ID_OB", "ID_ME", "ID_SCE".
    pub code: &'static str,
    /// Object type for objects (OB_*), else -1.
    pub object_type: i32,
    pub has_modifiers: bool,
}
impl IdInfo {
    pub fn new(index: IdIndex, code: &'static str) -> Self {
        Self { index, code, object_type: -1, has_modifiers: false }
    }
    pub fn object(index: IdIndex, object_type: i32, has_modifiers: bool) -> Self {
        Self { index, code: "ID_OB", object_type, has_modifiers }
    }
}

pub mod object_type {
    pub const EMPTY: i32 = 0;
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const SURF: i32 = 3;
    pub const FONT: i32 = 4;
    pub const MBALL: i32 = 5;
    pub const LATTICE: i32 = 22;
    pub const ARMATURE: i32 = 25;
    pub const CURVES: i32 = 27;
    pub const POINTCLOUD: i32 = 28;
    pub const VOLUME: i32 = 29;
    pub const GREASE_PENCIL: i32 = 30;
}

/// Component a geometry recalc tag maps to for this ID, or UNDEFINED.
pub fn geometry_tag_to_component(id: &IdInfo) -> i32 {
    match id.code {
        "ID_OB" => match id.object_type {
            object_type::EMPTY => {
                if id.has_modifiers { node_type::GEOMETRY } else { node_type::UNDEFINED }
            }
            object_type::MESH
            | object_type::CURVES_LEGACY
            | object_type::SURF
            | object_type::FONT
            | object_type::LATTICE
            | object_type::MBALL
            | object_type::CURVES
            | object_type::POINTCLOUD
            | object_type::VOLUME
            | object_type::GREASE_PENCIL => node_type::GEOMETRY,
            object_type::ARMATURE => node_type::EVAL_POSE,
            _ => node_type::UNDEFINED,
        },
        "ID_ME" | "ID_CU_LEGACY" | "ID_LT" | "ID_MB" | "ID_CV" | "ID_PT" | "ID_VO" | "ID_GR" | "ID_GD_LEGACY" | "ID_GP" => {
            node_type::GEOMETRY
        }
        "ID_PA" => node_type::UNDEFINED,
        "ID_LP" | "ID_PAL" | "ID_MSK" => node_type::PARAMETERS,
        _ => node_type::UNDEFINED,
    }
}

/// Tag request recorded for one graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagRequest {
    pub id: IdIndex,
    pub flags: u32,
    pub source: i32,
}

/// Minimal graph/registry surface the header declares.
#[derive(Debug, Default)]
pub struct TaggingGraph {
    pub is_active: bool,
    pub need_tag_on_visibility_update: bool,
    pub need_tag_on_visibility_time_update: bool,
    pub requests: Vec<TagRequest>,
    pub visible_tagged_ids: Vec<IdIndex>,
}
impl TaggingGraph {
    pub fn graph_id_tag_update(&mut self, id: IdIndex, flags: u32, source: i32) {
        self.requests.push(TagRequest { id, flags, source });
    }
    pub fn graph_tag_on_visible_update(&mut self, do_time: bool) {
        self.need_tag_on_visibility_update = true;
        self.need_tag_on_visibility_time_update |= do_time;
    }
    /// No-op unless a visibility update was requested.
    pub fn graph_tag_ids_for_visible_update(&mut self, visible_ids: &[IdIndex]) {
        if !self.need_tag_on_visibility_update {
            return;
        }
        self.visible_tagged_ids.extend_from_slice(visible_ids);
        self.need_tag_on_visibility_update = false;
        self.need_tag_on_visibility_time_update = false;
    }
}

/// Tag an ID in every registered graph (plus the no-graph pass upstream
/// performs first for editor/undo bookkeeping, returned as a request).
pub fn id_tag_update(
    graphs: &mut [TaggingGraph],
    id: IdIndex,
    flags: u32,
    source: i32,
) -> TagRequest {
    for graph in graphs.iter_mut() {
        graph.graph_id_tag_update(id, flags, source);
    }
    TagRequest { id, flags, source }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_component_mapping() {
        assert_eq!(geometry_tag_to_component(&IdInfo::object(1, object_type::MESH, false)),
                   node_type::GEOMETRY);
        assert_eq!(geometry_tag_to_component(&IdInfo::object(1, object_type::EMPTY, false)),
                   node_type::UNDEFINED);
        assert_eq!(geometry_tag_to_component(&IdInfo::object(1, object_type::EMPTY, true)),
                   node_type::GEOMETRY);
        assert_eq!(geometry_tag_to_component(&IdInfo::object(1, object_type::ARMATURE, false)),
                   node_type::EVAL_POSE);
        assert_eq!(geometry_tag_to_component(&IdInfo::new(2, "ID_PA")), node_type::UNDEFINED);
        assert_eq!(geometry_tag_to_component(&IdInfo::new(2, "ID_MSK")), node_type::PARAMETERS);
    }
    #[test]
    fn visibility_tagging_gated() {
        let mut graph = TaggingGraph::default();
        graph.graph_tag_ids_for_visible_update(&[1, 2]);
        assert!(graph.visible_tagged_ids.is_empty());
        graph.graph_tag_on_visible_update(true);
        graph.graph_tag_ids_for_visible_update(&[1, 2]);
        assert_eq!(graph.visible_tagged_ids, vec![1, 2]);
        assert!(!graph.need_tag_on_visibility_update);
    }
}
