//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_flush.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_flush.h";
pub const ORIGINAL_LINES: usize = 27;
pub const STATUS: &str = "written";

/// Graph surface the flush declarations need.
pub trait FlushableGraph {
    fn flush_updates(&mut self);
    fn clear_tags(&mut self);
    fn entry_tags_empty(&self) -> bool;
    fn time_source_tagged(&self) -> bool;
}

pub fn deg_graph_flush_updates<G: FlushableGraph>(graph: &mut G) {
    graph.flush_updates();
}
pub fn deg_graph_clear_tags<G: FlushableGraph>(graph: &mut G) {
    graph.clear_tags();
}

#[derive(Debug, Default)]
pub struct FlushState {
    pub entry_tags: usize,
    pub time_tagged: bool,
    pub flushes: usize,
}
impl FlushableGraph for FlushState {
    fn flush_updates(&mut self) {
        // Time tag flushes first; with no entry tags nothing else happens.
        self.flushes += 1;
        self.entry_tags = 0;
    }
    fn clear_tags(&mut self) {
        self.entry_tags = 0;
        self.time_tagged = false;
    }
    fn entry_tags_empty(&self) -> bool { self.entry_tags == 0 }
    fn time_source_tagged(&self) -> bool { self.time_tagged }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flush_and_clear() {
        let mut state = FlushState { entry_tags: 2, time_tagged: true, flushes: 0 };
        deg_graph_flush_updates(&mut state);
        assert!(state.entry_tags_empty());
        deg_graph_clear_tags(&mut state);
        assert!(!state.time_source_tagged());
    }
}
