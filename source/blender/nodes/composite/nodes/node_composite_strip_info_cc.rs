//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_strip_info.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_strip_info.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeSequencerStripInfo";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Sequencer Strip Info";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Returns information about the active strip of the modifier";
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
 SocketDecl{name:"Start Frame",identifier:"Start Frame",kind:SocketKind::Int,direction:Direction::Output},
 SocketDecl{name:"End Frame",identifier:"End Frame",kind:SocketKind::Int,direction:Direction::Output},
 SocketDecl{name:"Location",identifier:"Location",kind:SocketKind::Vector,direction:Direction::Output},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Scale",identifier:"Scale",kind:SocketKind::Vector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StripTransform{pub xofs:f32,pub yofs:f32,pub rotation:f32,
 pub scale_x:f32,pub scale_y:f32}
impl Default for StripTransform{fn default()->Self{Self{xofs:0.0,yofs:0.0,
 rotation:0.0,scale_x:1.0,scale_y:1.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Strip{pub start_frame:i32,pub end_frame:i32,
 pub transform:StripTransform}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StripInfo{pub start_frame:i32,pub end_frame:i32,
 pub location:[f32;2],pub rotation:f32,pub scale:[f32;2]}
impl Default for StripInfo{fn default()->Self{Self{start_frame:0,
 end_frame:0,location:[0.0,0.0],rotation:0.0,scale:[1.0,1.0]}}}
/// No active strip -> default outputs. Only supported in sequencer
/// compositing (see extra_info).
pub fn execute(strip:Option<&Strip>)->StripInfo{
 let Some(strip)=strip else{return StripInfo::default()};
 StripInfo{start_frame:strip.start_frame,end_frame:strip.end_frame,
  location:[strip.transform.xofs,strip.transform.yofs],
  rotation:strip.transform.rotation,
  scale:[strip.transform.scale_x,strip.transform.scale_y]}}
pub fn node_extra_info(in_sequencer_compositor:bool)
 ->Option<(&'static str,&'static str)>{
 if in_sequencer_compositor{None}
 else{Some(("Node Unsupported",
  "The Strip Info node is only supported for sequencer compositing"))}}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn info(){
  let strip=Strip{start_frame:10,end_frame:60,
   transform:StripTransform{xofs:5.0,yofs:-3.0,rotation:0.1,
    scale_x:2.0,scale_y:0.5}};
  let info=execute(Some(&strip));
  assert_eq!(info.start_frame,10);assert_eq!(info.location,[5.0,-3.0]);
  assert_eq!(execute(None),StripInfo::default());
  assert!(node_extra_info(true).is_none());
  assert!(node_extra_info(false).is_some());}}
