//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_sepcomb_color.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_sepcomb_color.cc";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial: YCC/YUV component conversion (GPU kernels recorded); RGB/HSV/HSL implemented";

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
pub const NODE_COMBSEP_COLOR_HSL: i32 = 2;
pub const NODE_COMBSEP_COLOR_HSV: i32 = 1;
pub const NODE_COMBSEP_COLOR_RGB: i32 = 0;

/// Declared sockets for `ShaderNodeSeparateColor` in declaration order.
pub const SOCKETS_0: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.8, 0.8, 0.8, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Red", identifier: "Red", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["dynamic_label:Red/Hue"] },
    SocketDecl { name: "Green", identifier: "Green", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["dynamic_label:Green/Saturation"] },
    SocketDecl { name: "Blue", identifier: "Blue", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["dynamic_label:Blue/Lightness"] },
];

pub const PANELS_0: &[PanelDecl] = &[];

/// Declared sockets for `ShaderNodeCombineColor` in declaration order.
pub const SOCKETS_1: &[SocketDecl] = &[
    SocketDecl { name: "Red", identifier: "Red", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &["dynamic_label:Red/Hue"] },
    SocketDecl { name: "Green", identifier: "Green", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &["dynamic_label:Green/Saturation"] },
    SocketDecl { name: "Blue", identifier: "Blue", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &["dynamic_label:Blue/Lightness"] },
    SocketDecl { name: "Color", identifier: "Color", socket_type: SocketType::Color, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_1: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeSeparateColor",
        legacy_type_name: Some("SH_NODE_SEPARATE_COLOR"),
        legacy_type: Some(712),
        ui_name: "Separate Color",
        ui_description: "Split a color into its individual components using multiple models",
        enum_name_legacy: Some("SEPARATE_COLOR"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: Some("NodeCombSepColor"),
        callbacks: &[("declare", "file_ns::sh_node_sepcolor_declare"), ("initfunc", "node_combsep_color_init"), ("gpu_fn", "file_ns::gpu_shader_sepcolor"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS_0, panels: PANELS_0,
    },
    NodeTypeDecl {
        idname: "ShaderNodeCombineColor",
        legacy_type_name: Some("SH_NODE_COMBINE_COLOR"),
        legacy_type: Some(711),
        ui_name: "Combine Color",
        ui_description: "Create a color from individual components using multiple models",
        enum_name_legacy: Some("COMBINE_COLOR"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: Some("NodeCombSepColor"),
        callbacks: &[("declare", "file_ns::sh_node_combcolor_declare"), ("initfunc", "node_combsep_color_init"), ("gpu_fn", "file_ns::gpu_shader_combcolor"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS_1, panels: PANELS_1,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("mode", "NODE_COMBSEP_COLOR_RGB")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["separate_color_rgb", "separate_color_hsv", "separate_color_hsl"],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["rgbtohsv", "combine3", "hsvtorgb"],
    inputs: &[("Color", "Color3"), ("Red", "Float"), ("Green", "Float"), ("Blue", "Float")],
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


/// Color blend modes (`MA_RAMP_*`), matching the ramp-blend semantics:
/// `fac` mixes the blended result over `a`; alpha follows the same mix.
pub fn ramp_blend(mode: i32, a: [f32; 4], fac: f32, b: [f32; 4]) -> [f32; 4] {
    let mut r = [0.0f32; 4];
    for i in 0..3 {
        let (x, y) = (a[i], b[i]);
        r[i] = match mode {
            1 => x + y,
            2 => x * y,
            3 => x - y,
            4 => 1.0 - (1.0 - x) * (1.0 - y),
            5 => if y != 0.0 { x / y } else { 0.0 },
            6 => (x - y).abs(),
            7 => x.min(y),
            8 => x.max(y),
            9 => if x < 0.5 { 2.0 * x * y } else { 1.0 - 2.0 * (1.0 - x) * (1.0 - y) },
            10 => if y < 1.0 { x / (1.0 - y) } else { 1.0 },
            11 => if y > 0.0 { 1.0 - (1.0 - x) / y } else { 0.0 },
            17 => x + 2.0 * (y - 0.5),
            18 => x + y - 2.0 * x * y,
            16 => { let d = if x < 0.25 { ((16.0 * x - 12.0) * x + 4.0) * x } else { x.sqrt() };
                    if y < 0.5 { x - (1.0 - 2.0 * y) * x * (1.0 - x) }
                    else { x + (2.0 * y - 1.0) * (d - x) } }
            _ => y,
        };
    }
    if (12..=15).contains(&mode) {
        let (ha, sa, va) = rgb_to_hsv(a);
        let (hb, sb, vb) = rgb_to_hsv(b);
        let (h, s, v) = match mode {
            12 => (hb, sa, va),
            13 => (ha, sb, va),
            14 => (ha, sa, vb),
            _ => (hb, sb, va),
        };
        r = hsv_to_rgb(h, s, v, a[3]);
    }
    let mut out = [0.0f32; 4];
    for i in 0..4 { out[i] = a[i] * (1.0 - fac) + r[i] * fac; }
    out[3] = a[3] * (1.0 - fac) + b[3] * fac;
    out
}

/// RGB to HSV (hue in `[0, 1)`); achromatic colors get hue 0.
pub fn rgb_to_hsv(c: [f32; 4]) -> (f32, f32, f32) {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0) / 6.0
    } else if max == c[1] { ((c[2] - c[0]) / d + 2.0) / 6.0 }
    else { ((c[0] - c[1]) / d + 4.0) / 6.0 };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

/// HSV (hue in `[0, 1)`) to RGBA with the given alpha.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32, alpha: f32) -> [f32; 4] {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor();
    let f = h6 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i as i32 % 6 {
        0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t),
        3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q),
    };
    [r, g, b, alpha]
}

/// Component labels per mode (`NODE_COMBSEP_COLOR_*`): the three channel
/// sockets keep Red/Green/Blue identifiers but relabel dynamically.
pub fn component_labels(mode: i32) -> [&'static str; 3] {
    match mode {
        1 => ["Hue", "Saturation", "Value"],
        2 => ["Hue", "Saturation", "Lightness"],
        3 => ["Y", "Cb", "Cr"],
        4 => ["Y", "U", "V"],
        _ => ["Red", "Green", "Blue"],
    }
}
pub fn separate_color(mode: i32, c: [f32; 4]) -> Option<[f32; 3]> {
    match mode {
        0 => Some([c[0], c[1], c[2]]),
        1 => { let (h, s, v) = rgb_to_hsv(c); Some([h, s, v]) }
        2 => {
            let max = c[0].max(c[1]).max(c[2]);
            let min = c[0].min(c[1]).min(c[2]);
            let l = (max + min) / 2.0;
            let (h, _, v) = rgb_to_hsv(c);
            let s = if max == min { 0.0 }
                    else if l < 0.5 { (max - min) / (max + min) }
                    else { (max - min) / (2.0 - max - min) };
            let _ = v;
            Some([h, s, l])
        }
        _ => None,
    }
}
pub fn combine_color(mode: i32, c: [f32; 3]) -> Option<[f32; 4]> {
    match mode {
        0 => Some([c[0], c[1], c[2], 1.0]),
        1 => Some(hsv_to_rgb(c[0], c[1], c[2], 1.0)),
        2 => {
            let (h, s, l) = (c[0], c[1], c[2]);
            if s == 0.0 { return Some([l, l, l, 1.0]); }
            let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
            let p = 2.0 * l - q;
            let hue = |mut t: f32| {
                t = t.rem_euclid(1.0);
                if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t }
                else if t < 0.5 { q }
                else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 }
                else { p }
            };
            Some([hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0), 1.0])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 2);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeSeparateColor");
        assert_eq!(NODE_TYPES[0].sockets.len(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Color");
        assert_eq!(NODE_TYPES[1].idname, "ShaderNodeCombineColor");
        assert_eq!(NODE_TYPES[1].sockets.len(), 4);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| s.is_input).count(), 3);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[1].sockets[0].name, "Red");
        assert!(GPU_PLAN.kernels.contains(&"separate_color_rgb"));
    }

    #[test]
    fn color_modes() {
        assert_eq!(component_labels(1), ["Hue", "Saturation", "Value"]);
        let hsv = separate_color(1, [1.0, 0.0, 0.0, 1.0]).unwrap();
        assert_eq!(hsv, [0.0, 1.0, 1.0]);
        assert_eq!(combine_color(0, [0.1, 0.2, 0.3]), Some([0.1, 0.2, 0.3, 1.0]));
        assert_eq!(separate_color(3, [0.0; 4]), None);
    }
}
