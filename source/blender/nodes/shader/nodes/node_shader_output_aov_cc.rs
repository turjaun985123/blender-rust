//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_output_aov.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_output_aov.cc";
pub const ORIGINAL_LINES: u32 = 135;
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
pub const NODE_CLASS_OUTPUT: i32 = 1;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_RGBA: i32 = 2;

/// Declared sockets for `ShaderNodeOutputAOV` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.0, 0.0, 0.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeOutputAOV",
        legacy_type_name: Some("SH_NODE_OUTPUT_AOV"),
        legacy_type: Some(707),
        ui_name: "AOV Output",
        ui_description: "Arbitrary Output Variables.\nProvide custom render passes for arbitrary shader node outputs",
        enum_name_legacy: Some("OUTPUT_AOV"),
        node_class_name: Some("NODE_CLASS_OUTPUT"),
        node_class: Some(1),
        width: None,
        no_muting: true,
        storage: Some("NodeShaderOutputAOV"),
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_output_aov"), ("initfunc", "file_ns::node_shader_init_output_aov"), ("gpu_fn", "file_ns::node_shader_gpu_output_aov")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["aov_name"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["node_output_aov"],
    material_flags: &["GPU_MATFLAG_AOV", "GPU_MATFLAG_OBJECT_INFO"],
    extra_args: &["reinterpret_cast"],
};

pub const HAS_MATERIALX: bool = false;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[],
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


/// Storage stand-in: AOV name and value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AovStorage<'a> { pub name: &'a str, pub data_type: i32 }
/// Icon kind for the AOV type in the buttons layout.
pub fn type_icon(data_type: i32) -> &'static str {
    match data_type {
        SOCK_RGBA => "ICON_NODE_SOCKET_RGBA",
        SOCK_FLOAT => "ICON_NODE_SOCKET_FLOAT",
        _ => "ICON_RECORD_OFF",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeOutputAOV");
        assert_eq!(NODE_TYPES[0].sockets.len(), 2);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Color");
        assert!(GPU_PLAN.kernels.contains(&"node_output_aov"));
    }

    #[test]
    fn aov_icon() { assert_eq!(type_icon(SOCK_FLOAT), "ICON_NODE_SOCKET_FLOAT"); }
}
