//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_math.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_math.cc";
pub const ORIGINAL_LINES: u32 = 480;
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
pub const NODE_MATH_ABSOLUTE: i32 = 18;
pub const NODE_MATH_ADD: i32 = 0;
pub const NODE_MATH_ARCCOSINE: i32 = 8;
pub const NODE_MATH_ARCSINE: i32 = 7;
pub const NODE_MATH_ARCTAN2: i32 = 19;
pub const NODE_MATH_ARCTANGENT: i32 = 9;
pub const NODE_MATH_CEIL: i32 = 21;
pub const NODE_MATH_COMPARE: i32 = 35;
pub const NODE_MATH_COSH: i32 = 30;
pub const NODE_MATH_COSINE: i32 = 5;
pub const NODE_MATH_DEGREES: i32 = 28;
pub const NODE_MATH_DIVIDE: i32 = 3;
pub const NODE_MATH_EXPONENT: i32 = 26;
pub const NODE_MATH_FLOOR: i32 = 20;
pub const NODE_MATH_FLOORED_MODULO: i32 = 40;
pub const NODE_MATH_FRACTION: i32 = 22;
pub const NODE_MATH_GREATER_THAN: i32 = 16;
pub const NODE_MATH_INV_SQRT: i32 = 24;
pub const NODE_MATH_LESS_THAN: i32 = 15;
pub const NODE_MATH_LOGARITHM: i32 = 11;
pub const NODE_MATH_MAXIMUM: i32 = 13;
pub const NODE_MATH_MINIMUM: i32 = 12;
pub const NODE_MATH_MODULO: i32 = 17;
pub const NODE_MATH_MULTIPLY: i32 = 2;
pub const NODE_MATH_MULTIPLY_ADD: i32 = 36;
pub const NODE_MATH_PINGPONG: i32 = 37;
pub const NODE_MATH_POWER: i32 = 10;
pub const NODE_MATH_RADIANS: i32 = 27;
pub const NODE_MATH_ROUND: i32 = 14;
pub const NODE_MATH_SIGN: i32 = 25;
pub const NODE_MATH_SINE: i32 = 4;
pub const NODE_MATH_SINH: i32 = 29;
pub const NODE_MATH_SMOOTH_MAX: i32 = 39;
pub const NODE_MATH_SMOOTH_MIN: i32 = 38;
pub const NODE_MATH_SNAP: i32 = 33;
pub const NODE_MATH_SQRT: i32 = 23;
pub const NODE_MATH_SUBTRACT: i32 = 1;
pub const NODE_MATH_TANGENT: i32 = 6;
pub const NODE_MATH_TANH: i32 = 31;
pub const NODE_MATH_TRUNC: i32 = 32;
pub const NODE_MATH_WRAP: i32 = 34;
pub const SHD_MATH_CLAMP: i32 = 1;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_IN: i32 = 1;
pub const SOCK_INT: i32 = 6;

/// Declared sockets for `ShaderNodeMath` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &["dynamic_label:Base/Radians/Degrees/Value"] },
    SocketDecl { name: "Value", identifier: "Value_001", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &["dynamic_label:Max/Multiplier/Threshold/Scale/Increment/Exponent/Base/Value"] },
    SocketDecl { name: "Value", identifier: "Value_002", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &["dynamic_label:Min/Addend/Epsilon/Distance/Value"] },
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeMath",
        legacy_type_name: Some("SH_NODE_MATH"),
        legacy_type: Some(115),
        ui_name: "Math",
        ui_description: "Perform math operations",
        enum_name_legacy: Some("MATH"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::sh_node_math_declare"), ("labelfunc", "node_math_label"), ("gpu_fn", "file_ns::gpu_shader_math"), ("updatefunc", "node_math_update"), ("build_multi_function", "nodes::node_math_build_multi_function"), ("gather_link_search_ops", "file_ns::sh_node_math_gather_link_searches"), ("materialx_fn", "file_ns::node_shader_materialx"), ("eval_elem", "file_ns::node_eval_elem"), ("eval_inverse_elem", "file_ns::node_eval_inverse_elem"), ("eval_inverse", "file_ns::node_eval_inverse"), ("deduplicate_equal", "bke::node_equal_common"), ("deduplicate_hash", "bke::node_hash_common")],
        sockets: SOCKETS, panels: PANELS,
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
    kernels: &["clamp_value"],
    material_flags: &[],
    extra_args: &["min", "max"],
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


/// Evaluate a scalar math operation (`NODE_MATH_*` in `custom1`) over the
/// three Value inputs. Division-like ops follow the safe semantics of the
/// MaterialX/multi-function paths (zero denominators yield 0 where the
/// original guards them).
pub fn eval_math(op: i32, x: f32, y: f32, z: f32) -> f32 {
    match op {
        0 => x + y,
        1 => x - y,
        2 => x * y,
        3 => if y != 0.0 { x / y } else { 0.0 },
        4 => x.sin(),
        5 => x.cos(),
        6 => x.tan(),
        7 => x.asin(),
        8 => x.acos(),
        9 => x.atan(),
        10 => x.powf(y),
        11 => if x > 0.0 && y > 0.0 { x.ln() / y.ln() } else { 0.0 },
        12 => x.min(y),
        13 => x.max(y),
        14 => (x + 0.5).floor(),
        15 => if x < y { 1.0 } else { 0.0 },
        16 => if x > y { 1.0 } else { 0.0 },
        17 => if y != 0.0 { x % y } else { 0.0 },
        18 => x.abs(),
        19 => x.atan2(y),
        20 => x.floor(),
        21 => x.ceil(),
        22 => x % 1.0,
        23 => if x > 0.0 { x.sqrt() } else { 0.0 },
        24 => if x > 0.0 { 1.0 / x.sqrt() } else { 0.0 },
        25 => if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 },
        26 => x.exp(),
        27 => x * std::f32::consts::PI / 180.0,
        28 => x * 180.0 / std::f32::consts::PI,
        29 => x.sinh(),
        30 => x.cosh(),
        31 => x.tanh(),
        32 => x.trunc(),
        33 => if y != 0.0 { (x / y).floor() * y } else { 0.0 },
        34 => { let range = y - z;
                if range != 0.0 { x - range * ((x - z) / range).floor() } else { z } }
        35 => if (x - y).abs() <= z { 1.0 } else { 0.0 },
        36 => x * y + z,
        37 => if y != 0.0 { ((x - y).rem_euclid(2.0 * y) - y).abs() } else { 0.0 },
        38 => smooth_min(x, y, z),
        39 => -smooth_min(-x, -y, -z),
        40 => if y != 0.0 { x - (x / y).floor() * y } else { 0.0 },
        _ => 0.0,
    }
}

fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k == 0.0 { return a.min(b); }
    let h = ((k - (a - b).abs()).max(0.0)) / k;
    a.min(b) - h * h * h * k / 6.0
}

/// Apply the optional output clamp (`custom2 & SHD_MATH_CLAMP`).
pub fn eval_math_clamped(op: i32, x: f32, y: f32, z: f32, clamp: bool) -> f32 {
    let r = eval_math(op, x, y, z);
    if clamp { r.clamp(0.0, 1.0) } else { r }
}

/// Second/third input defaults installed when the operation is chosen from
/// link search; `None` keeps the declared default (0.5).
pub fn input_defaults(op: i32) -> (Option<f32>, Option<f32>) {
    match op {
        2 | 3 | 10 | 17 | 19 | 40 => (Some(1.0), None),
        0 | 1 => (Some(0.0), None),
        36 => (Some(1.0), Some(0.0)),
        _ => (None, None),
    }
}

/// Dynamic labels for the three Value inputs under `op`.
pub fn input_labels(op: i32) -> [&'static str; 3] {
    let first = match op { 10 => "Base", 28 => "Radians", 27 => "Degrees", _ => "Value" };
    let second = match op {
        34 => "Max", 36 => "Multiplier", 15 | 16 => "Threshold", 37 => "Scale",
        33 => "Increment", 10 => "Exponent", 11 => "Base", _ => "Value",
    };
    let third = match op {
        34 => "Min", 36 => "Addend", 35 => "Epsilon", 38 | 39 => "Distance", _ => "Value",
    };
    [first, second, third]
}

/// Inverse evaluation: recover the first input from output and second input
/// for the four invertible arithmetic operations.
pub fn eval_inverse(op: i32, output: f32, second: f32) -> Option<f32> {
    match op {
        0 => Some(output - second),
        1 => Some(output + second),
        2 => Some(if second != 0.0 { output / second } else { 0.0 }),
        3 => Some(output * second),
        _ => None,
    }
}

/// Whether abstract-element evaluation propagates through this operation.
pub fn propagates_elem(op: i32) -> bool { matches!(op, 0 | 1 | 2 | 3) }

/// Link-search offers every operation except that compare-like operations
/// are hidden where a dedicated Compare node exists.
pub fn link_search_visible(op: i32, compare_node_supported: bool) -> bool {
    !(compare_node_supported && matches!(op, 15 | 16 | 35))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeMath");
        assert_eq!(NODE_TYPES[0].sockets.len(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Value");
        assert!(GPU_PLAN.kernels.contains(&"clamp_value"));
    }

    #[test]
    fn math_ops() {
        assert_eq!(eval_math(0, 1.0, 2.0, 0.0), 3.0);
        assert_eq!(eval_math(36, 2.0, 3.0, 4.0), 10.0);
        assert_eq!(eval_math(40, -1.0, 3.0, 0.0), 2.0);
        assert_eq!(eval_inverse(2, 6.0, 3.0), Some(2.0));
        assert_eq!(input_labels(10), ["Base", "Exponent", "Value"]);
        assert_eq!(eval_math_clamped(0, 2.0, 2.0, 0.0, true), 1.0);
    }
}
