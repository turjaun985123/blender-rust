//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_radial_tiling.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_radial_tiling.cc";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written-partial: rounded-polygon segment coordinate math (BLI_radial_tiling / GPU kernel); segment id and parameter clamping implemented";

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

/// Declared sockets for `ShaderNodeRadialTiling` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Segment Coordinates", identifier: "Segment Coordinates", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Segment coordinates for texture mapping within each angular segment"), flags: &["no_muted_links"] },
    SocketDecl { name: "Segment ID", identifier: "Segment ID", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Unique ID for every angular segment starting at 0 and increasing counterclockwise by 1"), flags: &["no_muted_links"] },
    SocketDecl { name: "Segment Width", identifier: "Segment Width", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Relative width of each angular segment. May be used to scale textures to fit into each segment"), flags: &["no_muted_links"] },
    SocketDecl { name: "Segment Rotation", identifier: "Segment Rotation", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Counterclockwise rotation of each segment coordinates system. May be used to align the rotation of the textures of each segment"), flags: &["no_muted_links"] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.0, 0.0, 0.0, 0.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Input texture coordinates"), flags: &["dimensions:2"] },
    SocketDecl { name: "Sides", identifier: "Sides", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[5.0], default_bool: None, min: Some(2.0), max: Some(1000.0), subtype: None, description: Some("Number of angular segments for tiling. A non-integer value results in an irregular segment"), flags: &[] },
    SocketDecl { name: "Roundness", identifier: "Roundness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Roundness of the segment coordinates systems"), flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeRadialTiling",
        legacy_type_name: None,
        legacy_type: None,
        ui_name: "Radial Tiling",
        ui_description: "Transform Coordinate System for Radial Tiling",
        enum_name_legacy: None,
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: None,
        no_muting: false,
        storage: Some("NodeRadialTiling"),
        callbacks: &[("declare", "file_ns::sh_node_radial_tiling_declare"), ("draw_buttons", "file_ns::node_shader_buts_radial_tiling"), ("initfunc", "file_ns::node_shader_init_radial_tiling"), ("gpu_fn", "file_ns::node_shader_gpu_radial_tiling"), ("build_multi_function", "file_ns::sh_node_radial_tiling_build_multi_function")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = true;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["normalize"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("normalize", "false")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["node_radial_tiling"],
    material_flags: &[],
    extra_args: &["normalize_r_gon_parameter", "calculate_r_gon_parameter_field", "calculate_segment_id", "calculate_max_unit_parameter", "calculate_x_axis_A_angle_bisector"],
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


/// Inputs are sanitized before evaluation: at least two sides, roundness
/// clamped to `[0, 1]`.
pub fn sanitize(sides: f32, roundness: f32) -> (f32, f32) {
    (sides.max(2.0), roundness.clamp(0.0, 1.0))
}
/// Segment index containing direction `coord`, counting counterclockwise
/// from the +X axis; irregular final segment for non-integer sides.
pub fn segment_id(sides: f32, coord: [f32; 2]) -> f32 {
    let (sides, _) = sanitize(sides, 0.0);
    let angle = coord[1].atan2(coord[0]).rem_euclid(2.0 * std::f32::consts::PI);
    (angle / (2.0 * std::f32::consts::PI) * sides).floor()
}
/// Relative width of a regular segment.
pub fn segment_width(sides: f32) -> f32 { 1.0 / sides.max(2.0) }
/// GPU constant arguments derived from storage and connected outputs.
pub fn gpu_constants(normalize: bool, outputs_connected: [bool; 4]) -> [f32; 5] {
    [if normalize { 1.0 } else { 0.0 },
     outputs_connected[0] as i32 as f32, outputs_connected[1] as i32 as f32,
     outputs_connected[2] as i32 as f32, outputs_connected[3] as i32 as f32]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeRadialTiling");
        assert_eq!(NODE_TYPES[0].sockets.len(), 7);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Segment Coordinates");
        assert!(GPU_PLAN.kernels.contains(&"node_radial_tiling"));
    }

    #[test]
    fn radial_segments() {
        assert_eq!(sanitize(1.0, 2.0), (2.0, 1.0));
        assert_eq!(segment_id(4.0, [1.0, 0.1]), 0.0);
        assert_eq!(segment_id(4.0, [-0.1, 1.0]), 1.0);
    }
}
