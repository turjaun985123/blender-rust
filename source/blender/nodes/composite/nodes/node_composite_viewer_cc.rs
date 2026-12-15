//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_viewer.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_viewer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeViewer";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Viewer";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Visualize data from inside a node graph, in the image editor or as a backdrop";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OUTPUT";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub type Color=[f32;4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ViewerShortcut{None,Viewer,Backdrop}
#[derive(Clone,Debug,PartialEq)]
pub struct ImageUser{pub start_frame:i32,pub frames:i32,pub frame_offset:i32,
 pub use_cyclic:bool,pub use_auto_refresh:bool}
impl Default for ImageUser{fn default()->Self{
 Self{start_frame:1,frames:1,frame_offset:0,use_cyclic:false,use_auto_refresh:false}}}
impl ImageUser{
 /// Frame index into the image sequence for a scene frame.
 pub fn frame_index(&self,scene_frame:i32)->i32{
  let mut f=scene_frame-self.start_frame+self.frame_offset;
  if self.frames>1{
   if self.use_cyclic{f=f.rem_euclid(self.frames);}
   else{f=f.clamp(0,self.frames-1);}}
  else{f=0;}f}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ViewerImage{pub width:usize,pub height:usize,pub pixels:Vec<Color>}
#[derive(Clone,Debug)]
pub struct ViewerNode{pub storage:ImageUser,pub shortcut:ViewerShortcut,
 pub no_muting:bool,pub last_written:Option<ViewerImage>}
impl Default for ViewerNode{fn default()->Self{
 Self{storage:ImageUser::default(),shortcut:ViewerShortcut::None,
      no_muting:true,last_written:None}}}
impl ViewerNode{
 pub fn new()->Self{Self::default()}
 /// ViewerOperation::execute stand-in: synchronously publish the input.
 pub fn execute(&mut self,image:ViewerImage)->&ViewerImage{
  self.last_written=Some(image);
  self.last_written.as_ref().unwrap()}
 pub fn uses_asynchronous_execution(&self)->bool{false}
 pub fn clear(&mut self){self.last_written=None;}
 pub fn mean_color(&self)->Option<Color>{
  let img=self.last_written.as_ref()?;
  if img.pixels.is_empty(){return None;}
  let mut acc=[0.0f64;4];
  for p in &img.pixels{for i in 0..4{acc[i]+=p[i]as f64;}}
  let n=img.pixels.len()as f64;
  Some([(acc[0]/n)as f32,(acc[1]/n)as f32,(acc[2]/n)as f32,(acc[3]/n)as f32])}
}
pub const VIEWER_IMAGE_NAME:&str="Viewer Node";
pub fn ensure_viewer_name(existing:&[&str])->String{
 if existing.contains(&VIEWER_IMAGE_NAME){VIEWER_IMAGE_NAME.to_string()}
 else{VIEWER_IMAGE_NAME.to_string()}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn execute_publishes(){let mut n=ViewerNode::new();
  n.execute(ViewerImage{width:1,height:1,pixels:vec![[1.0,0.0,0.0,1.0]]});
  assert_eq!(n.mean_color(),Some([1.0,0.0,0.0,1.0]));
  assert!(!n.uses_asynchronous_execution());}
 #[test]fn cyclic_frames(){let u=ImageUser{frames:4,use_cyclic:true,..Default::default()};
  assert_eq!(u.frame_index(6),1);}
}
