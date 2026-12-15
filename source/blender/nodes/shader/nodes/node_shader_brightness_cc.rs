//! Rust port of `source/blender/nodes/shader/nodes/node_shader_brightness.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_brightness.cc";
pub const ORIGINAL_LINES: u32 = 84;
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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeBrightContrast", ui_name: "Brightness/Contrast", ui_description: "Control the brightness and contrast of the input color", legacy_type: 165, legacy_enum_name: "BRIGHTCONTRAST", node_class: 3, default_width: None, gpu_function: Some("brightness_contrast"), has_materialx: true, alias: None, add_ui_poll: None, button_properties: &[], init_custom1: None, is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::Color([1.0, 1.0, 1.0, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Color input on which correction will be applied") },
    SocketDecl { name: "Brightness", identifier: "Bright", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(-100.0), max: Some(100.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Brightness correction value.\nAn additive-type factor by which to increase the overall brightness of the image. Use a negative number to darken an image, and a positive number to brighten it") },
    SocketDecl { name: "Contrast", identifier: "Contrast", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(-100.0), max: Some(100.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Contrast correction value.\nA scaling type factor by which to make brighter pixels brighter, but keeping the darker pixels dark. Use a negative number to decrease contrast, and a positive number to increase it") },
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

/// Per-channel correction used by the MaterialX lowering:
/// `max(bright + color * (contrast + 1) - contrast * 0.5, 0)`.
pub fn correct_channel(color: f32, bright: f32, contrast: f32) -> f32 {
    (bright + color * (contrast + 1.0) - contrast * 0.5).max(0.0)
}
pub fn correct(color: [f32; 3], bright: f32, contrast: f32) -> [f32; 3] {
    [correct_channel(color[0], bright, contrast),
     correct_channel(color[1], bright, contrast),
     correct_channel(color[2], bright, contrast)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn corrects() { assert_eq!(correct([0.5, 0.0, 1.0], 0.0, 0.0), [0.5, 0.0, 1.0]);
        assert_eq!(INPUTS[1].identifier, "Bright"); }
}
