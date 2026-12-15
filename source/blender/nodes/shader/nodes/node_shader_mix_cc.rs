//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_mix.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_mix.cc";
pub const ORIGINAL_LINES: u32 = 697;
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
pub const MA_RAMP_ADD: i32 = 1;
pub const MA_RAMP_BLEND: i32 = 0;
pub const MA_RAMP_BURN: i32 = 11;
pub const MA_RAMP_COLOR: i32 = 15;
pub const MA_RAMP_DARK: i32 = 7;
pub const MA_RAMP_DIFF: i32 = 6;
pub const MA_RAMP_DIV: i32 = 5;
pub const MA_RAMP_DODGE: i32 = 10;
pub const MA_RAMP_EXCLUSION: i32 = 18;
pub const MA_RAMP_HUE: i32 = 12;
pub const MA_RAMP_LIGHT: i32 = 8;
pub const MA_RAMP_LINEAR: i32 = 17;
pub const MA_RAMP_MULT: i32 = 2;
pub const MA_RAMP_OVERLAY: i32 = 9;
pub const MA_RAMP_SAT: i32 = 13;
pub const MA_RAMP_SCREEN: i32 = 4;
pub const MA_RAMP_SOFT: i32 = 16;
pub const MA_RAMP_SUB: i32 = 3;
pub const MA_RAMP_VAL: i32 = 14;
pub const NODE_CLASS_CONVERTER: i32 = 8;
pub const NODE_CLASS_OP_COLOR: i32 = 3;
pub const NODE_CLASS_OP_VECTOR: i32 = 4;
pub const NODE_MIX_MODE_NON_UNIFORM: i32 = 1;
pub const NODE_MIX_MODE_UNIFORM: i32 = 0;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_IN: i32 = 1;
pub const SOCK_INT: i32 = 6;
pub const SOCK_OUT: i32 = 2;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_VECTOR: i32 = 1;

/// Declared sockets for `ShaderNodeMix` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Factor", identifier: "Factor_Float", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of mixing between the A and B inputs"), flags: &["no_muted_links"] },
    SocketDecl { name: "Factor", identifier: "Factor_Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.0, 0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of mixing between the A and B vector inputs"), flags: &["no_muted_links"] },
    SocketDecl { name: "A", identifier: "A_Float", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: Some("Value of the first floating number input"), flags: &["is_default_link_socket", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "B", identifier: "B_Float", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-10000.0), max: Some(10000.0), subtype: None, description: Some("Value of the second floating number input"), flags: &["translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "A", identifier: "A_Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Value of the first vector input"), flags: &["is_default_link_socket", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "B", identifier: "B_Vector", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Value of the second vector input"), flags: &["translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "A", identifier: "A_Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.5, 0.5, 0.5, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Value of the first color input"), flags: &["is_default_link_socket", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "B", identifier: "B_Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.5, 0.5, 0.5, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Value of the second color input"), flags: &["translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "A", identifier: "A_Rotation", socket_type: SocketType::Rotation, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["is_default_link_socket", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "B", identifier: "B_Rotation", socket_type: SocketType::Rotation, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "Result", identifier: "Result_Float", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Result", identifier: "Result_Vector", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Result", identifier: "Result_Color", socket_type: SocketType::Color, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Result", identifier: "Result_Rotation", socket_type: SocketType::Rotation, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeMix",
        legacy_type_name: Some("SH_NODE_MIX"),
        legacy_type: Some(713),
        ui_name: "Mix",
        ui_description: "Mix values by a factor",
        enum_name_legacy: Some("MIX"),
        node_class_name: Some("NODE_CLASS_CONVERTER"),
        node_class: Some(8),
        width: None,
        no_muting: false,
        storage: Some("NodeShaderMix"),
        callbacks: &[("declare", "file_ns::sh_node_mix_declare"), ("ui_class", "file_ns::sh_node_mix_ui_class"), ("gpu_fn", "file_ns::gpu_shader_mix"), ("updatefunc", "file_ns::sh_node_mix_update"), ("initfunc", "file_ns::node_mix_init"), ("build_multi_function", "file_ns::sh_node_mix_build_multi_function"), ("draw_buttons", "file_ns::sh_node_mix_layout"), ("labelfunc", "file_ns::sh_node_mix_label"), ("gather_link_search_ops", "file_ns::node_mix_gather_link_searches"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = true;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["data_type", "factor_mode", "blend_type", "clamp_result", "clamp_factor"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("data_type", "SOCK_FLOAT"), ("factor_mode", "NODE_MIX_MODE_UNIFORM"), ("clamp_factor", "1"), ("clamp_result", "0"), ("blend_type", "MA_RAMP_BLEND")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("(by type)", "!use_vector_factor"), ("(by type)", "use_vector_factor"), ("(by type)", "socket->type == data_type"), ("(by type)", "socket.type == data_type")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["node_mix_clamp_vector", "node_mix_clamp_value", "Factor_Float", "Factor_Vector", "node_mix_clamp_color", "node_mix_float", "node_mix_blend", "node_mix_add", "node_mix_mult", "node_mix_sub", "node_mix_screen", "node_mix_div_fallback", "node_mix_diff", "node_mix_exclusion", "node_mix_dark", "node_mix_light", "node_mix_overlay", "node_mix_dodge", "node_mix_burn", "node_mix_hue", "node_mix_sat", "node_mix_val", "node_mix_color", "node_mix_soft", "node_mix_linear", "node_mix_rotation"],
    material_flags: &[],
    extra_args: &["in", "min", "max"],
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

/// Storage defaults installed at creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MixStorage {
    pub data_type: i32,
    pub factor_mode: i32,
    pub clamp_factor: bool,
    pub clamp_result: bool,
    pub blend_type: i32,
}
pub const DEFAULT_STORAGE: MixStorage = MixStorage {
    data_type: SOCK_FLOAT, factor_mode: NODE_MIX_MODE_UNIFORM,
    clamp_factor: true, clamp_result: false, blend_type: MA_RAMP_BLEND,
};

fn fac(factor: f32, clamp_factor: bool) -> f32 {
    if clamp_factor { factor.clamp(0.0, 1.0) } else { factor }
}
pub fn mix_float(factor: f32, a: f32, b: f32, clamp_factor: bool) -> f32 {
    a + (b - a) * fac(factor, clamp_factor)
}
pub fn mix_vector_uniform(factor: f32, a: [f32; 3], b: [f32; 3], clamp_factor: bool) -> [f32; 3] {
    let t = fac(factor, clamp_factor);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn mix_vector_non_uniform(factor: [f32; 3], a: [f32; 3], b: [f32; 3],
                              clamp_factor: bool) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 { out[i] = a[i] + (b[i] - a[i]) * fac(factor[i], clamp_factor); }
    out
}
pub fn mix_color(storage: MixStorage, factor: f32, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let mut out = ramp_blend(storage.blend_type, a, fac(factor, storage.clamp_factor), b);
    if storage.clamp_result {
        for c in &mut out { *c = c.clamp(0.0, 1.0); }
    }
    out
}
/// Quaternion (w, x, y, z) spherical interpolation for Rotation data.
pub fn mix_rotation(factor: f32, a: [f32; 4], b: [f32; 4], clamp_factor: bool) -> [f32; 4] {
    let t = fac(factor, clamp_factor);
    let mut dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let mut bb = b;
    if dot < 0.0 { dot = -dot; for c in &mut bb { *c = -*c; } }
    if dot > 0.9995 {
        let mut out = [0.0; 4];
        for i in 0..4 { out[i] = a[i] + (bb[i] - a[i]) * t; }
        let n = out.iter().map(|c| c * c).sum::<f32>().sqrt();
        if n > 0.0 { for c in &mut out { *c /= n; } }
        return out;
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin = theta.sin();
    let (wa, wb) = (((1.0 - t) * theta).sin() / sin, (t * theta).sin() / sin);
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = wa * a[i] + wb * bb[i]; }
    out
}
/// Socket identifiers visible for a storage configuration.
pub fn visible_sockets(storage: MixStorage) -> &'static [&'static str] {
    match storage.data_type {
        SOCK_RGBA => &["Factor_Float", "A_Color", "B_Color", "Result_Color"],
        SOCK_VECTOR if storage.factor_mode != NODE_MIX_MODE_UNIFORM =>
            &["Factor_Vector", "A_Vector", "B_Vector", "Result_Vector"],
        SOCK_VECTOR => &["Factor_Float", "A_Vector", "B_Vector", "Result_Vector"],
        14 => &["Factor_Float", "A_Rotation", "B_Rotation", "Result_Rotation"],
        _ => &["Factor_Float", "A_Float", "B_Float", "Result_Float"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeMix");
        assert_eq!(NODE_TYPES[0].sockets.len(), 14);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 10);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Factor");
        assert!(GPU_PLAN.kernels.contains(&"node_mix_clamp_vector"));
    }

    #[test]
    fn mix_modes() {
        assert_eq!(mix_float(0.25, 0.0, 4.0, true), 1.0);
        assert_eq!(mix_color(DEFAULT_STORAGE, 1.0, [0.0; 4], [1.0, 0.0, 0.0, 1.0]),
                   [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(visible_sockets(DEFAULT_STORAGE)[0], "Factor_Float");
    }
}
