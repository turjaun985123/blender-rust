//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_stats.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_stats.cc";
pub const ORIGINAL_LINES: usize = 40;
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

#[derive(Debug, Default)]
pub struct Graph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<Component>,
    pub operations: Vec<Operation>,
}

/// Reset ID/component current times, then accumulate every operation's
/// current time into its component and ID node.
pub fn deg_eval_stats_aggregate(graph: &mut Graph) {
    for id_node in &mut graph.id_nodes {
        for &comp_index in &id_node.components {
            graph.components[comp_index].current_time = 0.0;
        }
        id_node.current_time = 0.0;
    }
    for op_index in 0..graph.operations.len() {
        let time = graph.operations[op_index].current_time;
        let comp_index = graph.operations[op_index].owner;
        let id_index = graph.components[comp_index].owner;
        graph.id_nodes[id_index].current_time += time;
        graph.components[comp_index].current_time += time;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operation_times_roll_up() {
        let mut graph = Graph::default();
        graph.id_nodes.push(IdNode {
            components: vec![0], current_time: 99.0, ..IdNode::default()
        });
        graph.components.push(Component {
            owner: 0, operations: vec![0, 1], current_time: 99.0,
            ..Component::default()
        });
        graph.operations.push(Operation { owner: 0, current_time: 0.25, ..Operation::default() });
        graph.operations.push(Operation { owner: 0, current_time: 0.75, ..Operation::default() });
        deg_eval_stats_aggregate(&mut graph);
        assert_eq!(graph.components[0].current_time, 1.0);
        assert_eq!(graph.id_nodes[0].current_time, 1.0);
    }
}
