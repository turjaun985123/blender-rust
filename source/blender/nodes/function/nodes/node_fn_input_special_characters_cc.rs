//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_input_special_characters.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_input_special_characters.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Special Characters";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Output string characters that cannot be typed directly with the keyboard";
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
 SocketDecl{name:"Line Break",identifier:"Line Break",kind:SocketKind::String,direction:Direction::Output},
 SocketDecl{name:"Tab",identifier:"Tab",kind:SocketKind::String,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub struct SpecialCharacters{pub line_break:&'static str,pub tab:&'static str}
pub fn execute()->SpecialCharacters{
 SpecialCharacters{line_break:"\n",tab:"\t"}}
pub fn line_break()->&'static str{"\n"}
pub fn tab()->&'static str{"\t"}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn chars(){let s=execute();
  assert_eq!(s.line_break,"\n");assert_eq!(s.tab,"\t");}
}
