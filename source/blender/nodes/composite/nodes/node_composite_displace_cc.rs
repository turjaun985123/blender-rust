//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_displace.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_displace.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 365;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDisplace";
/// UI name of the node.
pub const UI_NAME: &str = "Displace";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Displace pixel position using an offset vector";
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
 SocketDecl{name:"Displacement",identifier:"Displacement",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Interpolation",identifier:"Interpolation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension X",identifier:"Extension X",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension Y",identifier:"Extension Y",kind:SocketKind::Menu,direction:Direction::Input},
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Interpolation{Closest,Bilinear,Bicubic}
pub const INTERPOLATION_ITEMS:&[(Interpolation,&str)]=&[
 (Interpolation::Closest,"Closest"),(Interpolation::Bilinear,"Bilinear"),
 (Interpolation::Bicubic,"Bicubic")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Extension{Clip,Extend,Repeat,Mirror}
pub const EXTENSION_ITEMS:&[(Extension,&str)]=&[
 (Extension::Clip,"Clip"),(Extension::Extend,"Extend"),
 (Extension::Repeat,"Repeat"),(Extension::Mirror,"Mirror")];
/// Defaults: Displacement=(0,0) pixels, Interpolation=Bilinear,
/// Extension X/Y=Clip.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DisplaceParams{pub interpolation:Interpolation,
 pub extension_x:Extension,pub extension_y:Extension}
impl Default for DisplaceParams{fn default()->Self{Self{
 interpolation:Interpolation::Bilinear,extension_x:Extension::Clip,
 extension_y:Extension::Clip}}}
fn wrap_coord(v:f32,size:usize,ext:Extension)->Option<f32>{
 let max=size as f32-1.0;
 match ext{
  Extension::Clip=>if v<0.0||v>max{None}else{Some(v)},
  Extension::Extend=>Some(v.clamp(0.0,max)),
  Extension::Repeat=>Some(v.rem_euclid(size as f32)),
  Extension::Mirror=>{
   let period=2.0*max.max(1.0);let m=v.rem_euclid(period);
   Some(if m>max{period-m}else{m})}}
}
pub fn sample(image:&Image,x:f32,y:f32,params:&DisplaceParams)->Color{
 let (Some(sx),Some(sy))=(wrap_coord(x,image.width,params.extension_x),
  wrap_coord(y,image.height,params.extension_y)) else{return [0.0;4];};
 match params.interpolation{
  Interpolation::Closest=>image.get_extend(sx.round() as i32,sy.round() as i32),
  // Bicubic approximated by bilinear sampling.
  Interpolation::Bilinear|Interpolation::Bicubic=>image.sample_bilinear(sx,sy)}
}
/// Displacement field is per-pixel [dx,dy] in pixels; output samples
/// the source at (x-dx, y-dy) so positive displacement moves content.
pub fn execute(image:&Image,displacement:&[[f32;2]],params:DisplaceParams)->Image{
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height{for x in 0..image.width{
  let d=displacement.get(y*image.width+x).copied().unwrap_or([0.0,0.0]);
  out.set(x,y,sample(image,x as f32-d[0],y as f32-d[1],&params));}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn shift_and_clip(){
  let mut img=Image::new(3,1,[0.0,0.0,0.0,1.0]);
  img.set(0,0,[1.0,0.0,0.0,1.0]);
  let disp=vec![[1.0,0.0];3];
  let out=execute(&img,&disp,DisplaceParams::default());
  assert_eq!(out.get(1,0),[1.0,0.0,0.0,1.0]);
  assert_eq!(out.get(0,0),[0.0;4]);}}
