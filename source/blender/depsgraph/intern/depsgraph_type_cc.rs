//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_type.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_type.cc";
pub const ORIGINAL_LINES: usize = 43;
pub const STATUS: &str = "written";

/// Which family of node types a registration step installs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeTypeFamily {
    Base,
    Component,
    Operation,
}

/// Records which node-type families have been registered. Upstream keeps
/// this in a global factory table; a value type keeps it testable.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NodeTypeRegistry {
    registered: Vec<NodeTypeFamily>,
}
impl NodeTypeRegistry {
    pub fn register(&mut self, family: NodeTypeFamily) {
        if !self.registered.contains(&family) {
            self.registered.push(family);
        }
    }
    pub fn is_registered(&self, family: NodeTypeFamily) -> bool {
        self.registered.contains(&family)
    }
    pub fn registered(&self) -> &[NodeTypeFamily] { &self.registered }
    pub fn clear(&mut self) { self.registered.clear(); }
}

/// Register base, component and operation node types, in that order.
pub fn deg_register_node_types(registry: &mut NodeTypeRegistry) {
    registry.register(NodeTypeFamily::Base);
    registry.register(NodeTypeFamily::Component);
    registry.register(NodeTypeFamily::Operation);
}
/// Upstream freeing is a no-op (factories are static); mirror that, but
/// still allow a registry value to be reset by its owner.
pub fn deg_free_node_types(_registry: &mut NodeTypeRegistry) {}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub lmask: u64,
    pub pmask: u64,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DegCustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}
impl From<&CustomDataMeshMasks> for DegCustomDataMeshMasks {
    fn from(other: &CustomDataMeshMasks) -> Self {
        Self {
            vert_mask: other.vmask,
            edge_mask: other.emask,
            face_mask: other.fmask,
            loop_mask: other.lmask,
            poly_mask: other.pmask,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_order() {
        let mut r = NodeTypeRegistry::default();
        deg_register_node_types(&mut r);
        assert_eq!(
            r.registered(),
            &[NodeTypeFamily::Base, NodeTypeFamily::Component, NodeTypeFamily::Operation]
        );
        deg_register_node_types(&mut r);
        assert_eq!(r.registered().len(), 3);
        deg_free_node_types(&mut r);
        assert_eq!(r.registered().len(), 3);
    }
    #[test]
    fn mask_conversion() {
        let dna = CustomDataMeshMasks { vmask: 1, emask: 2, fmask: 4, lmask: 8, pmask: 16 };
        let m = DegCustomDataMeshMasks::from(&dna);
        assert_eq!((m.vert_mask, m.edge_mask, m.face_mask, m.loop_mask, m.poly_mask),
                   (1, 2, 4, 8, 16));
    }
}
