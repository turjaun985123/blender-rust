//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_mapping.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_mapping.cc";
pub const ORIGINAL_LINES: u32 = 140;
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
pub const NODE_MAPPING_TYPE_NORMAL: i32 = 3;
pub const NODE_MAPPING_TYPE_POINT: i32 = 0;
pub const NODE_MAPPING_TYPE_TEXTURE: i32 = 1;
pub const NODE_MAPPING_TYPE_VECTOR: i32 = 2;
pub const SOCK_IN: i32 = 1;

/// Declared sockets for `ShaderNodeMapping` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[0.0, 0.0, 0.0], default_bool: None, min: Some(-f32::MAX), max: Some(f32::MAX), subtype: None, description: Some("The vector to be transformed"), flags: &[] },
    SocketDecl { name: "Location", identifier: "Location", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[0.0, 0.0, 0.0], default_bool: None, min: Some(-f32::MAX), max: Some(f32::MAX), subtype: Some("PROP_TRANSLATION"), description: Some("The amount of translation along each axis"), flags: &[] },
    SocketDecl { name: "Rotation", identifier: "Rotation", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[0.0, 0.0, 0.0], default_bool: None, min: Some(-f32::MAX), max: Some(f32::MAX), subtype: Some("PROP_EULER"), description: Some("The amount of rotation along each axis, XYZ order"), flags: &[] },
    SocketDecl { name: "Scale", identifier: "Scale", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[1.0, 1.0, 1.0], default_bool: None, min: Some(-f32::MAX), max: Some(f32::MAX), subtype: Some("PROP_XYZ"), description: Some("The amount of scaling along each axis"), flags: &[] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeMapping",
        legacy_type_name: Some("SH_NODE_MAPPING"),
        legacy_type: Some(109),
        ui_name: "Mapping",
        ui_description: "Transform the input vector by applying translation, rotation, and scale",
        enum_name_legacy: Some("MAPPING"),
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_mapping"), ("gpu_fn", "file_ns::gpu_shader_mapping"), ("updatefunc", "file_ns::node_shader_update_mapping"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["vector_type"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("(by type)", "NODE_MAPPING_TYPE_TEXTURE)")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["mapping_point", "mapping_texture", "mapping_vector", "mapping_normal"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[("Vector", "Vector3"), ("Scale", "Vector3"), ("Rotation", "Vector3"), ("Location", "Vector3")],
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


/// Vector type stored in `custom1` (`NODE_MAPPING_TYPE_*`).
pub fn gpu_kernel(vector_type: i32) -> Option<&'static str> {
    match vector_type {
        NODE_MAPPING_TYPE_POINT => Some("mapping_point"),
        NODE_MAPPING_TYPE_TEXTURE => Some("mapping_texture"),
        NODE_MAPPING_TYPE_VECTOR => Some("mapping_vector"),
        NODE_MAPPING_TYPE_NORMAL => Some("mapping_normal"),
        _ => None,
    }
}
/// Location socket is only available for point/texture mapping.
pub fn location_available(vector_type: i32) -> bool {
    matches!(vector_type, NODE_MAPPING_TYPE_POINT | NODE_MAPPING_TYPE_TEXTURE)
}
fn rotate_xyz(v: [f32; 3], r: [f32; 3]) -> [f32; 3] {
    let (sx, cx) = r[0].sin_cos();
    let (sy, cy) = r[1].sin_cos();
    let (sz, cz) = r[2].sin_cos();
    let v = [v[0], cx * v[1] - sx * v[2], sx * v[1] + cx * v[2]];
    let v = [cy * v[0] + sy * v[2], v[1], -sy * v[0] + cy * v[2]];
    [cz * v[0] - sz * v[1], sz * v[0] + cz * v[1], v[2]]
}
/// Point mapping: scale, rotate (XYZ Euler), then translate.
pub fn map_point(vector: [f32; 3], location: [f32; 3], rotation: [f32; 3],
                 scale: [f32; 3]) -> [f32; 3] {
    let scaled = [vector[0] * scale[0], vector[1] * scale[1], vector[2] * scale[2]];
    let rotated = rotate_xyz(scaled, rotation);
    [rotated[0] + location[0], rotated[1] + location[1], rotated[2] + location[2]]
}
/// Normal mapping: inverse-scale, rotate, normalize.
pub fn map_normal(vector: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) -> [f32; 3] {
    let inv = [vector[0] / scale[0], vector[1] / scale[1], vector[2] / scale[2]];
    let r = rotate_xyz(inv, rotation);
    let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
    if n > 0.0 { [r[0] / n, r[1] / n, r[2] / n] } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeMapping");
        assert_eq!(NODE_TYPES[0].sockets.len(), 5);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Vector");
        assert!(GPU_PLAN.kernels.contains(&"mapping_point"));
    }

    #[test]
    fn mapping_eval() {
        assert_eq!(gpu_kernel(0), Some("mapping_point"));
        assert!(location_available(1) && !location_available(2));
        assert_eq!(map_point([1.0, 2.0, 3.0], [10.0, 0.0, 0.0], [0.0; 3], [2.0; 3]),
                   [12.0, 4.0, 6.0]);
    }
}
