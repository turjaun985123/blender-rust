//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_sepcomb_xyz.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_sepcomb_xyz.cc";
pub const ORIGINAL_LINES: u32 = 256;
pub const STATUS: &str = "written";

/// Socket value kinds used by the declaration tables in this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketType { Float, Vector, Color, Shader, Bool, Int, String, Rotation, Quaternion, Extend }

/// One declared socket: name/identifier, kind, direction, panel, default
/// components, soft range, RNA subtype, description and builder flags.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SocketDecl {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: SocketType,
    pub is_input: bool,
    pub panel: Option<&'static str>,
    pub default_value: &'static [f32],
    pub default_bool: Option<bool>,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub subtype: Option<&'static str>,
    pub description: Option<&'static str>,
    pub flags: &'static [&'static str],
}

/// A declaration panel and whether it starts closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelDecl { pub name: &'static str, pub default_closed: bool }

/// Node-type registration record (identity, class, callbacks, storage).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeTypeDecl {
    pub idname: &'static str,
    pub legacy_type_name: Option<&'static str>,
    pub legacy_type: Option<i32>,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub enum_name_legacy: Option<&'static str>,
    pub node_class_name: Option<&'static str>,
    pub node_class: Option<i32>,
    pub width: Option<&'static str>,
    pub no_muting: bool,
    pub storage: Option<&'static str>,
    pub callbacks: &'static [(&'static str, &'static str)],
    pub sockets: &'static [SocketDecl],
    pub panels: &'static [PanelDecl],
}

/// GPU translation plan: shader kernels linked, material flags raised and
/// extra constant/uniform argument names passed to the main kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuPlan {
    pub kernels: &'static [&'static str],
    pub material_flags: &'static [&'static str],
    pub extra_args: &'static [&'static str],
}

/// MaterialX translation summary: created node kinds and consumed inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialXPlan {
    pub created_nodes: &'static [&'static str],
    pub inputs: &'static [(&'static str, &'static str)],
}

/// Verified DNA/BKE enum and flag values referenced by this node.
pub const NODE_CLASS_CONVERTER: i32 = 8;

/// Declared sockets for `ShaderNodeSeparateXYZ` in declaration order.
pub const SOCKETS_0: &[SocketDecl] = &[
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "X", identifier: "X", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Y", identifier: "Y", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Z", identifier: "Z", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_0: &[PanelDecl] = &[];

/// Declared sockets for `ShaderNodeCombineXYZ` in declaration order.
pub const SOCKETS_1: &[SocketDecl] = &[
    SocketDecl { name: "X", identifier: "X", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Y", identifier: "Y", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Z", identifier: "Z", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_1: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeSeparateXYZ",
        legacy_type_name: Some("SH_NODE_SEPXYZ"),
        legacy_type: Some(188),
        ui_name: "Separate XYZ",
        ui_description: "Split a vector into its X, Y, and Z components",
        enum_name_legacy: Some("SEPXYZ"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::sh_node_sepxyz_declare"), ("gpu_fn", "file_ns::gpu_shader_sepxyz"), ("build_multi_function", "file_ns::sh_node_sepxyz_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx"), ("eval_elem", "file_ns::sh_node_sepxyz_eval_elem"), ("eval_inverse_elem", "file_ns::sh_node_sepxyz_eval_inverse_elem"), ("eval_inverse", "file_ns::sh_node_sepxyz_eval_inverse"), ("deduplicate_equal", "bke::node_equal_common"), ("deduplicate_hash", "bke::node_hash_common")],
        sockets: SOCKETS_0, panels: PANELS_0,
    },
    NodeTypeDecl {
        idname: "ShaderNodeCombineXYZ",
        legacy_type_name: Some("SH_NODE_COMBXYZ"),
        legacy_type: Some(189),
        ui_name: "Combine XYZ",
        ui_description: "Create a vector from X, Y, and Z components",
        enum_name_legacy: Some("COMBXYZ"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::sh_node_combxyz_declare"), ("gpu_fn", "file_ns::gpu_shader_combxyz"), ("build_multi_function", "file_ns::sh_node_combxyz_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx"), ("eval_elem", "file_ns::sh_node_combxyz_eval_elem"), ("eval_inverse_elem", "file_ns::sh_node_combxyz_eval_inverse_elem"), ("eval_inverse", "file_ns::sh_node_combxyz_eval_inverse"), ("deduplicate_equal", "bke::node_equal_common"), ("deduplicate_hash", "bke::node_hash_common")],
        sockets: SOCKETS_1, panels: PANELS_1,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = true;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["separate_xyz", "combine_xyz"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["combine3"],
    inputs: &[("Vector", "Vector3"), ("X", "Float"), ("Y", "Float"), ("Z", "Float")],
};

/// Look up a registered node type by its idname.
pub fn node_type(idname: &str) -> Option<&'static NodeTypeDecl> {
    NODE_TYPES.iter().find(|n| n.idname == idname)
}

/// Declared inputs of the first registered node type.
pub fn inputs() -> impl Iterator<Item = &'static SocketDecl> {
    NODE_TYPES[0].sockets.iter().filter(|s| s.is_input)
}

/// Declared outputs of the first registered node type.
pub fn outputs() -> impl Iterator<Item = &'static SocketDecl> {
    NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input)
}


pub fn separate_xyz(v: [f32; 3]) -> (f32, f32, f32) { (v[0], v[1], v[2]) }
pub fn combine_xyz(x: f32, y: f32, z: f32) -> [f32; 3] { [x, y, z] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 2);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeSeparateXYZ");
        assert_eq!(NODE_TYPES[0].sockets.len(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Vector");
        assert_eq!(NODE_TYPES[1].idname, "ShaderNodeCombineXYZ");
        assert_eq!(NODE_TYPES[1].sockets.len(), 4);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[1].sockets[0].name, "X");
        assert!(GPU_PLAN.kernels.contains(&"separate_xyz"));
    }

    #[test]
    fn xyz_roundtrip() {
        assert_eq!(combine_xyz(1.0, 2.0, 3.0), [1.0, 2.0, 3.0]);
        assert_eq!(separate_xyz([1.0, 2.0, 3.0]), (1.0, 2.0, 3.0));
    }
}
