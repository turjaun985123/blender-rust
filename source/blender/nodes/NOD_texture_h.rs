//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_texture.h`.
//!
//! Texture node tree C API modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_texture.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: texture execution tree internals modelled as data";

/// Tree type idname for texture node trees.
pub const TREE_IDNAME:&str="TextureNodeTree";
/// Texture evaluation result (TexResult stand-in).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TexResult{pub color:[f32;4],pub value:f32}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TextureNode{pub name:String,pub idname:String,
 pub inputs:Vec<String>}
/// Stand-in texture tree with cycle checking and execution session.
#[derive(Clone,Debug,Default)]
pub struct TextureTree{pub nodes:Vec<TextureNode>,
 pub links:Vec<(String,String)>,pub executing:bool}
impl TextureTree{
 pub fn add_node(&mut self,name:&str,idname:&str){
  self.nodes.push(TextureNode{name:name.to_string(),
   idname:idname.to_string(),inputs:Vec::new()});}
 pub fn link(&mut self,from_node:&str,to_node:&str){
  self.links.push((from_node.to_string(),to_node.to_string()));}
 /// Nodes participating in a cycle (ntreeTexCheckCyclics): nodes
 /// that can reach themselves through links.
 pub fn cyclic_nodes(&self)->Vec<String>{
  let mut cyclic=Vec::new();
  for node in &self.nodes{
   let mut stack:Vec<String>=self.links.iter()
    .filter(|(f,_)|f==&node.name).map(|(_,t)|t.clone()).collect();
   let mut seen=std::collections::HashSet::new();
   let mut found=false;
   while let Some(current)=stack.pop(){
    if current==node.name{found=true;break;}
    if !seen.insert(current.clone()){continue;}
    for (f,t) in &self.links{
     if f==&current{stack.push(t.clone());}}}
   if found{cyclic.push(node.name.clone());}}
  cyclic}
 pub fn begin_exec(&mut self){self.executing=true;}
 pub fn end_exec(&mut self){self.executing=false;}
 /// Execute at a coordinate (ntreeTexExecTree stand-in): returns a
 /// checker-like value from the coordinate when the tree is valid.
 pub fn exec_tree(&self,co:[f32;3],which_output:i32)->Option<TexResult>{
  if !self.executing||!self.cyclic_nodes().is_empty(){return None;}
  let value=((co[0].floor()+co[1].floor()+co[2].floor()) as i32
   .rem_euclid(2)) as f32;
  let _=which_output;
  Some(TexResult{color:[value,value,value,1.0],value})}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn cycle_detected(){
  let mut t=TextureTree::default();
  t.add_node("A","TextureNodeMath");t.add_node("B","TextureNodeMath");
  t.link("A","B");t.link("B","A");
  assert_eq!(t.cyclic_nodes().len(),2);
  t.begin_exec();
  assert!(t.exec_tree([0.0,0.0,0.0],0).is_none());}
 #[test]fn exec_valid_tree(){
  let mut t=TextureTree::default();
  t.add_node("Out","TextureNodeOutput");
  t.begin_exec();
  let result=t.exec_tree([1.5,0.0,0.0],0).unwrap();
  assert_eq!(result.value,1.0);
  t.end_exec();
  assert!(t.exec_tree([0.0,0.0,0.0],0).is_none());}
}
