//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_alpha_over.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_alpha_over.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeAlphaOver";
/// UI name of the node.
pub const UI_NAME: &str = "Alpha Over";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Overlay a foreground image onto a background image";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_COLOR";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "ALPHAOVER";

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
 SocketDecl{name:"Background",identifier:"Background",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Foreground",identifier:"Foreground",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Straight Alpha",identifier:"Straight Alpha",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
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

/// Operation of the Type menu socket.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Operation{Over,DisjointOver,ConjointOver}
impl Operation{
 pub fn menu_items()->&'static[&'static str]{&["Over","Disjoint Over","Conjoint Over"]}
 pub fn from_menu_index(i:i32)->Self{match i{1=>Self::DisjointOver,2=>Self::ConjointOver,_=>Self::Over}}
}
/// Alpha-over of one pixel. Inputs are premultiplied unless
/// `straight_alpha` says the foreground is straight. Factor scales the
/// foreground contribution (clamped to [0,1] as in the socket range).
pub fn alpha_over_pixel(bg:Color,fg_in:Color,factor:f32,op:Operation,straight_alpha:bool)->Color{
 let f=clamp01(factor);
 let fg=if straight_alpha{premultiply(fg_in)}else{fg_in};
 let fg=[fg[0]*f,fg[1]*f,fg[2]*f,fg[3]*f];
 let keep=match op{
  Operation::Over=>1.0-fg[3],
  Operation::DisjointOver=>if bg[3]+fg[3]<=1.0{1.0}else{(1.0-fg[3])/bg[3].max(1e-6)},
  Operation::ConjointOver=>if bg[3]<=0.0{0.0}else{((bg[3]-fg[3])/bg[3]).clamp(0.0,1.0)},
 };
 [fg[0]+bg[0]*keep,fg[1]+bg[1]*keep,fg[2]+bg[2]*keep,fg[3]+bg[3]*keep]
}
/// Defaults: Background/Foreground white, Factor 1, Type Over,
/// Straight Alpha false. Output size follows the background; a smaller
/// foreground reads as transparent outside its bounds.
pub fn execute(bg:&Image,fg:&Image,factor:f32,op:Operation,straight_alpha:bool)->Image{
 let mut out=Image::new(bg.width,bg.height,[0.0;4]);
 for y in 0..bg.height as i32{for x in 0..bg.width as i32{
  out.set(x as usize,y as usize,alpha_over_pixel(bg.get(x,y),fg.get(x,y),factor,op,straight_alpha));}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn opaque_fg_wins(){
  assert_eq!(alpha_over_pixel([1.0,0.0,0.0,1.0],[0.0,1.0,0.0,1.0],1.0,Operation::Over,false),
             [0.0,1.0,0.0,1.0]);}
 #[test]fn factor_zero_is_background(){
  let bg=[0.2,0.3,0.4,1.0];
  assert_eq!(alpha_over_pixel(bg,[1.0;4],0.0,Operation::Over,false),bg);}
 #[test]fn half_alpha_blends(){
  let out=alpha_over_pixel([0.0,0.0,0.0,1.0],[0.5,0.0,0.0,0.5],1.0,Operation::Over,false);
  assert_eq!(out,[0.5,0.0,0.0,1.0]);}
 #[test]fn straight_alpha_premultiplies_first(){
  let out=alpha_over_pixel([0.0,0.0,0.0,1.0],[1.0,0.0,0.0,0.5],1.0,Operation::Over,true);
  assert_eq!(out,[0.5,0.0,0.0,1.0]);}
}
