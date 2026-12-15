//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_shader.h`.
//!
//! Shader node tree C API modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_shader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU material conversion and shader execution tree internals modelled as data";

/// Tree type idname for shader node trees.
pub const TREE_IDNAME:&str="ShaderNodeTree";
/// Output targets for shader output nodes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderOutputTarget{All,Eevee,Cycles}
impl ShaderOutputTarget{
 pub fn from_int(v:i32)->Self{match v{1=>Self::Eevee,2=>Self::Cycles,_=>Self::All}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ShaderNode{pub name:String,pub idname:String,
 pub target:Option<ShaderOutputTarget>}
/// Stand-in shader tree with an execution session.
#[derive(Clone,Debug,Default)]
pub struct ShaderTree{pub nodes:Vec<ShaderNode>,pub executing:bool}
impl ShaderTree{
 pub fn add_node(&mut self,name:&str,idname:&str){
  self.nodes.push(ShaderNode{name:name.to_string(),
   idname:idname.to_string(),target:None});}
 pub fn add_output(&mut self,name:&str,target:ShaderOutputTarget){
  self.nodes.push(ShaderNode{name:name.to_string(),
   idname:"ShaderNodeOutputMaterial".to_string(),target:Some(target)});}
 pub fn begin_exec(&mut self){self.executing=true;}
 pub fn end_exec(&mut self){self.executing=false;}
 /// The output node for a target: exact target wins, then All.
 pub fn output_node(&self,target:ShaderOutputTarget)->Option<&ShaderNode>{
  self.nodes.iter().find(|n|n.target==Some(target))
   .or_else(||self.nodes.iter().find(|n|n.target==Some(ShaderOutputTarget::All)))}
 /// Node idnames that would be converted to GPU material nodes.
 pub fn gpu_material_node_idnames(&self)->Vec<&str>{
  self.nodes.iter().map(|n|n.idname.as_str()).collect()}
}
/// The custom group node type registration entry point name.
pub const CUSTOM_GROUP_REGISTER:&str="register_node_type_sh_custom_group";
#[cfg(test)]
mod tests{use super::*;
 #[test]fn output_selection(){
  let mut t=ShaderTree::default();
  t.add_output("Out All",ShaderOutputTarget::All);
  t.add_output("Out Cycles",ShaderOutputTarget::Cycles);
  assert_eq!(t.output_node(ShaderOutputTarget::Cycles).unwrap().name,"Out Cycles");
  assert_eq!(t.output_node(ShaderOutputTarget::Eevee).unwrap().name,"Out All");}
 #[test]fn exec_session(){
  let mut t=ShaderTree::default();t.begin_exec();assert!(t.executing);
  t.end_exec();assert!(!t.executing);}
}
