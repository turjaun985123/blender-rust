//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_light_evaluation.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_light_evaluation.cc";
pub const ORIGINAL_LINES: u32 = 151;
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
pub const NODE_CLASS_INPUT: i32 = 0;
pub const SHD_LIGHT_EVAL_GLOSSY: i32 = 1;
pub const SOCK_IN: i32 = 1;

/// Declared sockets for `ShaderNodeLightEvaluation` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Position", identifier: "Position", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Evaluation position. Surface position by default"), flags: &["hide_value"] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Evaluation normal. Surface normal by default"), flags: &["hide_value"] },
    SocketDecl { name: "Roughness", identifier: "Roughness", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.5], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Evaluation roughness. Used for reflection factor"), flags: &["make_available_sets:custom1=SHD_LIGHT_EVAL_GLOSSY"] },
    SocketDecl { name: "LightIndex", identifier: "LightIndex", socket_type: SocketType::Int, is_input: true, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &["available:is_gpu_internal"] },
    SocketDecl { name: "Factor", identifier: "Factor", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Shading reflection factor, scaled by PI"), flags: &[] },
    SocketDecl { name: "Mask", identifier: "Mask", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("All local lights: Mask to smooth the light cutoff.\nSpot lights: Cutoff mask and spot attenuation.\nSun lights: 1.0"), flags: &[] },
    SocketDecl { name: "Direction", identifier: "Direction", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Local lights: Normalized direction from evaluation position to light position.\nSun lights: Sun direction * -1.0"), flags: &[] },
    SocketDecl { name: "Distance", identifier: "Distance", socket_type: SocketType::Float, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: Some("Local lights: Distance from evaluation position to light position.\nSun lights: 1.0"), flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeLightEvaluation",
        legacy_type_name: Some("SH_NODE_LIGHT_EVALUATION"),
        legacy_type: Some(722),
        ui_name: "Light Evaluation",
        ui_description: "Light Evaluation",
        enum_name_legacy: Some("LIGHT_EVALUATION"),
        node_class_name: Some("NODE_CLASS_INPUT"),
        node_class: Some(0),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_light_evaluation"), ("gather_link_search_ops", "search_link_ops_for_shader_material_lighting_node"), ("gpu_fn", "file_ns::node_shader_gpu_light_evaluation"), ("updatefunc", "file_ns::node_shader_update_light_evaluation"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["mode"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[("Roughness", "mode == SHD_LIGHT_EVAL_GLOSSY")];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_position_get", "world_normals_get", "node_light_evaluation_glossy", "node_light_evaluation_diffuse", "node_light_evaluation_common"],
    material_flags: &[],
    extra_args: &[],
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


/// Kernel selected by evaluation mode (`custom1`).
pub fn gpu_kernel(mode: i32) -> &'static str {
    if mode == SHD_LIGHT_EVAL_GLOSSY { "node_light_evaluation_glossy" }
    else { "node_light_evaluation_diffuse" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeLightEvaluation");
        assert_eq!(NODE_TYPES[0].sockets.len(), 8);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 4);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Position");
        assert!(GPU_PLAN.kernels.contains(&"world_position_get"));
    }

    #[test]
    fn light_eval_kernel() {
        assert_eq!(gpu_kernel(SHD_LIGHT_EVAL_GLOSSY), "node_light_evaluation_glossy");
    }
}
