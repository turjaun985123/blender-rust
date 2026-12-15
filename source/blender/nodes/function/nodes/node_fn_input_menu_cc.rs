//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_input_menu.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_input_menu.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeInputMenu";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Menu";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Provide a menu value that can be connected to other nodes in the tree";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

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
 SocketDecl{name:"Menu",identifier:"Menu",kind:SocketKind::Menu,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Debug,PartialEq)]
pub struct MenuItem{pub name:String,pub identifier:i32}
#[derive(Clone,Debug,Default)]
pub struct InputMenu{pub items:Vec<MenuItem>,pub active_index:i32,
 pub next_identifier:i32}
impl InputMenu{
 pub fn add_item(&mut self,name:&str)->i32{
  let id=self.next_identifier;self.next_identifier+=1;
  self.items.push(MenuItem{name:name.to_string(),identifier:id});id}
 pub fn remove_item(&mut self,index:usize)->bool{
  if index>=self.items.len(){return false;}
  self.items.remove(index);
  self.active_index=self.active_index.min(self.items.len()as i32-1).max(0);true}
 pub fn move_item(&mut self,from:usize,to:usize)->bool{
  if from>=self.items.len()||to>=self.items.len(){return false;}
  let it=self.items.remove(from);self.items.insert(to,it);true}
 pub fn set_active(&mut self,index:i32){
  if !self.items.is_empty(){
   self.active_index=index.clamp(0,self.items.len()as i32-1);}}
 /// Output is the selected item's identifier (menu value).
 pub fn execute(&self)->i32{
  self.items.get(self.active_index.max(0)as usize)
    .map(|i|i.identifier).unwrap_or(0)}
 pub fn active_name(&self)->Option<&str>{
  self.items.get(self.active_index.max(0)as usize).map(|i|i.name.as_str())}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn menu(){let mut m=InputMenu::default();
  m.add_item("A");let b=m.add_item("B");m.set_active(1);
  assert_eq!(m.execute(),b);assert_eq!(m.active_name(),Some("B"));}
}
