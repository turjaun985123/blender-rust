//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_input_int_vector.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_input_int_vector.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeInputIntVector";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Integer Vector";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Provide an integer vector value that can be connected to other nodes in the tree";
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
 SocketDecl{name:"Vector",identifier:"Vector",kind:SocketKind::IntVector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["vector_dimensions"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct InputIntVector{pub vector:[i32;3]}
impl InputIntVector{
 pub fn new(vector:[i32;3])->Self{Self{vector}}
 pub fn execute(&self)->[i32;3]{self.vector}
 pub fn as_float(&self)->[f32;3]{
  [self.vector[0]as f32,self.vector[1]as f32,self.vector[2]as f32]}}
pub fn execute(vector:[i32;3])->[i32;3]{vector}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn value(){assert_eq!(execute([1,2,3]),[1,2,3]);
  assert_eq!(InputIntVector::new([1,2,3]).as_float(),[1.0,2.0,3.0]);}
}
