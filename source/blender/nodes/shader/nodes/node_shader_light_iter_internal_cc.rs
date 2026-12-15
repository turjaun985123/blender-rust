//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_light_iter_internal.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_light_iter_internal.cc";
pub const ORIGINAL_LINES: u32 = 100;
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

/// Declared sockets for `ShaderNodeLightIterInternalInput` in declaration order.
pub const SOCKETS_0: &[SocketDecl] = &[
    SocketDecl { name: "LightIndex", identifier: "LightIndex", socket_type: SocketType::Int, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS_0: &[PanelDecl] = &[];

/// Declared sockets for `ShaderNodeLightIterInternalOutput` in declaration order.
pub const SOCKETS_1: &[SocketDecl] = &[
];

pub const PANELS_1: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeLightIterInternalInput",
        legacy_type_name: Some("SH_NODE_LIGHT_ITER_INTERNAL_INPUT"),
        legacy_type: Some(724),
        ui_name: "Light Iter Internal Input",
        ui_description: "Light Iter Internal Input",
        enum_name_legacy: Some("LIGHT_ITER_INTERNAL_INPUT"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_material_lighting_node"), ("gpu_fn", "file_ns::node_shader_fn"), ("add_ui_poll", "nodes::node_shader_light_iter_internal_cc::add_ui_poll")],
        sockets: SOCKETS_0, panels: PANELS_0,
    },
    NodeTypeDecl {
        idname: "ShaderNodeLightIterInternalOutput",
        legacy_type_name: Some("SH_NODE_LIGHT_ITER_INTERNAL_OUTPUT"),
        legacy_type: Some(725),
        ui_name: "Light Iter Internal Output",
        ui_description: "Light Iter Internal Output",
        enum_name_legacy: Some("LIGHT_ITER_INTERNAL_OUTPUT"),
        node_class_name: Some("NODE_CLASS_SHADER"),
        node_class: Some(40),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("gather_link_search_ops", "search_link_ops_for_shader_material_lighting_node"), ("gpu_fn", "file_ns::node_shader_fn"), ("add_ui_poll", "nodes::node_shader_light_iter_internal_cc::add_ui_poll")],
        sockets: SOCKETS_1, panels: PANELS_1,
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
    kernels: &["LIGHT_ITER_BEGIN", "LIGHT_ITER_END"],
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


/// Zone markers linked by the internal light-iteration nodes; the input
/// node reads its zone id from `custom3`, the output node from its node
/// identifier.
pub const INPUT_ZONE: &str = "LIGHT_ITER_BEGIN";
pub const OUTPUT_ZONE: &str = "LIGHT_ITER_END";
/// These nodes never appear in the add-node menu.
pub fn add_ui_poll() -> bool { false }
/// Zone link parameters: (is_end, input_count, output_count).
pub fn zone_params(is_output_node: bool) -> (bool, i32, i32) {
    if is_output_node { (true, 0, 0) } else { (false, 0, 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 2);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeLightIterInternalInput");
        assert_eq!(NODE_TYPES[0].sockets.len(), 1);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "LightIndex");
        assert_eq!(NODE_TYPES[1].idname, "ShaderNodeLightIterInternalOutput");
        assert_eq!(NODE_TYPES[1].sockets.len(), 0);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[1].sockets.iter().filter(|s| !s.is_input).count(), 0);
        assert!(GPU_PLAN.kernels.contains(&"LIGHT_ITER_BEGIN"));
    }

    #[test]
    fn light_iter_zones() {
        assert!(!add_ui_poll());
        assert_eq!(zone_params(false), (false, 0, 1));
        assert_eq!(zone_params(true), (true, 0, 0));
    }
}
