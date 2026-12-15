//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_factory.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_factory.cc";
pub const ORIGINAL_LINES: usize = 30;
pub const STATUS: &str = "written";

use std::sync::Mutex;

/// Number of node types (upstream `NodeType::NUM_TYPES`).
pub const NUM_NODE_TYPES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactoryInfo {
    pub node_type: i32,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
}

/// Global type registry: one slot per node type, empty until registered.
pub struct NodeTypeRegistry {
    slots: Vec<Option<FactoryInfo>>,
}
impl NodeTypeRegistry {
    pub fn new() -> Self { Self { slots: vec![None; NUM_NODE_TYPES] } }
    pub fn register_node_typeinfo(&mut self, factory: FactoryInfo) {
        let index = factory.node_type as usize;
        assert!(index < NUM_NODE_TYPES, "node type out of range");
        self.slots[index] = Some(factory);
    }
    pub fn type_get_factory(&self, node_type: i32) -> Option<FactoryInfo> {
        if node_type < 0 { return None; }
        self.slots.get(node_type as usize).copied().flatten()
    }
    pub fn registered_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }
    pub fn clear(&mut self) {
        for slot in &mut self.slots { *slot = None; }
    }
}
impl Default for NodeTypeRegistry {
    fn default() -> Self { Self::new() }
}

static REGISTRY: Mutex<Option<NodeTypeRegistry>> = Mutex::new(None);
fn with_registry<R>(f: impl FnOnce(&mut NodeTypeRegistry) -> R) -> R {
    let mut guard = REGISTRY.lock().unwrap();
    f(guard.get_or_insert_with(NodeTypeRegistry::new))
}
pub fn register_node_typeinfo(factory: FactoryInfo) {
    with_registry(|r| r.register_node_typeinfo(factory));
}
pub fn type_get_factory(node_type: i32) -> Option<FactoryInfo> {
    with_registry(|r| r.type_get_factory(node_type))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_slots() {
        let mut reg = NodeTypeRegistry::new();
        assert_eq!(reg.type_get_factory(7), None);
        reg.register_node_typeinfo(FactoryInfo {
            node_type: 7, type_name: "Geometry Component", id_recalc_tag: 2,
        });
        assert_eq!(reg.type_get_factory(7).unwrap().type_name, "Geometry Component");
        assert_eq!(reg.type_get_factory(-1), None);
        assert_eq!(reg.type_get_factory(10_000), None);
        assert_eq!(reg.registered_count(), 1);
        reg.clear();
        assert_eq!(reg.registered_count(), 0);
    }
}
