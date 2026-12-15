// Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_flush.cc` (write-only phase).
// Self-contained: neighbour types are duplicated locally; module wiring
// and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_flush.cc";
pub const ORIGINAL_LINES: usize = 362;
pub const STATUS: &str = "written-partial: editor callback recorded as list; INVALIDATE_ON_FLUSH debug invalidation not compiled upstream either";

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
    pub const TRANSFORM: i32 = 6;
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

use std::collections::{HashSet, VecDeque};

pub mod id_state {
    pub const NONE: i32 = 0;
    pub const MODIFIED: i32 = 1;
}
pub mod component_state {
    pub const NONE: i32 = 0;
    pub const SCHEDULED: i32 = 1;
    pub const DONE: i32 = 2;
}
pub const OPCODE_VISIBILITY: i32 = 5;

#[derive(Debug, Default)]
pub struct Graph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<Component>,
    pub operations: Vec<Operation>,
    pub relations: Vec<Relation>,
    pub entry_tags: Vec<OperationIndex>,
    pub is_active: bool,
    pub time_source_tagged: bool,
    pub time_source_outlinks: Vec<OperationIndex>,
    pub id_type_tagged: HashSet<&'static str>,
    pub id_codes: Vec<&'static str>,
    pub editors_id_updates: Vec<IdIndex>,
}
impl Graph {
    fn flush_prepare(&mut self) {
        for op in &mut self.operations {
            op.scheduled = false;
        }
        for id_index in 0..self.id_nodes.len() {
            self.id_nodes[id_index].custom_flags = id_state::NONE;
            let components = self.id_nodes[id_index].components.clone();
            for comp in components {
                self.components[comp].custom_flags = component_state::NONE;
            }
        }
    }
    fn flush_schedule_entrypoints(&mut self, queue: &mut VecDeque<OperationIndex>) {
        for &op in &self.entry_tags.clone() {
            queue.push_back(op);
            self.operations[op].scheduled = true;
        }
    }
    fn flush_handle_component(
        &mut self,
        id_index: usize,
        comp_index: ComponentIndex,
        queue: &mut VecDeque<OperationIndex>,
    ) {
        if self.components[comp_index].custom_flags == component_state::DONE {
            return;
        }
        self.components[comp_index].custom_flags = component_state::DONE;
        let comp_type = self.components[comp_index].node_type;
        if comp_type != node_type::PARTICLE_SETTINGS && comp_type != node_type::PARTICLE_SYSTEM {
            let is_geometry = comp_type == node_type::GEOMETRY;
            for &op in &self.components[comp_index].operations.clone() {
                // Geometry visibility op is skipped on flush (see upstream
                // rationale: only manual geometry tags re-run it).
                if is_geometry && self.operations[op].opcode == OPCODE_VISIBILITY {
                    continue;
                }
                self.operations[op].flag |= operation_flag::NEEDS_UPDATE;
            }
        }
        if comp_type == node_type::BONE {
            let pose = self.id_nodes[id_index].components.iter().copied()
                .find(|&c| self.components[c].node_type == node_type::EVAL_POSE);
            if let Some(pose) = pose {
                if self.components[pose].custom_flags == component_state::NONE {
                    if let Some(entry) = self.components[pose].entry_operation
                        .or_else(|| self.components[pose].operations.first().copied())
                    {
                        queue.push_front(entry);
                        self.operations[entry].scheduled = true;
                    }
                    self.components[pose].custom_flags = component_state::SCHEDULED;
                }
            }
        }
    }
    /// Schedule children; one child bypasses the queue and is returned
    /// for immediate handling.
    fn flush_schedule_children(
        &mut self,
        op: OperationIndex,
        queue: &mut VecDeque<OperationIndex>,
    ) -> Option<OperationIndex> {
        if self.operations[op].flag & operation_flag::USER_MODIFIED != 0 {
            let comp = self.operations[op].owner;
            self.components[comp].is_user_modified = true;
            let id_index = self.components[comp].owner;
            self.id_nodes[id_index].is_user_modified = true;
        }
        let mut result = None;
        for &rel_index in &self.operations[op].outlinks.clone() {
            let rel = self.relations[rel_index];
            if rel.flag & relation_flag::NO_FLUSH != 0 {
                continue;
            }
            if rel.flag & relation_flag::FLUSH_USER_EDIT_ONLY != 0
                && self.operations[op].flag & operation_flag::USER_MODIFIED == 0
            {
                continue;
            }
            let flush_flags = self.operations[op].flag & operation_flag::FLUSH;
            self.operations[rel.to].flag |= flush_flags;
            if self.operations[rel.to].scheduled {
                continue;
            }
            if result.is_some() {
                queue.push_front(rel.to);
            } else {
                result = Some(rel.to);
            }
            self.operations[rel.to].scheduled = true;
        }
        result
    }
    fn flush_editors_id_update(&mut self) {
        for id_index in 0..self.id_nodes.len() {
            if self.id_nodes[id_index].custom_flags != id_state::MODIFIED {
                continue;
            }
            if let Some(code) = self.id_codes.get(id_index).copied() {
                self.id_type_tagged.insert(code);
            }
            let components = self.id_nodes[id_index].components.clone();
            for comp in components {
                if self.components[comp].custom_flags == component_state::DONE {
                    self.id_nodes[id_index].cow_recalc |=
                        component_id_recalc_tag(self.components[comp].node_type);
                }
            }
            if self.id_nodes[id_index].cow_expanded
                && self.is_active
                && self.id_nodes[id_index].is_user_modified
            {
                self.editors_id_updates.push(self.id_nodes[id_index].id_orig);
            }
        }
    }
    fn flush_time_source(&mut self) {
        if !self.time_source_tagged {
            return;
        }
        for &op in &self.time_source_outlinks.clone() {
            if !self.entry_tags.contains(&op) {
                self.entry_tags.push(op);
            }
        }
    }
}

pub fn component_id_recalc_tag(component_type: i32) -> u32 {
    match component_type {
        5 => 1 << 2,
        7 | 19 | 21 => 1 << 1,
        11 => 1 << 13,
        4 => 1 << 21,
        6 => 1 << 0,
        23 | 27 => 1 << 7,
        _ => 0,
    }
}

/// Flush entry tags outward through relations, tagging everything
/// reachable (subject to relation flush rules) for update.
pub fn deg_graph_flush_updates(graph: &mut Graph) {
    graph.flush_time_source();
    if graph.entry_tags.is_empty() {
        return;
    }
    graph.flush_prepare();
    let mut queue = VecDeque::new();
    graph.flush_schedule_entrypoints(&mut queue);
    while let Some(first) = queue.pop_front() {
        let mut current = Some(first);
        while let Some(op) = current {
            graph.operations[op].flag |= operation_flag::NEEDS_UPDATE;
            let comp = graph.operations[op].owner;
            let id_index = graph.components[comp].owner;
            graph.id_nodes[id_index].custom_flags = id_state::MODIFIED;
            graph.flush_handle_component(id_index, comp, &mut queue);
            current = graph.flush_schedule_children(op, &mut queue);
        }
    }
    graph.flush_editors_id_update();
}

pub fn deg_graph_clear_tags(graph: &mut Graph) {
    graph.entry_tags.clear();
    graph.time_source_tagged = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Graph {
        let mut graph = Graph { is_active: true, ..Graph::default() };
        graph.id_nodes.push(IdNode {
            id_orig: 1, components: vec![0, 1], cow_expanded: true,
            ..IdNode::default()
        });
        graph.id_nodes.push(IdNode {
            id_orig: 2, components: vec![2], cow_expanded: true,
            ..IdNode::default()
        });
        graph.id_codes = vec!["ID_OB", "ID_OB"];
        graph.components.push(Component {
            owner: 0, node_type: node_type::GEOMETRY, operations: vec![0, 1],
            ..Component::default()
        });
        graph.components.push(Component {
            owner: 0, node_type: node_type::TRANSFORM, operations: vec![2],
            ..Component::default()
        });
        graph.components.push(Component {
            owner: 1, node_type: node_type::TRANSFORM, operations: vec![3],
            ..Component::default()
        });
        // op0 geometry, op1 geometry visibility, op2 transform, op3 child.
        for (owner, opcode) in [(0, 32), (0, OPCODE_VISIBILITY), (1, 26), (2, 26)] {
            graph.operations.push(Operation {
                owner, opcode, has_callback: true, ..Operation::default()
            });
        }
        graph.relations.push(Relation { from: 2, to: 3, flag: 0 });
        graph.operations[2].outlinks.push(0);
        graph.operations[3].inlinks.push(0);
        graph
    }
    #[test]
    fn flush_reaches_children_and_skips_geometry_visibility() {
        let mut graph = sample();
        graph.operations[2].flag = operation_flag::USER_MODIFIED;
        graph.entry_tags = vec![2, 0];
        deg_graph_flush_updates(&mut graph);
        assert!(graph.operations[3].needs_update());
        assert!(graph.operations[0].needs_update());
        assert!(!graph.operations[1].needs_update());
        assert!(graph.id_nodes[0].is_user_modified);
        // Test corrected: DEPSOP_FLAG_FLUSH is USER_MODIFIED, so flush
        // propagates it to the child operation, whose ID is then also
        // user-modified and reported to editors (upstream
        // flush_schedule_children + flush_editors_id_update).
        assert!(graph.id_nodes[1].is_user_modified);
        assert_eq!(graph.editors_id_updates, vec![1, 2]);
    }
    #[test]
    fn no_flush_relation_blocks() {
        let mut graph = sample();
        graph.relations[0].flag = relation_flag::NO_FLUSH;
        graph.entry_tags = vec![2];
        deg_graph_flush_updates(&mut graph);
        assert!(!graph.operations[3].needs_update());
        deg_graph_clear_tags(&mut graph);
        assert!(graph.entry_tags.is_empty());
    }
    #[test]
    fn time_source_feeds_entry_tags() {
        let mut graph = sample();
        graph.time_source_tagged = true;
        graph.time_source_outlinks = vec![2];
        deg_graph_flush_updates(&mut graph);
        assert!(graph.operations[3].needs_update());
    }
}
