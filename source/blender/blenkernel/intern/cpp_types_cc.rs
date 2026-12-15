//! Rust port of upstream Blender file `source/blender/blenkernel/intern/cpp_types.cc` (commit 7d892b4e).
//! One-time registration of the C++-type descriptors blenkernel/nodes code
//! looks up by type identity. Here type identity is the registered name
//! (the self-contained stand-in for `BLI_CPP_TYPE_REGISTER`'s typeid key);
//! the registered set and flags match upstream exactly, including the
//! OpenVDB-gated volume-grid types (behind `with_openvdb`).
use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/cpp_types.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written-partial: type identity is the registered name string instead of C++ typeid/template instantiation; register_cpp_types() basic-type pre-registration (BLI) represented as a flag, its type list lives in blenlib";

/// `CPPTypeFlags` (BLI_cpp_type.hh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CppTypeFlags(pub u8);
impl CppTypeFlags {
    pub const NONE: Self = Self(0);
    pub const HASHABLE: Self = Self(1 << 0);
    pub const PRINTABLE: Self = Self(1 << 1);
    pub const EQUALITY_COMPARABLE: Self = Self(1 << 2);
    pub const IDENTITY_DEFAULT_VALUE: Self = Self(1 << 3);
    pub const BASIC_TYPE: Self =
        Self(Self::HASHABLE.0 | Self::PRINTABLE.0 | Self::EQUALITY_COMPARABLE.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for CppTypeFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// One registered type descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CppType {
    pub name: &'static str,
    pub flags: CppTypeFlags,
}

/// Registry mirroring the process-global CPPType table.
#[derive(Clone, Debug, Default)]
pub struct CppTypeRegistry {
    types: Vec<CppType>,
    basic_types_registered: bool,
}
impl CppTypeRegistry {
    pub fn new() -> Self { Self::default() }
    /// `register_cpp_types()` (BLI): basic scalar/vector types; recorded
    /// here, the descriptors themselves belong to the blenlib port.
    pub fn register_cpp_types(&mut self) { self.basic_types_registered = true; }
    pub fn basic_types_registered(&self) -> bool { self.basic_types_registered }
    /// `BLI_CPP_TYPE_REGISTER`: re-registering a name replaces its flags
    /// in place (upstream asserts uniqueness).
    pub fn register(&mut self, name: &'static str, flags: CppTypeFlags) {
        if let Some(slot) = self.types.iter_mut().find(|t| t.name == name) {
            slot.flags = flags;
        } else {
            self.types.push(CppType { name, flags });
        }
    }
    pub fn get(&self, name: &str) -> Option<CppType> {
        self.types.iter().find(|t| t.name == name).copied()
    }
    pub fn types(&self) -> &[CppType] { &self.types }
    pub fn len(&self) -> usize { self.types.len() }
    pub fn is_empty(&self) -> bool { self.types.is_empty() }
}

const FIELD_INNERS: &[&str] = &[
    "float", "float2", "float3", "float4", "int", "int2", "bool", "int8_t",
    "short2", "ColorGeometry4f", "ColorGeometry4b", "math::Quaternion",
    "float4x4", "nodes::MenuValue", "std::string",
];

macro_rules! name_table {
    ($fn_name:ident, $prefix:literal) => {
        fn $fn_name(inner: &str) -> &'static str {
            match inner {
                "float" => concat!($prefix, "<float>"),
                "float2" => concat!($prefix, "<float2>"),
                "float3" => concat!($prefix, "<float3>"),
                "float4" => concat!($prefix, "<float4>"),
                "int" => concat!($prefix, "<int>"),
                "int2" => concat!($prefix, "<int2>"),
                "bool" => concat!($prefix, "<bool>"),
                "int8_t" => concat!($prefix, "<int8_t>"),
                "short2" => concat!($prefix, "<short2>"),
                "ColorGeometry4f" => concat!($prefix, "<ColorGeometry4f>"),
                "ColorGeometry4b" => concat!($prefix, "<ColorGeometry4b>"),
                "math::Quaternion" => concat!($prefix, "<math::Quaternion>"),
                "float4x4" => concat!($prefix, "<float4x4>"),
                "nodes::MenuValue" => concat!($prefix, "<nodes::MenuValue>"),
                "std::string" => concat!($prefix, "<std::string>"),
                _ => concat!($prefix, "<?>"),
            }
        }
    };
}
name_table!(field_name, "fn::Field");
name_table!(list_name, "nodes::ListPtr");

/// The exact registration list of `BKE_cpp_types_init`, in upstream order.
/// `with_openvdb` corresponds to the `WITH_OPENVDB` build flag.
pub fn register_bke_cpp_types(reg: &mut CppTypeRegistry, with_openvdb: bool) {
    use CppTypeFlags as F;
    reg.register_cpp_types();
    reg.register("bke::GeometrySet", F::PRINTABLE | F::EQUALITY_COMPARABLE);
    reg.register("bke::InstanceReference", F::NONE);
    for name in [
        "Object *", "Collection *", "Tex *", "Image *", "Material *", "VFont *",
        "Scene *", "Text *", "Mask *", "bSound *",
    ] {
        reg.register(name, F::BASIC_TYPE);
    }
    reg.register("MStringProperty", F::NONE);
    reg.register("nodes::MenuValue", F::HASHABLE | F::EQUALITY_COMPARABLE);
    reg.register("nodes::BundlePtr", F::EQUALITY_COMPARABLE);
    reg.register("nodes::ClosurePtr", F::EQUALITY_COMPARABLE);
    reg.register("bke::GeometryNodesReferenceSet", F::NONE);
    reg.register("bke::SocketValueVariant", F::NONE);
    reg.register("nodes::BundleItemValue", F::NONE);
    reg.register("fn::GField", F::NONE);
    for inner in FIELD_INNERS {
        reg.register(field_name(inner), F::NONE);
    }
    reg.register("nodes::GListPtr", F::NONE);
    for inner in FIELD_INNERS {
        reg.register(list_name(inner), F::NONE);
    }
    for name in [
        "nodes::ListPtr<nodes::BundlePtr>",
        "nodes::ListPtr<nodes::ClosurePtr>",
        "nodes::ListPtr<bke::GeometrySet>",
        "nodes::ListPtr<Object *>",
        "nodes::ListPtr<Material *>",
        "nodes::ListPtr<Image *>",
        "nodes::ListPtr<VFont *>",
        "nodes::ListPtr<Scene *>",
        "nodes::ListPtr<bSound *>",
        "nodes::ListPtr<Collection *>",
        "nodes::ListPtr<Tex *>",
        "nodes::ListPtr<Text *>",
        "nodes::ListPtr<Mask *>",
    ] {
        reg.register(name, F::NONE);
    }
    if with_openvdb {
        for name in [
            "bke::volume_grid::GVolumeGrid",
            "bke::volume_grid::VolumeGrid<float>",
            "bke::volume_grid::VolumeGrid<float3>",
            "bke::volume_grid::VolumeGrid<bool>",
            "bke::volume_grid::VolumeGrid<double>",
            "bke::volume_grid::VolumeGrid<int>",
            "bke::volume_grid::VolumeGrid<int64_t>",
            "bke::volume_grid::VolumeGrid<int3>",
            "bke::volume_grid::VolumeGrid<double3>",
            "nodes::ListPtr<bke::volume_grid::GVolumeGrid>",
            "nodes::ListPtr<bke::volume_grid::VolumeGrid<float>>",
            "nodes::ListPtr<bke::volume_grid::VolumeGrid<int>>",
            "nodes::ListPtr<bke::volume_grid::VolumeGrid<float3>>",
            "nodes::ListPtr<bke::volume_grid::VolumeGrid<bool>>",
        ] {
            reg.register(name, F::NONE);
        }
    }
}

fn global_registry() -> &'static Mutex<CppTypeRegistry> {
    static REGISTRY: OnceLock<Mutex<CppTypeRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(CppTypeRegistry::new()))
}

/// `BKE_cpp_types_init`: idempotent (upstream static `initialized` guard).
/// Returns true only for the call that performed registration.
pub fn bke_cpp_types_init() -> bool { bke_cpp_types_init_ex(false) }
pub fn bke_cpp_types_init_ex(with_openvdb: bool) -> bool {
    static INITIALIZED: OnceLock<()> = OnceLock::new();
    let mut did_init = false;
    INITIALIZED.get_or_init(|| {
        register_bke_cpp_types(&mut global_registry().lock().unwrap(), with_openvdb);
        did_init = true;
    });
    did_init
}
pub fn cpp_type_get(name: &str) -> Option<CppType> {
    global_registry().lock().unwrap().get(name)
}
pub fn cpp_types_registered_count() -> usize { global_registry().lock().unwrap().len() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_list_and_flags() {
        let mut reg = CppTypeRegistry::new();
        register_bke_cpp_types(&mut reg, false);
        assert!(reg.basic_types_registered());
        assert_eq!(reg.len(), 64);
        assert_eq!(reg.get("Object *").unwrap().flags, CppTypeFlags::BASIC_TYPE);
        assert!(reg.get("bke::GeometrySet").unwrap().flags
            .contains(CppTypeFlags::PRINTABLE | CppTypeFlags::EQUALITY_COMPARABLE));
        assert_eq!(reg.get("fn::Field<float3>").unwrap().flags, CppTypeFlags::NONE);
        assert!(reg.get("nodes::ListPtr<Mask *>").is_some());
        assert!(reg.get("bke::volume_grid::GVolumeGrid").is_none());
        let mut reg2 = CppTypeRegistry::new();
        register_bke_cpp_types(&mut reg2, true);
        assert_eq!(reg2.len(), 64 + 14);
    }
    #[test]
    fn init_is_idempotent() {
        let _ = bke_cpp_types_init_ex(false);
        assert!(!bke_cpp_types_init_ex(false));
        assert!(cpp_type_get("bke::GeometrySet").is_some());
    }
}
