//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_replace_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_replace_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeReplaceString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Replace String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Replace a given string segment with another";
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
 SocketDecl{name:"String",identifier:"String",kind:SocketKind::String,direction:Direction::Output},
 SocketDecl{name:"Find",identifier:"Find",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"Replace",identifier:"Replace",kind:SocketKind::String,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub fn execute(string:&str,find:&str,replace:&str)->String{
 if find.is_empty(){return string.to_string();}
 string.replace(find,replace)}
pub fn replace_count(string:&str,find:&str,replace:&str,count:usize)->String{
 if find.is_empty(){return string.to_string();}
 string.replacen(find,replace,count)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn replace(){assert_eq!(execute("aaa","a","b"),"bbb");
  assert_eq!(execute("abc","","x"),"abc");
  assert_eq!(replace_count("aaa","a","b",2),"bba");}
}
