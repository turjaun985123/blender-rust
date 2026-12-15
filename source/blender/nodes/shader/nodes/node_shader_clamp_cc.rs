//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_clamp.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_clamp.cc";
pub const ORIGINAL_LINES: u32 = 123;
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
pub const NODE_CLAMP_MINMAX: i32 = 0;
pub const NODE_CLAMP_RANGE: i32 = 1;
pub const NODE_CLASS_CONVERTER: i32 = 8;

/// Declared sockets for `ShaderNodeClamp` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Value", identifier: "Value", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Min", identifier: "Min", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Max", identifier: "Max", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Result", identifier: "Result", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeClamp",
        legacy_type_name: Some("SH_NODE_CLAMP"),
        legacy_type: Some(703),
        ui_name: "Clamp",
        ui_description: "Clamp a value between a minimum and a maximum",
        enum_name_legacy: Some("CLAMP"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::sh_node_clamp_declare"), ("draw_buttons", "file_ns::node_shader_buts_clamp"), ("initfunc", "file_ns::node_shader_init_clamp"), ("gpu_fn", "file_ns::gpu_shader_clamp"), ("build_multi_function", "file_ns::sh_node_clamp_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx"), ("deduplicate_equal", "bke::node_equal_common"), ("deduplicate_hash", "bke::node_hash_common")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = true;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["clamp_type"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "NODE_CLAMP_MINMAX")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["clamp_minmax"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[("Value", "Float"), ("Min", "Float"), ("Max", "Float")],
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

/// `NODE_CLAMP_MINMAX` clamps between the ordered bounds; `NODE_CLAMP_RANGE`
/// clamps between Min/Max in the given order (reversed range inverts).
pub fn eval_clamp(clamp_type: i32, value: f32, min: f32, max: f32) -> f32 {
    if clamp_type == NODE_CLAMP_MINMAX {
        clamp_range(value, min.min(max), min.max(max))
    } else if min < max {
        value.clamp(min, max)
    } else {
        value.clamp(max, min)
    }
}

/// GPU kernel selected by clamp type.
pub fn gpu_kernel(clamp_type: i32) -> &'static str {
    if clamp_type == NODE_CLAMP_MINMAX { "clamp_minmax" } else { "clamp_range" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeClamp");
        assert_eq!(NODE_TYPES[0].sockets.len(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Value");
        assert!(GPU_PLAN.kernels.contains(&"clamp_minmax"));
    }

    #[test]
    fn clamp_modes() {
        assert_eq!(eval_clamp(0, 2.0, 0.0, 1.0), 1.0);
        assert_eq!(eval_clamp(1, -1.0, 1.0, 0.0), 0.0);
        assert_eq!(gpu_kernel(1), "clamp_range");
    }
}
