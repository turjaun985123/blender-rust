//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_bsdf_metallic.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bsdf_metallic.cc";
pub const ORIGINAL_LINES: u32 = 220;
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
pub const NODE_CLASS_SHADER: i32 = 40;
pub const SHD_CONDUCTOR_F82: i32 = 1;
pub const SHD_GLOSSY_MULTI_GGX: i32 = 4;
pub const SHD_PHYSICAL_CONDUCTOR: i32 = 0;
pub const SOCK_IN: i32 = 1;

/// Declared sockets for `ShaderNodeBsdfMetallic` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "BSDF", identifier: "BSDF", socket_type: SocketType::Shader, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Base Color", identifier: "Base Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.617, 0.577, 0.540, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Color of the material"), flags: &["make_available_sets:custom2=SHD_CONDUCTOR_F82"] },
    SocketDecl { name: "Edge Tint", identifier: "Edge Tint", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.695, 0.726, 0.770, 1.0], default_bool: None, min: None, max: None, subtype: None, description: Some("Tint reflection at near-grazing incidence to simulate complex index of refraction"), flags: &["make_available_sets:custom2=SHD_CONDUCTOR_F82"] },
    SocketDecl { name: "IOR", identifier: "IOR", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[2.757, 2.513, 2.231], default_bool: None, min: Some(0.0), max: Some(100.0), subtype: None, description: Some("Real part of the conductor's refractive index, often called n"), flags: &["make_available_sets:custom2=SHD_PHYSICAL_CONDUCTOR"] },
    SocketDecl { name: "Extinction", identifier: "Extinction", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[3.867, 3.404, 3.009], default_bool: None, min: Some(0.0), max: Some(100.0), subtype: None, description: Some("Imaginary part of the conductor's refractive index, often called k"), flags: &["make_available_sets:custom2=SHD_PHYSICAL_CONDUCTOR"] },
    SocketDecl { name: "Roughness", identifier: "Roughness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Microfacet roughness of the surface (0.0 is a perfect mirror reflection, 1.0 is completely rough)"), flags: &[] },
    SocketDecl { name: "Anisotropy", identifier: "Anisotropy", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Amount of anisotropy for reflection. Higher values give elongated highlights along the tangent direction"), flags: &[] },
    SocketDecl { name: "Rotation", identifier: "Rotation", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Rotates the direction of anisotropy, with 1.0 going full circle"), flags: &[] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Tangent", identifier: "Tangent", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Weight", identifier: "Weight", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["available:is_gpu_internal"] },
    SocketDecl { name: "Thin Film Thickness", identifier: "Thin Film Thickness", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(100000.0), subtype: Some("PROP_WAVELENGTH"), description: Some("Thickness of the film in nanometers"), flags: &[] },
    SocketDecl { name: "Thin Film IOR", identifier: "Thin Film IOR", socket_type: SocketType::Float, is_input: true, panel: Some("Thin Film"), default_value: &[1.33], default_bool: None, min: Some(1.0), max: Some(1000.0), subtype: None, description: Some("Index of refraction (IOR) of the thin film"), flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[PanelDecl { name: "Thin Film", default_closed: true }];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeBsdfMetallic",
        legacy_type_name: Some("SH_NODE_BSDF_METALLIC"),
        legacy_type: Some(716),
        ui_name: "Metallic BSDF",
        ui_description: "Metallic reflection with microfacet distribution, and metallic fresnel",
        enum_name_legacy: Some("BSDF_METALLIC"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: Some("_240"),
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_bsdf_node"), ("add_ui_poll", "object_shader_nodes_poll"), ("draw_buttons", "file_ns::node_shader_buts_metallic"), ("initfunc", "file_ns::node_shader_init_metallic"), ("gpu_fn", "file_ns::node_shader_gpu_bsdf_metallic"), ("updatefunc", "file_ns::node_shader_update_metallic"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = true;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["distribution", "fresnel_type"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[("custom1", "SHD_GLOSSY_MULTI_GGX"), ("custom2", "SHD_CONDUCTOR_F82")];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("Base Color", "!is_physical"), ("Edge Tint", "!is_physical"), ("IOR", "is_physical"), ("Extinction", "is_physical")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "node_bsdf_metallic"],
    material_flags: &["GPU_MATFLAG_GLOSSY", "GPU_MATFLAG_REFLECTION_MAYBE_COLORED"],
    extra_args: &["use_multi_scatter", "use_complex_ior"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["artistic_ior", "conductor_bsdf"],
    inputs: &[("Base Color", "Color3"), ("Edge Tint", "Color3"), ("Roughness", "Vector2"), ("Anisotropy", "Color3"), ("Normal", "Vector3"), ("Tangent", "Vector3"), ("Thin Film Thickness", "Float"), ("Thin Film IOR", "Float"), ("IOR", "Color3"), ("Extinction", "Color3")],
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


/// Kernel constants from distribution (`custom1`) and fresnel type (`custom2`).
pub fn kernel_constants(distribution: i32, fresnel_type: i32) -> (f32, f32) {
    (if distribution == SHD_GLOSSY_MULTI_GGX { 1.0 } else { 0.0 },
     if fresnel_type == SHD_PHYSICAL_CONDUCTOR { 1.0 } else { 0.0 })
}
/// Artistic (F82) sockets vs physical conductor sockets availability.
pub fn socket_available(name: &str, fresnel_type: i32) -> bool {
    let physical = fresnel_type == SHD_PHYSICAL_CONDUCTOR;
    match name {
        "Base Color" | "Edge Tint" => !physical,
        "IOR" | "Extinction" => physical,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeBsdfMetallic");
        assert_eq!(NODE_TYPES[0].sockets.len(), 13);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 12);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "BSDF");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }

    #[test]
    fn metallic_rules() {
        assert_eq!(kernel_constants(SHD_GLOSSY_MULTI_GGX, SHD_CONDUCTOR_F82), (1.0, 0.0));
        assert!(socket_available("IOR", SHD_PHYSICAL_CONDUCTOR));
        assert!(!socket_available("IOR", SHD_CONDUCTOR_F82));
    }
}
