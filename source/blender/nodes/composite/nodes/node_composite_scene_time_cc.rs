//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_scene_time.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_scene_time.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeSceneTime";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Scene Time";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input the current scene time in seconds or frames";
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
 SocketDecl{name:"Seconds",identifier:"Seconds",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Frame",identifier:"Frame",kind:SocketKind::Float,direction:Direction::Output},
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
pub struct SceneContext{pub frame_number:i32,pub fps:f32,
 pub fps_base:f32}
impl Default for SceneContext{fn default()->Self{
 Self{frame_number:1,fps:24.0,fps_base:1.0}}}
impl SceneContext{
 /// Scene time in seconds: frame / (fps/fps_base).
 pub fn time_seconds(&self)->f32{
  let rate=if self.fps_base!=0.0{self.fps/self.fps_base}else{self.fps};
  if rate==0.0{0.0}else{self.frame_number as f32/rate}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SceneTimeOutput{pub seconds:f32,pub frame:f32}
pub fn execute(context:&SceneContext)->SceneTimeOutput{
 SceneTimeOutput{seconds:context.time_seconds(),
  frame:context.frame_number as f32}}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn time(){let ctx=SceneContext{frame_number:48,fps:24.0,fps_base:1.0};
  assert_eq!(execute(&ctx),SceneTimeOutput{seconds:2.0,frame:48.0});}}
