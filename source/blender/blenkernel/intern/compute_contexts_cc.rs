//! Rust port of upstream `compute_contexts.cc` (Blender, GPL-2.0-or-later).
//! A compute context identifies where node evaluation happens: a chain of
//! nested scopes (data-block, modifier, node, zone) whose hash keys caches.
//! Self-contained: parents are arena indices, hash is deterministic FNV-1a
//! over parent hash + kind tag + payload, mirroring
//! `ComputeContextHash::from(parent, "TAG", payload...)`.
//! Named omissions: exact upstream BLI hash values (equality semantics kept);
//! depsgraph original-ID resolution is caller-supplied `orig_session_uid`.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/compute_contexts.cc";
pub const ORIGINAL_LINES: u32 = 444;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub type ContextId = usize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ComputeContextHash(pub u64);

fn mix(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

impl ComputeContextHash {
    pub fn from_parts(parent: Option<Self>, tag: &str, payload: &[u64]) -> Self {
        let mut h = mix(0xcbf2_9ce4_8422_2325, &parent.map_or(0, |p| p.0).to_le_bytes());
        h = mix(h, tag.as_bytes());
        for v in payload {
            h = mix(h, &v.to_le_bytes());
        }
        Self(h)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClosureSourceLocation {
    pub tree: u64,
    pub closure_output_node_id: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContextKind {
    DataBlock { orig_session_uid: u32, id_name: Option<String> },
    GeometryNodesModifier { modifier_uid: i32, modifier_name: Option<String> },
    SceneCompositorEffect { effect_name: String },
    Node { node_id: i32, node_label: Option<String> },
    GroupNode { node_id: i32, node_label: Option<String> },
    SimulationZone { output_node_id: i32 },
    RepeatZone { output_node_id: i32, iteration: i32 },
    ForeachGeometryElementZone { output_node_id: i32, index: i32 },
    EvaluateClosure {
        node_id: i32,
        node_label: Option<String>,
        closure_source: Option<ClosureSourceLocation>,
    },
    ClosureToList { node_id: i32, list_index: i32 },
    Operator { tree_name: Option<String> },
    Shader { tree_name: Option<String> },
}

impl ContextKind {
    fn tag_payload(&self) -> (&'static str, Vec<u64>) {
        let i = |v: i32| v as i64 as u64;
        match self {
            Self::DataBlock { orig_session_uid, .. } => ("DATABLOCK", vec![*orig_session_uid as u64]),
            Self::GeometryNodesModifier { modifier_uid, .. } => ("MODIFIER", vec![i(*modifier_uid)]),
            Self::SceneCompositorEffect { effect_name } => (
                "SCENE_COMPOSITOR_EFFECT",
                vec![mix(0xcbf2_9ce4_8422_2325, effect_name.as_bytes())],
            ),
            Self::Node { node_id, .. }
            | Self::GroupNode { node_id, .. }
            | Self::EvaluateClosure { node_id, .. } => ("NODE", vec![i(*node_id)]),
            Self::SimulationZone { output_node_id } => ("SIM_ZONE", vec![i(*output_node_id)]),
            Self::RepeatZone { output_node_id, iteration } => {
                ("REPEAT_ZONE", vec![i(*output_node_id), i(*iteration)])
            }
            Self::ForeachGeometryElementZone { output_node_id, index } => {
                ("FOREACH_GEOMETRY_ELEMENT", vec![i(*output_node_id), i(*index)])
            }
            Self::ClosureToList { node_id, list_index } => {
                ("CLOSURE_TO_LIST", vec![i(*node_id), i(*list_index)])
            }
            Self::Operator { .. } => ("OPERATOR", vec![]),
            Self::Shader { .. } => ("SHADER", vec![]),
        }
    }

    /// Mirrors `print_current_in_line`.
    pub fn print_current_in_line(&self) -> String {
        match self {
            Self::DataBlock { orig_session_uid, id_name } => match id_name {
                Some(n) => format!("DataBlock: {orig_session_uid} {n}"),
                None => format!("DataBlock: {orig_session_uid}"),
            },
            Self::GeometryNodesModifier { modifier_name, .. } => modifier_name
                .as_ref()
                .map_or_else(String::new, |n| format!("Modifier: {n}")),
            Self::SceneCompositorEffect { effect_name } => {
                format!("Scene Compositor Effect: {effect_name}")
            }
            Self::Node { node_id, node_label }
            | Self::GroupNode { node_id, node_label }
            | Self::EvaluateClosure { node_id, node_label, .. } => match node_label {
                Some(l) => format!("Node: {l}"),
                None => format!("Node ID: {node_id}"),
            },
            Self::SimulationZone { output_node_id } => {
                format!("Simulation Zone ID: {output_node_id}")
            }
            Self::RepeatZone { output_node_id, iteration } => {
                format!("Repeat Zone ID: {output_node_id}, Iteration: {iteration}")
            }
            Self::ForeachGeometryElementZone { output_node_id, .. } => {
                format!("Foreach Geometry Element Zone ID: {output_node_id}")
            }
            Self::ClosureToList { node_id, list_index } => {
                format!("Closure to List ID: {node_id}, List Index: {list_index}")
            }
            Self::Operator { .. } => "Operator".into(),
            Self::Shader { tree_name } => match tree_name {
                Some(n) => format!("Shader {n}"),
                None => "Shader ".into(),
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct ComputeContext {
    pub parent: Option<ContextId>,
    pub kind: ContextKind,
    pub hash: ComputeContextHash,
}

#[derive(Default)]
pub struct ContextArena {
    contexts: Vec<ComputeContext>,
}

impl ContextArena {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get(&self, id: ContextId) -> &ComputeContext {
        &self.contexts[id]
    }
    pub fn len(&self) -> usize {
        self.contexts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.contexts.is_empty()
    }

    /// Uncached creation (`for_any_uncached` upstream).
    pub fn push(&mut self, parent: Option<ContextId>, kind: ContextKind) -> ContextId {
        let parent_hash = parent.map(|p| self.contexts[p].hash);
        let (tag, payload) = kind.tag_payload();
        let hash = ComputeContextHash::from_parts(parent_hash, tag, &payload);
        self.contexts.push(ComputeContext { parent, kind, hash });
        self.contexts.len() - 1
    }

    pub fn ancestors(&self, mut id: ContextId) -> Vec<ContextId> {
        let mut out = Vec::new();
        while let Some(parent) = self.contexts[id].parent {
            out.push(parent);
            id = parent;
        }
        out
    }

    pub fn print_chain(&self, id: ContextId) -> String {
        let mut chain = vec![id];
        chain.extend(self.ancestors(id));
        chain.reverse();
        chain
            .iter()
            .map(|&c| self.contexts[c].kind.print_current_in_line())
            .collect::<Vec<_>>()
            .join(" > ")
    }

    /// `EvaluateClosureComputeContext::is_recursive`; unknown source
    /// locations cannot be judged and yield `false`, as upstream.
    pub fn closure_is_recursive(&self, id: ContextId) -> bool {
        let source = match &self.contexts[id].kind {
            ContextKind::EvaluateClosure { closure_source, .. } => *closure_source,
            _ => return false,
        };
        let Some(source) = source else { return false };
        self.ancestors(id).iter().any(|&a| {
            matches!(
                &self.contexts[a].kind,
                ContextKind::EvaluateClosure { closure_source: Some(other), .. }
                    if *other == source
            )
        })
    }
}

/// Mirrors `ComputeContextCache`: identical (parent, key) requests reuse
/// the same context instead of allocating a new one.
#[derive(Default)]
pub struct ComputeContextCache {
    pub arena: ContextArena,
    data_block: HashMap<(Option<ContextId>, u32), ContextId>,
    modifier: HashMap<(Option<ContextId>, i32), ContextId>,
    compositor_effect: HashMap<(Option<ContextId>, String), ContextId>,
    operator: HashMap<Option<ContextId>, ContextId>,
    shader: HashMap<Option<ContextId>, ContextId>,
    group_node: HashMap<(Option<ContextId>, i32), ContextId>,
    simulation_zone: HashMap<(Option<ContextId>, i32), ContextId>,
    repeat_zone: HashMap<(Option<ContextId>, i32, i32), ContextId>,
    foreach_zone: HashMap<(Option<ContextId>, i32, i32), ContextId>,
    evaluate_closure: HashMap<(Option<ContextId>, i32), ContextId>,
}

impl ComputeContextCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_data_block(
        &mut self,
        parent: Option<ContextId>,
        orig_session_uid: u32,
        id_name: Option<String>,
    ) -> ContextId {
        if let Some(&id) = self.data_block.get(&(parent, orig_session_uid)) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::DataBlock { orig_session_uid, id_name });
        self.data_block.insert((parent, orig_session_uid), id);
        id
    }

    pub fn for_geometry_nodes_modifier(
        &mut self,
        parent: Option<ContextId>,
        modifier_uid: i32,
        modifier_name: Option<String>,
    ) -> ContextId {
        if let Some(&id) = self.modifier.get(&(parent, modifier_uid)) {
            return id;
        }
        let id = self.arena.push(
            parent,
            ContextKind::GeometryNodesModifier { modifier_uid, modifier_name },
        );
        self.modifier.insert((parent, modifier_uid), id);
        id
    }

    pub fn for_scene_compositor_effect(
        &mut self,
        parent: Option<ContextId>,
        effect_name: &str,
    ) -> ContextId {
        let key = (parent, effect_name.to_string());
        if let Some(&id) = self.compositor_effect.get(&key) {
            return id;
        }
        let id = self.arena.push(
            parent,
            ContextKind::SceneCompositorEffect { effect_name: effect_name.into() },
        );
        self.compositor_effect.insert(key, id);
        id
    }

    pub fn for_operator(&mut self, parent: Option<ContextId>, tree_name: Option<String>) -> ContextId {
        if let Some(&id) = self.operator.get(&parent) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::Operator { tree_name });
        self.operator.insert(parent, id);
        id
    }

    pub fn for_shader(&mut self, parent: Option<ContextId>, tree_name: Option<String>) -> ContextId {
        if let Some(&id) = self.shader.get(&parent) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::Shader { tree_name });
        self.shader.insert(parent, id);
        id
    }

    pub fn for_group_node(
        &mut self,
        parent: Option<ContextId>,
        node_id: i32,
        node_label: Option<String>,
    ) -> ContextId {
        if let Some(&id) = self.group_node.get(&(parent, node_id)) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::GroupNode { node_id, node_label });
        self.group_node.insert((parent, node_id), id);
        id
    }

    pub fn for_simulation_zone(&mut self, parent: Option<ContextId>, output_node_id: i32) -> ContextId {
        if let Some(&id) = self.simulation_zone.get(&(parent, output_node_id)) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::SimulationZone { output_node_id });
        self.simulation_zone.insert((parent, output_node_id), id);
        id
    }

    pub fn for_repeat_zone(
        &mut self,
        parent: Option<ContextId>,
        output_node_id: i32,
        iteration: i32,
    ) -> ContextId {
        let key = (parent, output_node_id, iteration);
        if let Some(&id) = self.repeat_zone.get(&key) {
            return id;
        }
        let id = self.arena.push(parent, ContextKind::RepeatZone { output_node_id, iteration });
        self.repeat_zone.insert(key, id);
        id
    }

    pub fn for_foreach_geometry_element_zone(
        &mut self,
        parent: Option<ContextId>,
        output_node_id: i32,
        index: i32,
    ) -> ContextId {
        let key = (parent, output_node_id, index);
        if let Some(&id) = self.foreach_zone.get(&key) {
            return id;
        }
        let id = self.arena.push(
            parent,
            ContextKind::ForeachGeometryElementZone { output_node_id, index },
        );
        self.foreach_zone.insert(key, id);
        id
    }

    pub fn for_evaluate_closure(
        &mut self,
        parent: Option<ContextId>,
        node_id: i32,
        node_label: Option<String>,
        closure_source: Option<ClosureSourceLocation>,
    ) -> ContextId {
        if let Some(&id) = self.evaluate_closure.get(&(parent, node_id)) {
            return id;
        }
        let id = self.arena.push(
            parent,
            ContextKind::EvaluateClosure { node_id, node_label, closure_source },
        );
        self.evaluate_closure.insert((parent, node_id), id);
        id
    }

    pub fn node_context(
        &mut self,
        parent: Option<ContextId>,
        node_id: i32,
        node_label: Option<String>,
    ) -> ContextId {
        self.arena.push(parent, ContextKind::Node { node_id, node_label })
    }

    pub fn closure_to_list_context(
        &mut self,
        parent: Option<ContextId>,
        node_id: i32,
        list_index: i32,
    ) -> ContextId {
        self.arena.push(parent, ContextKind::ClosureToList { node_id, list_index })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_reuses_contexts() {
        let mut cache = ComputeContextCache::new();
        let a = cache.for_data_block(None, 42, Some("OBCube".into()));
        assert_eq!(a, cache.for_data_block(None, 42, None));
        let m = cache.for_geometry_nodes_modifier(Some(a), 7, None);
        assert_eq!(m, cache.for_geometry_nodes_modifier(Some(a), 7, None));
        assert_ne!(cache.arena.get(a).hash, cache.arena.get(m).hash);
    }

    #[test]
    fn hash_depends_on_parent_and_payload() {
        let mut cache = ComputeContextCache::new();
        let root = cache.for_operator(None, None);
        let r0 = cache.for_repeat_zone(Some(root), 5, 0);
        let r1 = cache.for_repeat_zone(Some(root), 5, 1);
        assert_ne!(cache.arena.get(r0).hash, cache.arena.get(r1).hash);
        let other = cache.for_shader(None, None);
        let r0b = cache.for_repeat_zone(Some(other), 5, 0);
        assert_ne!(cache.arena.get(r0).hash, cache.arena.get(r0b).hash);
    }

    #[test]
    fn recursive_closure_detection() {
        let mut cache = ComputeContextCache::new();
        let src = ClosureSourceLocation { tree: 9, closure_output_node_id: 3 };
        let outer = cache.for_evaluate_closure(None, 1, None, Some(src));
        let inner = cache.for_evaluate_closure(Some(outer), 2, None, Some(src));
        assert!(cache.arena.closure_is_recursive(inner));
        assert!(!cache.arena.closure_is_recursive(outer));
        let unknown = cache.for_evaluate_closure(Some(outer), 4, None, None);
        assert!(!cache.arena.closure_is_recursive(unknown));
    }

    #[test]
    fn print_chain_root_first() {
        let mut cache = ComputeContextCache::new();
        let db = cache.for_data_block(None, 1, Some("SCScene".into()));
        let fx = cache.for_scene_compositor_effect(Some(db), "Glow");
        assert_eq!(
            cache.arena.print_chain(fx),
            "DataBlock: 1 SCScene > Scene Compositor Effect: Glow"
        );
    }
}
