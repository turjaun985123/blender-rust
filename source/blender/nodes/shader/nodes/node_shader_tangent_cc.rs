//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tangent.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tangent.cc";
pub const ORIGINAL_LINES: u32 = 155;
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
pub const NODE_CLASS_INPUT: i32 = 0;
pub const SHD_TANGENT_AXIS_X: i32 = 0;
pub const SHD_TANGENT_AXIS_Y: i32 = 1;
pub const SHD_TANGENT_AXIS_Z: i32 = 2;
pub const SHD_TANGENT_RADIAL: i32 = 0;
pub const SHD_TANGENT_UVMAP: i32 = 1;

/// Declared sockets for `ShaderNodeTangent` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Tangent", identifier: "Tangent", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeTangent",
        legacy_type_name: Some("SH_NODE_TANGENT"),
        legacy_type: Some(174),
        ui_name: "Tangent",
        ui_description: "Generate a tangent direction for the Anisotropic BSDF",
        enum_name_legacy: Some("TANGENT"),
        node_class_name: Some("NODE_CLASS_INPUT"),
        node_class: Some(0),
        width: Some("_160"),
        no_muting: false,
        storage: Some("NodeShaderTangent"),
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_tangent"), ("initfunc", "file_ns::node_shader_init_tangent"), ("gpu_fn", "file_ns::node_shader_gpu_tangent"), ("materialx_fn", "file_ns::node_shader_materialx"), ("deduplicate_equal", "file_ns::node_deduplicate_equal"), ("deduplicate_hash", "file_ns::node_deduplicate_hash")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["direction_type", "uv_map", "axis"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["node_tangentmap", "tangent_orco_x", "tangent_orco_y", "tangent_orco_z", "node_tangent"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["tangent"],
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


/// Storage stand-in used by deduplication equality/hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TangentStorage<'a> {
    pub direction_type: i32,
    pub axis: i32,
    pub uv_map: &'a str,
}
/// Radial tangents select an ORCO axis kernel; UV-map tangents use the
/// tangent-map kernel.
pub fn gpu_kernel(storage: TangentStorage) -> &'static str {
    if storage.direction_type == SHD_TANGENT_UVMAP { "node_tangentmap" }
    else {
        match storage.axis {
            SHD_TANGENT_AXIS_X => "tangent_orco_x",
            SHD_TANGENT_AXIS_Y => "tangent_orco_y",
            _ => "tangent_orco_z",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeTangent");
        assert_eq!(NODE_TYPES[0].sockets.len(), 1);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Tangent");
        assert!(GPU_PLAN.kernels.contains(&"node_tangentmap"));
    }

    #[test]
    fn tangent_kernel() {
        let s = TangentStorage { direction_type: SHD_TANGENT_RADIAL,
                                 axis: SHD_TANGENT_AXIS_Y, uv_map: "" };
        assert_eq!(gpu_kernel(s), "tangent_orco_y");
    }
}
