//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_eevee_specular.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_eevee_specular.cc";
pub const ORIGINAL_LINES: u32 = 120;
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

/// Declared sockets for `ShaderNodeEeveeSpecular` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Base Color", identifier: "Base Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.8, 0.8, 0.8, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Specular", identifier: "Specular", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.03, 0.03, 0.03, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Roughness", identifier: "Roughness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.2], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &[] },
    SocketDecl { name: "Emissive Color", identifier: "Emissive Color", socket_type: SocketType::Color, is_input: true, panel: None, default_value: &[0.0, 0.0, 0.0, 1.0], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
    SocketDecl { name: "Transparency", identifier: "Transparency", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &[] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Clear Coat", identifier: "Clear Coat", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &[] },
    SocketDecl { name: "Clear Coat Roughness", identifier: "Clear Coat Roughness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: None, flags: &[] },
    SocketDecl { name: "Clear Coat Normal", identifier: "Clear Coat Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Weight", identifier: "Weight", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["available:is_gpu_internal"] },
    SocketDecl { name: "BSDF", identifier: "BSDF", socket_type: SocketType::Shader, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeEeveeSpecular",
        legacy_type_name: Some("SH_NODE_EEVEE_SPECULAR"),
        legacy_type: Some(195),
        ui_name: "Specular BSDF",
        ui_description: "Similar to the Principled BSDF node but uses the specular workflow instead of metallic, which functions by specifying the facing (along normal) reflection color. Energy is not conserved, so the result may not be physically accurate",
        enum_name_legacy: Some("EEVEE_SPECULAR"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_bsdf_node"), ("add_ui_poll", "object_eevee_shader_nodes_poll"), ("gpu_fn", "file_ns::node_shader_gpu_eevee_specular")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "node_eevee_specular"],
    material_flags: &["GPU_MATFLAG_DIFFUSE", "GPU_MATFLAG_GLOSSY", "GPU_MATFLAG_REFLECTION_MAYBE_COLORED", "GPU_MATFLAG_COAT", "GPU_MATFLAG_TRANSPARENT"],
    extra_args: &["use_coat_f"],
};

pub const HAS_MATERIALX: bool = false;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeEeveeSpecular");
        assert_eq!(NODE_TYPES[0].sockets.len(), 11);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 10);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Base Color");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }
}
