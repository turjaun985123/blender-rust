//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_string_to_value.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_string_to_value.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 168;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeStringToValue";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "String to Value";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Derive a numeric value from a given string representation";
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
 SocketDecl{name:"String",identifier:"String",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"Base",identifier:"Base",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Length",identifier:"Length",kind:SocketKind::Int,direction:Direction::Output},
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
pub struct ParsedInt{pub value:i32,pub length:i32}
pub struct ParsedFloat{pub value:f32,pub length:i32}
/// Parses a leading integer in `base` (2..=36); length is the number
/// of characters consumed (0 on failure, value 0).
pub fn parse_int(string:&str,base:i32)->ParsedInt{
 if !(2..=36).contains(&base){return ParsedInt{value:0,length:0};}
 let s=string.trim_start();
 let skipped=string.len()-s.len();
 let (sign,rest)=if let Some(r)=s.strip_prefix('-'){(-1i64,r)}
   else if let Some(r)=s.strip_prefix('+'){(1,r)}else{(1,s)};
 let mut value: i64=0;let mut digits=0usize;
 for c in rest.chars(){
  match c.to_digit(base as u32){
   Some(d)=>{value=value.saturating_mul(base as i64)
              .saturating_add(d as i64);digits+=1;
             if value>i32::MAX as i64+1{break;}}
   None=>break}}
 if digits==0{return ParsedInt{value:0,length:0};}
 let signed=(sign*value).clamp(i32::MIN as i64,i32::MAX as i64);
 let sign_len=if rest.len()!=s.len(){1}else{0};
 ParsedInt{value:signed as i32,
           length:(skipped+sign_len+digits)as i32}}
pub fn parse_float(string:&str)->ParsedFloat{
 let s=string.trim_start();
 let skipped=string.len()-s.len();
 // Longest prefix that parses as a float.
 let mut best:Option<(f32,usize)>=None;
 for end in 1..=s.len(){
  if !s.is_char_boundary(end){continue;}
  if let Ok(v)=s[..end].parse::<f32>(){best=Some((v,end));}}
 match best{
  Some((v,end))=>ParsedFloat{value:v,length:(skipped+end)as i32},
  None=>ParsedFloat{value:0.0,length:0}}}
pub fn execute_int(string:&str,base:i32)->ParsedInt{parse_int(string,base)}
pub fn execute_float(string:&str)->ParsedFloat{parse_float(string)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn parse(){
  assert_eq!(parse_int("ff",16).value,255);
  assert_eq!(parse_int("101",2).value,5);
  assert_eq!(parse_int("-12x",10).value,-12);
  assert_eq!(parse_int("12x",10).length,2);
  assert_eq!(parse_int("zz",10).length,0);
  assert!((parse_float("2.5kg").value-2.5).abs()<1e-6);
  assert_eq!(parse_float("2.5kg").length,3);}
}
