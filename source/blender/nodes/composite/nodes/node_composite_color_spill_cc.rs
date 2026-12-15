//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_color_spill.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_color_spill.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeColorSpill";
/// UI name of the node.
pub const UI_NAME: &str = "Color Spill";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Remove colors from a blue or green screen, by reducing one RGB channel compared to the ";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "COLOR_SPILL";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Spill Channel",identifier:"Spill Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Limit Method",identifier:"Limit Method",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Limit Channel",identifier:"Limit Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Limit Strength",identifier:"Limit Strength",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Use Spill Strength",identifier:"Use Spill Strength",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Strength",identifier:"Spill Strength",kind:SocketKind::Color,direction:Direction::Input},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&["Spill Strength"];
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

/// Spill channel menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Channel{Red,Green,Blue}
impl Channel{
 pub fn menu_items()->&'static[&'static str]{&["Red","Green","Blue"]}
 pub fn from_menu_index(i:i32)->Self{match i{0=>Self::Red,2=>Self::Blue,_=>Self::Green}}
 pub fn index(self)->usize{match self{Self::Red=>0,Self::Green=>1,Self::Blue=>2}}
}
/// Limit method menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LimitMethod{Average,Max,Single}
impl LimitMethod{
 pub fn menu_items()->&'static[&'static str]{&["Average","Max","Single"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Max,2=>Self::Single,_=>Self::Average}}
}
/// Defaults: Factor 1, Spill Channel Green, Limit Method Average,
/// Limit Channel Red, Limit Strength 1, Use Spill Strength false,
/// Strength white.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub factor:f32,pub spill_channel:Channel,
 pub limit_method:LimitMethod,pub limit_channel:Channel,
 pub limit_strength:f32,pub use_spill_strength:bool,pub strength:Color}
impl Default for Params{fn default()->Self{Self{factor:1.0,
 spill_channel:Channel::Green,limit_method:LimitMethod::Average,
 limit_channel:Channel::Red,limit_strength:1.0,
 use_spill_strength:false,strength:[1.0;4]}}}
pub fn despill_pixel(c:Color,p:&Params)->Color{
 let spill=p.spill_channel.index();
 let others:Vec<usize>=(0..3).filter(|&i|i!=spill).collect();
 let limit=match p.limit_method{
  LimitMethod::Average=>(c[others[0]]+c[others[1]])*0.5,
  LimitMethod::Max=>c[others[0]].max(c[others[1]]),
  LimitMethod::Single=>c[p.limit_channel.index()]};
 let strength=if p.use_spill_strength{p.strength[spill]}else{1.0};
 let excess=(c[spill]-limit*p.limit_strength).max(0.0);
 let mut out=c;
 out[spill]=c[spill]-excess*clamp01(p.factor)*clamp01(strength);
 out}
pub fn execute(image:&Image,params:Params)->Image{
 image.map_pixels(|c|despill_pixel(c,&params))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn green_spill_reduced_to_average(){
  let out=despill_pixel([0.2,1.0,0.2,1.0],&Params::default());
  assert!((out[1]-0.2).abs()<1e-6);}
 #[test]fn no_spill_unchanged(){
  assert_eq!(despill_pixel([0.5,0.4,0.5,1.0],&Params::default()),[0.5,0.4,0.5,1.0]);}
 #[test]fn factor_scales(){
  let p=Params{factor:0.5,..Params::default()};
  assert!((despill_pixel([0.0,1.0,0.0,1.0],&p)[1]-0.5).abs()<1e-6);}
}
