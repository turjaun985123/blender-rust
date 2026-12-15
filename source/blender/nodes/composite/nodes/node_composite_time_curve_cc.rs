//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_time_curve.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_time_curve.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 111;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: CurveMapping storage approximated by piecewise-linear curve points";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeTime";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Time Curve";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generate a factor value (from 0.0 to 1.0) between scene start and end time, using a curve mapping";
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
 SocketDecl{name:"Start Frame",identifier:"Start Frame",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"End Frame",identifier:"End Frame",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Debug,PartialEq)]
pub struct Curve{pub points:Vec<[f32;2]>}
impl Default for Curve{fn default()->Self{
 // node_init: curve from (0,0) to (1,1).
 Self{points:vec![[0.0,0.0],[1.0,1.0]]}}}
impl Curve{pub fn evaluate(&self,x:f32)->f32{
 if self.points.is_empty(){return x;}
 let x=x.clamp(self.points[0][0],self.points[self.points.len()-1][0]);
 for w in self.points.windows(2){
  if x>=w[0][0]&&x<=w[1][0]{
   let span=(w[1][0]-w[0][0]).max(1e-6);
   let t=(x-w[0][0])/span;
   let s=t*t*(3.0-2.0*t);
   return w[0][1]+(w[1][1]-w[0][1])*s;}}
 self.points[self.points.len()-1][1]}}
/// Normalized time: 0 before start, 1 after end, 0 when start==end
/// (and frame within), else linear between.
pub fn normalized_time(frame:i32,start_frame:i32,end_frame:i32)->f32{
 if frame<start_frame{return 0.0;}
 if frame>end_frame{return 1.0;}
 if start_frame==end_frame{return 0.0;}
 (frame-start_frame) as f32/(end_frame-start_frame) as f32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct TimeCurveNode{pub curve:Curve}
impl TimeCurveNode{
 pub fn execute(&self,frame:i32,start_frame:i32,end_frame:i32)->f32{
  self.curve.evaluate(normalized_time(frame,start_frame,end_frame))
   .clamp(0.0,1.0)}}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn curve(){
  let node=TimeCurveNode::default();
  assert_eq!(node.execute(1,1,250),0.0);
  assert_eq!(node.execute(250,1,250),1.0);
  assert_eq!(node.execute(0,1,250),0.0);
  assert_eq!(node.execute(300,1,250),1.0);
  assert!((node.execute(125,1,249)-0.5).abs()<1e-6);
  assert_eq!(normalized_time(10,10,10),0.0);}}
