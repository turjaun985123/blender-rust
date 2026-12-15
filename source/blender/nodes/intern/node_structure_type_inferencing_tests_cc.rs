//! Rust port of `source/blender/nodes/intern/node_structure_type_inferencing_tests.cc`: structure-type inference tests.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_structure_type_inferencing_tests.cc";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written-partial: gtest fixture over stand-in switch/field inference model";
/// Socket datatypes used here (values from DNA_node_types.h).
pub mod sock { pub const FLOAT: i32 = 0; pub const GEOMETRY: i32 = 10; }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType { Single, Field, Dynamic, Grid }
/// Whether a socket type can carry a field (geometry cannot become a field).
pub fn socket_type_can_be_field(socket_type: i32) -> bool { socket_type != sock::GEOMETRY }

/// Stand-in tree: a named-attribute field node linked into a switch condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestTree {
    pub field_node_idname: &'static str,
    pub field_output: &'static str,
    pub switch_node_idname: &'static str,
    pub switch_input_type: i32,
    pub switch_condition_input: &'static str,
    pub switch_output: &'static str,
}
pub fn add_field_boolean_node() -> (&'static str, &'static str) {
    ("GeometryNodeInputNamedAttribute", "Exists")
}
pub fn add_switch_node(socket_type: i32) -> (&'static str, i32, &'static str, &'static str) {
    ("GeometryNodeSwitch", socket_type, "Switch", "Output")
}
/// Build the test tree and infer the switch output structure type: a field
/// condition makes value outputs fields, but geometry stays single.
pub fn infer_switch_output_structure_with_field_condition(socket_type: i32) -> StructureType {
    let (field_node, field_out) = add_field_boolean_node();
    let (switch_node, input_type, cond_in, out) = add_switch_node(socket_type);
    let _tree = TestTree { field_node_idname: field_node, field_output: field_out,
        switch_node_idname: switch_node, switch_input_type: input_type,
        switch_condition_input: cond_in, switch_output: out };
    if socket_type_can_be_field(socket_type) { StructureType::Field } else { StructureType::Single }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn geometry_output_does_not_become_field() {
        assert_eq!(infer_switch_output_structure_with_field_condition(sock::GEOMETRY),
                   StructureType::Single);
    }
    #[test] fn value_output_can_become_field() {
        assert_eq!(infer_switch_output_structure_with_field_condition(sock::FLOAT),
                   StructureType::Field);
    }
}
