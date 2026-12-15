//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_displacement.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_displacement.cc";
pub const ORIGINAL_LINES: u32 = 103;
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
pub const NODE_CLASS_OP_VECTOR: i32 = 4;
pub const SHD_SPACE_OBJECT: i32 = 1;

/// Declared sockets for `ShaderNodeDisplacement` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Height", identifier: "Height", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1000.0), subtype: None, description: Some("Distance to displace the surface along the normal"), flags: &[] },
    SocketDecl { name: "Midlevel", identifier: "Midlevel", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1000.0), subtype: None, description: Some("Neutral displacement value that causes no displacement.\nLower values cause the surface to move inwards, higher values push the surface outwards"), flags: &[] },
    SocketDecl { name: "Scale", identifier: "Scale", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.01], default_bool: None, min: Some(0.0), max: Some(1000.0), subtype: None, description: Some("Increase or decrease the amount of displacement"), flags: &[] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Displacement", identifier: "Displacement", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeDisplacement",
        legacy_type_name: Some("SH_NODE_DISPLACEMENT"),
        legacy_type: Some(198),
        ui_name: "Displacement",
        ui_description: "Displace the surface along the surface normal",
        enum_name_legacy: Some("DISPLACEMENT"),
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("initfunc", "file_ns::node_shader_init_displacement"), ("gpu_fn", "file_ns::gpu_shader_displacement"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "SHD_SPACE_OBJECT")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "node_displacement_object", "node_displacement_world"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["displacement"],
    inputs: &[("Midlevel", "Float"), ("Height", "Float"), ("Scale", "Float")],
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


/// Space stored in `custom1` selects the displacement kernel.
pub fn gpu_kernel(space: i32) -> &'static str {
    if space == SHD_SPACE_OBJECT { "node_displacement_object" }
    else { "node_displacement_world" }
}
/// Displaced position along the normal: midpoint offset scaled by height.
pub fn displace(position: [f32; 3], normal: [f32; 3], height: f32,
                midlevel: f32, scale: f32) -> [f32; 3] {
    let d = (height - midlevel) * scale;
    [position[0] + normal[0] * d, position[1] + normal[1] * d, position[2] + normal[2] * d]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeDisplacement");
        assert_eq!(NODE_TYPES[0].sockets.len(), 5);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Height");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }

    #[test]
    fn displacement_eval() {
        assert_eq!(gpu_kernel(SHD_SPACE_OBJECT), "node_displacement_object");
        assert_eq!(displace([0.0; 3], [0.0, 0.0, 1.0], 1.0, 0.5, 2.0), [0.0, 0.0, 1.0]);
    }
}
