//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_slice_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_slice_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeSliceString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Slice String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Extract a string segment from a larger string";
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
 SocketDecl{name:"Position",identifier:"Position",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Length",identifier:"Length",kind:SocketKind::Int,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

/// Position/length are in char indices; both clamp into range.
/// Default length in the declaration is 10.
pub fn execute(string:&str,position:i32,length:i32)->String{
 let chars:Vec<char>=string.chars().collect();
 let start=position.max(0)as usize;
 if start>=chars.len(){return String::new();}
 let end=(position.max(0)+length.max(0))as usize;
 let end=end.min(chars.len());
 if end<=start{return String::new();}
 chars[start..end].iter().collect()}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn slice(){assert_eq!(execute("héllo",1,3),"éll");
  assert_eq!(execute("abc",5,2),"");
  assert_eq!(execute("abc",-1,2),"ab");}
}
