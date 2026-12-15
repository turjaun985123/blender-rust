//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_input_color.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_input_color.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeInputColor";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Color";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Output a color value chosen with the color picker widget";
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
 SocketDecl{name:"Color",identifier:"Color",kind:SocketKind::Color,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub type Color=[f32;4];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct InputColor{pub color:Color}
impl Default for InputColor{fn default()->Self{Self{color:[0.8,0.8,0.8,1.0]}}}
impl InputColor{
 pub fn new(color:Color)->Self{Self{color}}
 pub fn execute(&self)->Color{self.color}
 pub fn clamped(&self)->Color{
  [self.color[0].clamp(0.0,1.0),self.color[1].clamp(0.0,1.0),
   self.color[2].clamp(0.0,1.0),self.color[3].clamp(0.0,1.0)]}}
pub fn execute(color:Color)->Color{color}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn value(){assert_eq!(execute([1.0,0.0,0.0,1.0])[0],1.0);
  assert_eq!(InputColor::new([2.0,0.0,0.0,1.0]).clamped()[0],1.0);}
}
