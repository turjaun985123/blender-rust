//! Rust conversion of upstream Blender file `source/blender/nodes/function/CMakeLists.txt`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: CMake build semantics (include dirs, compile definitions, install rules) omitted; source and library manifest transcribed as data";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[

];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

/// Source/header files listed by the original CMakeLists, in order.
pub const SOURCES:&[&str]=&[
 "RNA_prototypes.hh",
 "nodes/node_fn_align_euler_to_vector.cc",
 "nodes/node_fn_align_rotation_to_vector.cc",
 "nodes/node_fn_axes_to_rotation.cc",
 "nodes/node_fn_axis_angle_to_rotation.cc",
 "nodes/node_fn_bit_math.cc",
 "nodes/node_fn_boolean_math.cc",
 "nodes/node_fn_combine_color.cc",
 "nodes/node_fn_combine_matrix.cc",
 "nodes/node_fn_combine_transform.cc",
 "nodes/node_fn_compare.cc",
 "nodes/node_fn_euler_to_rotation.cc",
 "nodes/node_fn_find_in_string.cc",
 "nodes/node_fn_float_to_int.cc",
 "nodes/node_fn_format_string.cc",
 "nodes/node_fn_get_vector_component.cc",
 "nodes/node_fn_hash_value.cc",
 "nodes/node_fn_input_bool.cc",
 "nodes/node_fn_input_color.cc",
 "nodes/node_fn_input_int.cc",
 "nodes/node_fn_input_int_vector.cc",
 "nodes/node_fn_input_menu.cc",
 "nodes/node_fn_input_rotation.cc",
 "nodes/node_fn_input_special_characters.cc",
 "nodes/node_fn_input_string.cc",
 "nodes/node_fn_input_vector.cc",
 "nodes/node_fn_integer_math.cc",
 "nodes/node_fn_invert_matrix.cc",
 "nodes/node_fn_invert_rotation.cc",
 "nodes/node_fn_match_string.cc",
 "nodes/node_fn_matrix_determinant.cc",
 "nodes/node_fn_matrix_multiply.cc",
 "nodes/node_fn_matrix_svd.cc",
 "nodes/node_fn_project_point.cc",
 "nodes/node_fn_quaternion_to_rotation.cc",
 "nodes/node_fn_random_value.cc",
 "nodes/node_fn_replace_string.cc",
 "nodes/node_fn_reverse_string.cc",
 "nodes/node_fn_rotate_euler.cc",
 "nodes/node_fn_rotate_rotation.cc",
 "nodes/node_fn_rotate_vector.cc",
 "nodes/node_fn_rotation_to_axis_angle.cc",
 "nodes/node_fn_rotation_to_euler.cc",
 "nodes/node_fn_rotation_to_quaternion.cc",
 "nodes/node_fn_separate_color.cc",
 "nodes/node_fn_separate_matrix.cc",
 "nodes/node_fn_separate_transform.cc",
 "nodes/node_fn_set_string_case.cc",
 "nodes/node_fn_slice_string.cc",
 "nodes/node_fn_split_string.cc",
 "nodes/node_fn_string_length.cc",
 "nodes/node_fn_string_to_value.cc",
 "nodes/node_fn_transform_direction.cc",
 "nodes/node_fn_transform_point.cc",
 "nodes/node_fn_transpose_matrix.cc",
 "nodes/node_fn_trim_string.cc",
 "nodes/node_fn_value_to_string.cc",
 "node_function_util.cc",
 "include/NOD_fn_format_string.hh",
 "node_function_util.hh",
 "/register_function_nodes.cc"];
/// Blender library targets referenced by the original CMakeLists.
pub const LIBRARIES:&[&str]=&[
 "bf_nodes_function",
 "bf_nodes_functions_generated"];
pub fn source_count()->usize{SOURCES.len()}
pub fn has_source(name:&str)->bool{SOURCES.contains(&name)}
pub fn sources_with_extension(ext:&str)->Vec<&'static str>{
 SOURCES.iter().copied().filter(|s|s.ends_with(ext)).collect()}
pub fn node_sources()->Vec<&'static str>{
 SOURCES.iter().copied().filter(|s|s.contains("node_")).collect()}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn manifest(){assert!(source_count()>0);
  assert!(sources_with_extension(".cc").len()>0);}
}
