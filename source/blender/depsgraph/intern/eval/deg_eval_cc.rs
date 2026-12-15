//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval.cc";
pub const ORIGINAL_LINES: usize = 516;
pub const STATUS: &str = "written-partial: threaded task pool modelled as sequential stage scheduling with identical ordering rules; Python GIL/debug hooks omitted";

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

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationStage {
    CopyOnEval,
    DynamicVisibility,
    ThreadedEvaluation,
    SingleThreadedWorkaround,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierKind {
    FluidDomain,
    FluidOther,
    DynamicPaintCanvas,
    DynamicPaintOther,
    Other,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<Component>,
    pub operations: Vec<Operation>,
    pub relations: Vec<Relation>,
    pub entry_tags: Vec<OperationIndex>,
    pub is_evaluating: bool,
    pub has_animated_visibility: bool,
    pub need_update_nodes_visibility: bool,
    pub update_count: u64,
    pub scene_cow_expanded: bool,
    pub scene_cow_recalc: u32,
    pub view_layer_ensured: usize,
    /// Per-ID-node object facts for single-thread detection.
    pub object_type: Vec<Option<i32>>,
    pub modifiers: Vec<Vec<ModifierKind>>,
    pub evaluated_order: Vec<OperationIndex>,
    pub stats_aggregated: bool,
    pub tags_cleared: bool,
}
impl Graph {
    pub fn component_of(&self, op: OperationIndex) -> &Component {
        &self.components[self.operations[op].owner]
    }
}

#[derive(Debug)]
pub struct EvalState {
    pub do_stats: bool,
    pub stage: EvaluationStage,
    pub need_update_pending_parents: bool,
    pub need_single_thread_pass: bool,
}
impl Default for EvalState {
    fn default() -> Self {
        Self {
            do_stats: false,
            stage: EvaluationStage::CopyOnEval,
            need_update_pending_parents: true,
            need_single_thread_pass: false,
        }
    }
}

pub const OBJECT_TYPE_MBALL: i32 = 5;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;

pub fn check_operation_node_visible(
    graph: &Graph,
    state: &EvalState,
    op: OperationIndex,
) -> bool {
    let comp = graph.component_of(op);
    if comp.node_type == node_type::COPY_ON_EVAL {
        return true;
    }
    if state.stage == EvaluationStage::DynamicVisibility {
        return graph.operations[op].flag & operation_flag::AFFECTS_VISIBILITY != 0;
    }
    comp.affects_visible_id
}

pub fn calculate_pending_parents_for_node(
    graph: &mut Graph,
    state: &EvalState,
    op: OperationIndex,
) {
    graph.operations[op].num_links_pending = 0;
    graph.operations[op].scheduled = false;
    if !check_operation_node_visible(graph, state, op) {
        return;
    }
    if !graph.operations[op].needs_update() {
        return;
    }
    let inlinks = graph.operations[op].inlinks.clone();
    let mut pending = 0;
    for rel_index in inlinks {
        let rel = graph.relations[rel_index];
        if rel.flag & relation_flag::CYCLIC != 0 {
            continue;
        }
        if !check_operation_node_visible(graph, state, rel.from) {
            continue;
        }
        if !graph.operations[rel.from].needs_update() {
            continue;
        }
        pending += 1;
    }
    graph.operations[op].num_links_pending = pending;
}
pub fn calculate_pending_parents_if_needed(graph: &mut Graph, state: &mut EvalState) {
    if !state.need_update_pending_parents {
        return;
    }
    for op in 0..graph.operations.len() {
        calculate_pending_parents_for_node(graph, state, op);
    }
    state.need_update_pending_parents = false;
}
pub fn initialize_execution(graph: &mut Graph, state: &EvalState) {
    if state.do_stats {
        for op in &mut graph.operations {
            op.current_time = 0.0;
        }
    }
}
fn owner_id_node(graph: &Graph, op: OperationIndex) -> usize {
    graph.component_of(op).owner
}
pub fn is_metaball_object_operation(graph: &Graph, op: OperationIndex) -> bool {
    let id_node = owner_id_node(graph, op);
    graph.object_type.get(id_node).copied().flatten() == Some(OBJECT_TYPE_MBALL)
}
pub fn is_modifier_subframe_operation(graph: &Graph, op: OperationIndex) -> bool {
    let id_node = owner_id_node(graph, op);
    graph.modifiers.get(id_node)
        .map(|mods| mods.iter().any(|m| matches!(
            m, ModifierKind::FluidDomain | ModifierKind::DynamicPaintCanvas)))
        .unwrap_or(false)
}
pub fn need_evaluate_operation_at_stage(
    graph: &Graph,
    state: &mut EvalState,
    op: OperationIndex,
) -> bool {
    match state.stage {
        EvaluationStage::CopyOnEval => {
            graph.component_of(op).node_type == node_type::COPY_ON_EVAL
        }
        EvaluationStage::DynamicVisibility => {
            graph.operations[op].flag & operation_flag::AFFECTS_VISIBILITY != 0
        }
        EvaluationStage::ThreadedEvaluation => {
            if is_metaball_object_operation(graph, op)
                || is_modifier_subframe_operation(graph, op)
            {
                state.need_single_thread_pass = true;
                return false;
            }
            true
        }
        EvaluationStage::SingleThreadedWorkaround => true,
    }
}

/// Evaluate one operation through the caller's callback, clearing the
/// clear-on-eval flags afterwards.
pub fn evaluate_node<F>(graph: &mut Graph, op: OperationIndex, callback: &mut F)
where F: FnMut(OperationIndex) {
    debug_assert!(!graph.operations[op].is_noop());
    callback(op);
    graph.evaluated_order.push(op);
    graph.operations[op].flag &= !operation_flag::CLEAR_ON_EVAL;
}

/// Schedule a node if visible, tagged, parents done and stage-eligible.
/// Noop nodes clear their flags and immediately schedule children.
/// Returns operations ready to run (appended to `ready`).
pub fn schedule_node(
    graph: &mut Graph,
    state: &mut EvalState,
    op: OperationIndex,
    dec_parents: bool,
    ready: &mut VecDeque<OperationIndex>,
) {
    if !check_operation_node_visible(graph, state, op) {
        return;
    }
    if !graph.operations[op].needs_update() {
        return;
    }
    if dec_parents {
        debug_assert!(graph.operations[op].num_links_pending > 0);
        graph.operations[op].num_links_pending =
            graph.operations[op].num_links_pending.saturating_sub(1);
    }
    if graph.operations[op].num_links_pending != 0 {
        return;
    }
    if !need_evaluate_operation_at_stage(graph, state, op) {
        return;
    }
    if graph.operations[op].scheduled {
        return;
    }
    graph.operations[op].scheduled = true;
    if graph.operations[op].is_noop() {
        graph.operations[op].flag &= !operation_flag::CLEAR_ON_EVAL;
        schedule_children(graph, state, op, ready);
    } else {
        ready.push_back(op);
    }
}
pub fn schedule_children(
    graph: &mut Graph,
    state: &mut EvalState,
    op: OperationIndex,
    ready: &mut VecDeque<OperationIndex>,
) {
    let outlinks = graph.operations[op].outlinks.clone();
    for rel_index in outlinks {
        let rel = graph.relations[rel_index];
        if graph.operations[rel.to].scheduled {
            continue;
        }
        schedule_node(graph, state, rel.to, rel.flag & relation_flag::CYCLIC == 0, ready);
    }
}
pub fn schedule_graph(
    graph: &mut Graph,
    state: &mut EvalState,
    ready: &mut VecDeque<OperationIndex>,
) {
    for op in 0..graph.operations.len() {
        schedule_node(graph, state, op, false, ready);
    }
}

/// One stage: schedule everything eligible and drain it. Sequential here;
/// scheduling rules (pending parents, noop bypass, stage gating) match
/// the threaded version.
pub fn evaluate_stage<F>(
    graph: &mut Graph,
    state: &mut EvalState,
    stage: EvaluationStage,
    callback: &mut F,
) where F: FnMut(OperationIndex) {
    state.stage = stage;
    calculate_pending_parents_if_needed(graph, state);
    let mut ready = VecDeque::new();
    schedule_graph(graph, state, &mut ready);
    while let Some(op) = ready.pop_front() {
        evaluate_node(graph, op, callback);
        schedule_children(graph, state, op, &mut ready);
    }
}
pub fn evaluate_single_threaded_if_needed<F>(
    graph: &mut Graph,
    state: &mut EvalState,
    callback: &mut F,
) where F: FnMut(OperationIndex) {
    if !state.need_single_thread_pass {
        return;
    }
    evaluate_stage(graph, state, EvaluationStage::SingleThreadedWorkaround, callback);
}
pub fn ensure_view_layer(graph: &mut Graph) {
    if graph.scene_cow_expanded && graph.scene_cow_recalc & ID_RECALC_SYNC_TO_EVAL == 0 {
        return;
    }
    graph.view_layer_ensured += 1;
    graph.scene_cow_expanded = true;
}

/// Full refresh evaluation in stage order. `flush_visibility` runs after
/// the dynamic-visibility stage when animated visibility is present.
pub fn deg_evaluate_on_refresh<F, V>(
    graph: &mut Graph,
    do_stats: bool,
    callback: &mut F,
    flush_visibility: &mut V,
) where
    F: FnMut(OperationIndex),
    V: FnMut(&mut Graph),
{
    if graph.entry_tags.is_empty() {
        return;
    }
    static GLOBAL_UPDATE_COUNT: AtomicU64 = AtomicU64::new(0);
    graph.update_count = GLOBAL_UPDATE_COUNT.fetch_add(1, Ordering::SeqCst) + 1;
    graph.is_evaluating = true;
    ensure_view_layer(graph);
    let mut state = EvalState { do_stats, ..EvalState::default() };
    initialize_execution(graph, &state);
    evaluate_stage(graph, &mut state, EvaluationStage::CopyOnEval, callback);
    if graph.has_animated_visibility || graph.need_update_nodes_visibility {
        state.need_update_pending_parents = true;
        evaluate_stage(graph, &mut state, EvaluationStage::DynamicVisibility, callback);
        flush_visibility(graph);
        state.need_update_pending_parents = true;
    }
    evaluate_stage(graph, &mut state, EvaluationStage::ThreadedEvaluation, callback);
    evaluate_single_threaded_if_needed(graph, &mut state, callback);
    if state.do_stats {
        graph.stats_aggregated = true;
    }
    graph.entry_tags.clear();
    graph.tags_cleared = true;
    graph.is_evaluating = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_graph() -> Graph {
        // COW op 0 -> geometry op 1 -> noop op 2 -> op 3.
        let mut graph = Graph {
            entry_tags: vec![0],
            scene_cow_expanded: true,
            ..Graph::default()
        };
        graph.id_nodes.push(IdNode {
            id_orig: 1, components: vec![0, 1],
            is_visible_on_build: true, is_enabled_on_eval: true,
            ..IdNode::default()
        });
        graph.components.push(Component {
            owner: 0, node_type: node_type::COPY_ON_EVAL,
            operations: vec![0], affects_visible_id: true,
            ..Component::default()
        });
        graph.components.push(Component {
            owner: 0, node_type: node_type::GEOMETRY,
            operations: vec![1, 2, 3], affects_visible_id: true,
            ..Component::default()
        });
        for (owner, has_callback) in [(0, true), (1, true), (1, false), (1, true)] {
            graph.operations.push(Operation {
                owner,
                flag: operation_flag::NEEDS_UPDATE,
                has_callback,
                ..Operation::default()
            });
        }
        for (from, to) in [(0, 1), (1, 2), (2, 3)] {
            let rel = graph.relations.len();
            graph.relations.push(Relation { from, to, flag: 0 });
            graph.operations[from].outlinks.push(rel);
            graph.operations[to].inlinks.push(rel);
        }
        graph.object_type.push(Some(1));
        graph.modifiers.push(Vec::new());
        graph
    }
    #[test]
    fn stage_order_and_noop_bypass() {
        let mut graph = sample_graph();
        let mut ran = Vec::new();
        deg_evaluate_on_refresh(&mut graph, false, &mut |op| ran.push(op), &mut |_| {});
        assert_eq!(ran, vec![0, 1, 3]);
        assert!(graph.entry_tags.is_empty());
        assert!(!graph.is_evaluating);
        assert!(graph.operations.iter().all(|o| !o.needs_update()));
    }
    #[test]
    fn metaball_defers_to_single_thread() {
        let mut graph = sample_graph();
        graph.object_type[0] = Some(OBJECT_TYPE_MBALL);
        let mut ran = Vec::new();
        deg_evaluate_on_refresh(&mut graph, false, &mut |op| ran.push(op), &mut |_| {});
        // COW first, geometry ops in the single-threaded pass.
        assert_eq!(ran, vec![0, 1, 3]);
    }
    #[test]
    fn invisible_component_skipped_except_cow() {
        let mut graph = sample_graph();
        graph.components[1].affects_visible_id = false;
        let mut ran = Vec::new();
        deg_evaluate_on_refresh(&mut graph, false, &mut |op| ran.push(op), &mut |_| {});
        assert_eq!(ran, vec![0]);
    }
}
