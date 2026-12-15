//! Rust port of `source/blender/nodes/shader/nodes/node_shader_bsdf_hair_principled.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bsdf_hair_principled.cc";
pub const ORIGINAL_LINES: u32 = 283;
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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeBsdfHairPrincipled", ui_name: "Principled Hair BSDF", ui_description: "Physically-based, easy-to-use shader for rendering hair and fur", legacy_type: 701, legacy_enum_name: "BSDF_HAIR_PRINCIPLED", node_class: 40, default_width: Some(240), gpu_function: Some("node_bsdf_hair_principled"), has_materialx: false, alias: None, add_ui_poll: Some("object_cycles_shader_nodes_poll"), button_properties: &["model", "parametrization"], init_custom1: None, is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::Color([0.017513, 0.005763, 0.002059, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("The RGB color of the strand. Only used in Direct Coloring") },
    SocketDecl { name: "Melanin", identifier: "Melanin", kind: SocketKind::Float, default: DefaultValue::Float(0.8), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Hair pigment. Specify its absolute quantity between 0 and 1") },
    SocketDecl { name: "Melanin Redness", identifier: "Melanin Redness", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Fraction of pheomelanin in melanin, gives yellowish to reddish color, as opposed to the brownish to black color of eumelanin") },
    SocketDecl { name: "Tint", identifier: "Tint", kind: SocketKind::Color, default: DefaultValue::Color([1.0, 1.0, 1.0, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Additional color used for dyeing the hair") },
    SocketDecl { name: "Absorption Coefficient", identifier: "Absorption Coefficient", kind: SocketKind::Vector, default: DefaultValue::Vector([0.245531, 0.52, 1.365]), min: Some(0.0), max: Some(1000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Specifies energy absorption per unit length as light passes through the hair. A higher value leads to a darker color") },
    SocketDecl { name: "Aspect Ratio", identifier: "Aspect Ratio", kind: SocketKind::Float, default: DefaultValue::Float(0.85), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("The ratio of the minor axis to the major axis of an elliptical cross-section. Recommended values are 0.8~1 for Asian hair, 0.65~0.9 for Caucasian hair, 0.5~0.65 for African hair. The major axis is aligned with the curve normal, which is not supported in particle hair") },
    SocketDecl { name: "Roughness", identifier: "Roughness", kind: SocketKind::Float, default: DefaultValue::Float(0.3), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Hair roughness. A low value leads to a metallic look") },
    SocketDecl { name: "Radial Roughness", identifier: "Radial Roughness", kind: SocketKind::Float, default: DefaultValue::Float(0.3), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: None },
    SocketDecl { name: "Coat", identifier: "Coat", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Simulate a shiny coat by reducing the roughness to the given factor only for the first light bounce (diffuse). Range [0, 1] is equivalent to a reduction of [0%, 100%] of the original roughness") },
    SocketDecl { name: "IOR", identifier: "IOR", kind: SocketKind::Float, default: DefaultValue::Float(1.55), min: Some(0.0), max: Some(1000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: Some("Index of refraction determines how much the ray is bent. At 1.0 rays pass straight through like in a transparent material; higher values cause larger deflection in angle. Default value is 1.55 (the IOR of keratin)") },
    SocketDecl { name: "Offset", identifier: "Offset", kind: SocketKind::Float, default: DefaultValue::Float(2.0 * std::f32::consts::PI / 180.0), min: Some(-std::f32::consts::FRAC_PI_2), max: Some(std::f32::consts::FRAC_PI_2), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_ANGLE"), description: Some("The tilt angle of the cuticle scales (the outermost part of the hair). They are always tilted towards the hair root. The value is usually between 2 and 4 for human hair") },
    SocketDecl { name: "Random Color", identifier: "Random Color", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Vary the melanin concentration for each strand") },
    SocketDecl { name: "Random Roughness", identifier: "Random Roughness", kind: SocketKind::Float, default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Vary roughness values for each strand") },
    SocketDecl { name: "Random", identifier: "Random", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: true, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Weight", identifier: "Weight", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: true, panel: None, subtype: None, description: None },
    SocketDecl { name: "Reflection", identifier: "R lobe", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Optional factor for modulating the first light bounce off the hair surface. The color of this component is always white. Keep this 1.0 for physical correctness") },
    SocketDecl { name: "Transmission", identifier: "TT lobe", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Optional factor for modulating the transmission component. Picks up the color of the pigment inside the hair. Keep this 1.0 for physical correctness") },
    SocketDecl { name: "Secondary Reflection", identifier: "TRT lobe", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: Some("PROP_FACTOR"), description: Some("Optional factor for modulating the component which is transmitted into the hair, reflected off the backside of the hair and then transmitted out of the hair. This component is oriented approximately around the incoming direction, and picks up the color of the pigment inside the hair. Keep this 1.0 for physical correctness") },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum HairModel { Chiang = 0, Huang = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Parametrization { Reflectance = 0, PigmentConcentration = 1, DirectAbsorption = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeShaderHairPrincipled { pub model: HairModel, pub parametrization: Parametrization }
impl Default for NodeShaderHairPrincipled {
    fn default() -> Self { Self { model: HairModel::Chiang, parametrization: Parametrization::Reflectance } }
}
/// Socket availability after a model/parametrization change; sockets not
/// listed keep their current availability (`None`).
pub fn socket_availability(name: &str, storage: NodeShaderHairPrincipled) -> Option<bool> {
    use Parametrization as P;
    match name {
        "Color" => Some(storage.parametrization == P::Reflectance),
        "Melanin" | "Melanin Redness" | "Tint" | "Random Color" =>
            Some(storage.parametrization == P::PigmentConcentration),
        "Absorption Coefficient" => Some(storage.parametrization == P::DirectAbsorption),
        "Radial Roughness" | "Coat" => Some(storage.model == HairModel::Chiang),
        "Aspect Ratio" | "Reflection" | "Transmission" | "Secondary Reflection" =>
            Some(storage.model == HairModel::Huang),
        _ => None,
    }
}
/// Which storage field a socket's "make available" action sets, if any.
pub fn make_available_action(name: &str) -> Option<&'static str> {
    match name {
        "Color" => Some("parametrization=Reflectance"),
        "Melanin" | "Melanin Redness" | "Tint" | "Random Color" =>
            Some("parametrization=PigmentConcentration"),
        "Absorption Coefficient" => Some("parametrization=DirectAbsorption"),
        "Aspect Ratio" | "Reflection" | "Transmission" | "Secondary Reflection" =>
            Some("model=Huang"),
        "Radial Roughness" | "Coat" => Some("model=Chiang"),
        _ => None,
    }
}
pub const GPU_MATFLAG_DIFFUSE: &'static str = "GPU_MATFLAG_DIFFUSE";

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn availability() {
        let s = NodeShaderHairPrincipled::default();
        assert_eq!(socket_availability("Color", s), Some(true));
        assert_eq!(socket_availability("Melanin", s), Some(false));
        assert_eq!(socket_availability("Coat", s), Some(true));
        assert_eq!(socket_availability("Aspect Ratio", s), Some(false));
        assert_eq!(socket_availability("Roughness", s), None);
        assert_eq!(INPUTS.len(), 18);
    }
}
