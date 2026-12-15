//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_curves.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_curves.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial: CurveMapping spline evaluation and GPU band-texture packing; piecewise-linear control-point evaluation implemented";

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
pub const NODE_CLASS_OP_COLOR: i32 = 3;
pub const NODE_CLASS_OP_VECTOR: i32 = 4;

/// Declared sockets for `ShaderNodeVectorCurve` in declaration order.
pub const SOCKETS_0: &[SocketDecl] = &[
    SocketDecl { name: "Factor", identifier: "Fac", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of influence the node exerts on the output vector"), flags: &["no_muted_links"] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-1.0), max: Some(1.0), subtype: None, description: Some("Vector which would be mapped to the curve"), flags: &[] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_0: &[PanelDecl] = &[];

/// Declared sockets for `ShaderNodeRGBCurve` in declaration order.
pub const SOCKETS_1: &[SocketDecl] = &[
    SocketDecl { name: "Factor", identifier: "Fac", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of influence the node exerts on the output color"), flags: &["no_muted_links"] },
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color input on which correction will be applied"), flags: &[] },
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_1: &[PanelDecl] = &[];

/// Declared sockets for `ShaderNodeFloatCurve` in declaration order.
pub const SOCKETS_2: &[SocketDecl] = &[
    SocketDecl { name: "Factor", identifier: "Factor", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &["no_muted_links"] },
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["is_default_link_socket"] },
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_2: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeVectorCurve",
        legacy_type_name: Some("SH_NODE_CURVE_VEC"),
        legacy_type: Some(110),
        ui_name: "Vector Curves",
        ui_description: "Map input vector components with curves",
        enum_name_legacy: Some("CURVE_VEC"),
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: Some("_240"),
        no_muting: false,
        storage: Some("CurveMapping"),
        callbacks: &[("declare", "file_ns::sh_node_curve_vec_declare"), ("initfunc", "file_ns::node_shader_init_curve_vec"), ("gpu_fn", "file_ns::gpu_shader_curve_vec"), ("build_multi_function", "file_ns::sh_node_curve_vec_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS_0, panels: PANELS_0,
    },
    NodeTypeDecl {
        idname: "ShaderNodeRGBCurve",
        legacy_type_name: Some("SH_NODE_CURVE_RGB"),
        legacy_type: Some(111),
        ui_name: "RGB Curves",
        ui_description: "Apply color corrections for each color channel",
        enum_name_legacy: Some("CURVE_RGB"),
        node_class_name: Some("NODE_CLASS_OP_COLOR"),
        node_class: Some(3),
        width: Some("_240"),
        no_muting: false,
        storage: Some("CurveMapping"),
        callbacks: &[("declare", "file_ns::sh_node_curve_rgb_declare"), ("initfunc", "file_ns::node_shader_init_curve_rgb"), ("gpu_fn", "file_ns::gpu_shader_curve_rgb"), ("build_multi_function", "file_ns::sh_node_curve_rgb_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS_1, panels: PANELS_1,
    },
    NodeTypeDecl {
        idname: "ShaderNodeFloatCurve",
        legacy_type_name: Some("SH_NODE_CURVE_FLOAT"),
        legacy_type: Some(709),
        ui_name: "Float Curve",
        ui_description: "Map an input float to a curve and outputs a float value",
        enum_name_legacy: Some("CURVE_FLOAT"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: Some("_240"),
        no_muting: false,
        storage: Some("CurveMapping"),
        callbacks: &[("declare", "file_ns::sh_node_curve_float_declare"), ("initfunc", "file_ns::node_shader_init_curve_float"), ("gpu_fn", "file_ns::gpu_shader_curve_float"), ("build_multi_function", "file_ns::sh_node_curve_float_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS_2, panels: PANELS_2,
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
    kernels: &["curves_vector_mixed", "curves_combined_only", "curves_combined_rgb", "curves_float_mixed"],
    material_flags: &[],
    extra_args: &["band_layer", "range_minimums", "range_dividers", "start_slopes", "end_slopes", "black_level", "white_level"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[("Vector", "Vector3"), ("Color", "Color3"), ("Value", "Float")],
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


/// One curve mapping: channel count and the clip rectangle it was created
/// with (Vector: 3 channels over [-1,1]^2; RGB: 4 over [0,1]^2;
/// Float: 1 over [0,1]^2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveMappingSpec { pub channels: usize, pub clip: [f32; 4] }
pub const VECTOR_CURVE: CurveMappingSpec = CurveMappingSpec { channels: 3, clip: [-1.0, -1.0, 1.0, 1.0] };
pub const RGB_CURVE: CurveMappingSpec = CurveMappingSpec { channels: 4, clip: [0.0, 0.0, 1.0, 1.0] };
pub const FLOAT_CURVE: CurveMappingSpec = CurveMappingSpec { channels: 1, clip: [0.0, 0.0, 1.0, 1.0] };

/// Evaluate sorted control points piecewise-linearly, clamping outside the
/// end points (the stand-in for the host spline evaluation).
pub fn eval_curve(points: &[(f32, f32)], x: f32) -> f32 {
    if points.is_empty() { return x; }
    if x <= points[0].0 { return points[0].1; }
    for w in points.windows(2) {
        if x <= w[1].0 {
            let (x0, y0) = w[0];
            let (x1, y1) = w[1];
            if x1 == x0 { return y1; }
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    points[points.len() - 1].1
}
/// Factor mixes the input toward the curved value, per component.
pub fn apply_factor(fac: f32, input: f32, curved: f32) -> f32 {
    input * (1.0 - fac) + curved * fac
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 3);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeVectorCurve");
        assert_eq!(NODE_TYPES[0].sockets.len(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Factor");
        assert_eq!(NODE_TYPES[1].idname, "ShaderNodeRGBCurve");
        assert_eq!(NODE_TYPES[1].sockets.len(), 3);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[1].sockets[0].name, "Factor");
        assert_eq!(NODE_TYPES[2].idname, "ShaderNodeFloatCurve");
        assert_eq!(NODE_TYPES[2].sockets.len(), 3);
        assert_eq!(NODE_TYPES[2].sockets.iter().filter(|s| s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[2].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[2].sockets[0].name, "Factor");
        assert!(GPU_PLAN.kernels.contains(&"curves_vector_mixed"));
    }

    #[test]
    fn curve_eval() {
        let pts = [(0.0, 0.0), (0.5, 1.0), (1.0, 1.0)];
        assert_eq!(eval_curve(&pts, 0.25), 0.5);
        assert_eq!(apply_factor(0.5, 0.0, 1.0), 0.5);
        assert_eq!(RGB_CURVE.channels, 4);
    }
}
