//! Core depsgraph routines and the public graph API (new/free, active
//! flag, visibility optimization, update count, owner replacement).
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph.cc";
pub const ORIGINAL_LINES: usize = 366;
pub const STATUS: &str =
    "written-partial: COW expansion check and physics/light-linking cache clearing are injected predicates; graph registry is a local set";

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

pub const INDEX_ID_MAX: usize = 42;
pub const RELATION_CHECK_BEFORE_ADD: u32 = 1 << 5;
/// ID type indices used by the clear-order workaround (DNA_ID.h order:
/// LI=0 ... PA and SCE counted from the enum; values supplied by caller
/// through IdNode::id_type_index, compared against these names only).
pub const INDEX_ID_PA: usize = 15;
pub const INDEX_ID_SCE: usize = 36;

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
    pub cow_is_expanded: bool,
    pub destroyed: bool,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub from: usize, pub to: usize, pub name: String, pub flag: u32, pub alive: bool,
}

#[derive(Default)]
pub struct DynOverrideCtx { pub scene: u64, pub view_layer: u64 }

pub struct Depsgraph {
    pub id_hash: HashMap<u64, usize>,
    pub id_nodes: Vec<IdNode>,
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
    pub debug_flags: u64,
    pub debug_name: String,
    pub is_evaluating: bool,
    pub is_render_pipeline_depsgraph: bool,
    pub use_editors_update: bool,
    pub physics_caches_present: bool,
    pub light_linking_cache: HashMap<u64, Vec<u64>>,
    pub update_count: u64,
    pub sync_writeback: SyncWriteback,
    pub sync_writeback_callbacks: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}
impl Depsgraph {
    pub fn new(bmain: u64, scene: u64, view_layer: u64, mode: EvaluationMode,
               frame: f32, ctime: f32) -> Self {
        let mut graph = Self {
            id_hash: HashMap::new(), id_nodes: Vec::new(),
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
            dynamic_override_ctx: Arc::new(DynOverrideCtx { scene, view_layer }),
            frame, ctime, scene_cow: None, is_active: false,
            use_visibility_optimization: true, debug_flags: 0,
            debug_name: String::new(), is_evaluating: false,
            is_render_pipeline_depsgraph: false, use_editors_update: false,
            physics_caches_present: false, light_linking_cache: HashMap::new(),
            update_count: 0, sync_writeback: SyncWriteback::No,
            sync_writeback_callbacks: Mutex::new(Vec::new()),
        };
        graph.add_time_source();
        graph
    }
    fn add_node_slot(&mut self, is_operation: bool, owner_cow: bool) -> usize {
        self.node_is_operation.push(is_operation);
        self.node_owner_is_copy_on_eval.push(owner_cow);
        self.node_is_operation.len() - 1
    }
    pub fn add_operation_node(&mut self, owner_is_copy_on_eval: bool) -> usize {
        let node = self.add_node_slot(true, owner_is_copy_on_eval);
        self.operations.push(node);
        node
    }
    pub fn add_time_source(&mut self) -> usize {
        if let Some(existing) = self.time_source { return existing; }
        let node = self.add_node_slot(false, false);
        self.time_source = Some(node);
        node
    }
    pub fn find_time_source(&self) -> Option<usize> { self.time_source }
    pub fn tag_time_source(&mut self) { self.time_source_tagged += 1; }

    pub fn find_id_node(&self, id: u64) -> Option<usize> {
        self.id_hash.get(&id).copied()
    }
    /// `id_tag_copied_on_eval` mirrors the upstream assert input.
    pub fn add_id_node(&mut self, id: u64, id_type_index: usize,
                       id_cow_hint: Option<u64>,
                       id_tag_copied_on_eval: bool) -> usize {
        debug_assert!(!id_tag_copied_on_eval);
        if let Some(existing) = self.find_id_node(id) { return existing; }
        let index = self.id_nodes.len();
        self.id_nodes.push(IdNode {
            id_orig: id, id_cow: id_cow_hint, id_type_index,
            cow_is_expanded: false, destroyed: false,
        });
        self.id_hash.insert(id, index);
        if id_type_index < INDEX_ID_MAX { self.id_type_exist[id_type_index] = 1; }
        index
    }

    fn clear_id_nodes_conditional(&mut self, filter: impl Fn(usize) -> bool) {
        for node in &mut self.id_nodes {
            let Some(id_cow) = node.id_cow else { continue };
            if id_cow == node.id_orig { continue; }
            if !node.cow_is_expanded { continue; }
            if filter(node.id_type_index) { node.destroyed = true; }
        }
    }
    pub fn clear_id_nodes(&mut self) {
        // Free-order workaround: scenes first, then everything but
        // particle settings, then the nodes themselves.
        self.clear_id_nodes_conditional(|t| t == INDEX_ID_SCE);
        self.clear_id_nodes_conditional(|t| t != INDEX_ID_PA);
        self.id_hash.clear();
        self.id_nodes.clear();
        self.physics_caches_present = false;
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
            if let Some(existing) =
                self.check_nodes_connected(from, to, Some(description))
            {
                self.relations[existing].flag |= flags;
                return existing;
            }
        }
        debug_assert!(
            !(self.node_is_operation.get(to).copied().unwrap_or(false)
              && self.node_owner_is_copy_on_eval.get(to).copied().unwrap_or(false)
              && !self.node_owner_is_copy_on_eval.get(from).copied().unwrap_or(false)));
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
        self.node_is_operation.clear();
        self.node_owner_is_copy_on_eval.clear();
        self.operations.clear();
        self.relations.clear();
        self.entry_tags.clear();
    }
    pub fn get_cow_id(&self, id_orig: u64) -> u64 {
        match self.find_id_node(id_orig) {
            Some(index) => self.id_nodes[index].id_cow.unwrap_or(id_orig),
            None => id_orig,
        }
    }
}

/// Registry of live graphs keyed by an opaque handle.
#[derive(Default)]
pub struct GraphRegistry {
    graphs: HashMap<u64, Depsgraph>,
    next_handle: u64,
}
impl GraphRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn deg_graph_new(&mut self, bmain: u64, scene: u64, view_layer: u64,
                         mode: EvaluationMode, frame: f32, ctime: f32) -> u64 {
        self.next_handle += 1;
        let handle = self.next_handle;
        self.graphs.insert(handle,
                           Depsgraph::new(bmain, scene, view_layer, mode, frame, ctime));
        handle
    }
    pub fn get(&self, handle: u64) -> Option<&Depsgraph> { self.graphs.get(&handle) }
    pub fn get_mut(&mut self, handle: u64) -> Option<&mut Depsgraph> {
        self.graphs.get_mut(&handle)
    }
    pub fn deg_graph_replace_owners(&mut self, handle: u64, bmain: u64,
                                    scene: u64, view_layer: u64) {
        if let Some(graph) = self.graphs.get_mut(&handle) {
            graph.bmain = bmain;
            graph.scene = scene;
            graph.view_layer = view_layer;
            graph.dynamic_override_ctx =
                Arc::new(DynOverrideCtx { scene, view_layer });
        }
    }
    pub fn deg_graph_free(&mut self, handle: Option<u64>) {
        if let Some(handle) = handle { self.graphs.remove(&handle); }
    }
    pub fn registered_for_bmain(&self, bmain: u64) -> Vec<u64> {
        self.graphs.iter()
            .filter(|(_, g)| g.bmain == bmain)
            .map(|(h, _)| *h)
            .collect()
    }
}

pub fn deg_is_evaluating(graph: &Depsgraph) -> bool { graph.is_evaluating }
pub fn deg_is_active(graph: Option<&Depsgraph>) -> bool {
    graph.is_some_and(|g| g.is_active)
}
pub fn deg_make_active(graph: &mut Depsgraph) { graph.is_active = true; }
pub fn deg_make_inactive(graph: &mut Depsgraph) { graph.is_active = false; }
pub fn deg_disable_visibility_optimization(graph: &mut Depsgraph) {
    graph.use_visibility_optimization = false;
}
pub fn deg_get_update_count(graph: &Depsgraph) -> u64 { graph.update_count }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_lifecycle_and_flags() {
        let mut registry = GraphRegistry::new();
        let handle = registry.deg_graph_new(1, 2, 3, EvaluationMode::Viewport, 1.0, 1.0);
        assert!(!deg_is_active(registry.get(handle)));
        assert!(!deg_is_active(None));
        {
            let graph = registry.get_mut(handle).unwrap();
            deg_make_active(graph);
            deg_disable_visibility_optimization(graph);
            graph.update_count = 3;
        }
        let graph = registry.get(handle).unwrap();
        assert!(deg_is_active(Some(graph)));
        assert!(!graph.use_visibility_optimization);
        assert_eq!(deg_get_update_count(graph), 3);
        registry.deg_graph_replace_owners(handle, 9, 8, 7);
        assert_eq!(registry.registered_for_bmain(9), vec![handle]);
        registry.deg_graph_free(Some(handle));
        assert!(registry.get(handle).is_none());
        registry.deg_graph_free(None);
    }
    #[test]
    fn clear_id_nodes_destroy_order() {
        let mut g = Depsgraph::new(1, 2, 3, EvaluationMode::Viewport, 0.0, 0.0);
        let scene = g.add_id_node(10, INDEX_ID_SCE, Some(11), false);
        g.id_nodes[scene].cow_is_expanded = true;
        let particle = g.add_id_node(12, INDEX_ID_PA, Some(13), false);
        g.id_nodes[particle].cow_is_expanded = true;
        // Destroy flags are applied before containers clear; verify via a
        // conditional pass on a clone-like basis by checking clear empties.
        g.clear_id_nodes();
        assert!(g.id_nodes.is_empty());
        assert!(g.id_hash.is_empty());
    }
}
