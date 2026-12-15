//! Rust port of `source/blender/nodes/shader/nodes/node_shader_blackbody.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_blackbody.cc";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written-partial: color-management blackbody temperature-to-RGB table/conversion substituted by caller-supplied table";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind { Shader, Color, Float, Vector, Int }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultValue { None, Float(f32), Color([f32; 4]), Vector([f32; 3]), Int(i32) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SocketDecl {
    pub name: &'static str,
    pub identifier: &'static str,
    pub kind: SocketKind,
    pub default: DefaultValue,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub hide_value: bool,
    /// Only present in GPU-internal trees (the upstream "Weight"/internal sockets).
    pub gpu_internal_only: bool,
    pub panel: Option<&'static str>,
    pub subtype: Option<&'static str>,
    pub description: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeTypeInfo {
    pub idname: &'static str,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub legacy_type: i16,
    pub legacy_enum_name: &'static str,
    pub node_class: i32,
    pub default_width: Option<u16>,
    pub gpu_function: Option<&'static str>,
    pub has_materialx: bool,
    pub alias: Option<&'static str>,
    pub add_ui_poll: Option<&'static str>,
    pub button_properties: &'static [&'static str],
    pub init_custom1: Option<i32>,
    pub is_function_node: bool,
    pub custom_socket_order: bool,
}

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeBlackbody", ui_name: "Blackbody", ui_description: "Convert a blackbody temperature to an RGB value", legacy_type: 181, legacy_enum_name: "BLACKBODY", node_class: 8, default_width: Some(160), gpu_function: Some("node_blackbody"), has_materialx: true, alias: None, add_ui_poll: None, button_properties: &[], init_custom1: None, is_function_node: true, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Temperature", identifier: "Temperature", kind: SocketKind::Float, default: DefaultValue::Float(6500.0), min: Some(800.0), max: Some(12000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_COLOR_TEMPERATURE"), description: None },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
];

/// Inputs visible for a tree; GPU-internal sockets appear only in internal trees.
pub fn visible_inputs(is_gpu_internal: bool) -> Vec<&'static SocketDecl> {
    INPUTS.iter().filter(|s| is_gpu_internal || !s.gpu_internal_only).collect()
}
pub fn input_by_identifier(identifier: &str) -> Option<&'static SocketDecl> {
    INPUTS.iter().find(|s| s.identifier == identifier)
}
pub fn output_by_identifier(identifier: &str) -> Option<&'static SocketDecl> {
    OUTPUTS.iter().find(|s| s.identifier == identifier)
}
/// Registration record (the stand-in for registering the type with the node system).
pub fn register_node_type() -> NodeTypeInfo { NODE_INFO }

pub const CM_TABLE: usize = 256;
pub const TABLE_SIZE: usize = CM_TABLE + 1;
pub const TEMPERATURE_MIN: f32 = 800.0;
pub const TEMPERATURE_MAX: f32 = 12000.0;
/// Sample a caller-built RGBA temperature table (TABLE_SIZE entries spanning
/// 800..12000 K) with clamping, mirroring the GPU color-band lookup shape.
pub fn sample_table(table: &[[f32; 4]], temperature: f32) -> Option<[f32; 4]> {
    if table.len() != TABLE_SIZE { return None; }
    let t = ((temperature - TEMPERATURE_MIN) / (TEMPERATURE_MAX - TEMPERATURE_MIN)).clamp(0.0, 1.0);
    let pos = t * CM_TABLE as f32;
    let i = (pos.floor() as usize).min(CM_TABLE - 1);
    let frac = pos - i as f32;
    let mut out = [0.0; 4];
    for c in 0..4 { out[c] = table[i][c] + (table[i + 1][c] - table[i][c]) * frac; }
    Some(out)
}
pub const MATERIALX_CATEGORY: &'static str = "blackbody";
pub const MATERIALX_INPUT: &'static str = "temperature";

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table() { let t = vec![[1.0, 0.0, 0.0, 1.0]; TABLE_SIZE];
        assert_eq!(sample_table(&t, 6500.0), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(sample_table(&t[..3], 6500.0), None); }
}
