//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_channel_key.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_channel_key.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 456;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeChannelMatte";
/// UI name of the node.
pub const UI_NAME: &str = "Channel Key";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create matte based on differences in color channels";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "CHANNEL_MATTE";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Matte",identifier:"Matte",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Minimum",identifier:"Minimum",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Maximum",identifier:"Maximum",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Color Space",identifier:"Color Space",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"RGB Key Channel",identifier:"RGB Key Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"HSV Key Channel",identifier:"HSV Key Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"YUV Key Channel",identifier:"YUV Key Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"YCbCr Key Channel",identifier:"YCbCr Key Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Limit Method",identifier:"Limit Method",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"RGB Limit Channel",identifier:"RGB Limit Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"HSV Limit Channel",identifier:"HSV Limit Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"YUV Limit Channel",identifier:"YUV Limit Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"YCbCr Limit Channel",identifier:"YCbCr Limit Channel",kind:SocketKind::Menu,direction:Direction::Input},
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

/// Color space menu for key/limit channel selection.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColorSpace{Rgb,Hsv,Yuv,Ycbcr}
impl ColorSpace{
 pub fn menu_items()->&'static[&'static str]{&["RGB","HSV","YUV","YCbCr"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Hsv,2=>Self::Yuv,3=>Self::Ycbcr,_=>Self::Rgb}}
}
/// Limit method menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LimitMethod{Single,Max}
impl LimitMethod{
 pub fn menu_items()->&'static[&'static str]{&["Single","Max"]}
 pub fn from_menu_index(i:i32)->Self{if i==1{Self::Max}else{Self::Single}}
}
/// Convert a pixel to the selected space's three channels.
pub fn to_space(c:Color,space:ColorSpace)->[f32;3]{match space{
 ColorSpace::Rgb=>[c[0],c[1],c[2]],
 ColorSpace::Hsv=>rgb_to_hsv(c),
 ColorSpace::Yuv=>{let y=0.299*c[0]+0.587*c[1]+0.114*c[2];
  [y,0.492*(c[2]-y),0.877*(c[0]-y)]}
 ColorSpace::Ycbcr=>{let y=0.299*c[0]+0.587*c[1]+0.114*c[2];
  [y,0.5+0.564*(c[2]-y),0.5+0.713*(c[0]-y)]}}}
/// Defaults: Minimum 0, Maximum 1, Color Space RGB, key channel Green
/// (index 1), limit channel Red (index 0), Limit Method Single.
/// The matte is how far the key channel rises above the limit
/// channel(s), remapped from [minimum, maximum] to [0,1].
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub minimum:f32,pub maximum:f32,pub space:ColorSpace,
 pub key_channel:usize,pub limit_method:LimitMethod,pub limit_channel:usize}
impl Default for Params{fn default()->Self{Self{minimum:0.0,maximum:1.0,
 space:ColorSpace::Rgb,key_channel:1,limit_method:LimitMethod::Single,limit_channel:0}}}
pub fn matte_pixel(c:Color,p:&Params)->f32{
 let ch=to_space(c,p.space);
 let key=ch[p.key_channel.min(2)];
 let limit=match p.limit_method{
  LimitMethod::Single=>ch[p.limit_channel.min(2)],
  LimitMethod::Max=>(0..3).filter(|&i|i!=p.key_channel.min(2))
   .map(|i|ch[i]).fold(f32::MIN,f32::max)};
 let diff=key-limit;
 let range=(p.maximum-p.minimum).max(1e-6);
 clamp01((diff-p.minimum)/range)}
/// Returns (image with matte written into alpha, matte).
pub fn execute(image:&Image,params:Params)->(Image,Mask){
 let mut out=image.clone();let mut matte=Mask::new(image.width,image.height,0.0);
 for y in 0..image.height{for x in 0..image.width{
  let c=image.get(x as i32,y as i32);let m=matte_pixel(c,&params);
  matte.data[y*image.width+x]=m;
  out.set(x,y,[c[0]*m,c[1]*m,c[2]*m,m]);}}
 (out,matte)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn green_screen_keys_out(){
  assert!(matte_pixel([0.0,1.0,0.0,1.0],&Params::default())>0.99);}
 #[test]fn grey_has_no_key_dominance(){
  assert!(matte_pixel([0.5,0.5,0.5,1.0],&Params::default())<0.01);}
 #[test]fn max_limit_uses_strongest_other(){
  let p=Params{limit_method:LimitMethod::Max,..Params::default()};
  assert!(matte_pixel([0.9,1.0,0.0,1.0],&p)<0.2);}
 #[test]fn spaces_convert(){
  assert_eq!(to_space([1.0,0.0,0.0,1.0],ColorSpace::Rgb),[1.0,0.0,0.0]);
  let hsv=to_space([0.0,1.0,0.0,1.0],ColorSpace::Hsv);
  assert!((hsv[0]-1.0/3.0).abs()<0.01);}
}
