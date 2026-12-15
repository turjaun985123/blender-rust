//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_split_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_split_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeSplitString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Split String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Split a string into a list using a separator";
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
 SocketDecl{name:"Separator",identifier:"Separator",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"List",identifier:"List",kind:SocketKind::String,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

/// Output is a string list. Empty separator splits into characters.
pub fn execute(string:&str,separator:&str)->Vec<String>{
 if separator.is_empty(){
  return string.chars().map(|c|c.to_string()).collect();}
 string.split(separator).map(|s|s.to_string()).collect()}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn split(){assert_eq!(execute("a,b,c",","),
   vec!["a".to_string(),"b".to_string(),"c".to_string()]);
  assert_eq!(execute("ab","").len(),2);
  assert_eq!(execute("abc",","),vec!["abc".to_string()]);}
}
