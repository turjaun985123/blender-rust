//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_float_to_int.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_float_to_int.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeFloatToInt";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Float to Integer";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Convert the given floating-point number to an integer, with a choice of methods";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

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
 SocketDecl{name:"Float",identifier:"Float",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Integer",identifier:"Integer",kind:SocketKind::Int,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["rounding_mode"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RoundingMode{Round,Floor,Ceil,Truncate}
impl RoundingMode{
 pub fn apply(&self,v:f32)->i32{
  if !v.is_finite(){return 0;}
  let r=match self{Self::Round=>v.round(),Self::Floor=>v.floor(),
                   Self::Ceil=>v.ceil(),Self::Truncate=>v.trunc()};
  r.clamp(i32::MIN as f32,i32::MAX as f32)as i32}}
pub fn execute(value:f32,mode:RoundingMode)->i32{mode.apply(value)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn modes(){
  assert_eq!(execute(2.5,RoundingMode::Round),3);
  assert_eq!(execute(-2.5,RoundingMode::Floor),-3);
  assert_eq!(execute(-2.5,RoundingMode::Truncate),-2);
  assert_eq!(execute(f32::NAN,RoundingMode::Round),0);}
}
