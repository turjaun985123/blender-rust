//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_pixelate.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_pixelate.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 138;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodePixelate";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Pixelate";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Reduce detail in an image by making individual pixels more prominent, for a blocky or mosaic-like appearance";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";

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
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Int,direction:Direction::Input},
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

pub fn effective_size(size:i32,pixel_size:f32)->i32{
 ((size as f32*pixel_size) as i32).max(1)}
/// Replace each size x size block by its average color. Block grid
/// anchored at the origin; edge blocks are clipped to the image.
pub fn execute(image:&Image,size:i32,pixel_size:f32)->Image{
 let block=effective_size(size,pixel_size) as usize;
 let mut out=image.clone();
 if image.is_empty()||block<=1{return out;}
 let mut by=0;
 while by<image.height{
  let mut bx=0;
  while bx<image.width{
   let x_end=(bx+block).min(image.width);
   let y_end=(by+block).min(image.height);
   let mut acc=[0.0f64;4];let mut n=0.0f64;
   for y in by..y_end{for x in bx..x_end{
    let c=image.get(x as i32,y as i32);
    for i in 0..4{acc[i]+=c[i] as f64;}n+=1.0;}}
   let avg=[(acc[0]/n)as f32,(acc[1]/n)as f32,(acc[2]/n)as f32,(acc[3]/n)as f32];
   for y in by..y_end{for x in bx..x_end{out.set(x,y,avg);}}
   bx+=block;}
  by+=block;}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn blocks(){let mut img=Image::new(2,2,[0.0,0.0,0.0,1.0]);
  img.set(1,1,[1.0,1.0,1.0,1.0]);
  let out=execute(&img,2,1.0);
  assert_eq!(out.get(0,0),[0.25,0.25,0.25,1.0]);
  assert_eq!(execute(&img,1,1.0).get(1,1),[1.0,1.0,1.0,1.0]);
  assert_eq!(effective_size(0,1.0),1);}}
