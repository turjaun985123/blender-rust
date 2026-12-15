//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_visibility.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_visibility.h";
pub const ORIGINAL_LINES: usize = 34;
pub const STATUS: &str = "written";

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
pub const DEPSOP_FLAG_MUTE: i32 = 1 << 5;

/// Whether an object is enabled for evaluation in this mode.
pub fn object_is_enabled(
    mode: EvaluationMode,
    use_visibility_optimization: bool,
    base_flag: i32,
) -> bool {
    let required = match mode {
        EvaluationMode::Viewport => base_flag::ENABLED_VIEWPORT,
        EvaluationMode::Render => base_flag::ENABLED_RENDER,
    };
    !use_visibility_optimization || base_flag & required != 0
}
pub fn modifier_is_enabled(
    mode: EvaluationMode,
    use_visibility_optimization: bool,
    modifier_mode_flags: i32,
) -> bool {
    let required = match mode {
        EvaluationMode::Viewport => modifier_mode::REALTIME,
        EvaluationMode::Render => modifier_mode::RENDER,
    };
    !use_visibility_optimization || modifier_mode_flags & required != 0
}

/// Graph surface for the visibility declarations.
pub trait VisibilityGraph {
    fn evaluate_object_node_visibility(&mut self, id_node: usize);
    fn evaluate_object_modifiers_mode_node_visibility(&mut self, id_node: usize);
    fn flush_visibility_flags(&mut self);
    fn need_update_nodes_visibility(&self) -> bool;
}
pub fn deg_graph_flush_visibility_flags_if_needed<G: VisibilityGraph>(graph: &mut G) -> bool {
    if !graph.need_update_nodes_visibility() {
        return false;
    }
    graph.flush_visibility_flags();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enabled_rules() {
        assert!(object_is_enabled(EvaluationMode::Viewport, false, 0));
        assert!(!object_is_enabled(EvaluationMode::Viewport, true, 0));
        assert!(object_is_enabled(
            EvaluationMode::Render, true, base_flag::ENABLED_RENDER));
        assert!(modifier_is_enabled(
            EvaluationMode::Viewport, true, modifier_mode::REALTIME));
        assert!(!modifier_is_enabled(
            EvaluationMode::Render, true, modifier_mode::REALTIME));
    }
}
