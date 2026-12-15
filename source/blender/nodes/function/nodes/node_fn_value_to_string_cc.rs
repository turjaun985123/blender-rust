//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_value_to_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_value_to_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 176;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeValueToString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Value to String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generate a string representation of the given input value";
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
 SocketDecl{name:"Decimals",identifier:"Decimals",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Base",identifier:"Base",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Padding",identifier:"Padding",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"String",identifier:"String",kind:SocketKind::String,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["data_type"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ValueDataType{Float,Int}
pub fn int_to_string(value:i32,base:i32,padding:i32)->String{
 if !(2..=36).contains(&base){return String::new();}
 let digits="0123456789abcdefghijklmnopqrstuvwxyz";
 let neg=value<0;
 let mut n=(value as i64).abs();
 let mut out=String::new();
 if n==0{out.push('0');}
 while n>0{
  out.push(digits.as_bytes()[(n%base as i64)as usize]as char);
  n/=base as i64;}
 if neg{out.push('-');}
 let mut result:String=out.chars().rev().collect();
 let padding=padding.max(0)as usize;
 if padding>result.len(){
  // Zero-pad after the sign, as the original does.
  let zeros="0".repeat(padding-result.len());
  result=if neg{format!("-{}{}",zeros,&result[1..])}
         else{format!("{}{}",zeros,result)};}
 result}
pub fn float_to_string(value:f32,decimals:i32)->String{
 let d=decimals.max(0)as usize;
 format!("{:.*}",d,value)}
pub fn execute_int(value:i32,base:i32,padding:i32)->String{
 int_to_string(value,base,padding)}
pub fn execute_float(value:f32,decimals:i32)->String{
 float_to_string(value,decimals)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn convert(){
  assert_eq!(int_to_string(255,16,0),"ff");
  assert_eq!(int_to_string(-5,2,8),"-0000101");
  assert_eq!(int_to_string(7,10,3),"007");
  assert_eq!(float_to_string(1.23456,2),"1.23");}
}
