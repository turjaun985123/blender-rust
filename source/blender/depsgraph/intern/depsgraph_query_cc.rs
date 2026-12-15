//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_query.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_query.cc";
pub const ORIGINAL_LINES: usize = 442;
pub const STATUS: &str = "written-partial: RNA pointer resolution modelled by path string; pose-bone lookup by name";

use std::collections::HashMap;

pub type IdIndex = usize;

pub mod id_tag {
    pub const LOCALIZED: i32 = 1 << 22;
    pub const COPIED_ON_EVAL: i32 = 1 << 23;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum EvaluationMode {
    Viewport = 0,
    Render = 1,
}

/// Data-block header slice the query API needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Id {
    pub index: IdIndex,
    pub name: String,
    pub id_type: i32,
    pub tag: i32,
    pub orig_id: Option<IdIndex>,
    pub depsgraph: Option<u64>,
}
impl Id {
    pub fn original(index: IdIndex, name: impl Into<String>, id_type: i32) -> Self {
        Self { index, name: name.into(), id_type, tag: 0, orig_id: None, depsgraph: None }
    }
    pub fn is_original(&self) -> bool {
        self.tag & (id_tag::COPIED_ON_EVAL | id_tag::LOCALIZED) == 0
    }
    pub fn is_evaluated(&self) -> bool { !self.is_original() }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MeshMasks {
    pub vert: u64,
    pub edge: u64,
    pub face: u64,
    pub loop_: u64,
    pub poly: u64,
}
impl MeshMasks {
    pub fn accumulate(&mut self, other: MeshMasks) {
        self.vert |= other.vert;
        self.edge |= other.edge;
        self.face |= other.face;
        self.loop_ |= other.loop_;
        self.poly |= other.poly;
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComponentState {
    pub node_type: i32,
    pub is_user_modified: bool,
    /// (opcode, needs_update) per operation.
    pub operations: Vec<(i32, bool)>,
}
#[derive(Debug, Clone, Default)]
pub struct IdNodeState {
    pub id_cow: Option<IdIndex>,
    pub is_user_modified: bool,
    pub eval_flags: u32,
    pub customdata_masks: MeshMasks,
    pub components: Vec<ComponentState>,
}
impl IdNodeState {
    pub fn find_component(&self, node_type: i32) -> Option<&ComponentState> {
        self.components.iter().find(|c| c.node_type == node_type)
    }
}

/// Graph state the queries read.
#[derive(Debug, Clone)]
pub struct Depsgraph {
    pub scene: Option<IdIndex>,
    pub scene_cow: Option<IdIndex>,
    pub scene_cow_expanded: bool,
    pub view_layer_name: String,
    pub evaluated_view_layers: Vec<String>,
    pub bmain: u64,
    pub mode: EvaluationMode,
    pub ctime: f32,
    pub id_nodes: HashMap<IdIndex, IdNodeState>,
    /// Indexed by ID type index (see `id_type_index`).
    pub id_type_updated: Vec<bool>,
    pub id_type_exist: Vec<bool>,
    pub need_update_relations: bool,
    pub entry_tags_empty: bool,
    pub total_evaluation_time: f64,
}
impl Default for Depsgraph {
    fn default() -> Self {
        Self {
            scene: None,
            scene_cow: None,
            scene_cow_expanded: false,
            view_layer_name: String::new(),
            evaluated_view_layers: Vec::new(),
            bmain: 0,
            mode: EvaluationMode::Viewport,
            ctime: 0.0,
            id_nodes: HashMap::new(),
            id_type_updated: Vec::new(),
            id_type_exist: Vec::new(),
            need_update_relations: false,
            entry_tags_empty: true,
            total_evaluation_time: 0.0,
        }
    }
}

/// Two-letter ID codes packed as `c0 | c1 << 8` map to a small index;
/// unknown codes return `None` instead of indexing blindly.
pub fn id_type_index(id_type: i32) -> Option<usize> {
    // Order is local to this file; only consistency matters here.
    const CODES: &[i32] = &[
        0x4353, // SC scene
        0x424f, // OB object
        0x454d, // ME mesh
        0x5543, // CU curve
        0x4143, // CA camera
        0x414c, // LA light
        0x414d, // MA material
        0x4f57, // WO world
        0x5242, // BR brush
        0x4c43, // CL collection
    ];
    CODES.iter().position(|c| *c == id_type)
}

pub fn get_original_id(id: Option<&Id>) -> Option<IdIndex> {
    let id = id?;
    match id.orig_id {
        None => Some(id.index),
        Some(orig) => {
            debug_assert!(id.tag & id_tag::COPIED_ON_EVAL != 0);
            Some(orig)
        }
    }
}
impl Depsgraph {
    pub fn get_input_scene(&self) -> Option<IdIndex> { self.scene }
    pub fn get_input_view_layer(&self) -> &str { &self.view_layer_name }
    pub fn get_bmain(&self) -> u64 { self.bmain }
    pub fn get_mode(&self) -> EvaluationMode { self.mode }
    pub fn get_ctime(&self) -> f32 { self.ctime }

    fn find_id_node(&self, original: IdIndex) -> Option<&IdNodeState> {
        self.id_nodes.get(&original)
    }
    pub fn get_evaluated_id(&self, id: Option<&Id>) -> Option<IdIndex> {
        let id = id?;
        match self.find_id_node(id.index) {
            None => Some(id.index),
            Some(node) => node.id_cow,
        }
    }
    pub fn id_type_updated(&self, id_type: i32) -> bool {
        id_type_index(id_type)
            .and_then(|i| self.id_type_updated.get(i).copied())
            .unwrap_or(false)
    }
    pub fn id_type_any_updated(&self) -> bool {
        self.id_type_updated.iter().any(|v| *v)
    }
    pub fn id_type_any_exists(&self, id_type: i32) -> bool {
        id_type_index(id_type)
            .and_then(|i| self.id_type_exist.get(i).copied())
            .unwrap_or(false)
    }
    pub fn id_is_user_modified(&self, id: &Id) -> bool {
        get_original_id(Some(id))
            .and_then(|orig| self.find_id_node(orig))
            .map(|n| n.is_user_modified)
            .unwrap_or(false)
    }
    /// Scene component type indices: parameters/animation/sequencer/
    /// compositor map to node types 4/5/8/9 in declaration order.
    pub fn scene_component_is_user_modified(&self, scene: &Id, component: i32) -> bool {
        let node_type = match component {
            0 => 4,
            1 => 5,
            2 => 8,
            3 => 9,
            _ => return false,
        };
        get_original_id(Some(scene))
            .and_then(|orig| self.find_id_node(orig))
            .and_then(|n| n.find_component(node_type))
            .map(|c| c.is_user_modified)
            .unwrap_or(false)
    }
    pub fn get_eval_flags_for_id(&self, id: &Id) -> u32 {
        get_original_id(Some(id))
            .and_then(|orig| self.find_id_node(orig))
            .map(|n| n.eval_flags)
            .unwrap_or(0)
    }
    pub fn get_customdata_mask_for_object(&self, object: &Id, mask: &mut MeshMasks) {
        if let Some(node) = get_original_id(Some(object)).and_then(|o| self.find_id_node(o)) {
            mask.accumulate(node.customdata_masks);
        }
    }
    pub fn get_evaluated_scene(&self) -> Option<IdIndex> {
        debug_assert!(self.scene_cow.is_none() || self.scene_cow_expanded);
        self.scene_cow
    }
    pub fn get_evaluated_view_layer(&self) -> Option<&str> {
        self.get_evaluated_scene()?;
        self.evaluated_view_layers.iter()
            .find(|name| *name == &self.view_layer_name)
            .map(|s| s.as_str())
    }
    pub fn is_fully_evaluated(&self) -> bool {
        !self.need_update_relations && self.entry_tags_empty
    }
    pub fn relations_need_update(&self) -> bool { self.need_update_relations }
    pub fn id_is_fully_evaluated(&self, id_eval: &Id) -> bool {
        let Some(node) = get_original_id(Some(id_eval)).and_then(|o| self.find_id_node(o))
        else { return false };
        node.components.iter()
            .flat_map(|c| c.operations.iter())
            .all(|(_, needs_update)| !needs_update)
    }
    fn operation_needs_update(&self, id: &Id, component_type: i32, opcode: i32) -> bool {
        get_original_id(Some(id))
            .and_then(|o| self.find_id_node(o))
            .and_then(|n| n.find_component(component_type))
            .and_then(|c| c.operations.iter().find(|(op, _)| *op == opcode))
            .map(|(_, needs)| *needs)
            .unwrap_or(false)
    }
    /// Geometry/transform readiness: node types GEOMETRY=7, TRANSFORM=6;
    /// opcodes GEOMETRY_EVAL=32, TRANSFORM_FINAL=26, GEOMETRY_EVAL_DONE=33.
    pub fn object_geometry_is_evaluated(&self, object: &Id) -> bool {
        object.depsgraph.is_none() || !self.operation_needs_update(object, 7, 32)
    }
    pub fn object_transform_is_evaluated(&self, object: &Id) -> bool {
        object.depsgraph.is_none() || !self.operation_needs_update(object, 6, 26)
    }
    pub fn collection_geometry_is_evaluated(&self, collection: &Id) -> bool {
        collection.depsgraph.is_none() || !self.operation_needs_update(collection, 7, 33)
    }
    pub fn get_last_evaluation_time(&self) -> Option<f64> {
        if self.is_fully_evaluated() {
            Some(self.total_evaluation_time)
        } else {
            None
        }
    }
}

pub fn get_depsgraph_by_id(id: &Id) -> Option<u64> { id.depsgraph }
pub fn is_original_id(id: &Id) -> bool { id.is_original() }
pub fn is_evaluated_id(id: &Id) -> bool { id.is_evaluated() }

/// RNA pointer slice: owner ID, whether data is the ID itself, a pose
/// bone name, or a resolvable path from the ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RnaPointer {
    pub owner_id: IdIndex,
    pub is_id_itself: bool,
    pub pose_bone_name: Option<String>,
    pub path: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaluatedRnaPointer {
    Id(IdIndex),
    PoseBone { owner: IdIndex, bone_name: String },
    Path { owner: IdIndex, path: String },
}
pub fn get_evaluated_rna_pointer(
    graph: &Depsgraph,
    ids: &HashMap<IdIndex, Id>,
    ptr: &RnaPointer,
) -> Result<EvaluatedRnaPointer, String> {
    let orig = ids.get(&ptr.owner_id).ok_or("unknown owner ID")?;
    let cow = graph.get_evaluated_id(Some(orig)).ok_or("no evaluated ID")?;
    if ptr.is_id_itself {
        Ok(EvaluatedRnaPointer::Id(cow))
    } else if let Some(bone) = &ptr.pose_bone_name {
        Ok(EvaluatedRnaPointer::PoseBone { owner: cow, bone_name: bone.clone() })
    } else if let Some(path) = &ptr.path {
        Ok(EvaluatedRnaPointer::Path { owner: cow, path: path.clone() })
    } else {
        Err(format!("couldn't get RNA path relative to {}", orig.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn graph_with_object() -> (Depsgraph, Id) {
        let mut graph = Depsgraph::default();
        graph.id_nodes.insert(1, IdNodeState {
            id_cow: Some(101),
            is_user_modified: true,
            eval_flags: 3,
            customdata_masks: MeshMasks { vert: 1, ..MeshMasks::default() },
            components: vec![ComponentState {
                node_type: 7,
                is_user_modified: false,
                operations: vec![(32, true)],
            }],
        });
        let mut object = Id::original(1, "Cube", 0x424f);
        object.depsgraph = Some(9);
        (graph, object)
    }
    #[test]
    fn evaluated_and_original() {
        let (graph, object) = graph_with_object();
        assert_eq!(graph.get_evaluated_id(Some(&object)), Some(101));
        assert_eq!(graph.get_evaluated_id(None), None);
        let mut cow = object.clone();
        cow.index = 101;
        cow.orig_id = Some(1);
        cow.tag = id_tag::COPIED_ON_EVAL;
        assert_eq!(get_original_id(Some(&cow)), Some(1));
        assert!(is_evaluated_id(&cow));
        assert!(is_original_id(&object));
        assert!(graph.id_is_user_modified(&cow));
        assert_eq!(graph.get_eval_flags_for_id(&object), 3);
    }
    #[test]
    fn readiness_and_fully_evaluated() {
        let (mut graph, object) = graph_with_object();
        assert!(!graph.object_geometry_is_evaluated(&object));
        assert!(graph.object_transform_is_evaluated(&object));
        assert!(!graph.id_is_fully_evaluated(&object));
        graph.entry_tags_empty = false;
        assert!(!graph.is_fully_evaluated());
        assert_eq!(graph.get_last_evaluation_time(), None);
        graph.entry_tags_empty = true;
        graph.total_evaluation_time = 0.25;
        assert_eq!(graph.get_last_evaluation_time(), Some(0.25));
    }
}
