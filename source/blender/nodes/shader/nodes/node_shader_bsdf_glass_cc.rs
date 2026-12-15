//! Rust port of `source/blender/nodes/shader/nodes/node_shader_bsdf_glass.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bsdf_glass.cc";
pub const ORIGINAL_LINES: u32 = 161;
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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeBsdfGlass", ui_name: "Glass BSDF", ui_description: "Glass-like shader mixing refraction and reflection at grazing angles", legacy_type: 134, legacy_enum_name: "BSDF_GLASS", node_class: 40, default_width: Some(160), gpu_function: Some("node_bsdf_glass"), has_materialx: true, alias: None, add_ui_poll: Some("object_shader_nodes_poll"), button_properties: &["distribution"], init_custom1: Some(4), is_function_node: false, custom_socket_order: true };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::Color([1.0, 1.0, 1.0, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Roughness", identifier: "Roughness", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: None },
    SocketDecl { name: "Anisotropy", identifier: "Anisotropy", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(-1.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Amount of anisotropy for specular reflection. Higher absolute values give elongated highlights along the tangent direction") },
    SocketDecl { name: "Rotation", identifier: "Rotation", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Rotates the direction of anisotropy, with 1.0 going full circle") },
    SocketDecl { name: "IOR", identifier: "IOR", kind: SocketKind::Float, default: DefaultValue::Float(1.5), min: Some(0.0), max: Some(1000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Normal", identifier: "Normal", kind: SocketKind::Vector, default: DefaultValue::None, min: None, max: None, hide_value: true, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Tangent", identifier: "Tangent", kind: SocketKind::Vector, default: DefaultValue::None, min: None, max: None, hide_value: true, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Weight", identifier: "Weight", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: true, panel: None, subtype: None, description: None },
    SocketDecl { name: "Thin Film Thickness", identifier: "Thin Film Thickness", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(100000.0), hide_value: false, gpu_internal_only: false, panel: Some("Thin Film"), subtype: Some("PROP_WAVELENGTH"), description: Some("Thickness of the film in nanometers") },
    SocketDecl { name: "Thin Film IOR", identifier: "Thin Film IOR", kind: SocketKind::Float, default: DefaultValue::Float(1.33), min: Some(1.0), max: Some(1000.0), hide_value: false, gpu_internal_only: false, panel: Some("Thin Film"), subtype: None, description: Some("Index of refraction (IOR) of the thin film") },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "BSDF", identifier: "BSDF", kind: SocketKind::Shader, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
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

pub const SHD_GLOSSY_MULTI_GGX: i32 = 4;
pub const THIN_FILM_PANEL_DEFAULT_CLOSED: bool = true;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuPlan { pub needs_world_normal: bool, pub glossy: bool, pub refract: bool,
    pub reflection_maybe_colored: bool, pub refraction_maybe_colored: bool, pub use_multi_scatter: f32 }
pub fn gpu_plan(normal_linked: bool, color_might_be_tinted: bool, distribution: i32) -> GpuPlan {
    GpuPlan { needs_world_normal: !normal_linked, glossy: true, refract: true,
        reflection_maybe_colored: color_might_be_tinted,
        refraction_maybe_colored: color_might_be_tinted,
        use_multi_scatter: if distribution == SHD_GLOSSY_MULTI_GGX { 1.0 } else { 0.0 } }
}
pub const MATERIALX_CATEGORY: &'static str = "dielectric_bsdf";
pub const MATERIALX_INPUTS: &[(&str, &str)] = &[
    ("normal", "Normal"), ("tint", "Color"), ("roughness", "Roughness"), ("ior", "IOR"),
    ("thinfilm_thickness", "Thin Film Thickness"), ("thinfilm_ior", "Thin Film IOR"),
    ("scatter_mode", "RT")];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() { let p = gpu_plan(false, true, SHD_GLOSSY_MULTI_GGX);
        assert_eq!(p.use_multi_scatter, 1.0); assert!(p.refraction_maybe_colored);
        assert_eq!(INPUTS[8].panel, Some("Thin Film")); }
}
