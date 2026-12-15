//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_map_range.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_map_range.cc";
pub const ORIGINAL_LINES: u32 = 550;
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
pub const NODE_CLASS_OP_VECTOR: i32 = 4;
pub const NODE_MAP_RANGE_LINEAR: i32 = 0;
pub const NODE_MAP_RANGE_SMOOTHERSTEP: i32 = 3;
pub const NODE_MAP_RANGE_SMOOTHSTEP: i32 = 2;
pub const NODE_MAP_RANGE_STEPPED: i32 = 1;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_IN: i32 = 1;
pub const SOCK_INT: i32 = 6;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_VECTOR: i32 = 1;

/// Declared sockets for `ShaderNodeMapRange` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "From Min", identifier: "From Min", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "From Max", identifier: "From Max", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "To Min", identifier: "To Min", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "To Max", identifier: "To Max", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Steps", identifier: "Steps", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[4.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "From Min", identifier: "From_Min_FLOAT3", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "From Max", identifier: "From_Max_FLOAT3", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "To Min", identifier: "To_Min_FLOAT3", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "To Max", identifier: "To_Max_FLOAT3", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Steps", identifier: "Steps_FLOAT3", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.0, 4.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Result", identifier: "Result", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Vector", identifier: "Vector", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeMapRange",
        legacy_type_name: Some("SH_NODE_MAP_RANGE"),
        legacy_type: Some(702),
        ui_name: "Map Range",
        ui_description: "Remap a value from a range to a target range",
        enum_name_legacy: Some("MAP_RANGE"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: Some("NodeMapRange"),
        callbacks: &[("declare", "file_ns::sh_node_map_range_declare"), ("draw_buttons", "file_ns::node_shader_buts_map_range"), ("ui_class", "file_ns::node_shader_map_range_ui_class"), ("initfunc", "file_ns::node_shader_init_map_range"), ("updatefunc", "file_ns::node_shader_update_map_range"), ("gpu_fn", "file_ns::gpu_shader_map_range"), ("build_multi_function", "file_ns::sh_node_map_range_build_multi_function"), ("gather_link_search_ops", "file_ns::node_map_range_gather_link_searches"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = true;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["data_type", "interpolation_type", "clamp"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "true"), ("custom2", "NODE_MAP_RANGE_LINEAR"), ("clamp", "1"), ("data_type", "CD_PROP_FLOAT"), ("interpolation_type", "NODE_MAP_RANGE_LINEAR")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("(by type)", "new_input_availability[index]"), ("(by type)", "new_output_availability[index]")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["map_range_linear", "clamp_range", "vector_map_range_linear", "vector_map_range_stepped", "vector_map_range_smoothstep", "vector_map_range_smootherstep", "map_range_stepped", "map_range_smoothstep", "map_range_smootherstep"],
    material_flags: &[],
    extra_args: &["clamp"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["remap"],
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


/// Clamp `v` into `[lo, hi]`, tolerating a reversed range.
pub fn clamp_range(v: f32, lo: f32, hi: f32) -> f32 {
    if lo > hi { v.clamp(hi, lo) } else { v.clamp(lo, hi) }
}

/// Map `value` from `[from_min, from_max]` to `[to_min, to_max]` under the
/// interpolation type (`NODE_MAP_RANGE_*`); `steps` only affects Stepped.
/// A degenerate source range yields `to_min` (safe-divide semantics).
pub fn map_range(interpolation: i32, clamp: bool, value: f32,
                 from_min: f32, from_max: f32, to_min: f32, to_max: f32, steps: f32) -> f32 {
    let denom = from_max - from_min;
    let mut factor = if denom != 0.0 { (value - from_min) / denom } else { 0.0 };
    match interpolation {
        NODE_MAP_RANGE_STEPPED => {
            if steps > 0.0 { factor = (factor * (steps + 1.0)).floor() / steps; }
        }
        NODE_MAP_RANGE_SMOOTHSTEP => {
            let t = factor.clamp(0.0, 1.0);
            factor = t * t * (3.0 - 2.0 * t);
        }
        NODE_MAP_RANGE_SMOOTHERSTEP => {
            let t = factor.clamp(0.0, 1.0);
            factor = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        }
        _ => {}
    }
    let result = to_min + factor * (to_max - to_min);
    if clamp { clamp_range(result, to_min, to_max) } else { result }
}

/// Component-wise vector form.
pub fn map_range_vector(interpolation: i32, clamp: bool, value: [f32; 3],
                        from_min: [f32; 3], from_max: [f32; 3],
                        to_min: [f32; 3], to_max: [f32; 3], steps: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = map_range(interpolation, clamp, value[i], from_min[i], from_max[i],
                           to_min[i], to_max[i], steps[i]);
    }
    out
}

/// Whether the Steps sockets are shown (only for Stepped interpolation).
pub fn steps_available(interpolation: i32) -> bool {
    interpolation == NODE_MAP_RANGE_STEPPED
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeMapRange");
        assert_eq!(NODE_TYPES[0].sockets.len(), 14);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 12);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Value");
        assert!(GPU_PLAN.kernels.contains(&"map_range_linear"));
    }

    #[test]
    fn map_range_modes() {
        assert_eq!(map_range(0, true, 0.5, 0.0, 1.0, 0.0, 10.0, 4.0), 5.0);
        assert_eq!(map_range(0, true, 2.0, 0.0, 1.0, 0.0, 10.0, 4.0), 10.0);
        assert!((map_range(2, false, 0.5, 0.0, 1.0, 0.0, 1.0, 4.0) - 0.5).abs() < 1e-6);
        assert!(steps_available(1) && !steps_available(0));
    }
}
