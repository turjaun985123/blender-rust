//! Rust port of `source/blender/nodes/intern/node_register.cc`: registering undefined/zone/socket/tree/node types.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_register.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: global type registries represented by an ordered registration log";
/// Verified constants: undefined socket link limits and custom socket type.
pub const UNDEFINED_LINK_LIMIT: u32 = 0xFFF;
pub const SOCK_CUSTOM: i32 = -1;
pub const PROP_NONE: i32 = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndefinedTypes {
    pub tree_type_name: &'static str, pub tree_idname: &'static str,
    pub tree_ui_name: &'static str, pub tree_ui_description: &'static str,
    pub node_idname: &'static str, pub node_ui_name: &'static str,
    pub node_legacy_name: &'static str, pub node_poll_allows_add: bool,
    pub socket_idname: &'static str, pub socket_type: i32, pub socket_subtype: i32,
    pub use_link_limits_of_type: bool,
    pub input_link_limit: u32, pub output_link_limit: u32,
}
/// Placeholder types for undefined tree/node/socket; not in the type hashes.
pub fn register_undefined_types() -> UndefinedTypes {
    UndefinedTypes {
        tree_type_name: "NTREE_UNDEFINED", tree_idname: "NodeTreeUndefined",
        tree_ui_name: "Undefined", tree_ui_description: "Undefined Node Tree Type",
        node_idname: "NodeUndefined", node_ui_name: "Undefined",
        node_legacy_name: "UNDEFINED", node_poll_allows_add: false,
        socket_idname: "NodeSocketUndefined", socket_type: SOCK_CUSTOM,
        socket_subtype: PROP_NONE, use_link_limits_of_type: true,
        input_link_limit: UNDEFINED_LINK_LIMIT, output_link_limit: UNDEFINED_LINK_LIMIT,
    }
}
/// Undefined node can never be added deliberately.
pub fn node_undefined_poll() -> bool { false }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneType {
    pub name: &'static str,
    pub input_idname: &'static str, pub output_idname: &'static str,
    pub input_type_name: &'static str, pub output_type_name: &'static str,
    pub theme_id_name: &'static str,
    /// Where the corresponding output id is read from on the input node.
    pub output_id_source: &'static str,
}
pub const ZONE_TYPES: &[ZoneType] = &[
    ZoneType { name: "SimulationZoneType",
        input_idname: "GeometryNodeSimulationInput", output_idname: "GeometryNodeSimulationOutput",
        input_type_name: "GEO_NODE_SIMULATION_INPUT", output_type_name: "GEO_NODE_SIMULATION_OUTPUT",
        theme_id_name: "TH_NODE_ZONE_SIMULATION", output_id_source: "storage.output_node_id" },
    ZoneType { name: "RepeatZoneType",
        input_idname: "GeometryNodeRepeatInput", output_idname: "GeometryNodeRepeatOutput",
        input_type_name: "GEO_NODE_REPEAT_INPUT", output_type_name: "GEO_NODE_REPEAT_OUTPUT",
        theme_id_name: "TH_NODE_ZONE_REPEAT", output_id_source: "storage.output_node_id" },
    ZoneType { name: "ForeachGeometryElementZoneType",
        input_idname: "GeometryNodeForeachGeometryElementInput",
        output_idname: "GeometryNodeForeachGeometryElementOutput",
        input_type_name: "GEO_NODE_FOREACH_GEOMETRY_ELEMENT_INPUT",
        output_type_name: "GEO_NODE_FOREACH_GEOMETRY_ELEMENT_OUTPUT",
        theme_id_name: "TH_NODE_ZONE_FOREACH_GEOMETRY_ELEMENT",
        output_id_source: "storage.output_node_id" },
    ZoneType { name: "ClosureZoneType",
        input_idname: "NodeClosureInput", output_idname: "NodeClosureOutput",
        input_type_name: "NODE_CLOSURE_INPUT", output_type_name: "NODE_CLOSURE_OUTPUT",
        theme_id_name: "TH_NODE_ZONE_CLOSURE", output_id_source: "storage.output_node_id" },
    ZoneType { name: "LightIterInternalZoneType",
        input_idname: "ShaderNodeLightIterInternalInput",
        output_idname: "ShaderNodeLightIterInternalOutput",
        input_type_name: "SH_NODE_LIGHT_ITER_INTERNAL_INPUT",
        output_type_name: "SH_NODE_LIGHT_ITER_INTERNAL_OUTPUT",
        theme_id_name: "TH_NODE_ZONE_REPEAT", output_id_source: "custom3" },
];
impl ZoneType {
    /// Corresponding output id for an input node, given its storage/custom value.
    pub fn corresponding_output_id(&self, stored_output_node_id: i32) -> i32 { stored_output_node_id }
    pub fn is_input(&self, idname: &str) -> bool { idname == self.input_idname }
    pub fn is_output(&self, idname: &str) -> bool { idname == self.output_idname }
}
pub fn zone_type_by_input(idname: &str) -> Option<&'static ZoneType> {
    ZONE_TYPES.iter().find(|z| z.is_input(idname))
}
/// Registration order in `register_nodes`.
pub const REGISTRATION_ORDER: &[&str] = &[
    "register_zone_types", "register_undefined_types",
    "register_standard_node_socket_types",
    "register_node_tree_type_geo", "register_node_tree_type_cmp",
    "register_node_type_frame", "register_node_type_reroute",
    "register_node_type_implicit_conversion", "register_node_type_comment",
    "register_node_type_group_input", "register_node_type_group_output",
    "register_compositor_nodes", "register_shader_nodes",
    "register_texture_nodes", "register_geometry_nodes",
    "register_function_nodes",
];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistrationLog { pub steps: Vec<&'static str>, pub zones: Vec<&'static str> }
pub fn register_nodes() -> RegistrationLog {
    RegistrationLog { steps: REGISTRATION_ORDER.to_vec(),
                      zones: ZONE_TYPES.iter().map(|z| z.name).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn undefined_and_zones() {
        let u = register_undefined_types();
        assert_eq!(u.input_link_limit, 0xFFF); assert_eq!(u.socket_type, -1);
        assert!(!node_undefined_poll() && !u.node_poll_allows_add);
        assert_eq!(ZONE_TYPES.len(), 5);
        assert_eq!(zone_type_by_input("NodeClosureInput").unwrap().output_idname, "NodeClosureOutput");
        assert_eq!(ZONE_TYPES[4].output_id_source, "custom3");
        let log = register_nodes();
        assert_eq!(log.steps.first(), Some(&"register_zone_types"));
        assert_eq!(log.steps.last(), Some(&"register_function_nodes"));
        assert_eq!(log.steps.len(), 16);
    }
}
