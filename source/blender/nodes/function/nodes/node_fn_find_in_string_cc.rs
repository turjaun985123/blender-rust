//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_find_in_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_find_in_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeFindInString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Find in String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Find the number of times a given string occurs in another string and the position of the ";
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
 SocketDecl{name:"Search",identifier:"Search",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"Mode",identifier:"Mode",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"First Found",identifier:"First Found",kind:SocketKind::Int,direction:Direction::Output},
 SocketDecl{name:"Count",identifier:"Count",kind:SocketKind::Int,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FindMode{FirstFromStart,FirstFromEnd}
pub struct FindResult{pub first_found:i32,pub count:i32}
/// Positions are in Unicode scalar (char) indices, as in the original.
/// Not found / empty search yields first_found = 0 with count = 0;
/// count disambiguates a match at position 0.
pub fn execute(text:&str,search:&str,mode:FindMode)->FindResult{
 if text.is_empty()||search.is_empty(){
  return FindResult{first_found:0,count:0};}
 let mut positions:Vec<usize>=Vec::new();
 let mut start=0usize;
 while let Some(rel)=text[start..].find(search){
  let byte=start+rel;positions.push(byte);
  start=byte+search.len();}
 let count=positions.len()as i32;
 let byte=match mode{
  FindMode::FirstFromStart=>positions.first().copied(),
  FindMode::FirstFromEnd=>positions.last().copied()};
 let first_found=byte.map(|b|text[..b].chars().count()as i32).unwrap_or(0);
 FindResult{first_found,count}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn find(){
  let r=execute("héllo héllo","héllo",FindMode::FirstFromEnd);
  assert_eq!(r.count,2);assert_eq!(r.first_found,6);
  assert_eq!(execute("abc","z",FindMode::FirstFromStart).count,0);
  assert_eq!(execute("aaaa","aa",FindMode::FirstFromStart).count,2);}
}
