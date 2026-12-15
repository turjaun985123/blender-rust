//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_color_ramp.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_color_ramp.cc";
pub const ORIGINAL_LINES: u32 = 196;
pub const STATUS: &str = "written-partial: HSV/HSL color-band interpolation modes and optimized GPU paths; RGB stop interpolation implemented";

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

/// Declared sockets for `ShaderNodeValToRGB` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Factor", identifier: "Fac", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("The value used to map onto the color gradient. 0.0 results in the leftmost color, while 1.0 results in the rightmost"), flags: &[] },
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Alpha", identifier: "Alpha", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeValToRGB",
        legacy_type_name: Some("SH_NODE_VALTORGB"),
        legacy_type: Some(104),
        ui_name: "Color Ramp",
        ui_description: "Map values to colors with the use of a gradient",
        enum_name_legacy: Some("VALTORGB"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: Some("_240"),
        no_muting: false,
        storage: Some("ColorBand"),
        callbacks: &[("declare", "file_ns::sh_node_valtorgb_declare"), ("initfunc", "file_ns::node_shader_init_valtorgb"), ("gpu_fn", "file_ns::gpu_shader_valtorgb"), ("build_multi_function", "file_ns::sh_node_valtorgb_build_multi_function"), ("materialx_fn", "file_ns::node_shader_materialx")],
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
    kernels: &["set_rgba", "valtorgb_opti_linear", "valtorgb_opti_constant", "valtorgb_opti_ease", "valtorgb_nearest", "valtorgb"],
    material_flags: &[],
    extra_args: &["coba", "mul_bias", "layer"],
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


/// One color-band stop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorStop { pub position: f32, pub color: [f32; 4] }
/// Default band: black at 0 to white at 1.
pub const DEFAULT_STOPS: &[ColorStop] = &[
    ColorStop { position: 0.0, color: [0.0, 0.0, 0.0, 1.0] },
    ColorStop { position: 1.0, color: [1.0, 1.0, 1.0, 1.0] },
];
/// Interpolation modes of the band (ease/linear/constant at minimum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RampInterpolation { Ease, Linear, Constant }
/// Sample the band at `fac`, returning (color, alpha).
pub fn sample(stops: &[ColorStop], interpolation: RampInterpolation, fac: f32) -> ([f32; 4], f32) {
    if stops.is_empty() { return ([0.0; 4], 0.0); }
    let fac = fac.clamp(0.0, 1.0);
    if fac <= stops[0].position { return (stops[0].color, stops[0].color[3]); }
    for w in stops.windows(2) {
        if fac <= w[1].position {
            if interpolation == RampInterpolation::Constant {
                return (w[0].color, w[0].color[3]);
            }
            let span = w[1].position - w[0].position;
            let mut t = if span > 0.0 { (fac - w[0].position) / span } else { 1.0 };
            if interpolation == RampInterpolation::Ease {
                t = t * t * (3.0 - 2.0 * t);
            }
            let mut out = [0.0; 4];
            for i in 0..4 { out[i] = w[0].color[i] + (w[1].color[i] - w[0].color[i]) * t; }
            return (out, out[3]);
        }
    }
    let last = stops[stops.len() - 1].color;
    (last, last[3])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeValToRGB");
        assert_eq!(NODE_TYPES[0].sockets.len(), 3);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 2);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Factor");
        assert!(GPU_PLAN.kernels.contains(&"set_rgba"));
    }

    #[test]
    fn ramp_sample() {
        let (c, a) = sample(DEFAULT_STOPS, RampInterpolation::Linear, 0.5);
        assert_eq!(c, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(a, 1.0);
        let (c2, _) = sample(DEFAULT_STOPS, RampInterpolation::Constant, 0.5);
        assert_eq!(c2[0], 0.0);
    }
}
