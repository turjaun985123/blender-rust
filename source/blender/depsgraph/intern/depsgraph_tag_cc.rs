//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_tag.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_tag.cc";
pub const ORIGINAL_LINES: usize = 1022;
pub const STATUS: &str = "written-partial: editor/lib-override callbacks recorded as effects; ID-type index table local; debug printing omitted";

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

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

pub type IdIndex = usize;

/// Opcode indices needed here (declaration order).
pub mod opcode {
    pub const OPERATION: i32 = 0;
    pub const VISIBILITY: i32 = 5;
    pub const HIERARCHY: i32 = 6;
    pub const OBJECT_FROM_LAYER_ENTRY: i32 = 16;
    pub const OBJECT_BASE_FLAGS: i32 = 17;
    pub const PARTICLE_SETTINGS_RESET: i32 = 57;
    pub const VIEW_LAYER_EVAL: i32 = 60;
    pub const COPY_ON_EVAL: i32 = 61;
    pub const GEOMETRY_SELECT_UPDATE: i32 = 70;
    pub const NTREE_OUTPUT: i32 = 68;
    pub const COMPOSITOR_EVAL: i32 = 78;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdInfo {
    pub index: IdIndex,
    pub code: &'static str,
    pub object_type: i32,
    pub has_modifiers: bool,
    /// Object data ID (legacy geometry compat).
    pub data_id: Option<IdIndex>,
    /// Shape-key ID (legacy geometry compat).
    pub key_id: Option<IdIndex>,
    /// Embedded node tree ID, if any.
    pub nested_ntree: Option<IdIndex>,
    pub has_animdata: bool,
    pub uses_copy_on_eval: bool,
    pub recalc: u32,
    pub recalc_after_undo_push: u32,
    pub image_update_count: u64,
}
impl IdInfo {
    pub fn new(index: IdIndex, code: &'static str) -> Self {
        Self {
            index,
            code,
            object_type: -1,
            has_modifiers: false,
            data_id: None,
            key_id: None,
            nested_ntree: None,
            has_animdata: false,
            uses_copy_on_eval: true,
            recalc: 0,
            recalc_after_undo_push: 0,
            image_update_count: 0,
        }
    }
}

pub fn geometry_tag_to_component(id: &IdInfo) -> i32 {
    match id.code {
        "ID_OB" => match id.object_type {
            object_type::EMPTY => {
                if id.has_modifiers { node_type::GEOMETRY } else { node_type::UNDEFINED }
            }
            object_type::MESH | object_type::CURVES_LEGACY | object_type::SURF
            | object_type::FONT | object_type::LATTICE | object_type::MBALL
            | object_type::CURVES | object_type::POINTCLOUD | object_type::VOLUME
            | object_type::GREASE_PENCIL => node_type::GEOMETRY,
            object_type::ARMATURE => node_type::EVAL_POSE,
            _ => node_type::UNDEFINED,
        },
        "ID_ME" | "ID_CU_LEGACY" | "ID_LT" | "ID_MB" | "ID_CV" | "ID_PT" | "ID_VO"
        | "ID_GR" | "ID_GD_LEGACY" | "ID_GP" => node_type::GEOMETRY,
        "ID_PA" => node_type::UNDEFINED,
        "ID_LP" | "ID_PAL" | "ID_MSK" => node_type::PARAMETERS,
        _ => node_type::UNDEFINED,
    }
}
pub fn is_selectable_data_id_type(code: &str) -> bool {
    matches!(code, "ID_ME" | "ID_CU_LEGACY" | "ID_MB" | "ID_LT" | "ID_GD_LEGACY"
                   | "ID_CV" | "ID_PT" | "ID_VO")
}
fn select_tag_to_component_opcode(id: &IdInfo) -> (i32, i32) {
    if id.code == "ID_SCE" {
        (node_type::LAYER_COLLECTIONS, opcode::VIEW_LAYER_EVAL)
    } else if id.code == "ID_OB" {
        (node_type::OBJECT_FROM_LAYER, opcode::OBJECT_FROM_LAYER_ENTRY)
    } else if is_selectable_data_id_type(id.code) {
        (node_type::BATCH_CACHE, opcode::GEOMETRY_SELECT_UPDATE)
    } else {
        (node_type::COPY_ON_EVAL, opcode::COPY_ON_EVAL)
    }
}
fn base_flags_tag_to_component_opcode(id: &IdInfo) -> (i32, i32) {
    if id.code == "ID_SCE" {
        (node_type::LAYER_COLLECTIONS, opcode::VIEW_LAYER_EVAL)
    } else if id.code == "ID_OB" {
        (node_type::OBJECT_FROM_LAYER, opcode::OBJECT_BASE_FLAGS)
    } else {
        (node_type::UNDEFINED, opcode::OPERATION)
    }
}
pub fn psys_tag_to_operation_code(tag: u32) -> i32 {
    if tag == id_recalc::PSYS_RESET {
        opcode::PARTICLE_SETTINGS_RESET
    } else {
        opcode::OPERATION
    }
}

/// Map one recalc flag to (component node type, operation code).
pub fn tag_to_component_opcode(id: &IdInfo, tag: u32) -> (i32, i32) {
    if tag == 0 {
        return (node_type::ID_REF, opcode::OPERATION);
    }
    match tag {
        id_recalc::TRANSFORM => (node_type::TRANSFORM, opcode::OPERATION),
        id_recalc::GEOMETRY => (geometry_tag_to_component(id), opcode::OPERATION),
        id_recalc::ANIMATION => (node_type::ANIMATION, opcode::OPERATION),
        id_recalc::DYNAMIC_OVERRIDE => (node_type::PARAMETERS, opcode::OPERATION),
        id_recalc::PSYS_REDO | id_recalc::PSYS_RESET | id_recalc::PSYS_CHILD
        | id_recalc::PSYS_PHYS => {
            if id.code == "ID_PA" {
                (node_type::PARTICLE_SETTINGS, psys_tag_to_operation_code(tag))
            } else {
                (node_type::PARTICLE_SYSTEM, opcode::OPERATION)
            }
        }
        id_recalc::SYNC_TO_EVAL => (node_type::COPY_ON_EVAL, opcode::OPERATION),
        id_recalc::SHADING => (node_type::SHADING, opcode::OPERATION),
        id_recalc::SELECT => select_tag_to_component_opcode(id),
        id_recalc::BASE_FLAGS => base_flags_tag_to_component_opcode(id),
        id_recalc::POINT_CACHE => (node_type::POINT_CACHE, opcode::OPERATION),
        id_recalc::SEQUENCER_STRIPS => (node_type::SEQUENCER, opcode::OPERATION),
        id_recalc::FRAME_CHANGE | id_recalc::AUDIO_FPS | id_recalc::AUDIO_VOLUME
        | id_recalc::AUDIO_MUTE | id_recalc::AUDIO_LISTENER | id_recalc::AUDIO => {
            (node_type::AUDIO, opcode::OPERATION)
        }
        id_recalc::PARAMETERS | id_recalc::SOURCE => {
            (node_type::PARAMETERS, opcode::OPERATION)
        }
        id_recalc::NTREE_OUTPUT => (node_type::NTREE_OUTPUT, opcode::NTREE_OUTPUT),
        id_recalc::HIERARCHY => (node_type::HIERARCHY, opcode::HIERARCHY),
        id_recalc::COMPOSITOR => (node_type::COMPOSITOR, opcode::COMPOSITOR_EVAL),
        // Editors handled separately; undo/provision bits ignored.
        _ => (node_type::UNDEFINED, opcode::OPERATION),
    }
}

pub fn update_tag_as_string(flag: u32) -> Option<&'static str> {
    Some(match flag {
        id_recalc::TRANSFORM => "TRANSFORM",
        id_recalc::GEOMETRY => "GEOMETRY",
        id_recalc::ANIMATION => "ANIMATION",
        id_recalc::DYNAMIC_OVERRIDE => "DYNAMIC_OVERRIDE",
        id_recalc::PSYS_REDO => "PSYS_REDO",
        id_recalc::PSYS_RESET => "PSYS_RESET",
        id_recalc::PSYS_CHILD => "PSYS_CHILD",
        id_recalc::PSYS_PHYS => "PSYS_PHYS",
        id_recalc::SYNC_TO_EVAL => "COPY_ON_EVAL",
        id_recalc::SHADING => "SHADING",
        id_recalc::SELECT => "SELECT",
        id_recalc::BASE_FLAGS => "BASE_FLAGS",
        id_recalc::POINT_CACHE => "POINT_CACHE",
        id_recalc::EDITORS => "EDITORS",
        id_recalc::SEQUENCER_STRIPS => "SEQUENCER_STRIPS",
        id_recalc::FRAME_CHANGE => "FRAME_CHANGE",
        id_recalc::AUDIO_FPS => "AUDIO_FPS",
        id_recalc::AUDIO_VOLUME => "AUDIO_VOLUME",
        id_recalc::AUDIO_MUTE => "AUDIO_MUTE",
        id_recalc::AUDIO_LISTENER => "AUDIO_LISTENER",
        id_recalc::AUDIO => "AUDIO",
        id_recalc::PARAMETERS => "PARAMETERS",
        id_recalc::SOURCE => "SOURCE",
        id_recalc::TAG_FOR_UNDO => "TAG_FOR_UNDO",
        id_recalc::NTREE_OUTPUT => "ID_RECALC_NTREE_OUTPUT",
        id_recalc::HIERARCHY => "ID_RECALC_HIERARCHY",
        id_recalc::COMPOSITOR => "ID_RECALC_COMPOSITOR",
        _ => return None,
    })
}
pub fn stringify_update_bitfield(flags: u32) -> String {
    if flags == 0 {
        return "LEGACY_0".to_string();
    }
    let mut parts = Vec::new();
    let mut remaining = flags;
    while remaining != 0 {
        let bit = remaining.trailing_zeros();
        remaining &= remaining - 1;
        if let Some(name) = update_tag_as_string(1u32 << bit) {
            parts.push(name);
        }
    }
    parts.join(" | ")
}
pub fn update_source_as_string(source: i32) -> &'static str {
    match source {
        update_source::TIME => "TIME",
        update_source::USER_EDIT => "USER_EDIT",
        update_source::RELATIONS => "RELATIONS",
        update_source::VISIBILITY => "VISIBILITY",
        update_source::SIDE_EFFECT_REQUEST => "SIDE_EFFECT_REQUEST",
        _ => "UNKNOWN",
    }
}

/// Flags a legacy zero tag expands to: everything except particle,
/// animation, dynamic-override, frame-change, source, editors and the
/// provision bits.
pub fn recalc_flags_for_legacy_zero() -> u32 {
    let provision = id_recalc::PROVISION_29 | id_recalc::PROVISION_30 | id_recalc::PROVISION_31;
    id_recalc::ALL & !(id_recalc::PSYS_ALL | id_recalc::ANIMATION
        | id_recalc::DYNAMIC_OVERRIDE | id_recalc::FRAME_CHANGE | id_recalc::SOURCE
        | id_recalc::EDITORS | provision)
}
pub fn recalc_flags_effective(graph_active: Option<bool>, flags: u32) -> u32 {
    if graph_active == Some(false) {
        return 0;
    }
    if flags == 0 {
        recalc_flags_for_legacy_zero()
    } else {
        flags
    }
}

/// Recalc tag a component kind contributes to the evaluated ID.
pub fn component_id_recalc_tag(component_type: i32) -> u32 {
    match component_type {
        node_type::ANIMATION => id_recalc::ANIMATION,
        node_type::BATCH_CACHE | node_type::SHADING => id_recalc::SHADING,
        node_type::GEOMETRY | node_type::EVAL_POSE | node_type::PARTICLE_SYSTEM => {
            id_recalc::GEOMETRY
        }
        node_type::COPY_ON_EVAL => id_recalc::SYNC_TO_EVAL,
        node_type::PARAMETERS => id_recalc::PARAMETERS,
        node_type::COMPOSITOR => id_recalc::COMPOSITOR,
        node_type::TRANSFORM => id_recalc::TRANSFORM,
        node_type::NTREE_OUTPUT => id_recalc::NTREE_OUTPUT,
        _ => 0,
    }
}
/// Whether tagging a component must tag copy-on-eval first.
pub fn component_need_tag_cow(component_type: i32, tag: u32, params_without_cow: bool) -> bool {
    match component_type {
        // No-COW-tag component kinds.
        node_type::BATCH_CACHE | node_type::SHADING | node_type::OBJECT_FROM_LAYER
        | node_type::HIERARCHY => false,
        node_type::PARAMETERS => !params_without_cow,
        node_type::AUDIO => tag != id_recalc::FRAME_CHANGE,
        _ => true,
    }
}

#[derive(Debug, Clone, Default)]
pub struct IdNodeState {
    pub components: HashSet<i32>,
    pub cow_recalc: u32,
    pub cow_recalc_backup: u32,
    pub cow_expanded: bool,
    pub visible_components_mask: u64,
    pub previously_visible_components_mask: u64,
    pub is_user_modified: bool,
    pub is_cow_explicitly_tagged: bool,
    pub component_user_modified: HashSet<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaggedComponent {
    pub id: IdIndex,
    pub component_type: i32,
    pub opcode: i32,
    pub source: i32,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub is_active: bool,
    pub is_evaluating: bool,
    pub use_editors_update: bool,
    pub need_tag_on_visibility_update: bool,
    pub need_tag_on_visibility_time_update: bool,
    pub id_nodes: HashMap<IdIndex, IdNodeState>,
    pub id_type_updated: HashSet<&'static str>,
    pub id_type_updated_backup: HashSet<&'static str>,
    pub tagged: Vec<TaggedComponent>,
    pub editors_id_updates: Vec<IdIndex>,
    pub editors_scene_updates: Vec<bool>,
    pub time_source_tagged: bool,
    pub lib_override_tagged: Vec<IdIndex>,
}
impl Graph {
    pub fn new() -> Self {
        Self { is_active: true, ..Self::default() }
    }
    fn tag_component(
        &mut self,
        id: IdIndex,
        component_type: i32,
        op: i32,
        source: i32,
        params_without_cow: bool,
    ) {
        let exists = self.id_nodes.get(&id)
            .map(|n| n.components.contains(&component_type))
            .unwrap_or(false);
        if !exists {
            if component_type == node_type::ANIMATION {
                if let Some(node) = self.id_nodes.get_mut(&id) {
                    node.is_cow_explicitly_tagged = true;
                }
                self.tag_copy_on_write(id, source);
            }
            return;
        }
        self.tagged.push(TaggedComponent { id, component_type, opcode: op, source });
        let cow_recalc = self.id_nodes.get(&id).map(|n| n.cow_recalc).unwrap_or(0);
        if component_need_tag_cow(component_type, cow_recalc, params_without_cow) {
            self.tag_copy_on_write(id, source);
        }
        if component_type == node_type::COPY_ON_EVAL {
            if let Some(node) = self.id_nodes.get_mut(&id) {
                node.is_cow_explicitly_tagged = true;
            }
        }
    }
    fn tag_copy_on_write(&mut self, id: IdIndex, source: i32) {
        let exists = self.id_nodes.get(&id)
            .map(|n| n.components.contains(&node_type::COPY_ON_EVAL))
            .unwrap_or(false);
        if exists {
            self.tagged.push(TaggedComponent {
                id,
                component_type: node_type::COPY_ON_EVAL,
                opcode: opcode::OPERATION,
                source,
            });
        }
    }
    fn legacy_compat(&mut self, ids: &HashMap<IdIndex, IdInfo>, id: IdIndex, tag: u32, source: i32) {
        if tag != id_recalc::GEOMETRY && tag != 0 {
            return;
        }
        let Some(info) = ids.get(&id) else { return };
        let target = match info.code {
            "ID_OB" => info.data_id,
            "ID_ME" | "ID_LT" | "ID_CU_LEGACY" => info.key_id,
            _ => None,
        };
        if let Some(target) = target {
            let mut ids = ids.clone();
            self.graph_id_tag_update(&mut ids, target, 0, source, 1);
        }
    }
    fn tag_single_flag(
        &mut self,
        ids: &HashMap<IdIndex, IdInfo>,
        id: IdIndex,
        tag: u32,
        source: i32,
    ) {
        if tag == id_recalc::EDITORS {
            if self.is_active {
                self.editors_id_updates.push(id);
            }
            return;
        }
        let Some(info) = ids.get(&id) else { return };
        let (component_type, op) = tag_to_component_opcode(info, tag);
        if component_type == node_type::UNDEFINED || !self.id_nodes.contains_key(&id) {
            return;
        }
        if let Some(node) = self.id_nodes.get_mut(&id) {
            node.cow_recalc |= component_id_recalc_tag(component_type);
        }
        let op_source = if tag == id_recalc::FRAME_CHANGE {
            update_source::TIME
        } else {
            source
        };
        if component_type == node_type::ID_REF {
            // Whole-ID tag: every component except animation (relations
            // source handled by caller semantics; here tag all present).
            let components: Vec<i32> = self.id_nodes[&id].components.iter().copied().collect();
            for comp in components {
                self.tagged.push(TaggedComponent {
                    id, component_type: comp, opcode: opcode::OPERATION, source: op_source,
                });
            }
        } else {
            let params_without_cow = info.code == "ID_ME";
            self.tag_component(id, component_type, op, op_source, params_without_cow);
        }
        self.legacy_compat(ids, id, tag, source);
    }
    fn tag_zero(&mut self, ids: &HashMap<IdIndex, IdInfo>, id: IdIndex, source: i32) {
        if !self.id_nodes.contains_key(&id) {
            return;
        }
        if let Some(node) = self.id_nodes.get_mut(&id) {
            node.cow_recalc |= recalc_flags_for_legacy_zero();
        }
        let components: Vec<i32> = self.id_nodes[&id].components.iter().copied().collect();
        for comp in components {
            if comp == node_type::ANIMATION {
                continue;
            }
            if comp == node_type::COPY_ON_EVAL {
                if let Some(node) = self.id_nodes.get_mut(&id) {
                    node.is_cow_explicitly_tagged = true;
                }
            }
            self.tagged.push(TaggedComponent {
                id, component_type: comp, opcode: opcode::OPERATION, source,
            });
        }
        self.legacy_compat(ids, id, 0, source);
    }
    fn tag_parameters_if_needed(
        &mut self,
        ids: &HashMap<IdIndex, IdInfo>,
        id: IdIndex,
        flags: u32,
        source: i32,
    ) {
        if flags == 0 || flags & id_recalc::PARAMETERS != 0 {
            return;
        }
        let clean = flags & !(id_recalc::SYNC_TO_EVAL | id_recalc::SELECT
            | id_recalc::BASE_FLAGS | id_recalc::SHADING | id_recalc::FRAME_CHANGE);
        if clean == 0 {
            return;
        }
        self.tag_single_flag(ids, id, id_recalc::PARAMETERS, source);
    }

    /// Tag one ID in this graph. `depth` guards nested-tree recursion.
    pub fn graph_id_tag_update(
        &mut self,
        ids: &mut HashMap<IdIndex, IdInfo>,
        id: IdIndex,
        flags: u32,
        source: i32,
        depth: usize,
    ) {
        if self.is_evaluating || depth > 8 {
            return;
        }
        set_id_update_count(ids, id);
        if let Some(info) = ids.get(&id) {
            self.graph_id_type_tag(info.code);
        }
        if flags == 0 {
            self.tag_zero(ids, id, source);
        }
        if let Some(node) = self.id_nodes.get_mut(&id) {
            node.cow_recalc |= flags;
        }
        if source == update_source::USER_EDIT {
            let effective = recalc_flags_effective(Some(self.is_active), flags);
            if let Some(info) = ids.get_mut(&id) {
                info.recalc |= effective;
            }
        }
        let mut remaining = flags;
        while remaining != 0 {
            let bit = remaining.trailing_zeros();
            remaining &= remaining - 1;
            self.tag_single_flag(ids, id, 1u32 << bit, source);
        }
        // Nested node tree gets the same flags.
        if let Some(ntree) = ids.get(&id).and_then(|i| i.nested_ntree) {
            self.graph_id_tag_update(ids, ntree, flags, source, depth + 1);
        }
        if source == update_source::USER_EDIT && flags != id_recalc::SHADING {
            self.tag_single_flag(ids, id, id_recalc::POINT_CACHE, source);
        }
        self.tag_parameters_if_needed(ids, id, flags, source);
    }

    pub fn graph_id_type_tag(&mut self, code: &'static str) {
        if code == "ID_NT" {
            for parent in ["ID_MA", "ID_TE", "ID_LA", "ID_WO", "ID_SCE"] {
                self.graph_id_type_tag(parent);
            }
        }
        self.id_type_updated.insert(code);
    }
    pub fn graph_tag_on_visible_update(&mut self, do_time: bool) {
        self.need_tag_on_visibility_update = true;
        self.need_tag_on_visibility_time_update |= do_time;
    }
    pub fn graph_tag_ids_for_visible_update(&mut self, ids: &mut HashMap<IdIndex, IdInfo>) {
        if !self.need_tag_on_visibility_update {
            return;
        }
        let do_time = self.need_tag_on_visibility_time_update;
        let node_ids: Vec<IdIndex> = self.id_nodes.keys().copied().collect();
        for id in node_ids {
            let (visible_mask, prev_mask, expanded) = {
                let node = &self.id_nodes[&id];
                (node.visible_components_mask,
                 node.previously_visible_components_mask,
                 node.cow_expanded)
            };
            if visible_mask == 0 {
                continue;
            }
            let Some(info) = ids.get(&id).cloned() else { continue };
            let mut flags = 0u32;
            if !expanded {
                flags |= id_recalc::SYNC_TO_EVAL;
                if do_time && info.has_animdata {
                    flags |= id_recalc::ANIMATION;
                }
            } else if visible_mask == prev_mask {
                continue;
            }
            if info.code == "ID_OB" {
                flags |= id_recalc::TRANSFORM | id_recalc::GEOMETRY;
            }
            if info.uses_copy_on_eval || flags != 0 {
                self.graph_id_tag_update(ids, id, flags, update_source::VISIBILITY, 0);
            }
            if info.code == "ID_SCE" {
                let components: Vec<i32> =
                    self.id_nodes[&id].components.iter().copied().collect();
                for comp in components {
                    self.tagged.push(TaggedComponent {
                        id,
                        component_type: comp,
                        opcode: opcode::OPERATION,
                        source: update_source::VISIBILITY,
                    });
                }
            }
            if let Some(node) = self.id_nodes.get_mut(&id) {
                node.previously_visible_components_mask = visible_mask;
            }
        }
        self.need_tag_on_visibility_update = false;
        self.need_tag_on_visibility_time_update = false;
    }
    pub fn tag_time_source(&mut self) {
        self.time_source_tagged = true;
    }
    pub fn enable_editors_update(&mut self) {
        self.use_editors_update = true;
    }
    pub fn editors_update(&mut self, time: bool) {
        if !self.use_editors_update {
            return;
        }
        let updated = time || !self.id_type_updated.is_empty();
        self.editors_scene_updates.push(updated);
    }
    pub fn ids_clear_recalc(&mut self, ids: &mut HashMap<IdIndex, IdInfo>, backup: bool) {
        if self.id_type_updated.is_empty() {
            return;
        }
        let node_ids: Vec<IdIndex> = self.id_nodes.keys().copied().collect();
        for id in node_ids {
            if let Some(node) = self.id_nodes.get_mut(&id) {
                if backup {
                    node.cow_recalc_backup |= node.cow_recalc;
                }
                node.is_user_modified = false;
                node.is_cow_explicitly_tagged = false;
                node.component_user_modified.clear();
                node.cow_recalc &= !id_recalc::ALL;
            }
            if self.is_active {
                if let Some(info) = ids.get_mut(&id) {
                    info.recalc &= !id_recalc::ALL;
                    if let Some(ntree) = info.nested_ntree {
                        if let Some(ntree_info) = ids.get_mut(&ntree) {
                            ntree_info.recalc &= !id_recalc::ALL;
                        }
                    }
                }
            }
        }
        if backup {
            self.id_type_updated_backup.extend(self.id_type_updated.iter().copied());
        }
        self.id_type_updated.clear();
    }
    pub fn ids_restore_recalc(&mut self) {
        for node in self.id_nodes.values_mut() {
            node.cow_recalc |= node.cow_recalc_backup;
            node.cow_recalc_backup = 0;
        }
        self.id_type_updated.extend(self.id_type_updated_backup.iter().copied());
        self.id_type_updated_backup.clear();
    }
}

static GLOBAL_IMAGE_UPDATE_COUNT: AtomicU64 = AtomicU64::new(0);
pub fn set_id_update_count(ids: &mut HashMap<IdIndex, IdInfo>, id: IdIndex) {
    if let Some(info) = ids.get_mut(&id) {
        if info.code == "ID_IM" {
            info.image_update_count =
                GLOBAL_IMAGE_UPDATE_COUNT.fetch_add(1, Ordering::SeqCst) + 1;
        }
    }
}

/// Tag in all graphs, plus undo accumulation on the ID itself.
pub fn id_tag_update(
    graphs: &mut [Graph],
    ids: &mut HashMap<IdIndex, IdInfo>,
    id: IdIndex,
    flags: u32,
    source: i32,
) {
    for graph in graphs.iter_mut() {
        graph.graph_id_tag_update(ids, id, flags, source, 0);
    }
    if source & update_source::USER_EDIT != 0 {
        for graph in graphs.iter_mut() {
            graph.lib_override_tagged.push(id);
        }
    }
    if let Some(info) = ids.get_mut(&id) {
        info.recalc_after_undo_push |= recalc_flags_effective(None, flags);
    }
}
pub fn id_tag_update_user_edit(
    graphs: &mut [Graph],
    ids: &mut HashMap<IdIndex, IdInfo>,
    id: Option<IdIndex>,
    flags: u32,
) {
    if let Some(id) = id {
        id_tag_update(graphs, ids, id, flags, update_source::USER_EDIT);
    }
}
pub fn time_tag_update(graphs: &mut [Graph]) {
    for graph in graphs.iter_mut() {
        graph.tag_time_source();
    }
}
pub fn id_type_tag(graphs: &mut [Graph], code: &'static str) {
    for graph in graphs.iter_mut() {
        graph.graph_id_type_tag(code);
    }
}
pub fn tag_on_visible_update(graphs: &mut [Graph], do_time: bool) {
    for graph in graphs.iter_mut() {
        graph.graph_tag_on_visible_update(do_time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Graph, HashMap<IdIndex, IdInfo>) {
        let mut ids = HashMap::new();
        let mut object = IdInfo::new(1, "ID_OB");
        object.object_type = object_type::MESH;
        object.data_id = Some(2);
        ids.insert(1, object);
        ids.insert(2, IdInfo::new(2, "ID_ME"));
        let mut graph = Graph::new();
        for id in [1, 2] {
            graph.id_nodes.insert(id, IdNodeState {
                components: [node_type::GEOMETRY, node_type::TRANSFORM,
                             node_type::COPY_ON_EVAL, node_type::PARAMETERS,
                             node_type::POINT_CACHE].into_iter().collect(),
                cow_expanded: true,
                ..IdNodeState::default()
            });
        }
        (graph, ids)
    }
    #[test]
    fn flag_mapping() {
        let (_, ids) = setup();
        assert_eq!(tag_to_component_opcode(&ids[&1], id_recalc::GEOMETRY).0,
                   node_type::GEOMETRY);
        assert_eq!(tag_to_component_opcode(&ids[&1], id_recalc::SELECT),
                   (node_type::OBJECT_FROM_LAYER, opcode::OBJECT_FROM_LAYER_ENTRY));
        assert_eq!(tag_to_component_opcode(&ids[&2], id_recalc::SELECT).0,
                   node_type::BATCH_CACHE);
        assert_eq!(tag_to_component_opcode(&ids[&1], id_recalc::TAG_FOR_UNDO).0,
                   node_type::UNDEFINED);
        assert_eq!(update_tag_as_string(id_recalc::SYNC_TO_EVAL), Some("COPY_ON_EVAL"));
        assert_eq!(stringify_update_bitfield(0), "LEGACY_0");
    }
    #[test]
    fn user_edit_tags_geometry_and_point_cache() {
        let (mut graph, mut ids) = setup();
        graph.graph_id_tag_update(&mut ids, 1, id_recalc::GEOMETRY,
                                  update_source::USER_EDIT, 0);
        assert!(graph.tagged.iter().any(|t| t.id == 1
            && t.component_type == node_type::GEOMETRY));
        assert!(graph.tagged.iter().any(|t| t.component_type == node_type::POINT_CACHE));
        // Legacy compat tags the object data with a zero tag.
        assert!(graph.tagged.iter().any(|t| t.id == 2));
        assert_ne!(ids[&1].recalc & id_recalc::GEOMETRY, 0);
    }
    #[test]
    fn clear_and_restore_recalc() {
        let (mut graph, mut ids) = setup();
        graph.graph_id_tag_update(&mut ids, 1, id_recalc::TRANSFORM,
                                  update_source::USER_EDIT, 0);
        graph.ids_clear_recalc(&mut ids, true);
        assert_eq!(graph.id_nodes[&1].cow_recalc, 0);
        assert!(graph.id_type_updated.is_empty());
        graph.ids_restore_recalc();
        assert_ne!(graph.id_nodes[&1].cow_recalc, 0);
        assert!(!graph.id_type_updated.is_empty());
    }
    #[test]
    fn legacy_zero_flags() {
        let flags = recalc_flags_for_legacy_zero();
        assert_eq!(flags & id_recalc::ANIMATION, 0);
        assert_eq!(flags & id_recalc::PSYS_ALL, 0);
        assert_ne!(flags & id_recalc::GEOMETRY, 0);
        assert_eq!(recalc_flags_effective(Some(false), id_recalc::GEOMETRY), 0);
    }
}
