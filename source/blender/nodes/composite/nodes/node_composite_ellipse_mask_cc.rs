//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_ellipse_mask.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_ellipse_mask.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 266;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeEllipseMask";
/// UI name of the node.
pub const UI_NAME: &str = "Ellipse Mask";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create elliptical mask suitable for use as a simple matte or vignette mask";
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
 SocketDecl{name:"Operation",identifier:"Operation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Position",identifier:"Position",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Output},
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
pub enum MaskOperation{Add,Subtract,Multiply,Not}
pub const OPERATION_ITEMS:&[(MaskOperation,&str,&str)]=&[
 (MaskOperation::Add,"ADD","Add"),(MaskOperation::Subtract,"SUBTRACT","Subtract"),
 (MaskOperation::Multiply,"MULTIPLY","Multiply"),(MaskOperation::Not,"NOT","Not")];
/// Defaults: Operation=Add, Mask=0, Value=1, Position=(0.5,0.5),
/// Size=(0.2,0.1), Rotation=0. Position/Size are frame fractions.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EllipseParams{pub operation:MaskOperation,pub value:f32,
 pub position:[f32;2],pub size:[f32;2],pub rotation:f32}
impl Default for EllipseParams{fn default()->Self{Self{
 operation:MaskOperation::Add,value:1.0,position:[0.5,0.5],
 size:[0.2,0.1],rotation:0.0}}}
/// Anti-aliased ellipse coverage at normalized coords (u,v).
pub fn ellipse_mask(u:f32,v:f32,params:&EllipseParams)->f32{
 let (dx,dy)=(u-params.position[0],v-params.position[1]);
 let (sin,cos)=(params.rotation.sin(),params.rotation.cos());
 let rx=dx*cos+dy*sin;let ry=-dx*sin+dy*cos;
 let a=params.size[0].max(1e-6);let b=params.size[1].max(1e-6);
 let q=((rx/a).powi(2)+(ry/b).powi(2)).sqrt();
 // One-pixel-ish soft edge in normalized units.
 clamp01(0.5+(1.0-q)*a.min(b)*50.0)*clamp01(params.value)
}
pub fn combine(base:f32,ellipse:f32,op:MaskOperation)->f32{
 clamp01(match op{
  MaskOperation::Add=>base+ellipse,
  MaskOperation::Subtract=>base-ellipse,
  MaskOperation::Multiply=>base*ellipse,
  MaskOperation::Not=>if ellipse>0.5{0.0}else{1.0}})}
pub fn execute(width:usize,height:usize,base:Option<&Mask>,
 params:EllipseParams)->Mask{
 let mut out=Mask::new(width,height,0.0);
 for y in 0..height{for x in 0..width{
  let u=(x as f32+0.5)/width.max(1) as f32;
  let v=(y as f32+0.5)/height.max(1) as f32;
  let e=ellipse_mask(u,v,&params);
  let b=base.map(|m|m.get_extend(x as i32,y as i32)).unwrap_or(0.0);
  out.data[y*width+x]=combine(b,e,params.operation);}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn center_and_corner(){
  let out=execute(100,100,None,EllipseParams::default());
  assert!(out.get(50,50)>0.99);assert_eq!(out.get(0,0),0.0);
  assert_eq!(combine(0.25,0.5,MaskOperation::Add),0.75);
  assert_eq!(combine(0.25,0.5,MaskOperation::Multiply),0.125);}}
