//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_luminance_key.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_luminance_key.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 120;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeLumaMatte";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Luminance Key";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create a matte based on luminance (brightness) difference";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Matte",identifier:"Matte",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Minimum",identifier:"Minimum",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Maximum",identifier:"Maximum",kind:SocketKind::Float,direction:Direction::Input},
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

/// Matte from luminance: alpha ramp between minimum and maximum,
/// capped by the pixel's own alpha. Image output is premultiplied
/// by the matte.
pub fn luminance_matte(color:Color,minimum:f32,maximum:f32)->f32{
 let lum=luminance(color);
 let lo=clamp01(minimum);let hi=clamp01(maximum);
 let alpha=if hi<=lo{if lum>=hi{1.0}else{0.0}}
  else{clamp01((lum-lo)/(hi-lo))};
 alpha.min(color[3])}
#[derive(Clone,Debug,PartialEq)]
pub struct LuminanceKeyOutput{pub image:Image,pub matte:Vec<f32>}
pub fn execute(image:&Image,minimum:f32,maximum:f32)->LuminanceKeyOutput{
 let matte:Vec<f32>=image.pixels.iter()
  .map(|c|luminance_matte(*c,minimum,maximum)).collect();
 let mut out=image.clone();
 for (i,p) in out.pixels.iter_mut().enumerate(){let m=matte[i];
  *p=[p[0]*m,p[1]*m,p[2]*m,m];}
 LuminanceKeyOutput{image:out,matte}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn matte(){assert_eq!(luminance_matte([1.0,1.0,1.0,1.0],0.0,1.0),1.0);
  assert_eq!(luminance_matte([0.0,0.0,0.0,1.0],0.0,1.0),0.0);
  assert_eq!(luminance_matte([1.0,1.0,1.0,0.25],0.0,1.0),0.25);
  let img=Image::new(1,1,[1.0,1.0,1.0,1.0]);
  assert_eq!(execute(&img,0.5,1.0).matte,vec![1.0]);}}
