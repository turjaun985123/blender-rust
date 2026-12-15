//! Rust conversion of upstream Blender file `source/blender/nodes/function/node_function_util.hh`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/node_function_util.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "";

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
pub enum TreeKind{Geometry,Compositor,Shader,Texture,Other}
#[derive(Clone,Debug,PartialEq)]
pub struct NodeTypeBase{pub idname:String,pub legacy_type:Option<i16>,
 pub poll:PollKind,pub insert_link_default:bool,pub gather_link_search_basic:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PollKind{FunctionOnly,FunctionOrCompositor}
impl NodeTypeBase{
 pub fn poll(&self,tree:&str)->Result<(),&'static str>{
  match self.poll{
   PollKind::FunctionOnly=>
     if tree=="GeometryNodeTree"{Ok(())}else{Err("Not a geometry node tree")},
   PollKind::FunctionOrCompositor=>
     if tree=="GeometryNodeTree"||tree=="CompositorNodeTree"{Ok(())}
     else{Err("Not a geometry or compositor node tree")}}}
 pub fn poll_kind(&self,kind:TreeKind)->bool{
  match self.poll{
   PollKind::FunctionOnly=>kind==TreeKind::Geometry,
   PollKind::FunctionOrCompositor=>matches!(kind,TreeKind::Geometry|TreeKind::Compositor)}}}
pub fn fn_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
 NodeTypeBase{idname:idname.to_string(),legacy_type,poll:PollKind::FunctionOnly,
  insert_link_default:true,gather_link_search_basic:true}}
pub fn fn_cmp_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
 NodeTypeBase{idname:idname.to_string(),legacy_type,
  poll:PollKind::FunctionOrCompositor,insert_link_default:true,
  gather_link_search_basic:true}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn polls(){assert!(fn_node_type_base("FunctionNodeX",None).poll("GeometryNodeTree").is_ok());
  assert!(fn_node_type_base("FunctionNodeX",None).poll("CompositorNodeTree").is_err());
  assert!(fn_cmp_node_type_base("FunctionNodeX",None).poll("CompositorNodeTree").is_ok());}
}
