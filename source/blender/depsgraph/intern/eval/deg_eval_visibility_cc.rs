//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_visibility.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_visibility.cc";
pub const ORIGINAL_LINES: usize = 235;
pub const STATUS: &str = "written";

pub type OperationIndex = usize;
pub type ComponentIndex = usize;
pub type IdIndex = usize;

pub mod operation_flag {
    pub const NEEDS_UPDATE: i32 = 1 << 0;
    pub const DIRECTLY_MODIFIED: i32 = 1 << 1;
    pub const USER_MODIFIED: i32 = 1 << 2;
    pub const PINNED: i32 = 1 << 3;
    pub const AFFECTS_VISIBILITY: i32 = 1 << 4;
    pub const MUTE: i32 = 1 << 5;
    pub const FLUSH: i32 = USER_MODIFIED;
    pub const CLEAR_ON_EVAL: i32 = DIRECTLY_MODIFIED | NEEDS_UPDATE | USER_MODIFIED;
}
pub mod relation_flag {
    pub const CYCLIC: i32 = 1 << 0;
    pub const NO_FLUSH: i32 = 1 << 1;
    pub const FLUSH_USER_EDIT_ONLY: i32 = 1 << 2;
    pub const NO_VISIBILITY_CHANGE: i32 = 1 << 6;
}
pub mod node_type {
    pub const COPY_ON_EVAL: i32 = 11;
    pub const GEOMETRY: i32 = 7;
    pub const BONE: i32 = 20;
    pub const EVAL_POSE: i32 = 19;
    pub const PARTICLE_SYSTEM: i32 = 21;
    pub const PARTICLE_SETTINGS: i32 = 22;
    pub const VISIBILITY: i32 = 18;
    pub const SYNCHRONIZATION: i32 = 29;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relation {
    pub from: OperationIndex,
    pub to: OperationIndex,
    pub flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Component {
    pub owner: IdIndex,
    pub node_type: i32,
    pub name: String,
    pub operations: Vec<OperationIndex>,
    pub entry_operation: Option<OperationIndex>,
    pub possibly_affects_visible_id: bool,
    pub affects_visible_id: bool,
    pub is_user_modified: bool,
    pub custom_flags: i32,
    pub current_time: f64,
}
#[derive(Debug, Clone, Default)]
pub struct IdNode {
    pub id_orig: IdIndex,
    pub components: Vec<ComponentIndex>,
    pub is_visible_on_build: bool,
    pub is_enabled_on_eval: bool,
    pub is_user_modified: bool,
    pub custom_flags: i32,
    pub current_time: f64,
    pub cow_recalc: u32,
    pub cow_expanded: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Operation {
    pub owner: ComponentIndex,
    pub opcode: i32,
    pub name: String,
    pub flag: i32,
    pub has_callback: bool,
    pub num_links_pending: u32,
    pub scheduled: bool,
    pub inlinks: Vec<usize>,
    pub outlinks: Vec<usize>,
    pub custom_flags: i32,
    pub current_time: f64,
}
impl Operation {
    pub fn is_noop(&self) -> bool { !self.has_callback }
    pub fn needs_update(&self) -> bool {
        self.flag & operation_flag::NEEDS_UPDATE != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }
pub mod base_flag {
    pub const ENABLED_VIEWPORT: i32 = 1 << 6;
    pub const ENABLED_RENDER: i32 = 1 << 7;
}
pub mod modifier_mode {
    pub const REALTIME: i32 = 1 << 0;
    pub const RENDER: i32 = 1 << 1;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierState {
    pub name: String,
    pub mode: i32,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<Component>,
    pub operations: Vec<Operation>,
    pub relations: Vec<Relation>,
    pub mode: Option<EvaluationMode>,
    pub use_visibility_optimization: bool,
    pub need_update_nodes_visibility: bool,
    /// Per-ID-node object base flags / modifiers.
    pub object_base_flags: Vec<i32>,
    pub object_modifiers: Vec<Vec<ModifierState>>,
}
impl Graph {
    pub fn new(mode: EvaluationMode) -> Self {
        Self { mode: Some(mode), use_visibility_optimization: true, ..Self::default() }
    }
    fn mode(&self) -> EvaluationMode {
        self.mode.unwrap_or(EvaluationMode::Viewport)
    }
}

pub fn evaluate_object_node_visibility(graph: &mut Graph, id_node: usize) {
    let required = match graph.mode() {
        EvaluationMode::Viewport => base_flag::ENABLED_VIEWPORT,
        EvaluationMode::Render => base_flag::ENABLED_RENDER,
    };
    let flags = graph.object_base_flags.get(id_node).copied().unwrap_or(0);
    let is_enabled = !graph.use_visibility_optimization || flags & required != 0;
    if graph.id_nodes[id_node].is_enabled_on_eval != is_enabled {
        graph.id_nodes[id_node].is_enabled_on_eval = is_enabled;
        graph.need_update_nodes_visibility = true;
    }
}

pub fn evaluate_object_modifiers_mode_node_visibility(graph: &mut Graph, id_node: usize) {
    let modifiers = graph.object_modifiers.get(id_node).cloned().unwrap_or_default();
    if modifiers.is_empty() {
        return;
    }
    let required_mode = match graph.mode() {
        EvaluationMode::Viewport => modifier_mode::REALTIME,
        EvaluationMode::Render => modifier_mode::RENDER,
    };
    let geometry = graph.id_nodes[id_node].components.iter().copied()
        .find(|&c| graph.components[c].node_type == node_type::GEOMETRY);
    let Some(geometry) = geometry else { return };
    for modifier in modifiers {
        let op = graph.components[geometry].operations.iter().copied()
            .find(|&op| graph.operations[op].name == modifier.name);
        let Some(op) = op else { continue };
        let enabled = !graph.use_visibility_optimization
            || modifier.mode & required_mode != 0;
        let mute = if enabled { 0 } else { operation_flag::MUTE };
        if graph.operations[op].flag & operation_flag::MUTE != mute {
            graph.operations[op].flag &= !operation_flag::MUTE;
            graph.operations[op].flag |= mute;
            graph.need_update_nodes_visibility = true;
        }
    }
}

/// Propagate affects-visible flags backwards from sinks to parents.
pub fn deg_graph_flush_visibility_flags(graph: &mut Graph) {
    for id_index in 0..graph.id_nodes.len() {
        let visible_on_build = graph.id_nodes[id_index].is_visible_on_build;
        let enabled = graph.id_nodes[id_index].is_enabled_on_eval;
        for &comp in &graph.id_nodes[id_index].components.clone() {
            graph.components[comp].possibly_affects_visible_id = visible_on_build;
            graph.components[comp].affects_visible_id = visible_on_build && enabled;
            if graph.components[comp].node_type == node_type::VISIBILITY {
                graph.components[comp].affects_visible_id = visible_on_build;
            }
            if graph.components[comp].node_type == node_type::SYNCHRONIZATION {
                graph.components[comp].possibly_affects_visible_id = true;
                graph.components[comp].affects_visible_id = true;
            }
        }
    }

    const VISITED: i32 = 1 << 0;
    let mut stack: Vec<OperationIndex> = Vec::new();
    for op in 0..graph.operations.len() {
        graph.operations[op].custom_flags = 0;
        let mut pending = 0;
        for &rel_index in &graph.operations[op].outlinks.clone() {
            if graph.relations[rel_index].flag & relation_flag::CYCLIC == 0 {
                pending += 1;
            }
        }
        graph.operations[op].num_links_pending = pending;
        if pending == 0 {
            stack.push(op);
            graph.operations[op].custom_flags |= VISITED;
        }
    }

    while let Some(op) = stack.pop() {
        // Flush flags to parents.
        for &rel_index in &graph.operations[op].inlinks.clone() {
            let rel = graph.relations[rel_index];
            let comp_to = graph.operations[rel.to].owner;
            if graph.components[comp_to].node_type == node_type::SYNCHRONIZATION {
                continue;
            }
            let comp_from = graph.operations[rel.from].owner;
            let affects = graph.operations[rel.to].flag
                & operation_flag::AFFECTS_VISIBILITY;
            graph.operations[rel.from].flag |= affects;
            if rel.flag & relation_flag::NO_VISIBILITY_CHANGE != 0 {
                continue;
            }
            let target_possibly = graph.components[comp_to].possibly_affects_visible_id;
            let mut target_affects = graph.components[comp_to].affects_visible_id;
            if comp_from != comp_to
                && graph.operations[rel.to].flag & operation_flag::MUTE != 0
            {
                target_affects = false;
            }
            if graph.components[comp_from].node_type == node_type::VISIBILITY {
                let id_from = graph.components[comp_from].owner;
                for &comp in &graph.id_nodes[id_from].components.clone() {
                    graph.components[comp].possibly_affects_visible_id |= target_possibly;
                    graph.components[comp].affects_visible_id |= target_affects;
                }
            } else {
                graph.components[comp_from].possibly_affects_visible_id |= target_possibly;
                graph.components[comp_from].affects_visible_id |= target_affects;
            }
        }
        // Schedule parents whose children are all processed.
        for &rel_index in &graph.operations[op].inlinks.clone() {
            let rel = graph.relations[rel_index];
            if rel.flag & relation_flag::CYCLIC == 0 {
                graph.operations[rel.from].num_links_pending =
                    graph.operations[rel.from].num_links_pending.saturating_sub(1);
            }
            if graph.operations[rel.from].num_links_pending == 0
                && graph.operations[rel.from].custom_flags & VISITED == 0
            {
                stack.push(rel.from);
                graph.operations[rel.from].custom_flags |= VISITED;
            }
        }
    }
    graph.need_update_nodes_visibility = false;
}

pub fn deg_graph_flush_visibility_flags_if_needed(graph: &mut Graph) {
    if graph.need_update_nodes_visibility {
        deg_graph_flush_visibility_flags(graph);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Graph {
        // Hidden ID 0 geometry op0 -> visible ID 1 transform op1.
        let mut graph = Graph::new(EvaluationMode::Viewport);
        graph.id_nodes.push(IdNode {
            id_orig: 1, components: vec![0],
            is_visible_on_build: false, is_enabled_on_eval: true,
            ..IdNode::default()
        });
        graph.id_nodes.push(IdNode {
            id_orig: 2, components: vec![1],
            is_visible_on_build: true, is_enabled_on_eval: true,
            ..IdNode::default()
        });
        graph.components.push(Component {
            owner: 0, node_type: node_type::GEOMETRY, operations: vec![0],
            ..Component::default()
        });
        graph.components.push(Component {
            owner: 1, node_type: 6, operations: vec![1], ..Component::default()
        });
        graph.operations.push(Operation { owner: 0, ..Operation::default() });
        graph.operations.push(Operation { owner: 1, ..Operation::default() });
        graph.relations.push(Relation { from: 0, to: 1, flag: 0 });
        graph.operations[0].outlinks.push(0);
        graph.operations[1].inlinks.push(0);
        graph.object_base_flags = vec![0, base_flag::ENABLED_VIEWPORT];
        graph.object_modifiers = vec![Vec::new(), Vec::new()];
        graph
    }
    #[test]
    fn visibility_propagates_to_parents() {
        let mut graph = sample();
        deg_graph_flush_visibility_flags(&mut graph);
        assert!(graph.components[0].affects_visible_id);
        assert!(graph.components[0].possibly_affects_visible_id);
    }
    #[test]
    fn object_enablement_change_requests_flush() {
        let mut graph = sample();
        evaluate_object_node_visibility(&mut graph, 0);
        assert!(!graph.id_nodes[0].is_enabled_on_eval);
        assert!(graph.need_update_nodes_visibility);
        deg_graph_flush_visibility_flags_if_needed(&mut graph);
        assert!(!graph.need_update_nodes_visibility);
    }
    #[test]
    fn modifier_mute_by_mode() {
        let mut graph = sample();
        graph.id_nodes[1].components.push(2);
        graph.components.push(Component {
            owner: 1, node_type: node_type::GEOMETRY, operations: vec![2],
            ..Component::default()
        });
        graph.operations.push(Operation {
            owner: 2, name: "Bevel".into(), ..Operation::default()
        });
        graph.object_modifiers[1] = vec![ModifierState {
            name: "Bevel".into(), mode: modifier_mode::RENDER,
        }];
        evaluate_object_modifiers_mode_node_visibility(&mut graph, 1);
        assert_ne!(graph.operations[2].flag & operation_flag::MUTE, 0);
        assert!(graph.need_update_nodes_visibility);
    }
}
