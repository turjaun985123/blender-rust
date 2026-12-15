//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_normal.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_normal.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeNormal";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Normal";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input normalized normal values to other nodes in the tree";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Font,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Normal",identifier:"Normal",kind:SocketKind::Vector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
/// Normal input node: a single direction value, default (0,0,1),
/// components in -1..1, normalized on output.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NormalNode{pub value:[f32;3]}
impl Default for NormalNode{fn default()->Self{Self{value:[0.0,0.0,1.0]}}}
impl NormalNode{
 pub fn new(value:[f32;3])->Self{
  Self{value:[value[0].clamp(-1.0,1.0),value[1].clamp(-1.0,1.0),
              value[2].clamp(-1.0,1.0)]}}
 pub fn execute(&self)->[f32;3]{normalize3(self.value)}}
pub fn normalize3(v:[f32;3])->[f32;3]{
 let len=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
 if len<=1e-8{[0.0,0.0,1.0]}else{[v[0]/len,v[1]/len,v[2]/len]}}
/// Encode as a normal-map color (0..1 range).
pub fn to_color(normal:[f32;3])->[f32;4]{
 let n=normalize3(normal);
 [n[0]*0.5+0.5,n[1]*0.5+0.5,n[2]*0.5+0.5,1.0]}
pub fn from_color(color:[f32;4])->[f32;3]{
 normalize3([color[0]*2.0-1.0,color[1]*2.0-1.0,color[2]*2.0-1.0])}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn normal(){assert_eq!(NormalNode::default().execute(),[0.0,0.0,1.0]);
  assert_eq!(normalize3([0.0,0.0,0.0]),[0.0,0.0,1.0]);
  let c=to_color([0.0,0.0,1.0]);assert_eq!(c,[0.5,0.5,1.0,1.0]);
  assert_eq!(from_color(c),[0.0,0.0,1.0]);}}
