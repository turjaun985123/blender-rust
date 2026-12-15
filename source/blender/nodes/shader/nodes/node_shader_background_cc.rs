//! Rust port of `source/blender/nodes/shader/nodes/node_shader_background.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_background.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeBackground", ui_name: "Background", ui_description: "Add background light emission.\nNote: This node should only be used for the world surface output", legacy_type: 130, legacy_enum_name: "BACKGROUND", node_class: 40, default_width: None, gpu_function: Some("node_background"), has_materialx: false, alias: None, add_ui_poll: Some("world_shader_nodes_poll"), button_properties: &[], init_custom1: None, is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::Color([0.8, 0.8, 0.8, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Color of the emitted light") },
    SocketDecl { name: "Strength", identifier: "Strength", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1000000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Strength of the emitted light") },
    SocketDecl { name: "Weight", identifier: "Weight", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: true, panel: None, subtype: None, description: None },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Background", identifier: "Background", kind: SocketKind::Shader, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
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

pub const STRENGTH_TRANSLATION_CONTEXT: &'static str = "BLT_I18NCONTEXT_AMOUNT";
/// Emitted radiance for constant inputs: color scaled by strength.
pub fn emitted(color: [f32; 4], strength: f32) -> [f32; 4] {
    [color[0] * strength, color[1] * strength, color[2] * strength, color[3]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn emit() { assert_eq!(emitted([0.8, 0.8, 0.8, 1.0], 2.0)[0], 1.6);
        assert_eq!(visible_inputs(false).len(), 2); assert_eq!(visible_inputs(true).len(), 3); }
}
