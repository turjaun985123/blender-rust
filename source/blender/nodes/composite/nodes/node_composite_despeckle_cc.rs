//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_despeckle.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_despeckle.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 217;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDespeckle";
/// UI name of the node.
pub const UI_NAME: &str = "Despeckle";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Smooth areas of an image in which noise is noticeable, while leaving complex areas untouched";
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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Color Threshold",identifier:"Color Threshold",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Neighbor Threshold",identifier:"Neighbor Threshold",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property / storage names exposed in the node layout.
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
  if self.is_empty()||x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0;4];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0;4];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
 pub fn sample_bilinear(&self,x:f32,y:f32)->Color{
  let x0=x.floor() as i32;let y0=y.floor() as i32;
  let fx=x-x0 as f32;let fy=y-y0 as f32;let mut out=[0.0;4];
  for (dx,dy,w) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),(0,1,(1.0-fx)*fy),(1,1,fx*fy)]{
   let c=self.get_extend(x0+dx,y0+dy);for i in 0..4{out[i]+=c[i]*w;}}out}
}
#[derive(Clone,Debug,PartialEq)]
pub struct Mask{pub width:usize,pub height:usize,pub data:Vec<f32>}
impl Mask{
 pub fn new(width:usize,height:usize,fill:f32)->Self{Self{width,height,data:vec![fill;width*height]}}
 pub fn get(&self,x:i32,y:i32)->f32{
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{0.0}
  else{self.data[y as usize*self.width+x as usize]}}
 pub fn get_extend(&self,x:i32,y:i32)->f32{
  if self.width==0||self.height==0{return 0.0;}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.data[cy as usize*self.width+cx as usize]}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

/// Defaults: Factor=1.0, Color Threshold=0.5, Neighbor Threshold=0.5.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DespeckleParams{pub factor:f32,pub color_threshold:f32,pub neighbor_threshold:f32}
impl Default for DespeckleParams{fn default()->Self{
 Self{factor:1.0,color_threshold:0.5,neighbor_threshold:0.5}}}
fn color_diff(a:Color,b:Color)->f32{
 ((a[0]-b[0]).abs()+(a[1]-b[1]).abs()+(a[2]-b[2]).abs())/3.0}
/// A pixel is replaced by its 3x3 neighbor average (mixed by Factor)
/// only when it differs from that average beyond the color threshold
/// and the neighbors agree with each other within the neighbor threshold.
pub fn execute(image:&Image,params:DespeckleParams)->Image{
 let mut out=image.clone();
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let center=image.get(x,y);let mut avg=[0.0;4];let mut n=0.0;
  let mut spread=0.0f32;
  for dy in -1..=1{for dx in -1..=1{
   if dx==0&&dy==0{continue;}
   let c=image.get_extend(x+dx,y+dy);
   for i in 0..4{avg[i]+=c[i];}n+=1.0;}}
  for i in 0..4{avg[i]/=n;}
  for dy in -1..=1{for dx in -1..=1{
   if dx==0&&dy==0{continue;}
   spread=spread.max(color_diff(image.get_extend(x+dx,y+dy),avg));}}
  if color_diff(center,avg)>params.color_threshold
   &&spread<=params.neighbor_threshold{
   out.set(x as usize,y as usize,
    lerp_color(center,avg,clamp01(params.factor)));}}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn removes_speckle_keeps_flat(){
  let mut img=Image::new(3,3,[0.0,0.0,0.0,1.0]);
  img.set(1,1,[1.0,1.0,1.0,1.0]);
  let out=execute(&img,DespeckleParams::default());
  assert_eq!(out.get(1,1),[0.0,0.0,0.0,1.0]);
  assert_eq!(out.get(0,0),[0.0,0.0,0.0,1.0]);}}
