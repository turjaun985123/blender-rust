//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_factory.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_factory.hh";
pub const ORIGINAL_LINES: usize = 47;
pub const STATUS: &str = "written";

pub type IdIndex = usize;

/// A node created by a factory, before graph wiring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedNode {
    pub node_type: i32,
    pub name: String,
    pub init_id: Option<IdIndex>,
    pub init_subdata: Option<String>,
}

/// Factory interface for one concrete node kind.
pub trait DepsNodeFactory {
    fn node_type(&self) -> i32;
    fn type_name(&self) -> &'static str;
    fn id_recalc_tag(&self) -> i32;
    fn create_node(&self, id: Option<IdIndex>, subdata: Option<&str>, name: &str) -> CreatedNode;
}

/// Static type information a concrete node kind publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    pub node_type: i32,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
}

/// Generic factory driven purely by a kind's static type info; the Rust
/// counterpart of the templated upstream implementation.
#[derive(Debug, Clone, Copy)]
pub struct DepsNodeFactoryImpl {
    pub typeinfo: TypeInfo,
}
impl DepsNodeFactoryImpl {
    pub const fn new(typeinfo: TypeInfo) -> Self { Self { typeinfo } }
}
impl DepsNodeFactory for DepsNodeFactoryImpl {
    fn node_type(&self) -> i32 { self.typeinfo.node_type }
    fn type_name(&self) -> &'static str { self.typeinfo.type_name }
    fn id_recalc_tag(&self) -> i32 { self.typeinfo.id_recalc_tag }
    fn create_node(&self, id: Option<IdIndex>, subdata: Option<&str>, name: &str) -> CreatedNode {
        CreatedNode {
            node_type: self.typeinfo.node_type,
            name: name.to_string(),
            init_id: id,
            init_subdata: subdata.map(|s| s.to_string()),
        }
    }
}

/// Registry indexed by node type; slots start empty.
#[derive(Debug, Clone)]
pub struct FactoryRegistry {
    slots: Vec<Option<DepsNodeFactoryImpl>>,
}
impl FactoryRegistry {
    pub fn new(num_types: usize) -> Self {
        Self { slots: vec![None; num_types] }
    }
    pub fn register_node_typeinfo(&mut self, factory: DepsNodeFactoryImpl) {
        let index = factory.node_type() as usize;
        assert!(index < self.slots.len(), "node type out of registry range");
        self.slots[index] = Some(factory);
    }
    pub fn type_get_factory(&self, node_type: i32) -> Option<&DepsNodeFactoryImpl> {
        self.slots.get(node_type as usize).and_then(|s| s.as_ref())
    }
    pub fn registered_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_and_create() {
        let mut reg = FactoryRegistry::new(32);
        assert!(reg.type_get_factory(7).is_none());
        reg.register_node_typeinfo(DepsNodeFactoryImpl::new(TypeInfo {
            node_type: 7, type_name: "Geometry Component", id_recalc_tag: 2,
        }));
        let factory = reg.type_get_factory(7).unwrap();
        assert_eq!(factory.type_name(), "Geometry Component");
        assert_eq!(factory.id_recalc_tag(), 2);
        let node = factory.create_node(Some(3), None, "");
        assert_eq!(node.node_type, 7);
        assert_eq!(node.init_id, Some(3));
        assert_eq!(reg.registered_count(), 1);
    }
}
