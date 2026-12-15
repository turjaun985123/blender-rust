//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_box_mask.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_box_mask.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 259;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeBoxMask";
/// UI name of the node.
pub const UI_NAME: &str = "Box Mask";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create rectangular mask suitable for use as a simple matte";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "BOXMASK";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Font,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage or a mode, are represented by their
/// static declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Operation",identifier:"Operation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Position",identifier:"Position",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Output},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&[];
/// RNA property names defined by the node itself.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(identifier:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.identifier==identifier&&s.direction==direction)}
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
  if self.is_empty(){return [0.0;4];}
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
 pub fn map<F:Fn(f32)->f32>(&self,f:F)->Mask{
  Mask{width:self.width,height:self.height,data:self.data.iter().map(|v|f(*v)).collect()}}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}
pub fn premultiply(c:Color)->Color{[c[0]*c[3],c[1]*c[3],c[2]*c[3],c[3]]}
pub fn unpremultiply(c:Color)->Color{
 if c[3]<=0.0{[0.0,0.0,0.0,c[3]]}else{[c[0]/c[3],c[1]/c[3],c[2]/c[3],c[3]]}}
/// RGB -> HSV, hue in [0,1).
pub fn rgb_to_hsv(c:Color)->[f32;3]{
 let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let d=mx-mn;
 let h=if d<=0.0{0.0}else if mx==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)/6.0}
  else if mx==c[1]{((c[2]-c[0])/d+2.0)/6.0}else{((c[0]-c[1])/d+4.0)/6.0};
 let s=if mx<=0.0{0.0}else{d/mx};[h,s,mx]}
pub fn hsv_to_rgb(hsv:[f32;3],alpha:f32)->Color{
 let h=hsv[0].rem_euclid(1.0)*6.0;let s=hsv[1];let v=hsv[2];
 let i=h.floor();let f=h-i;let p=v*(1.0-s);let q=v*(1.0-s*f);let t=v*(1.0-s*(1.0-f));
 let rgb=match i as i32%6{0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]};
 [rgb[0],rgb[1],rgb[2],alpha]}

/// Operation menu: how the box combines with the input mask.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Operation{Add,Subtract,Multiply,Not}
impl Operation{
 pub fn menu_items()->&'static[&'static str]{&["Add","Subtract","Multiply","Not"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Subtract,2=>Self::Multiply,3=>Self::Not,_=>Self::Add}}
 pub fn combine(self,input:f32,box_value:f32)->f32{match self{
  Self::Add=>(input+box_value).clamp(0.0,1.0),
  Self::Subtract=>(input-box_value).clamp(0.0,1.0),
  Self::Multiply=>input*box_value,
  Self::Not=>1.0-box_value}}
}
/// Defaults: Operation Add, Value 1, Position (0.5,0.5) in normalized
/// image space, Size (0.5,0.5), Rotation 0. Output size comes from
/// the input mask, or `fallback_size` when unconnected.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub operation:Operation,pub value:f32,
 pub position:[f32;2],pub size:[f32;2],pub rotation:f32}
impl Default for Params{fn default()->Self{Self{operation:Operation::Add,
 value:1.0,position:[0.5,0.5],size:[0.5,0.5],rotation:0.0}}}
/// Signed distance to the rotated box in normalized coordinates;
/// negative inside.
pub fn box_distance(u:f32,v:f32,params:&Params,aspect:f32)->f32{
 let dx=(u-params.position[0])*aspect;let dy=v-params.position[1];
 let (sin,cos)=params.rotation.sin_cos();
 let lx=dx*cos+dy*sin;let ly=-dx*sin+dy*cos;
 let hx=params.size[0]*0.5*aspect;let hy=params.size[1]*0.5;
 let qx=lx.abs()-hx;let qy=ly.abs()-hy;
 let outside=(qx.max(0.0).powi(2)+qy.max(0.0).powi(2)).sqrt();
 outside+qx.max(qy).min(0.0)}
pub fn execute(input:&Mask,fallback_size:(usize,usize),params:Params)->Mask{
 let (w,h)=if input.width>0{(input.width,input.height)}else{fallback_size};
 let aspect=if h>0{w as f32/h as f32}else{1.0};
 let mut out=Mask::new(w,h,0.0);
 let feather=1.0/h.max(1) as f32;
 for y in 0..h{for x in 0..w{
  let u=(x as f32+0.5)/w as f32;let v=(y as f32+0.5)/h as f32;
  let d=box_distance(u,v,&params,aspect);
  let coverage=clamp01(0.5-d/feather.max(1e-6));
  let base=if input.width>0{input.get(x as i32,y as i32)}else{0.0};
  out.data[y*w+x]=params.operation.combine(base,coverage*params.value);}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn center_inside_corner_outside(){
  let out=execute(&Mask::new(0,0,0.0),(100,100),Params::default());
  assert!(out.get(50,50)>0.99);assert!(out.get(2,2)<0.01);}
 #[test]fn subtract_removes(){
  let input=Mask::new(100,100,1.0);
  let p=Params{operation:Operation::Subtract,..Params::default()};
  let out=execute(&input,(0,0),p);
  assert!(out.get(50,50)<0.01);assert!(out.get(2,2)>0.99);}
 #[test]fn combine_ops(){
  assert_eq!(Operation::Multiply.combine(0.5,0.5),0.25);
  assert_eq!(Operation::Not.combine(0.5,0.25),0.75);}
}
