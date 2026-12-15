//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_bsdf_open_pbr.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bsdf_open_pbr.cc";
pub const ORIGINAL_LINES: u32 = 683;
pub const STATUS: &str = "written-partial: MaterialX open_pbr_surface graph assembly detail; declaration and GPU flags plan modeled";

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

/// Declared socket indices used by the GPU translation.
pub const OPENPBR_SOCK_WEIGHT_ID: usize = 0;
pub const OPENPBR_SOCK_BASE_WEIGHT_ID: usize = 1;
pub const OPENPBR_SOCK_BASE_COLOR_ID: usize = 2;
pub const OPENPBR_SOCK_BASE_METALNESS_ID: usize = 3;
pub const OPENPBR_SOCK_DIFFUSE_ROUGHNESS_ID: usize = 4;
pub const OPENPBR_SOCK_SPECULAR_WEIGHT_ID: usize = 5;
pub const OPENPBR_SOCK_SPECULAR_COLOR_ID: usize = 6;
pub const OPENPBR_SOCK_SPECULAR_ROUGHNESS_ID: usize = 7;
pub const OPENPBR_SOCK_SPECULAR_ROUGHNESS_ANISOTROPY_ID: usize = 8;
pub const OPENPBR_SOCK_SPECULAR_IOR_ID: usize = 9;
pub const OPENPBR_SOCK_TRANSMISSION_WEIGHT_ID: usize = 10;
pub const OPENPBR_SOCK_TRANSMISSION_COLOR_ID: usize = 11;
pub const OPENPBR_SOCK_TRANSMISSION_DEPTH_ID: usize = 12;
pub const OPENPBR_SOCK_TRANSMISSION_SCATTER_ID: usize = 13;
pub const OPENPBR_SOCK_TRANSMISSION_SCATTER_ANISOTROPY_ID: usize = 14;
pub const OPENPBR_SOCK_TRANSMISSION_DISPERSION_SCALE_ID: usize = 15;
pub const OPENPBR_SOCK_TRANSMISSION_DISPERSION_ABBE_NUMBER_ID: usize = 16;
pub const OPENPBR_SOCK_SUBSURFACE_WEIGHT_ID: usize = 17;
pub const OPENPBR_SOCK_SUBSURFACE_COLOR_ID: usize = 18;
pub const OPENPBR_SOCK_SUBSURFACE_RADIUS_ID: usize = 19;
pub const OPENPBR_SOCK_SUBSURFACE_RADIUS_SCALE_ID: usize = 20;
pub const OPENPBR_SOCK_SUBSURFACE_SCATTER_ANISOTROPY_ID: usize = 21;
pub const OPENPBR_SOCK_COAT_WEIGHT_ID: usize = 22;
pub const OPENPBR_SOCK_COAT_COLOR_ID: usize = 23;
pub const OPENPBR_SOCK_COAT_ROUGHNESS_ID: usize = 24;
pub const OPENPBR_SOCK_COAT_ROUGHNESS_ANISOTROPY_ID: usize = 25;
pub const OPENPBR_SOCK_COAT_IOR_ID: usize = 26;
pub const OPENPBR_SOCK_COAT_DARKENING_ID: usize = 27;
pub const OPENPBR_SOCK_FUZZ_WEIGHT_ID: usize = 28;
pub const OPENPBR_SOCK_FUZZ_COLOR_ID: usize = 29;
pub const OPENPBR_SOCK_FUZZ_ROUGHNESS_ID: usize = 30;
pub const OPENPBR_SOCK_EMISSION_LUMINANCE_ID: usize = 31;
pub const OPENPBR_SOCK_EMISSION_COLOR_ID: usize = 32;
pub const OPENPBR_SOCK_THIN_FILM_WEIGHT_ID: usize = 33;
pub const OPENPBR_SOCK_THIN_FILM_THICKNESS_ID: usize = 34;
pub const OPENPBR_SOCK_THIN_FILM_IOR_ID: usize = 35;
pub const OPENPBR_SOCK_GEOMETRY_OPACITY_ID: usize = 36;
pub const OPENPBR_SOCK_GEOMETRY_THIN_WALLED_ID: usize = 37;
pub const OPENPBR_SOCK_GEOMETRY_NORMAL_ID: usize = 38;
pub const OPENPBR_SOCK_GEOMETRY_TANGENT_ID: usize = 39;
pub const OPENPBR_SOCK_GEOMETRY_COAT_NORMAL_ID: usize = 40;
pub const OPENPBR_SOCK_GEOMETRY_COAT_TANGENT_ID: usize = 41;

/// Declared sockets for `ShaderNodeBsdfOpenPBR` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "BSDF", identifier: "BSDF", socket_type: SocketType::Shader, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Weight", identifier: "Weight", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["available:is_gpu_internal"] },
    SocketDecl { name: "Base Weight", identifier: "Base Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Base"), default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Scalar multiplier of the Base Color"), flags: &[] },
    SocketDecl { name: "Base Color", identifier: "Base Color", socket_type: SocketType::Color, is_input: true, panel: Some("Base"), default_value: &[0.8, 0.8, 0.8, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of the diffuse component, and the metallic reflection at normal incidence"), flags: &[] },
    SocketDecl { name: "Base Metalness", identifier: "Base Metalness", socket_type: SocketType::Float, is_input: true, panel: Some("Base"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blends between dielectric and metallic components. At 0.0 the material is fully dielectric, at 1.0 it is fully metallic"), flags: &[] },
    SocketDecl { name: "Base Diffuse Roughness", identifier: "Base Diffuse Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Base"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Roughness of the diffuse component. 0.0 is perfect Lambertian reflection, 1.0 is fully Oren-Nayar"), flags: &[] },
    SocketDecl { name: "Specular Weight", identifier: "Specular Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Modulates the dielectric reflectivity at normal incidence, and the metallic reflection. When it is 0.0, the specular reflection disappears entirely; when above 1.0, the reflectivity is increased above the level specified by Specular IOR"), flags: &[] },
    SocketDecl { name: "Specular Color", identifier: "Specular Color", socket_type: SocketType::Color, is_input: true, panel: Some("Specular"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Tints the metallic reflection at near-grazing incidence, and the whole dielectric reflection"), flags: &[] },
    SocketDecl { name: "Specular Roughness", identifier: "Specular Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[0.3], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Specifies microfacet roughness for both dielectric and metallic components. 0.0 is perfect mirror reflection, 1.0 is completely rough"), flags: &[] },
    SocketDecl { name: "Specular Roughness Anisotropy", identifier: "Specular Roughness Anisotropy", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of anisotropy for glossy, transmission and metallic components. Higher values give elongated highlights along the tangent direction"), flags: &[] },
    SocketDecl { name: "Specular IOR", identifier: "Specular IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Specular"), default_value: &[1.5], default_bool: None, min: Some(1.0), max: Some(3.0), subtype: Some("PROP_FACTOR"), description: Some("Controls the refractive index of the dielectric. For most materials, the IOR is "), flags: &[] },
    SocketDecl { name: "Transmission Weight", identifier: "Transmission Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blends between transmission and other opaque components (glossy-diffuse and subsurface)"), flags: &[] },
    SocketDecl { name: "Transmission Color", identifier: "Transmission Color", socket_type: SocketType::Color, is_input: true, panel: Some("Transmission"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Tint the dielectric refraction"), flags: &[] },
    SocketDecl { name: "Transmission Depth", identifier: "Transmission Depth", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_DISTANCE"), description: Some("Controls the depth into the medium at which the transmission color is realized; if zero, interior medium is absent, and transmission color acts as a constant (on-surface) transmission tint"), flags: &[] },
    SocketDecl { name: "Transmission Scatter", identifier: "Transmission Scatter", socket_type: SocketType::Color, is_input: true, panel: Some("Transmission"), default_value: &[0.0, 0.0, 0.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Scattering coefficient of the interior medium"), flags: &[] },
    SocketDecl { name: "Transmission Scatter Anisotropy", identifier: "Transmission Scatter Anisotropy", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(-1.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Directionality of the scattering of the interior medium. Zero is isotropic, negative is backward, positive is forward"), flags: &[] },
    SocketDecl { name: "Transmission Dispersion Scale", identifier: "Transmission Dispersion Scale", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Scales the amount of dispersion"), flags: &[] },
    SocketDecl { name: "Transmission Dispersion Abbe Number", identifier: "Transmission Dispersion Abbe Number", socket_type: SocketType::Float, is_input: true, panel: Some("Transmission"), default_value: &[20.0], default_bool: None, min: Some(9.0), max: Some(91.0), subtype: Some("PROP_FACTOR"), description: Some("Abbe number of the base dielectric medium. Smaller number gives stronger dispersion"), flags: &[] },
    SocketDecl { name: "Subsurface Weight", identifier: "Subsurface Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Blends between diffuse-glossy and subsurface components"), flags: &[] },
    SocketDecl { name: "Subsurface Color", identifier: "Subsurface Color", socket_type: SocketType::Color, is_input: true, panel: Some("Subsurface"), default_value: &[0.8, 0.8, 0.8, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("The observed reflection albedo color of the subsurface"), flags: &[] },
    SocketDecl { name: "Subsurface Radius", identifier: "Subsurface Radius", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_DISTANCE"), description: Some("The average distance that a ray travels through the medium before being absorbed or scattered. Together with Subsurface Radius Scale, this controls the apparent density of the medium"), flags: &[] },
    SocketDecl { name: "Subsurface Radius Scale", identifier: "Subsurface Radius Scale", socket_type: SocketType::Color, is_input: true, panel: Some("Subsurface"), default_value: &[1.0, 0.5, 0.25, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Multiplier to Subsurface Radius per color channel. The default value approximates Rayleigh scattering"), flags: &[] },
    SocketDecl { name: "Subsurface Scatter Anisotropy", identifier: "Subsurface Scatter Anisotropy", socket_type: SocketType::Float, is_input: true, panel: Some("Subsurface"), default_value: &[0.0], default_bool: None, min: Some(-1.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Directionality of scattering within the subsurface medium. Zero scatters uniformly in all directions, positive values scatter more in the forward direction, and negative values scatter more backwards. For example, skin has been measured to have an anisotropy of 0.8"), flags: &[] },
    SocketDecl { name: "Coat Weight", identifier: "Coat Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Coverage weight of the coat layer"), flags: &[] },
    SocketDecl { name: "Coat Color", identifier: "Coat Color", socket_type: SocketType::Color, is_input: true, panel: Some("Coat"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Observed tint color of the underlying base at normal incidence due to absorption in the coat"), flags: &[] },
    SocketDecl { name: "Coat Roughness", identifier: "Coat Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Roughness of the coat layer"), flags: &[] },
    SocketDecl { name: "Coat Roughness Anisotropy", identifier: "Coat Roughness Anisotropy", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Anisotropy of the coat layer"), flags: &[] },
    SocketDecl { name: "Coat IOR", identifier: "Coat IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[1.6], default_bool: None, min: Some(1.0), max: Some(3.0), subtype: Some("PROP_FACTOR"), description: Some("Refractive index of the coat layer"), flags: &[] },
    SocketDecl { name: "Coat Darkening", identifier: "Coat Darkening", socket_type: SocketType::Float, is_input: true, panel: Some("Coat"), default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Default to 1 for physically correct darkening effect due to internal reflections in the coat. When set to 0, the base albedo is boosted so that the observed coated color matches the specified base layer color"), flags: &[] },
    SocketDecl { name: "Fuzz Weight", identifier: "Fuzz Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Fuzz"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Coverage weight of the fuzz layer"), flags: &[] },
    SocketDecl { name: "Fuzz Color", identifier: "Fuzz Color", socket_type: SocketType::Color, is_input: true, panel: Some("Fuzz"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of the fuzz reflection"), flags: &[] },
    SocketDecl { name: "Fuzz Roughness", identifier: "Fuzz Roughness", socket_type: SocketType::Float, is_input: true, panel: Some("Fuzz"), default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Controls how fiber-like the fuzz layer is. At low roughness the fuzz produces a high-sheen fabric appearance, while at high roughness it produces a dusty appearance"), flags: &[] },
    SocketDecl { name: "Emission Luminance", identifier: "Emission Luminance", socket_type: SocketType::Float, is_input: true, panel: Some("Emission"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1000.0), subtype: Some("PROP_FACTOR"), description: Some("Emission luminance"), flags: &[] },
    SocketDecl { name: "Emission Color", identifier: "Emission Color", socket_type: SocketType::Color, is_input: true, panel: Some("Emission"), default_value: &[1.0, 1.0, 1.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of light emission from the surface"), flags: &[] },
    SocketDecl { name: "Thin Film Weight", identifier: "Thin Film Weight", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Coverage weight of the thin film"), flags: &[] },
    SocketDecl { name: "Thin Film Thickness", identifier: "Thin Film Thickness", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_WAVELENGTH_UM"), description: Some("Thickness of the thin film in micrometers"), flags: &[] },
    SocketDecl { name: "Thin Film IOR", identifier: "Thin Film IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[1.4], default_bool: None, min: Some(1.0), max: Some(3.0), subtype: Some("PROP_FACTOR"), description: Some("Refractive index of the thin film"), flags: &[] },
    SocketDecl { name: "Geometry Opacity", identifier: "Geometry Opacity", socket_type: SocketType::Float, is_input: true, panel: Some("Geometry"), default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Controls the transparency of the material, at 0.0 it is fully transparent, and at 1.0 fully opaque"), flags: &[] },
    SocketDecl { name: "Geometry Thin Walled", identifier: "Geometry Thin Walled", socket_type: SocketType::Bool, is_input: true, panel: Some("Geometry"), default_value: &[], default_bool: Some(false), min: None, max: None, subtype: None, description: Some("When enabled, the geometry becomes a thin structure with the same material on both sides. Useful for modeling thin objects such as window, papers and leaves"), flags: &[] },
    SocketDecl { name: "Geometry Normal", identifier: "Geometry Normal", socket_type: SocketType::Vector, is_input: true, panel: Some("Geometry"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Shading normal of the base layer"), flags: &["hide_value"] },
    SocketDecl { name: "Geometry Tangent", identifier: "Geometry Tangent", socket_type: SocketType::Vector, is_input: true, panel: Some("Geometry"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Tangent direction of the anisotropy on the base layer"), flags: &["hide_value"] },
    SocketDecl { name: "Geometry Coat Normal", identifier: "Geometry Coat Normal", socket_type: SocketType::Vector, is_input: true, panel: Some("Geometry"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Shading normal of the coat layer"), flags: &["hide_value"] },
    SocketDecl { name: "Geometry Coat Tangent", identifier: "Geometry Coat Tangent", socket_type: SocketType::Vector, is_input: true, panel: Some("Geometry"), default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Tangent direction of the anisotropy on the coat layer"), flags: &["hide_value"] },
];

pub const PANELS: &[PanelDecl] = &[PanelDecl { name: "Base", default_closed: false }, PanelDecl { name: "Specular", default_closed: false }, PanelDecl { name: "Transmission", default_closed: true }, PanelDecl { name: "Subsurface", default_closed: true }, PanelDecl { name: "Coat", default_closed: true }, PanelDecl { name: "Fuzz", default_closed: true }, PanelDecl { name: "Emission", default_closed: true }, PanelDecl { name: "Thin Film", default_closed: true }, PanelDecl { name: "Geometry", default_closed: false }];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeBsdfOpenPBR",
        legacy_type_name: Some("SH_NODE_BSDF_OPEN_PBR"),
        legacy_type: Some(726),
        ui_name: "OpenPBR BSDF",
        ui_description: "OpenPBR Surface ueber-shader for general-purpose CG materials (spec v1.1.2).",
        enum_name_legacy: Some("BSDF_OPEN_PBR"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: Some("_240"),
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_bsdf_node"), ("add_ui_poll", "object_shader_nodes_poll"), ("gpu_fn", "file_ns::node_shader_gpu_bsdf_open_pbr"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = true;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "node_bsdf_open_pbr"],
    material_flags: &["GPU_MATFLAG_GLOSSY", "GPU_MATFLAG_DIFFUSE", "GPU_MATFLAG_DIFFUSE_ROUGHNESS", "GPU_MATFLAG_REFRACT", "GPU_MATFLAG_SUBSURFACE", "GPU_MATFLAG_TRANSPARENT", "GPU_MATFLAG_COAT", "GPU_MATFLAG_TRANSLUCENT", "GPU_MATFLAG_REFLECTION_MAYBE_COLORED", "GPU_MATFLAG_REFRACTION_MAYBE_COLORED"],
    extra_args: &["zero"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[("Base Weight", "Float"), ("Base Color", "Color3"), ("Base Metalness", "Float"), ("Base Diffuse Roughness", "Float"), ("Specular Weight", "Float"), ("Specular Color", "Color3"), ("Specular Roughness", "Float"), ("Specular Roughness Anisotropy", "Float"), ("Specular IOR", "Float"), ("Transmission Weight", "Float"), ("Transmission Color", "Color3"), ("Transmission Depth", "Float"), ("Transmission Scatter", "Color3"), ("Transmission Scatter Anisotropy", "Float"), ("Transmission Dispersion Scale", "Float"), ("Transmission Dispersion Abbe Number", "Float"), ("Subsurface Weight", "Float"), ("Subsurface Color", "Color3"), ("Subsurface Radius", "Float"), ("Subsurface Radius Scale", "Vector3"), ("Subsurface Radius Scale", "Color3"), ("Subsurface Scatter Anisotropy", "Float"), ("Coat Weight", "Float"), ("Coat Color", "Color3"), ("Coat Roughness", "Float"), ("Coat Roughness Anisotropy", "Float"), ("Coat IOR", "Float"), ("Coat Darkening", "Float"), ("Fuzz Weight", "Float"), ("Fuzz Color", "Color3"), ("Fuzz Roughness", "Float"), ("Thin Film Weight", "Float"), ("Thin Film Thickness", "Float"), ("Thin Film IOR", "Float"), ("Geometry Opacity", "Float"), ("Geometry Thin Walled", "Boolean"), ("Geometry Normal", "Vector3"), ("Geometry Tangent", "Vector3"), ("Geometry Coat Normal", "Vector3"), ("Geometry Coat Tangent", "Vector3"), ("Emission Luminance", "Float"), ("Emission Color", "Color3")],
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


/// Lobe usage derived from socket states, driving material flags and the
/// constant-zero specialization of unused weight sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LobeUsage {
    pub diffuse: bool,
    pub diffuse_roughness: bool,
    pub subsurface: bool,
    pub refract: bool,
    pub transparent: bool,
    pub coat: bool,
    pub translucent: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SocketStates {
    pub fuzz_not_zero: bool,
    pub metalness_not_one: bool,
    pub transmission_not_one: bool,
    pub transmission_not_zero: bool,
    pub diffuse_roughness_not_zero: bool,
    pub subsurface_not_zero: bool,
    pub opacity_not_one: bool,
    pub coat_not_zero: bool,
    pub thin_walled_not_zero: bool,
}
pub fn lobe_usage(s: SocketStates) -> LobeUsage {
    let diffuse = s.fuzz_not_zero || (s.metalness_not_one && s.transmission_not_one);
    let subsurface = s.subsurface_not_zero && diffuse;
    LobeUsage {
        diffuse,
        diffuse_roughness: diffuse && (s.diffuse_roughness_not_zero || s.fuzz_not_zero),
        subsurface,
        refract: s.metalness_not_one && s.transmission_not_zero,
        transparent: s.opacity_not_one,
        coat: s.coat_not_zero,
        translucent: subsurface && s.thin_walled_not_zero,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeBsdfOpenPBR");
        assert_eq!(NODE_TYPES[0].sockets.len(), 43);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 42);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "BSDF");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }

    #[test]
    fn open_pbr_lobes() {
        let s = SocketStates { metalness_not_one: true, transmission_not_one: true,
                               ..Default::default() };
        assert!(lobe_usage(s).diffuse);
        assert!(!lobe_usage(SocketStates::default()).diffuse);
    }
}
