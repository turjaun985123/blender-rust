//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_factory_impl.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_factory_impl.hh";
pub const ORIGINAL_LINES: usize = 47;
pub const STATUS: &str = "written";

pub type IdIndex = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    pub node_type: i32,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
}

/// A concrete node kind: publishes static type info and knows how to
/// initialise itself from an ID plus optional sub-data (e.g. bone name).
pub trait NodeKind: Default {
    const TYPEINFO: TypeInfo;
    fn set_type_and_name(&mut self, node_type: i32, name: &str);
    fn init(&mut self, id: Option<IdIndex>, subdata: Option<&str>);
}

/// Templated factory: every answer comes from the kind's type info, and
/// creation is default-construct, stamp type/name, then initialise.
#[derive(Debug, Clone, Copy, Default)]
pub struct DepsNodeFactoryImpl<T> {
    marker: std::marker::PhantomData<T>,
}
impl<T: NodeKind> DepsNodeFactoryImpl<T> {
    pub fn new() -> Self { Self { marker: std::marker::PhantomData } }
    pub fn node_type(&self) -> i32 { T::TYPEINFO.node_type }
    pub fn type_name(&self) -> &'static str { T::TYPEINFO.type_name }
    pub fn id_recalc_tag(&self) -> i32 { T::TYPEINFO.id_recalc_tag }
    pub fn create_node(&self, id: Option<IdIndex>, subdata: Option<&str>, name: &str) -> T {
        let mut node = T::default();
        node.set_type_and_name(self.node_type(), name);
        node.init(id, subdata);
        node
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct BoneNode {
        node_type: i32,
        name: String,
        bone: Option<String>,
    }
    impl NodeKind for BoneNode {
        const TYPEINFO: TypeInfo = TypeInfo {
            node_type: 20, type_name: "Bone Component", id_recalc_tag: 2,
        };
        fn set_type_and_name(&mut self, node_type: i32, name: &str) {
            self.node_type = node_type;
            self.name = name.to_string();
        }
        fn init(&mut self, _id: Option<IdIndex>, subdata: Option<&str>) {
            self.bone = subdata.map(|s| s.to_string());
        }
    }
    #[test]
    fn factory_creates_initialised_node() {
        let factory = DepsNodeFactoryImpl::<BoneNode>::new();
        assert_eq!(factory.node_type(), 20);
        assert_eq!(factory.type_name(), "Bone Component");
        assert_eq!(factory.id_recalc_tag(), 2);
        let node = factory.create_node(Some(1), Some("Arm"), "Arm");
        assert_eq!(node.node_type, 20);
        assert_eq!(node.bone.as_deref(), Some("Arm"));
    }
}
