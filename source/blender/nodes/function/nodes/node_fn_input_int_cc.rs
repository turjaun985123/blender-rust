//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_input_int.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_input_int.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 85;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeInputInt";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Integer";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Provide an integer value that can be connected to other nodes in the tree";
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
 SocketDecl{name:"Integer",identifier:"Integer",kind:SocketKind::Int,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct InputInt{pub integer:i32,pub min:i32,pub max:i32}
impl InputInt{
 pub fn new(integer:i32)->Self{Self{integer,min:i32::MIN,max:i32::MAX}}
 pub fn execute(&self)->i32{self.integer.clamp(self.min,self.max)}}
pub fn execute(integer:i32)->i32{integer}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn value(){assert_eq!(InputInt::new(7).execute(),7);
  let mut n=InputInt::new(100);n.max=10;assert_eq!(n.execute(),10);}
}
