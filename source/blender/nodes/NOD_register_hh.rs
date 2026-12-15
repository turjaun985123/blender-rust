//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_register.hh`.
//!
//! Node registration entry points modelled as a registry stand-in; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_register.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registration functions declared by the original header, in order.
pub const REGISTER_FUNCTIONS:&[&str]=&[
 "register_nodes","register_node_type_frame","register_node_type_reroute",
 "register_node_type_implicit_conversion","register_node_type_comment",
 "register_node_type_group_input","register_node_type_group_output",
 "register_compositor_nodes","register_function_nodes",
 "register_geometry_nodes","register_shader_nodes","register_texture_nodes"];
/// The always-registered utility node types.
pub const UTILITY_NODE_IDNAMES:&[&str]=&[
 "NodeFrame","NodeReroute","NodeImplicitConversion","NodeComment",
 "NodeGroupInput","NodeGroupOutput"];
/// Registry stand-in; registering the same idname twice is a no-op.
#[derive(Clone,Debug,Default)]
pub struct NodeRegistry{pub idnames:Vec<String>}
impl NodeRegistry{
 pub fn new()->Self{Self::default()}
 pub fn register(&mut self,idname:&str)->bool{
  if self.idnames.iter().any(|i|i==idname){return false;}
  self.idnames.push(idname.to_string());true}
 pub fn register_utility_nodes(&mut self){
  for idname in UTILITY_NODE_IDNAMES{self.register(idname);}}
 pub fn is_registered(&self,idname:&str)->bool{
  self.idnames.iter().any(|i|i==idname)}
 pub fn len(&self)->usize{self.idnames.len()}
 pub fn is_empty(&self)->bool{self.idnames.is_empty()}
}
/// Top-level registration: utility nodes plus per-tree-type sets.
pub fn register_nodes(registry:&mut NodeRegistry,
 compositor:&[&str],function:&[&str],geometry:&[&str],
 shader:&[&str],texture:&[&str]){
 registry.register_utility_nodes();
 for idname in compositor.iter().chain(function).chain(geometry)
  .chain(shader).chain(texture){registry.register(idname);}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn utility_nodes_registered_once(){
  let mut r=NodeRegistry::new();
  r.register_utility_nodes();r.register_utility_nodes();
  assert_eq!(r.len(),UTILITY_NODE_IDNAMES.len());
  assert!(r.is_registered("NodeReroute"));}
 #[test]fn register_all(){
  let mut r=NodeRegistry::new();
  register_nodes(&mut r,&["CompositorNodeBlur"],&[],&["GeometryNodeTransform"],
                 &["ShaderNodeBsdfPrincipled"],&[]);
  assert!(r.is_registered("CompositorNodeBlur"));
  assert_eq!(r.len(),UTILITY_NODE_IDNAMES.len()+3);}
 #[test]fn function_table(){assert_eq!(REGISTER_FUNCTIONS.len(),12);}
}
