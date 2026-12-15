//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_directional_blur.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_directional_blur.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 308;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDBlur";
/// UI name of the node.
pub const UI_NAME: &str = "Directional Blur";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Blur an image along a direction";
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
 SocketDecl{name:"Samples",identifier:"Samples",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Center",identifier:"Center",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Scale",identifier:"Scale",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Amount",identifier:"Translation Amount",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Direction",identifier:"Translation Direction",kind:SocketKind::Float,direction:Direction::Input},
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

/// Defaults: Samples=1, Center=(0.5,0.5), Rotation=0, Scale=1,
/// Translation Amount=0, Translation Direction=0 (angles in radians).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DirectionalBlurParams{pub samples:i32,pub center:[f32;2],pub rotation:f32,
 pub scale:f32,pub amount:f32,pub direction:f32}
impl Default for DirectionalBlurParams{fn default()->Self{Self{samples:1,
 center:[0.5,0.5],rotation:0.0,scale:1.0,amount:0.0,direction:0.0}}}
/// Sample position for step t in 0..1: rotate/scale about the center
/// (normalized coords) and translate along the direction, in pixels.
pub fn sample_position(x:f32,y:f32,width:usize,height:usize,t:f32,
 params:&DirectionalBlurParams)->(f32,f32){
 let cx=params.center[0]*width as f32;let cy=params.center[1]*height as f32;
 let angle=params.rotation*t;
 let s=lerp(1.0,params.scale.max(0.0),t);
 let (dx,dy)=((x-cx)*s,(y-cy)*s);
 let (sin,cos)=(angle.sin(),angle.cos());
 let rx=cx+dx*cos-dy*sin;let ry=cy+dx*sin+dy*cos;
 let dist=params.amount*t;
 (rx+dist*params.direction.cos(),ry+dist*params.direction.sin())
}
pub fn execute(image:&Image,params:DirectionalBlurParams)->Image{
 let samples=params.samples.max(1);
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height{for x in 0..image.width{
  let mut acc=[0.0;4];
  for i in 0..samples{
   let t=if samples==1{0.0}else{i as f32/(samples-1) as f32};
   let (sx,sy)=sample_position(x as f32,y as f32,image.width,image.height,t,&params);
   let c=image.sample_bilinear(sx,sy);
   for k in 0..4{acc[k]+=c[k];}}
  for k in 0..4{acc[k]/=samples as f32;}
  out.set(x,y,acc);}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_and_shift(){
  let img=Image::new(4,4,[0.25,0.5,0.75,1.0]);
  let out=execute(&img,DirectionalBlurParams::default());
  assert_eq!(out.get(2,2),[0.25,0.5,0.75,1.0]);
  let p=DirectionalBlurParams{samples:2,amount:2.0,direction:0.0,..Default::default()};
  let (sx,_)=sample_position(1.0,1.0,4,4,1.0,&p);assert_eq!(sx,3.0);}}
