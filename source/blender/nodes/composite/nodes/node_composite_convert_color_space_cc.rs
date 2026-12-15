//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_convert_color_space.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_convert_color_space.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 224;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OCIO color-space transforms approximated by built-in sRGB/linear/XYZ matrices; arbitrary OCIO spaces not resolved";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeConvertColorSpace";
/// UI name of the node.
pub const UI_NAME: &str = "Convert Colorspace";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Convert between color spaces";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "CONVERT_COLORSPACE";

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

/// Built-in spaces standing in for the OCIO config's space list. The
/// original stores from/to space names in node storage and converts
/// through OCIO.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColorSpace{LinearSrgb,SrgbDisplay,Xyz,Rec709}
impl ColorSpace{
 pub fn names()->&'static[&'static str]{
  &["Linear Rec.709","sRGB","XYZ","Rec.709"]}
 pub fn from_name(name:&str)->Option<Self>{match name{
  "Linear Rec.709"|"Linear"|"linear"=>Some(Self::LinearSrgb),
  "sRGB"=>Some(Self::SrgbDisplay),"XYZ"=>Some(Self::Xyz),
  "Rec.709"=>Some(Self::Rec709),_=>None}}
}
fn srgb_to_linear(v:f32)->f32{
 if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}}
fn linear_to_srgb(v:f32)->f32{
 if v<=0.0031308{v*12.92}else{1.055*v.max(0.0).powf(1.0/2.4)-0.055}}
fn rec709_to_linear(v:f32)->f32{
 if v<0.081{v/4.5}else{((v+0.099)/1.099).powf(1.0/0.45)}}
fn linear_to_rec709(v:f32)->f32{
 if v<0.018{4.5*v}else{1.099*v.max(0.0).powf(0.45)-0.099}}
/// Convert via linear sRGB as the hub space.
pub fn convert_pixel(c:Color,from:ColorSpace,to:ColorSpace)->Color{
 if from==to{return c;}
 let lin:[f32;3]=match from{
  ColorSpace::LinearSrgb=>[c[0],c[1],c[2]],
  ColorSpace::SrgbDisplay=>[srgb_to_linear(c[0]),srgb_to_linear(c[1]),srgb_to_linear(c[2])],
  ColorSpace::Rec709=>[rec709_to_linear(c[0]),rec709_to_linear(c[1]),rec709_to_linear(c[2])],
  ColorSpace::Xyz=>[
   3.2406*c[0]-1.5372*c[1]-0.4986*c[2],
   -0.9689*c[0]+1.8758*c[1]+0.0415*c[2],
   0.0557*c[0]-0.2040*c[1]+1.0570*c[2]]};
 let out:[f32;3]=match to{
  ColorSpace::LinearSrgb=>lin,
  ColorSpace::SrgbDisplay=>[linear_to_srgb(lin[0]),linear_to_srgb(lin[1]),linear_to_srgb(lin[2])],
  ColorSpace::Rec709=>[linear_to_rec709(lin[0]),linear_to_rec709(lin[1]),linear_to_rec709(lin[2])],
  ColorSpace::Xyz=>[
   0.4124*lin[0]+0.3576*lin[1]+0.1805*lin[2],
   0.2126*lin[0]+0.7152*lin[1]+0.0722*lin[2],
   0.0193*lin[0]+0.1192*lin[1]+0.9505*lin[2]]};
 [out[0],out[1],out[2],c[3]]}
pub fn execute(image:&Image,from:ColorSpace,to:ColorSpace)->Image{
 image.map_pixels(|c|convert_pixel(c,from,to))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn same_space_identity(){
  assert_eq!(convert_pixel([0.2,0.4,0.6,1.0],ColorSpace::SrgbDisplay,ColorSpace::SrgbDisplay),
             [0.2,0.4,0.6,1.0]);}
 #[test]fn srgb_round_trip(){
  let c=[0.2,0.5,0.8,1.0];
  let back=convert_pixel(convert_pixel(c,ColorSpace::SrgbDisplay,ColorSpace::LinearSrgb),
                         ColorSpace::LinearSrgb,ColorSpace::SrgbDisplay);
  for i in 0..3{assert!((back[i]-c[i]).abs()<1e-5);}}
 #[test]fn linear_mid_is_brighter_in_srgb(){
  let out=convert_pixel([0.5,0.5,0.5,1.0],ColorSpace::LinearSrgb,ColorSpace::SrgbDisplay);
  assert!(out[0]>0.7);}
 #[test]fn unknown_space_rejected(){assert!(ColorSpace::from_name("ACEScg").is_none());}
}
