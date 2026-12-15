//! Rust conversion of upstream Blender file `source/blender/nodes/function/node_function_util.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/node_function_util.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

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
impl TreeKind{pub fn from_idname(s:&str)->Self{match s{
 "GeometryNodeTree"=>Self::Geometry,"CompositorNodeTree"=>Self::Compositor,
 "ShaderNodeTree"=>Self::Shader,"TextureNodeTree"=>Self::Texture,_=>Self::Other}}
 pub fn idname(&self)->&'static str{match self{
  Self::Geometry=>"GeometryNodeTree",Self::Compositor=>"CompositorNodeTree",
  Self::Shader=>"ShaderNodeTree",Self::Texture=>"TextureNodeTree",Self::Other=>""}}}
#[derive(Clone,Debug,PartialEq)]
pub struct NodeTypeBase{pub idname:String,pub legacy_type:Option<i16>,
 pub poll:fn(&str)->Result<(),&'static str>,
 pub insert_link_default:bool,pub gather_link_search_basic:bool}
pub fn fn_node_poll_default(tree_idname:&str)->Result<(),&'static str>{
 if tree_idname=="GeometryNodeTree"{Ok(())}else{Err("Not a geometry node tree")}}
pub fn fn_cmp_node_poll_default(tree_idname:&str)->Result<(),&'static str>{
 if tree_idname=="GeometryNodeTree"||tree_idname=="CompositorNodeTree"{Ok(())}
 else{Err("Not a geometry or compositor node tree")}}
fn base(idname:&str,legacy:Option<i16>,poll:fn(&str)->Result<(),&'static str>)->NodeTypeBase{
 NodeTypeBase{idname:idname.to_string(),legacy_type:legacy,poll,
  insert_link_default:true,gather_link_search_basic:true}}
pub fn fn_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
 base(idname,legacy_type,fn_node_poll_default)}
pub fn fn_cmp_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
 base(idname,legacy_type,fn_cmp_node_poll_default)}
impl NodeTypeBase{
 pub fn available_in(&self,tree_idname:&str)->bool{(self.poll)(tree_idname).is_ok()}
 pub fn disabled_hint(&self,tree_idname:&str)->Option<&'static str>{
  (self.poll)(tree_idname).err()}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn base_polls(){
  let a=fn_node_type_base("FunctionNodeBooleanMath",Some(1));
  assert!(a.available_in("GeometryNodeTree"));
  assert_eq!(a.disabled_hint("ShaderNodeTree"),Some("Not a geometry node tree"));
  let b=fn_cmp_node_type_base("FunctionNodeCompare",None);
  assert!(b.available_in("CompositorNodeTree"));}
}
