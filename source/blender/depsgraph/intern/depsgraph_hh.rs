//! Internal depsgraph object: ID nodes, operations, relations, time
//! source, tagging state, and evaluation bookkeeping. Index-based
//! storage replaces the upstream pointer graph.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph.hh";
pub const ORIGINAL_LINES: usize = 216;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// ID type index count (INDEX_ID_NULL + 1), counted in DNA_ID.h.
pub const INDEX_ID_MAX: usize = 42;
pub const DEG_PHYSICS_COLLISION_NUM: usize = 3;
pub const RELATION_CHECK_BEFORE_ADD: u32 = 1 << 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EvaluationMode { Viewport = 0, Render = 1 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncWriteback { No, Yes }

#[derive(Clone, Debug)]
pub struct IdNode {
    pub id_orig: u64,
    pub id_cow: Option<u64>,
    pub id_type_index: usize,
    pub components: Vec<usize>,
    pub destroyed: bool,
}

#[derive(Clone, Debug)]
pub struct OperationNode {
    pub name: String,
    pub owner_component: usize,
    pub flag: u32,
    pub custom_flags: u32,
    pub num_links_pending: usize,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub from: usize,
    pub to: usize,
    pub name: String,
    pub flag: u32,
    pub alive: bool,
}
impl Relation { pub fn unlink(&mut self) { self.alive = false; } }

#[derive(Clone, Debug, Default)]
pub struct DepsgraphDebug {
    pub flags: u64,
    pub name: String,
}

#[derive(Default)]
pub struct DynOverrideCtx {
    pub scene: u64,
    pub view_layer: u64,
    pub targets: Vec<u64>,
}
impl DynOverrideCtx {
    pub fn gather_id_targets(&self, _from_build: bool) -> Vec<u64> {
        self.targets.clone()
    }
}

pub struct Depsgraph {
    pub id_hash: HashMap<u64, usize>,
    pub id_nodes: Vec<IdNode>,
    /// Generic node arena for relations (operations, components, time).
    pub node_names: Vec<String>,
    pub node_is_operation: Vec<bool>,
    pub node_owner_is_copy_on_eval: Vec<bool>,
    pub operations: Vec<usize>,
    pub relations: Vec<Relation>,
    pub time_source: Option<usize>,
    pub time_source_tagged: u64,
    pub has_animated_visibility: bool,
    pub need_update_relations: bool,
    pub need_update_nodes_visibility: bool,
    pub need_tag_id_on_graph_visibility_update: bool,
    pub need_tag_id_on_graph_visibility_time_update: bool,
    pub id_type_updated: [u8; INDEX_ID_MAX],
    pub id_type_updated_backup: [u8; INDEX_ID_MAX],
    pub id_type_exist: [u8; INDEX_ID_MAX],
    pub entry_tags: HashSet<usize>,
    pub bmain: u64,
    pub scene: u64,
    pub view_layer: u64,
    pub mode: EvaluationMode,
    pub dynamic_override_ctx: Arc<DynOverrideCtx>,
    pub frame: f32,
    pub ctime: f32,
    pub scene_cow: Option<u64>,
    pub is_active: bool,
    pub use_visibility_optimization: bool,
    pub debug: DepsgraphDebug,
    pub is_evaluating: bool,
    pub is_render_pipeline_depsgraph: bool,
    pub use_editors_update: bool,
    pub physics_relations_effector: Option<HashMap<u64, Vec<u64>>>,
    pub physics_relations_collision:
        [Option<HashMap<u64, Vec<u64>>>; DEG_PHYSICS_COLLISION_NUM],
    pub light_linking_cache: HashMap<u64, Vec<u64>>,
    pub update_count: u64,
    pub sync_writeback: SyncWriteback,
    pub sync_writeback_callbacks: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}
impl Depsgraph {
    pub fn new(bmain: u64, scene: u64, view_layer: u64, mode: EvaluationMode,
               frame: f32, ctime: f32) -> Self {
        let mut graph = Self {
            id_hash: HashMap::new(), id_nodes: Vec::new(), node_names: Vec::new(),
            node_is_operation: Vec::new(), node_owner_is_copy_on_eval: Vec::new(),
            operations: Vec::new(), relations: Vec::new(), time_source: None,
            time_source_tagged: 0, has_animated_visibility: false,
            need_update_relations: true, need_update_nodes_visibility: true,
            need_tag_id_on_graph_visibility_update: true,
            need_tag_id_on_graph_visibility_time_update: false,
            id_type_updated: [0; INDEX_ID_MAX],
            id_type_updated_backup: [0; INDEX_ID_MAX],
            id_type_exist: [0; INDEX_ID_MAX],
            entry_tags: HashSet::new(), bmain, scene, view_layer, mode,
            dynamic_override_ctx: Arc::new(DynOverrideCtx {
                scene, view_layer, targets: Vec::new(),
            }),
            frame, ctime, scene_cow: None, is_active: false,
            use_visibility_optimization: true, debug: DepsgraphDebug::default(),
            is_evaluating: false, is_render_pipeline_depsgraph: false,
            use_editors_update: false, physics_relations_effector: None,
            physics_relations_collision: [None, None, None],
            light_linking_cache: HashMap::new(), update_count: 0,
            sync_writeback: SyncWriteback::No,
            sync_writeback_callbacks: Mutex::new(Vec::new()),
        };
        graph.add_time_source();
        graph
    }

    pub fn add_generic_node(&mut self, name: impl Into<String>, is_operation: bool,
                            owner_is_copy_on_eval: bool) -> usize {
        self.node_names.push(name.into());
        self.node_is_operation.push(is_operation);
        self.node_owner_is_copy_on_eval.push(owner_is_copy_on_eval);
        self.node_names.len() - 1
    }

    pub fn add_time_source(&mut self) -> usize {
        if let Some(existing) = self.time_source { return existing; }
        let node = self.add_generic_node("Time Source", false, false);
        self.time_source = Some(node);
        node
    }
    pub fn find_time_source(&self) -> Option<usize> { self.time_source }
    pub fn tag_time_source(&mut self) { self.time_source_tagged += 1; }

    pub fn find_id_node(&self, id: u64) -> Option<usize> {
        self.id_hash.get(&id).copied()
    }
    pub fn add_id_node(&mut self, id: u64, id_type_index: usize,
                       id_cow_hint: Option<u64>) -> usize {
        if let Some(existing) = self.find_id_node(id) { return existing; }
        let index = self.id_nodes.len();
        self.id_nodes.push(IdNode {
            id_orig: id, id_cow: id_cow_hint, id_type_index,
            components: Vec::new(), destroyed: false,
        });
        self.id_hash.insert(id, index);
        if id_type_index < INDEX_ID_MAX {
            self.id_type_exist[id_type_index] = 1;
        }
        index
    }
    pub fn clear_id_nodes(&mut self) {
        self.id_hash.clear();
        self.id_nodes.clear();
        self.physics_relations_effector = None;
        self.physics_relations_collision = [None, None, None];
        self.light_linking_cache.clear();
    }

    pub fn check_nodes_connected(&self, from: usize, to: usize,
                                 description: Option<&str>) -> Option<usize> {
        self.relations.iter().position(|rel| {
            rel.alive && rel.from == from && rel.to == to
                && description.is_none_or(|d| rel.name == d)
        })
    }
    pub fn add_new_relation(&mut self, from: usize, to: usize,
                            description: &str, flags: u32) -> usize {
        if flags & RELATION_CHECK_BEFORE_ADD != 0 {
            if let Some(existing) = self.check_nodes_connected(from, to, Some(description)) {
                self.relations[existing].flag |= flags;
                return existing;
            }
        }
        debug_assert!(
            !(self.node_is_operation.get(to).copied().unwrap_or(false)
              && self.node_owner_is_copy_on_eval.get(to).copied().unwrap_or(false)
              && !self.node_owner_is_copy_on_eval.get(from).copied().unwrap_or(false)),
            "only copy-on-eval may feed copy-on-eval");
        self.relations.push(Relation {
            from, to, name: description.to_string(), flag: flags, alive: true,
        });
        self.relations.len() - 1
    }

    pub fn add_entry_tag(&mut self, node: Option<usize>) {
        if let Some(node) = node { self.entry_tags.insert(node); }
    }
    pub fn clear_all_nodes(&mut self) {
        self.clear_id_nodes();
        self.time_source = None;
        self.node_names.clear();
        self.node_is_operation.clear();
        self.node_owner_is_copy_on_eval.clear();
        self.operations.clear();
        self.relations.clear();
        self.entry_tags.clear();
    }
    /// COW ID for an original, or the original itself when unknown.
    pub fn get_cow_id(&self, id_orig: u64) -> u64 {
        match self.find_id_node(id_orig) {
            Some(index) => self.id_nodes[index].id_cow.unwrap_or(id_orig),
            None => id_orig,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn construction_defaults_and_time_source() {
        let g = Depsgraph::new(1, 2, 3, EvaluationMode::Viewport, 1.0, 1.0);
        assert!(g.need_update_relations);
        assert!(g.use_visibility_optimization);
        assert!(g.find_time_source().is_some());
        assert_eq!(g.sync_writeback, SyncWriteback::No);
    }
    #[test]
    fn id_nodes_and_relations_dedupe() {
        let mut g = Depsgraph::new(1, 2, 3, EvaluationMode::Render, 0.0, 0.0);
        let id_node = g.add_id_node(10, 5, Some(11));
        assert_eq!(g.add_id_node(10, 5, None), id_node);
        assert_eq!(g.id_type_exist[5], 1);
        assert_eq!(g.get_cow_id(10), 11);
        assert_eq!(g.get_cow_id(99), 99);
        let a = g.add_generic_node("a", true, false);
        let b = g.add_generic_node("b", true, false);
        let r1 = g.add_new_relation(a, b, "x", RELATION_CHECK_BEFORE_ADD);
        let r2 = g.add_new_relation(a, b, "x", RELATION_CHECK_BEFORE_ADD);
        assert_eq!(r1, r2);
        assert_eq!(g.relations.len(), 1);
    }
}
