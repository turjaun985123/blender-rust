//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_invert.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_invert.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeInvert";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Invert Color";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Invert colors, producing a negative";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_COLOR";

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
 SocketDecl{name:"Color",identifier:"Color",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Color",identifier:"Color",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Invert Color",identifier:"Invert Color",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Invert Alpha",identifier:"Invert Alpha",kind:SocketKind::Bool,direction:Direction::Input},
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

/// Per-pixel invert: mix(color, inverted, factor) for channels whose
/// invert flag is set. Factor clamped to its 0..1 socket range.
pub fn invert_pixel(color:Color,factor:f32,invert_color:bool,invert_alpha:bool)->Color{
 let f=clamp01(factor);let mut out=color;
 if invert_color{for i in 0..3{out[i]=lerp(color[i],1.0-color[i],f);}}
 if invert_alpha{out[3]=lerp(color[3],1.0-color[3],f);}
 out}
pub fn execute(image:&Image,factor:f32,invert_color:bool,invert_alpha:bool)->Image{
 image.map_pixels(|c|invert_pixel(c,factor,invert_color,invert_alpha))}
/// GPU material / multi-function path shares the same math.
pub fn gpu_material_pixel(color:Color,factor:f32,invert_color:bool,invert_alpha:bool)->Color{
 invert_pixel(color,factor,invert_color,invert_alpha)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn invert(){assert_eq!(invert_pixel([0.25,0.5,1.0,0.8],1.0,true,false),
   [0.75,0.5,0.0,0.8]);
  assert_eq!(invert_pixel([0.0,0.0,0.0,0.0],0.5,true,true),[0.5,0.5,0.5,0.5]);
  assert_eq!(invert_pixel([0.2,0.2,0.2,0.2],2.0,false,false),[0.2,0.2,0.2,0.2]);}}
