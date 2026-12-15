//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_bit_math.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_bit_math.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 259;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeBitMath";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Bit Math";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform bitwise operations on 32-bit integers";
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
 SocketDecl{name:"A",identifier:"A",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"B",identifier:"B",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Shift",identifier:"Shift",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Int,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["operation"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BitMathOperation{And,Or,Xor,Not,ShiftLeft,ShiftRight,RotateLeft,RotateRight}
impl BitMathOperation{
 pub fn all()->[Self;8]{[Self::And,Self::Or,Self::Xor,Self::Not,
  Self::ShiftLeft,Self::ShiftRight,Self::RotateLeft,Self::RotateRight]}
 pub fn uses_b(&self)->bool{matches!(self,Self::And|Self::Or|Self::Xor)}
 pub fn uses_shift(&self)->bool{!self.uses_b()&&*self!=Self::Not}
 pub fn apply(&self,a:i32,b:i32,shift:i32)->i32{
  let s=shift.rem_euclid(32)as u32;
  match self{
   Self::And=>a&b,Self::Or=>a|b,Self::Xor=>a^b,Self::Not=>!a,
   Self::ShiftLeft=>if shift>=32||shift<0{0}else{a<<shift},
   // Arithmetic shift right, sign-extending.
   Self::ShiftRight=>if shift>=32{if a<0{-1}else{0}}
                      else if shift<0{0}else{a>>shift},
   Self::RotateLeft=>(a as u32).rotate_left(s)as i32,
   Self::RotateRight=>(a as u32).rotate_right(s)as i32}}}
pub fn execute(op:BitMathOperation,a:i32,b:i32,shift:i32)->i32{op.apply(a,b,shift)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn ops(){
  assert_eq!(execute(BitMathOperation::And,0b1100,0b1010,0),0b1000);
  assert_eq!(execute(BitMathOperation::ShiftRight,-8,0,2),-2);
  assert_eq!(execute(BitMathOperation::RotateLeft,1,0,31),i32::MIN);
  assert_eq!(execute(BitMathOperation::ShiftLeft,1,0,40),0);}
}
