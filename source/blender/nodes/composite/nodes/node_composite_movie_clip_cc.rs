//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_movie_clip.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_movie_clip.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 291;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: movie-clip data-block decoding, cache and stabilization data omitted; frame supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeMovieClip";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Movie Clip";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input image or movie from a movie clip data-block, typically used for motion tracking";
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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Offset X",identifier:"Offset X",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Offset Y",identifier:"Offset Y",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Scale",identifier:"Scale",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Angle",identifier:"Angle",kind:SocketKind::Float,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["clip", "use_stabilization"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
pub type Color=[f32;4];
#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:usize,pub height:usize,pub pixels:Vec<Color>}
impl Image{
 pub fn new(width:usize,height:usize,fill:Color)->Self{Self{width,height,pixels:vec![fill;width*height]}}
 pub fn is_empty(&self)->bool{self.width==0||self.height==0||self.pixels.is_empty()}
 pub fn get(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0,0.0,0.0,0.0];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ClipUser{pub frame_current:i32,pub frame_offset:i32,
 pub frame_start:i32,pub frame_duration:i32,pub use_cyclic:bool}
impl Default for ClipUser{fn default()->Self{Self{frame_current:1,
 frame_offset:0,frame_start:1,frame_duration:1,use_cyclic:false}}}
impl ClipUser{
 /// Clip frame index for a scene frame, honoring offset/cyclic.
 pub fn clip_frame(&self,scene_frame:i32)->i32{
  let mut f=scene_frame-self.frame_start+self.frame_offset;
  if self.frame_duration>1{
   if self.use_cyclic{f=f.rem_euclid(self.frame_duration);}
   else{f=f.clamp(0,self.frame_duration-1);}}
  else{f=0;}
  f}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Stabilization{pub offset:[f32;2],pub scale:f32,pub angle:f32}
impl Default for Stabilization{fn default()->Self{
 Self{offset:[0.0,0.0],scale:1.0,angle:0.0}}}
#[derive(Clone,Debug,PartialEq)]
pub struct MovieClipOutput{pub image:Image,pub alpha:Vec<f32>,
 pub offset_x:f32,pub offset_y:f32,pub scale:f32,pub angle:f32}
/// Outputs: frame image, its alpha channel, and stabilization
/// offset/scale/angle for the current frame.
pub fn execute(frame:Option<&Image>,stabilization:Stabilization)
 ->MovieClipOutput{
 let image=frame.cloned().unwrap_or_else(||Image::new(0,0,[0.0;4]));
 let alpha=image.pixels.iter().map(|p|p[3]).collect();
 MovieClipOutput{image,alpha,offset_x:stabilization.offset[0],
  offset_y:stabilization.offset[1],scale:stabilization.scale,
  angle:stabilization.angle}}
/// Init: node takes the scene clip, preview flag set.
pub fn node_init(scene_clip_present:bool)->(bool,bool){
 (scene_clip_present,true)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn frames_and_alpha(){
  let u=ClipUser{frame_start:1,frame_duration:10,use_cyclic:true,
   ..Default::default()};
  assert_eq!(u.clip_frame(12),1);
  let img=Image::new(2,1,[1.0,0.0,0.0,0.5]);
  let out=execute(Some(&img),Stabilization{offset:[3.0,-2.0],
   scale:1.1,angle:0.05});
  assert_eq!(out.alpha,vec![0.5,0.5]);assert_eq!(out.offset_x,3.0);
  assert!(execute(None,Stabilization::default()).image.is_empty());}}
