//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_split.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_split.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 143;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeSplit";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Split";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Combine two images for side-by-side display. Typically used in combination with a Viewer node";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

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
 SocketDecl{name:"Position",identifier:"Position",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image_001",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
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
pub struct SplitSettings{pub position:[f32;2],pub rotation:f32}
impl Default for SplitSettings{fn default()->Self{Self{
 position:[0.5,0.5],rotation:std::f32::consts::FRAC_PI_4}}}
/// Line normal from rotation: (-sin, cos).
pub fn line_normal(rotation:f32)->[f32;2]{[-rotation.sin(),rotation.cos()]}
/// Below/on the line -> first image, above -> second image.
/// Position is relative (0..1) to the domain size.
pub fn execute(first:&Image,second:&Image,s:&SplitSettings)->Image{
 let (w,h)=(first.width,first.height);
 let mut out=Image::new(w,h,[0.0,0.0,0.0,0.0]);
 let normal=line_normal(s.rotation);
 let line_point=[w as f32*s.position[0].clamp(0.0,1.0),
                 h as f32*s.position[1].clamp(0.0,1.0)];
 for y in 0..h{for x in 0..w{
  let direction=[line_point[0]-x as f32,line_point[1]-y as f32];
  let projection=normal[0]*direction[0]+normal[1]*direction[1];
  let is_below=projection<=0.0;
  out.set(x,y,if is_below{first.get(x as i32,y as i32)}
              else{second.get(x as i32,y as i32)});}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn split(){
  let first=Image::new(2,2,[1.0,0.0,0.0,1.0]);
  let second=Image::new(2,2,[0.0,0.0,1.0,1.0]);
  // Horizontal line (rotation 0 -> normal (0,1)) through middle.
  let s=SplitSettings{position:[0.5,0.5],rotation:0.0};
  let out=execute(&first,&second,&s);
  assert_eq!(out.get(0,0),[0.0,0.0,1.0,1.0]);
  assert_eq!(out.get(0,1),[1.0,0.0,0.0,1.0]);
  assert_eq!(line_normal(0.0),[0.0,1.0]);}}
