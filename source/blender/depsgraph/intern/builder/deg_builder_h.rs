//! Base builder class declaration: shared state (main, graph,
//! cache, dynamic-override context) and the virtual queries every
//! builder answers, plus graph membership helpers.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder.h";
pub const ORIGINAL_LINES: usize = 78;
pub const STATUS: &str = "written-partial: DNA Base/Object/ModifierData/bPoseChannel and dynoverride context modelled as local records; query logic in the .cc port";

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum EvaluationMode {
    #[default]
    Viewport = 0,
    Render = 1,
}

// Base flags (DNA_layer_types.h).
pub const BASE_ENABLED_VIEWPORT: i32 = 1 << 6;
pub const BASE_ENABLED_RENDER: i32 = 1 << 7;

pub const OB_ARMATURE: i16 = 25;

#[derive(Clone, Debug, Default)]
pub struct Base {
    pub object: u64,
    pub flag: i32,
    /// Original base's object (undo/rebuild indirection upstream).
    pub base_orig_object: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ObjectInfo {
    pub id: u64,
    pub object_type: i16,
    pub data_id: u64,
    pub pose_bones: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ModifierInfo {
    pub data: usize,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannelInfo {
    pub name: String,
    pub bone_segments: i32,
    pub has_bone: bool,
}

/// Animated-property lookup surface the builder queries.
pub trait AnimatedPropertyCache {
    fn is_property_animated(&mut self, owner_id: u64, data: usize, property: &str) -> bool;
}

#[derive(Clone, Debug, Default)]
pub struct SimpleCache {
    pub animated: HashSet<(u64, usize, String)>,
}
impl AnimatedPropertyCache for SimpleCache {
    fn is_property_animated(&mut self, owner_id: u64, data: usize, property: &str) -> bool {
        self.animated.contains(&(owner_id, data, property.to_string()))
    }
}

#[derive(Clone, Debug, Default)]
pub struct GraphState {
    pub mode: EvaluationMode,
    pub use_visibility_optimization: bool,
    /// ID nodes present, and whether each has a base.
    pub id_nodes: HashMap<u64, bool>,
}

pub fn check_id_in_depsgraph(graph: &GraphState, id_orig: u64) -> bool {
    graph.id_nodes.contains_key(&id_orig)
}
pub fn check_base_in_depsgraph(graph: &GraphState, base: &Base) -> bool {
    graph.id_nodes.get(&base.base_orig_object).copied().unwrap_or(false)
}

/// Shared builder context. `dynamic_override_ctx` is shared
/// ownership, as upstream.
pub struct DepsgraphBuilder<C: AnimatedPropertyCache> {
    pub main_id: u64,
    pub graph: GraphState,
    pub cache: C,
    pub dynamic_override_ctx: Option<Arc<()>>,
}

impl<C: AnimatedPropertyCache> DepsgraphBuilder<C> {
    pub fn new(main_id: u64, graph: GraphState, cache: C) -> Self {
        Self { main_id, graph, cache, dynamic_override_ctx: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership_helpers() {
        let mut graph = GraphState::default();
        graph.id_nodes.insert(10, true);
        graph.id_nodes.insert(11, false);
        assert!(check_id_in_depsgraph(&graph, 10));
        assert!(!check_id_in_depsgraph(&graph, 12));
        let base = Base { object: 10, flag: 0, base_orig_object: 10 };
        assert!(check_base_in_depsgraph(&graph, &base));
        let base = Base { base_orig_object: 11, ..base };
        assert!(!check_base_in_depsgraph(&graph, &base));
    }

    #[test]
    fn constants() {
        assert_eq!(BASE_ENABLED_VIEWPORT, 64);
        assert_eq!(BASE_ENABLED_RENDER, 128);
        assert_eq!(OB_ARMATURE, 25);
    }
}
