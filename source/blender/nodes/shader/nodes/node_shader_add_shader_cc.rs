//! Rust port of `source/blender/nodes/shader/nodes/node_shader_add_shader.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_add_shader.cc";
pub const ORIGINAL_LINES: u32 = 81;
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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeAddShader", ui_name: "Add Shader", ui_description: "Add two Shaders together", legacy_type: 156, legacy_enum_name: "ADD_SHADER", node_class: 40, default_width: None, gpu_function: Some("node_add_shader"), has_materialx: true, alias: None, add_ui_poll: None, button_properties: &[], init_custom1: None, is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Shader", identifier: "Shader", kind: SocketKind::Shader, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Shader", identifier: "Shader_001", kind: SocketKind::Shader, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Shader", identifier: "Shader", kind: SocketKind::Shader, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialXTarget { Bsdf, Edf, SurfaceOpacity, Other }
#[derive(Clone, Debug, PartialEq)]
pub enum MaterialXExpr { Empty, Input(usize), Add(Box<MaterialXExpr>, Box<MaterialXExpr>), Scale(Box<MaterialXExpr>, f32) }

/// MaterialX lowering: only BSDF/EDF/opacity targets are produced; a single
/// connected shader passes through, opacity averages, otherwise shaders add.
pub fn materialx_expr(target: MaterialXTarget, first: bool, second: bool) -> MaterialXExpr {
    if target == MaterialXTarget::Other || (!first && !second) { return MaterialXExpr::Empty; }
    if first && !second { return MaterialXExpr::Input(0); }
    if !first && second { return MaterialXExpr::Input(1); }
    let sum = MaterialXExpr::Add(Box::new(MaterialXExpr::Input(0)), Box::new(MaterialXExpr::Input(1)));
    if target == MaterialXTarget::SurfaceOpacity { MaterialXExpr::Scale(Box::new(sum), 0.5) } else { sum }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sockets_and_mx() {
        assert_eq!(INPUTS[1].identifier, "Shader_001");
        assert_eq!(materialx_expr(MaterialXTarget::Bsdf, true, false), MaterialXExpr::Input(0));
        assert!(matches!(materialx_expr(MaterialXTarget::SurfaceOpacity, true, true), MaterialXExpr::Scale(_, 0.5)));
        assert_eq!(materialx_expr(MaterialXTarget::Other, true, true), MaterialXExpr::Empty);
    }
}
