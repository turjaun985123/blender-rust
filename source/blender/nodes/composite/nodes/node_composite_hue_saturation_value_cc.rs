//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_hue_saturation_value.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_hue_saturation_value.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 118;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeHueSat";
/// UI name of the node.
pub const UI_NAME: &str = "Hue/Saturation/Value";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Apply a color transformation in the HSV color model";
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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Hue",identifier:"Hue",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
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

/// Defaults: Hue=0.5 (neutral, 0..1), Saturation=1 (0..2), Value=1
/// (0..2), Factor=1 (0..1).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct HsvParams{pub hue:f32,pub saturation:f32,pub value:f32,pub factor:f32}
impl Default for HsvParams{fn default()->Self{
 Self{hue:0.5,saturation:1.0,value:1.0,factor:1.0}}}
pub fn rgb_to_hsv(c:Color)->[f32;3]{
 let max=c[0].max(c[1]).max(c[2]);let min=c[0].min(c[1]).min(c[2]);
 let d=max-min;
 let h=if d==0.0{0.0}else if max==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)/6.0}
  else if max==c[1]{((c[2]-c[0])/d+2.0)/6.0}
  else{((c[0]-c[1])/d+4.0)/6.0};
 [h,if max==0.0{0.0}else{d/max},max]
}
pub fn hsv_to_rgb(hsv:[f32;3],alpha:f32)->Color{
 let h=hsv[0].rem_euclid(1.0)*6.0;let s=hsv[1].clamp(0.0,1.0);let v=hsv[2].max(0.0);
 let c=v*s;let x=c*(1.0-(h.rem_euclid(2.0)-1.0).abs());let m=v-c;
 let (r,g,b)=match h as i32{0=>(c,x,0.0),1=>(x,c,0.0),2=>(0.0,c,x),
  3=>(0.0,x,c),4=>(x,0.0,c),_=>(c,0.0,x)};
 [r+m,g+m,b+m,alpha]
}
pub fn hsv_pixel(color:Color,params:HsvParams)->Color{
 let hsv=rgb_to_hsv(color);
 let hue=hsv[0]+(params.hue.clamp(0.0,1.0)-0.5);
 let sat=(hsv[1]*params.saturation.clamp(0.0,2.0)).clamp(0.0,1.0);
 let val=hsv[2]*params.value.clamp(0.0,2.0);
 let adjusted=hsv_to_rgb([hue,sat,val],color[3]);
 lerp_color(color,adjusted,clamp01(params.factor))
}
pub fn execute(image:&Image,params:HsvParams)->Image{
 image.map_pixels(|c|hsv_pixel(c,params))}
pub fn gpu_material_pixel(color:Color,params:HsvParams)->Color{
 hsv_pixel(color,params)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn neutral_and_shift(){
  let red=[1.0,0.0,0.0,1.0];
  let out=hsv_pixel(red,HsvParams::default());
  assert!((out[0]-1.0).abs()<1e-5&&out[1].abs()<1e-5);
  // Hue +1/3 turn: red -> green.
  let green=hsv_pixel(red,HsvParams{hue:0.5+1.0/3.0,..Default::default()});
  assert!(green[1]>0.99&&green[0]<0.01);
  let dark=hsv_pixel(red,HsvParams{value:0.5,..Default::default()});
  assert!((dark[0]-0.5).abs()<1e-5);}}
