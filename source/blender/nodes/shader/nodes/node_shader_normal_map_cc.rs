//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_normal_map.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_normal_map.cc";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: tangent-space basis construction in GPU kernels; storage, convention and kernel plan modeled";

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
pub const SHD_NORMAL_MAP_BASE_DISPLACED: i32 = 1;
pub const SHD_NORMAL_MAP_CONVENTION_DIRECTX: i32 = 1;
pub const SHD_NORMAL_MAP_CONVENTION_OPENGL: i32 = 0;
pub const SHD_SPACE_BLENDER_OBJECT: i32 = 3;
pub const SHD_SPACE_BLENDER_WORLD: i32 = 4;
pub const SHD_SPACE_OBJECT: i32 = 1;
pub const SHD_SPACE_TANGENT: i32 = 0;
pub const SHD_SPACE_WORLD: i32 = 2;

/// Declared sockets for `ShaderNodeNormalMap` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Strength", identifier: "Strength", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(10.0), subtype: None, description: Some("Strength of the normal mapping effect"), flags: &["translation_context:BLT_I18NCONTEXT_AMOUNT"] },
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.5, 0.5, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color that encodes the normal map in the specified space"), flags: &[] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeNormalMap",
        legacy_type_name: Some("SH_NODE_NORMAL_MAP"),
        legacy_type: Some(175),
        ui_name: "Normal Map",
        ui_description: "Generate a perturbed normal from an RGB normal map image. Typically used for faking highly detailed surfaces",
        enum_name_legacy: Some("NORMAL_MAP"),
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: Some("_160"),
        no_muting: false,
        storage: Some("NodeShaderNormalMap"),
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_normal_map"), ("initfunc", "file_ns::node_shader_init_normal_map"), ("gpu_fn", "file_ns::gpu_shader_normal_map"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["space", "convention", "base", "uv_map"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["color_invert_green_channel", "node_normal_map", "normal_transform_object_to_world", "node_normal_map_mix"],
    material_flags: &["GPU_MATFLAG_OBJECT_INFO"],
    extra_args: &["in"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["normalmap"],
    inputs: &[("Color", "Vector3"), ("Strength", "Float")],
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


/// Storage stand-in: UV map name plus space/convention/base enums.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalMapStorage<'a> {
    pub uv_map: &'a str,
    pub space: i32,
    pub convention: i32,
    pub base: i32,
}
/// DirectX convention flips the green channel before decoding.
pub fn flip_green(convention: i32) -> bool {
    convention == SHD_NORMAL_MAP_CONVENTION_DIRECTX
}
/// Decode a tangent-space normal color to a signed vector.
pub fn decode(color: [f32; 4], convention: i32) -> [f32; 3] {
    let g = if flip_green(convention) { 1.0 - color[1] } else { color[1] };
    [color[0] * 2.0 - 1.0, g * 2.0 - 1.0, color[2] * 2.0 - 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeNormalMap");
        assert_eq!(NODE_TYPES[0].sockets.len(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Strength");
        assert!(GPU_PLAN.kernels.contains(&"color_invert_green_channel"));
    }

    #[test]
    fn normal_decode() {
        assert_eq!(decode([0.5, 0.5, 1.0, 1.0], SHD_NORMAL_MAP_CONVENTION_OPENGL),
                   [0.0, 0.0, 1.0]);
        assert!(flip_green(SHD_NORMAL_MAP_CONVENTION_DIRECTX));
    }
}
