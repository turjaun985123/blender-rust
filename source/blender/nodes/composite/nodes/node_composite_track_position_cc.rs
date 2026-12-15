//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_track_position.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_track_position.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 393;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: movie-clip tracking data-block access omitted; markers supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeTrackPos";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Track Position";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Provide information about motion tracking points, such as x and y values";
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
 SocketDecl{name:"Mode",identifier:"Mode",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Frame",identifier:"Frame",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"X",identifier:"X",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Y",identifier:"Y",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Speed",identifier:"Speed",kind:SocketKind::Vector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["clip", "tracking_object", "track"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TrackMode{Absolute,RelativeStart,RelativeFrame,AbsoluteFrame}
pub const MODE_ITEMS:&[(TrackMode,&str,&str)]=&[
 (TrackMode::Absolute,"ABSOLUTE","Absolute"),
 (TrackMode::RelativeStart,"RELATIVE_START","Relative to Start"),
 (TrackMode::RelativeFrame,"RELATIVE_FRAME","Relative to Frame"),
 (TrackMode::AbsoluteFrame,"ABSOLUTE_FRAME","Absolute Frame")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Marker{pub frame:i32,pub position:[f32;2],pub enabled:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Track{pub markers:Vec<Marker>}
impl Track{
 pub fn marker_at(&self,frame:i32)->Option<&Marker>{
  self.markers.iter().find(|m|m.frame==frame&&m.enabled)}
 /// Interpolated position at a frame; None if no enabled markers.
 pub fn position_at(&self,frame:i32)->Option<[f32;2]>{
  let mut enabled:Vec<&Marker>=
   self.markers.iter().filter(|m|m.enabled).collect();
  if enabled.is_empty(){return None;}
  enabled.sort_by_key(|m|m.frame);
  if frame<=enabled[0].frame{return Some(enabled[0].position);}
  if frame>=enabled[enabled.len()-1].frame{
   return Some(enabled[enabled.len()-1].position);}
  for w in enabled.windows(2){
   if frame>=w[0].frame&&frame<=w[1].frame{
    let span=(w[1].frame-w[0].frame).max(1) as f32;
    let t=(frame-w[0].frame) as f32/span;
    return Some([w[0].position[0]+(w[1].position[0]-w[0].position[0])*t,
                 w[0].position[1]+(w[1].position[1]-w[0].position[1])*t]);}}
  None}
 pub fn speed_at(&self,frame:i32)->[f32;4]{
  let current=self.position_at(frame).unwrap_or([0.0,0.0]);
  let previous=self.position_at(frame-1).unwrap_or(current);
  [current[0]-previous[0],current[1]-previous[1],0.0,0.0]}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TrackPositionOutput{pub x:f32,pub y:f32,pub speed:[f32;4]}
/// Modes: Absolute = position at current frame; RelativeStart =
/// offset from first marker; RelativeFrame = offset from frame
/// (current+frame input); AbsoluteFrame = position at given frame.
pub fn execute(track:Option<&Track>,mode:TrackMode,frame_input:i32,
 current_frame:i32)->TrackPositionOutput{
 let zero=TrackPositionOutput{x:0.0,y:0.0,speed:[0.0;4]};
 let Some(track)=track else{return zero};
 let position=match mode{
  TrackMode::Absolute=>track.position_at(current_frame),
  TrackMode::AbsoluteFrame=>track.position_at(frame_input),
  TrackMode::RelativeStart=>{
   let first=track.markers.iter().filter(|m|m.enabled)
    .min_by_key(|m|m.frame).map(|m|m.position);
   match (track.position_at(current_frame),first){
    (Some(p),Some(f))=>Some([p[0]-f[0],p[1]-f[1]]),_=>None}}
  TrackMode::RelativeFrame=>{
   match (track.position_at(current_frame),
          track.position_at(current_frame+frame_input)){
    (Some(p),Some(f))=>Some([p[0]-f[0],p[1]-f[1]]),_=>None}}};
 let Some(position)=position else{return zero};
 TrackPositionOutput{x:position[0],y:position[1],
  speed:track.speed_at(current_frame)}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn track(){
  let track=Track{markers:vec![
   Marker{frame:1,position:[0.0,0.0],enabled:true},
   Marker{frame:11,position:[1.0,0.5],enabled:true}]};
  assert_eq!(track.position_at(6),Some([0.5,0.25]));
  let abs=execute(Some(&track),TrackMode::Absolute,0,6);
  assert_eq!((abs.x,abs.y),(0.5,0.25));
  let rel=execute(Some(&track),TrackMode::RelativeStart,0,11);
  assert_eq!((rel.x,rel.y),(1.0,0.5));
  let abs_frame=execute(Some(&track),TrackMode::AbsoluteFrame,11,1);
  assert_eq!(abs_frame.x,1.0);
  assert_eq!(execute(None,TrackMode::Absolute,0,1).x,0.0);}}
