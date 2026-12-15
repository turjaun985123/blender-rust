//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_set_string_case.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_set_string_case.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 127;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeSetStringCase";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Set String Case";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Convert the case of a string";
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
 SocketDecl{name:"Case",identifier:"Case",kind:SocketKind::Menu,direction:Direction::Input},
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
pub enum StringCase{Uppercase,Lowercase}
pub fn execute(string:&str,case:StringCase)->String{
 match case{StringCase::Uppercase=>string.to_uppercase(),
            StringCase::Lowercase=>string.to_lowercase()}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn case(){assert_eq!(execute("aBc",StringCase::Uppercase),"ABC");
  assert_eq!(execute("aBc",StringCase::Lowercase),"abc");}
}
