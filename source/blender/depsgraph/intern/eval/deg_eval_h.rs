//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval.h";
pub const ORIGINAL_LINES: usize = 26;
pub const STATUS: &str = "written";

pub type GraphId = u64;

/// Evaluation entry point declared by this header. The graph value is
/// modelled by the trait so the declaration stays usable without the
/// full graph type.
pub trait EvaluableGraph {
    fn entry_tags_empty(&self) -> bool;
    fn evaluate_on_refresh(&mut self);
}

/// Refresh evaluation: nothing to do when no entry tags are pending.
pub fn deg_evaluate_on_refresh<G: EvaluableGraph>(graph: &mut G) -> bool {
    if graph.entry_tags_empty() {
        return false;
    }
    graph.evaluate_on_refresh();
    true
}

#[derive(Debug, Default)]
pub struct RefreshState {
    pub pending_entry_tags: usize,
    pub evaluations: usize,
}
impl EvaluableGraph for RefreshState {
    fn entry_tags_empty(&self) -> bool { self.pending_entry_tags == 0 }
    fn evaluate_on_refresh(&mut self) {
        self.evaluations += 1;
        self.pending_entry_tags = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn early_out_without_tags() {
        let mut state = RefreshState::default();
        assert!(!deg_evaluate_on_refresh(&mut state));
        state.pending_entry_tags = 3;
        assert!(deg_evaluate_on_refresh(&mut state));
        assert_eq!(state.evaluations, 1);
    }
}
