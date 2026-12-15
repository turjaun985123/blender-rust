//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_raycast.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_raycast.cc";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written-partial: dynamic attribute socket items, blend-file storage serialization and BVH raycast kernel";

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

/// Declared sockets for `ShaderNodeRaycast` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Is Hit", identifier: "Is Hit", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Self Hit", identifier: "Self Hit", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Hit Distance", identifier: "Hit Distance", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Hit Position", identifier: "Hit Position", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Hit Normal", identifier: "Hit Normal", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Position", identifier: "Position", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Direction", identifier: "Direction", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Length", identifier: "Length", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "", identifier: "__extend__", socket_type: SocketType::Extend, is_input: true, panel: Some("Attributes"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "", identifier: "__extend__", socket_type: SocketType::Extend, is_input: false, panel: Some("Attributes"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["align_with_previous"] },
];

pub const PANELS: &[PanelDecl] = &[PanelDecl { name: "Attributes", default_closed: true }];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeRaycast",
        legacy_type_name: Some("SH_NODE_RAYCAST"),
        legacy_type: Some(718),
        ui_name: "Raycast",
        ui_description: "Cast rays and retrieve information from the hit point",
        enum_name_legacy: Some("MATERIAL_RAYCAST"),
        node_class_name: Some("NODE_CLASS_INPUT"),
        node_class: Some(0),
        width: None,
        no_muting: false,
        storage: Some("NodeShaderRaycast"),
        callbacks: &[("initfunc", "file_ns::node_shader_init"), ("add_ui_poll", "object_shader_nodes_poll"), ("insert_link", "file_ns::node_insert_link"), ("draw_buttons", "file_ns::node_shader_buts"), ("draw_buttons_ex", "file_ns::node_layout_ex"), ("register_operators", "file_ns::node_operators"), ("declare", "file_ns::node_declare"), ("gpu_fn", "file_ns::node_shader_gpu"), ("materialx_fn", "file_ns::node_shader_materialx"), ("get_extra_info", "file_ns::node_extra_info"), ("blend_write_storage_content", "file_ns::node_blend_write"), ("blend_data_read_storage_content", "file_ns::node_blend_read")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = true;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["only_local"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "0")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_position_get", "world_normals_get", "set_value", "Position"],
    material_flags: &["GPU_MATFLAG_RAYCAST"],
    extra_args: &["ZERO"],
};

pub const HAS_MATERIALX: bool = true;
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


/// One sampled-attribute item driving a dynamic input/output socket pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleAttributeItem<'a> { pub name: &'a str, pub data_type: i32 }
/// Color attributes additionally expose a separate Alpha output.
pub fn has_alpha_output(data_type: i32) -> bool { data_type == 47 /* CD_PROP_COLOR */ }
/// Identifiers generated for an attribute item.
pub fn attribute_identifiers(name: &str) -> (String, String) {
    (format!("{name}_input"), format!("{name}_output"))
}
/// Ray query parameters assembled for the kernel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayQuery {
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub length: f32,
    pub only_local: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeRaycast");
        assert_eq!(NODE_TYPES[0].sockets.len(), 10);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 6);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Is Hit");
        assert!(GPU_PLAN.kernels.contains(&"world_position_get"));
    }

    #[test]
    fn raycast_items() {
        assert!(has_alpha_output(47));
        assert_eq!(attribute_identifiers("Col").1, "Col_output");
    }
}
