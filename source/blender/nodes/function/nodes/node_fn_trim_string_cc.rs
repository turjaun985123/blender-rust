//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_trim_string.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_trim_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeTrimString";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Trim String";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Remove characters from the beginning and end of a string";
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
 SocketDecl{name:"Characters",identifier:"Characters",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"Whitespace",identifier:"Whitespace",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Start",identifier:"Start",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"End",identifier:"End",kind:SocketKind::Bool,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug)]
pub struct TrimOptions{pub whitespace:bool,pub start:bool,pub end:bool}
impl Default for TrimOptions{fn default()->Self{
 Self{whitespace:true,start:true,end:true}}}
/// Trims any of `characters` (plus whitespace when enabled) from the
/// selected ends.
pub fn execute(string:&str,characters:&str,opts:TrimOptions)->String{
 let is_trim=|c:char|characters.contains(c)||(opts.whitespace&&c.is_whitespace());
 let mut s=string;
 if opts.start{s=s.trim_start_matches(is_trim);}
 if opts.end{s=s.trim_end_matches(is_trim);}
 s.to_string()}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn trim(){
  assert_eq!(execute("  hello  ","",TrimOptions::default()),"hello");
  assert_eq!(execute("xxhelloxx","x",TrimOptions::default()),"hello");
  let start_only=TrimOptions{start:true,end:false,..Default::default()};
  assert_eq!(execute("  hello  ","",start_only),"hello  ");}
}
