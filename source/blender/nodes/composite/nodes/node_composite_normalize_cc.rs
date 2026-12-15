//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_normalize.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_normalize.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 124;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeNormalize";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Normalize";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Map values to 0 to 1 range, based on the minimum and maximum pixel values";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_VECTOR";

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
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Float,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
pub const RANGE:f32=10000.0;
/// Min/max ignoring values outside +-RANGE (upstream range clamp).
pub fn min_max_in_range(values:&[f32])->Option<(f32,f32)>{
 let mut min=f32::INFINITY;let mut max=f32::NEG_INFINITY;
 for v in values{if *v>=-RANGE&&*v<=RANGE{min=min.min(*v);max=max.max(*v);}}
 if min<=max{Some((min,max))}else{None}}
/// Map values to 0..1 by (v-min)/(max-min), clamped; constant field
/// maps to 0. Single-value input passes through unchanged upstream.
pub fn execute(values:&[f32])->Vec<f32>{
 let Some((min,max))=min_max_in_range(values) else{
  return values.iter().map(|_|0.0).collect()};
 let scale=if max!=min{1.0/(max-min)}else{0.0};
 values.iter().map(|v|((v-min)*scale).clamp(0.0,1.0)).collect()}
pub fn execute_single_value(value:f32)->f32{value}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn normalize(){assert_eq!(execute(&[2.0,4.0,6.0]),vec![0.0,0.5,1.0]);
  assert_eq!(execute(&[3.0,3.0]),vec![0.0,0.0]);
  assert_eq!(execute(&[0.0,20000.0,1.0]),vec![0.0,1.0,1.0]);
  assert_eq!(execute_single_value(0.7),0.7);}}
