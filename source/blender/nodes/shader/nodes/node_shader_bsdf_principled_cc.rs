//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_bsdf_principled.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bsdf_principled.cc";
pub const ORIGINAL_LINES: u32 = 870;
pub const STATUS: &str = "written-partial: MaterialX open_pbr_surface graph assembly detail; declaration, GPU flags plan and update rule modeled";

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
pub const NODE_CLASS_SHADER: i32 = 40;
pub const SHD_GLOSSY_MULTI_GGX: i32 = 4;
pub const SHD_SUBSURFACE_BURLEY: i32 = 3;
pub const SHD_SUBSURFACE_RANDOM_WALK: i32 = 6;
pub const SHD_SUBSURFACE_RANDOM_WALK_LEGACY: i32 = 4;
pub const SHD_SUBSURFACE_RANDOM_WALK_SKIN: i32 = 5;
pub const SOCK_IN: i32 = 1;

/// Declared socket indices used by the GPU translation.
pub const SOCK_BASE_COLOR_ID: usize = 0;
pub const SOCK_METALLIC_ID: usize = 1;
pub const SOCK_ROUGHNESS_ID: usize = 2;
pub const SOCK_IOR_ID: usize = 3;
pub const SOCK_ALPHA_ID: usize = 4;
pub const SOCK_THIN_WALL_ID: usize = 5;
pub const SOCK_NORMAL_ID: usize = 6;
pub const SOCK_WEIGHT_ID: usize = 7;
pub const SOCK_DIFFUSE_ROUGHNESS_ID: usize = 8;
pub const SOCK_SUBSURFACE_WEIGHT_ID: usize = 9;
pub const SOCK_SUBSURFACE_RADIUS_ID: usize = 10;
pub const SOCK_SUBSURFACE_SCALE_ID: usize = 11;
pub const SOCK_SUBSURFACE_IOR_ID: usize = 12;
pub const SOCK_SUBSURFACE_ANISOTROPY_ID: usize = 13;
pub const SOCK_SPECULAR_ID: usize = 14;
pub const SOCK_SPECULAR_TINT_ID: usize = 15;
pub const SOCK_ANISOTROPIC_ID: usize = 16;
pub const SOCK_ANISOTROPIC_ROTATION_ID: usize = 17;
pub const SOCK_TANGENT_ID: usize = 18;
pub const SOCK_TRANSMISSION_WEIGHT_ID: usize = 19;
pub const SOCK_TRANSMISSION_DISPERSION_SCALE_ID: usize = 20;
pub const SOCK_TRANSMISSION_DISPERSION_ABBE_NUMBER_ID: usize = 21;
pub const SOCK_COAT_WEIGHT_ID: usize = 22;
pub const SOCK_COAT_ROUGHNESS_ID: usize = 23;
pub const SOCK_COAT_IOR_ID: usize = 24;
pub const SOCK_COAT_TINT_ID: usize = 25;
pub const SOCK_COAT_NORMAL_ID: usize = 26;
pub const SOCK_SHEEN_WEIGHT_ID: usize = 27;
pub const SOCK_SHEEN_ROUGHNESS_ID: usize = 28;
pub const SOCK_SHEEN_TINT_ID: usize = 29;
pub const SOCK_EMISSION_ID: usize = 30;
pub const SOCK_EMISSION_STRENGTH_ID: usize = 31;
pub const SOCK_THIN_FILM_THICKNESS_ID: usize = 32;
pub const SOCK_THIN_FILM_IOR_ID: usize = 33;

/// Declared sockets for `ShaderNodeBsdfPrincipled` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "BSDF", identifier: "BSDF", socket_type: SocketType::Shader, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Base Color", identifier: "Base Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.8, 0.8, 0.8, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of the material used for diffuse, subsurface, metallic and transmission"), flags: &[] },
    SocketDecl { name: "Metallic", identifier: "Metallic", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blends between a dielectric and metallic material model. At 0.0 the material consists of a diffuse or transmissive base layer, with a specular reflection layer on top. A value of 1.0 gives a fully specular reflection tinted with the base color, without diffuse reflection or transmission"), flags: &[] },
    SocketDecl { name: "Roughness", identifier: "Roughness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Specifies microfacet roughness of the surface for specular reflection and transmission (0.0 is a perfect mirror reflection, 1.0 is completely rough)"), flags: &[] },
    SocketDecl { name: "IOR", identifier: "IOR", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.5], default_bool: None, min: Some(1.0), max: Some(1000.0), subtype: None, description: Some("Index of Refraction (IOR) for specular reflection and transmission. "), flags: &[] },
    SocketDecl { name: "Alpha", identifier: "Alpha", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Controls the transparency of the surface, with 1.0 fully opaque"), flags: &[] },
    SocketDecl { name: "Thin Wall", identifier: "Thin Wall", socket_type: SocketType::Bool, is_input: true, panel: None, default_value: &[], default_bool: Some(false), min: None, max: None, subtype: None, description: Some("A thin structure with the same material on both sides, useful for modeling thin objects such as window, papers and leaves"), flags: &[] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Weight", identifier: "Weight", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["available:is_gpu_internal"] },
    SocketDecl { name: "Diffuse Roughness", identifier: "Diffuse Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Diffuse"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Specifies microfacet roughness of the diffuse base (0.0 is perfect lambertian reflection, 1.0 is completely rough)"), flags: &[] },
    SocketDecl { name: "Subsurface Weight", identifier: "Subsurface Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blend between diffuse surface and subsurface scattering. Typically should be zero or one (either fully diffuse or subsurface)"), flags: &["short_label:Weight"] },
    SocketDecl { name: "Subsurface Radius", identifier: "Subsurface Radius", socket_type: SocketType::Vector, is_input: true, panel: Some("Subsurface"), default_value: &[1.0, 0.2, 0.1], default_bool: None, min: Some(0.0), max: Some(100.0), subtype: None, description: Some("Scattering radius per color channel (RGB), multiplied with Scale"), flags: &["short_label:Radius"] },
    SocketDecl { name: "Subsurface Scale", identifier: "Subsurface Scale", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[0.005], default_bool: None, min: Some(0.0), max: Some(10.0), subtype: Some("PROP_DISTANCE"), description: Some("Scale factor of the subsurface scattering radius"), flags: &["short_label:Scale"] },
    SocketDecl { name: "Subsurface IOR", identifier: "Subsurface IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[1.4], default_bool: None, min: Some(1.01), max: Some(3.8), subtype: Some("PROP_FACTOR"), description: Some("Index of Refraction (IOR) used for rays that enter the subsurface component"), flags: &["make_available_sets:custom2=SHD_SUBSURFACE_RANDOM_WALK_SKIN", "short_label:IOR"] },
    SocketDecl { name: "Subsurface Anisotropy", identifier: "Subsurface Anisotropy", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[0.0], default_bool: None, min: Some(-1.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Directionality of volume scattering within the subsurface medium. Zero scatters uniformly in all directions, positive values scatter more in the forward direction, and negative values scatter more backwards. For example, skin has been measured to have an anisotropy of 0.8"), flags: &["make_available_sets:custom2=SHD_SUBSURFACE_RANDOM_WALK", "short_label:Anisotropy"] },
    SocketDecl { name: "Specular IOR Level", identifier: "Specular IOR Level", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Adjustment to the Index of Refraction (IOR) to increase or decrease specular intensity (0.5 means no adjustment, 0 removes all reflections, 1 doubles them at normal incidence)"), flags: &["short_label:IOR Level"] },
    SocketDecl { name: "Specular Tint", identifier: "Specular Tint", socket_type: SocketType::Color, is_input: true, panel: Some("Specular"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Tint dielectric reflection at normal incidence for artistic control, and metallic reflection at near-grazing incidence to simulate complex index of refraction"), flags: &["short_label:Tint", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "Anisotropic", identifier: "Anisotropic", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of anisotropy for specular reflection. Higher values give elongated highlights along the tangent direction"), flags: &["short_label:Anisotropy"] },
    SocketDecl { name: "Anisotropic Rotation", identifier: "Anisotropic Rotation", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Rotates the direction of anisotropy, with 1.0 going full circle"), flags: &[] },
    SocketDecl { name: "Tangent", identifier: "Tangent", socket_type: SocketType::Vector, is_input: true, panel: Some("Specular"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Controls the tangent direction for anisotropy"), flags: &["hide_value"] },
    SocketDecl { name: "Transmission Weight", identifier: "Transmission Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blend between transmission and other base layer components"), flags: &["short_label:Weight"] },
    SocketDecl { name: "Transmission Dispersion Scale", identifier: "Transmission Dispersion Scale", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Linearly scales the amount of dispersion"), flags: &[] },
    SocketDecl { name: "Transmission Dispersion Abbe Number", identifier: "Transmission Dispersion Abbe Number", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[20.0], default_bool: None, min: Some(9.0), max: Some(91.0), subtype: None, description: Some("Abbe number of the base dielectric medium. Smaller number gives stronger dispersion"), flags: &[] },
    SocketDecl { name: "Coat Weight", identifier: "Coat Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Controls the intensity of the coat layer, both the reflection and the tinting. Typically should be zero or one for physically-based materials"), flags: &["short_label:Weight"] },
    SocketDecl { name: "Coat Roughness", identifier: "Coat Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[0.03], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("The roughness of the coat layer"), flags: &["short_label:Roughness"] },
    SocketDecl { name: "Coat IOR", identifier: "Coat IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[1.5], default_bool: None, min: Some(1.0), max: Some(4.0), subtype: None, description: Some("The Index of Refraction (IOR) of the coat layer (affects its reflectivity as well as the falloff of coat tinting)"), flags: &["short_label:IOR"] },
    SocketDecl { name: "Coat Tint", identifier: "Coat Tint", socket_type: SocketType::Color, is_input: true, panel: Some("Coat"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Adds a colored tint to the coat layer by modeling absorption in the layer. Saturation increases at shallower angles, as the light travels farther through the medium (depending on the Coat IOR)"), flags: &["short_label:Tint", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "Coat Normal", identifier: "Coat Normal", socket_type: SocketType::Vector, is_input: true, panel: Some("Coat"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value", "short_label:Normal"] },
    SocketDecl { name: "Sheen Weight", identifier: "Sheen Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Sheen"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Intensity of the sheen layer, which simulates very small fibers on the surface"), flags: &["short_label:Weight"] },
    SocketDecl { name: "Sheen Roughness", identifier: "Sheen Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Sheen"), default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Roughness of the sheen layer. Low and high roughness values produce fuzzy or dusty appearance, respectively"), flags: &["short_label:Roughness"] },
    SocketDecl { name: "Sheen Tint", identifier: "Sheen Tint", socket_type: SocketType::Color, is_input: true, panel: Some("Sheen"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of the sheen reflection"), flags: &["short_label:Tint", "translation_context:BLT_I18NCONTEXT_ID_NODETREE"] },
    SocketDecl { name: "Emission Color", identifier: "Emission Color", socket_type: SocketType::Color, is_input: true, panel: Some("Emission"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of light emission from the surface"), flags: &["short_label:Color"] },
    SocketDecl { name: "Emission Strength", identifier: "Emission Strength", socket_type: SocketType::Float, is_input: true, panel: Some("Emission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1000000.0), subtype: None, description: Some("Strength of the emitted light. A value of 1.0 ensures that the object in the image has the exact same color as the Emission Color"), flags: &["short_label:Strength", "translation_context:BLT_I18NCONTEXT_AMOUNT"] },
    SocketDecl { name: "Thin Film Thickness", identifier: "Thin Film Thickness", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(100000.0), subtype: Some("PROP_WAVELENGTH"), description: Some("Thickness of the film in nanometers"), flags: &[] },
    SocketDecl { name: "Thin Film IOR", identifier: "Thin Film IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[1.33], default_bool: None, min: Some(1.0), max: Some(1000.0), subtype: None, description: Some("Index of refraction (IOR) of the thin film"), flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[PanelDecl { name: "Diffuse", default_closed: true }, PanelDecl { name: "Subsurface", default_closed: true }, PanelDecl { name: "Specular", default_closed: true }, PanelDecl { name: "Transmission", default_closed: true }, PanelDecl { name: "Coat", default_closed: true }, PanelDecl { name: "Sheen", default_closed: true }, PanelDecl { name: "Emission", default_closed: true }, PanelDecl { name: "Thin Film", default_closed: true }];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeBsdfPrincipled",
        legacy_type_name: Some("SH_NODE_BSDF_PRINCIPLED"),
        legacy_type: Some(193),
        ui_name: "Principled BSDF",
        ui_description: "Physically-based, easy-to-use shader for rendering surface materials, based on the OpenPBR model",
        enum_name_legacy: Some("BSDF_PRINCIPLED"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: Some("_240"),
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_bsdf_node"), ("add_ui_poll", "object_shader_nodes_poll"), ("initfunc", "file_ns::node_shader_init_principled"), ("gpu_fn", "file_ns::node_shader_gpu_bsdf_principled"), ("updatefunc", "file_ns::node_shader_update_principled"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = true;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["subsurface_method", "distribution"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "SHD_GLOSSY_MULTI_GGX"), ("custom2", "SHD_SUBSURFACE_RANDOM_WALK")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("Subsurface IOR", "sss_method == SHD_SUBSURFACE_RANDOM_WALK_SKIN")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "node_bsdf_principled"],
    material_flags: &["GPU_MATFLAG_GLOSSY", "GPU_MATFLAG_DIFFUSE", "GPU_MATFLAG_DIFFUSE_ROUGHNESS", "GPU_MATFLAG_REFRACT", "GPU_MATFLAG_SUBSURFACE", "GPU_MATFLAG_TRANSPARENT", "GPU_MATFLAG_COAT", "GPU_MATFLAG_TRANSLUCENT", "GPU_MATFLAG_REFLECTION_MAYBE_COLORED", "GPU_MATFLAG_REFRACTION_MAYBE_COLORED"],
    extra_args: &["random_walk_scale", "zero", "use_multi_scatter"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["dielectric_bsdf", "conductor_bsdf", "sheen_bsdf", "oren_nayar_diffuse_bsdf", "layer", "normal", "tangent", "open_pbr_surface"],
    inputs: &[("Base Color", "Color3"), ("Diffuse Roughness", "Float"), ("Subsurface Weight", "Float"), ("Subsurface Scale", "Float"), ("Subsurface Radius", "Vector3"), ("Subsurface Radius", "Color3"), ("Subsurface IOR", "Vector3"), ("Subsurface Anisotropy", "Float"), ("Metallic", "Float"), ("Specular IOR Level", "Float"), ("Specular Tint", "Color3"), ("Roughness", "Float"), ("Anisotropic", "Float"), ("Anisotropic Rotation", "Float"), ("Sheen Weight", "Float"), ("Sheen Roughness", "Float"), ("Sheen Tint", "Color3"), ("Coat Weight", "Float"), ("Coat Roughness", "Float"), ("Coat IOR", "Float"), ("Coat Tint", "Color3"), ("IOR", "Float"), ("Transmission Weight", "Float"), ("Thin Film Thickness", "Float"), ("Thin Film IOR", "Float"), ("Alpha", "Float"), ("Normal", "Vector3"), ("Coat Normal", "Vector3"), ("Tangent", "Vector3"), ("Thin Wall", "Boolean"), ("Emission Strength", "Float"), ("Emission Color", "Color3")],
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


/// Random-walk subsurface radius scale passed to the kernel.
pub fn random_walk_scale(subsurface_method: i32) -> f32 {
    if subsurface_method == SHD_SUBSURFACE_RANDOM_WALK {
        4.0 * std::f32::consts::PI
    } else { 1.0 }
}
/// Multi-scatter GGX constant passed to the kernel.
pub fn use_multi_scatter(distribution: i32) -> f32 {
    if distribution == SHD_GLOSSY_MULTI_GGX { 1.0 } else { 0.0 }
}
/// Subsurface IOR socket is only available for the skin random-walk method.
pub fn subsurface_ior_available(subsurface_method: i32) -> bool {
    subsurface_method == SHD_SUBSURFACE_RANDOM_WALK_SKIN
}
/// Whether the specular lobe may be tinted, given socket states.
pub fn specular_might_be_tinted(metallic_not_zero: bool, base_tinted: bool,
                                specular_tint_tinted: bool) -> bool {
    if metallic_not_zero { base_tinted || specular_tint_tinted }
    else { specular_tint_tinted }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeBsdfPrincipled");
        assert_eq!(NODE_TYPES[0].sockets.len(), 35);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 34);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "BSDF");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }

    #[test]
    fn principled_rules() {
        assert!(subsurface_ior_available(SHD_SUBSURFACE_RANDOM_WALK_SKIN));
        assert_eq!(use_multi_scatter(SHD_GLOSSY_MULTI_GGX), 1.0);
        assert!(specular_might_be_tinted(true, true, false));
        assert!(!specular_might_be_tinted(false, true, false));
    }
}
