//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_crop.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_crop.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 279;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeCrop";
/// UI name of the node.
pub const UI_NAME: &str = "Crop";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Crops image to a smaller region, either making the cropped area transparent or resizing the image";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_DISTORT";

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
 SocketDecl{name:"X",identifier:"X",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Y",identifier:"Y",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Width",identifier:"Width",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Height",identifier:"Height",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Alpha Crop",identifier:"Alpha Crop",kind:SocketKind::Bool,direction:Direction::Input},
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

/// Crop rectangle; defaults X=0,Y=0,Width=1920,Height=1080,Alpha Crop=false.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CropParams{pub x:i32,pub y:i32,pub width:i32,pub height:i32,pub alpha_crop:bool}
impl Default for CropParams{fn default()->Self{Self{x:0,y:0,width:1920,height:1080,alpha_crop:false}}}
impl CropParams{
 /// Socket ranges: X,Y >= 0; Width,Height >= 1.
 pub fn sanitized(self)->Self{Self{x:self.x.max(0),y:self.y.max(0),
  width:self.width.max(1),height:self.height.max(1),alpha_crop:self.alpha_crop}}
 pub fn contains(&self,px:i32,py:i32)->bool{
  px>=self.x&&py>=self.y&&px<self.x+self.width&&py<self.y+self.height}
}
/// Non-alpha crop resizes to the region (out-of-bounds reads transparent);
/// alpha crop keeps the canvas and zeroes pixels outside the region.
pub fn execute(image:&Image,params:CropParams)->Image{
 let p=params.sanitized();
 if p.alpha_crop{
  let mut out=image.clone();
  for y in 0..image.height as i32{for x in 0..image.width as i32{
   if !p.contains(x,y){out.set(x as usize,y as usize,[0.0;4]);}}}
  out
 }else{
  let mut out=Image::new(p.width as usize,p.height as usize,[0.0;4]);
  for y in 0..p.height{for x in 0..p.width{
   out.set(x as usize,y as usize,image.get(p.x+x,p.y+y));}}
  out
 }
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn resize_and_alpha(){
  let mut img=Image::new(4,3,[1.0,0.0,0.0,1.0]);img.set(1,1,[0.0,1.0,0.0,1.0]);
  let p=CropParams{x:1,y:1,width:2,height:1,alpha_crop:false};
  let out=execute(&img,p);assert_eq!((out.width,out.height),(2,1));
  assert_eq!(out.get(0,0),[0.0,1.0,0.0,1.0]);
  let a=execute(&img,CropParams{alpha_crop:true,..p});
  assert_eq!((a.width,a.height),(4,3));assert_eq!(a.get(0,0),[0.0;4]);
  assert_eq!(a.get(1,1),[0.0,1.0,0.0,1.0]);}}
