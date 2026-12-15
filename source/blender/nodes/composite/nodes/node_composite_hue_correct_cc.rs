//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_hue_correct.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_hue_correct.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 158;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeHueCorrect";
/// UI name of the node.
pub const UI_NAME: &str = "Hue Correct";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Adjust hue, saturation, and value with a curve";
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
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
];
/// RNA property / storage names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["hue_curve","saturation_curve","value_curve"];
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

/// Three correction curves sampled over hue 0..1; value 0.5 is neutral
/// for hue shift, 1.0 neutral for saturation/value scale. Storage holds
/// the curve mappings; defaults are identity.
#[derive(Clone,Debug,PartialEq)]
pub struct HueCorrectCurves{pub hue:Vec<f32>,pub saturation:Vec<f32>,pub value:Vec<f32>}
impl Default for HueCorrectCurves{fn default()->Self{Self{
 hue:vec![0.5;2],saturation:vec![1.0;2],value:vec![1.0;2]}}}
impl HueCorrectCurves{
 pub fn sample(curve:&[f32],t:f32)->f32{
  if curve.is_empty(){return 0.5;}
  if curve.len()==1{return curve[0];}
  let pos=clamp01(t)*(curve.len()-1) as f32;
  let i=(pos.floor() as usize).min(curve.len()-2);
  lerp(curve[i],curve[i+1],pos-i as f32)}
}
pub fn rgb_to_hsv(c:Color)->[f32;3]{
 let max=c[0].max(c[1]).max(c[2]);let min=c[0].min(c[1]).min(c[2]);
 let d=max-min;
 let h=if d==0.0{0.0}else if max==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)/6.0}
  else if max==c[1]{((c[2]-c[0])/d+2.0)/6.0}
  else{((c[0]-c[1])/d+4.0)/6.0};
 let s=if max==0.0{0.0}else{d/max};
 [h,s,max]
}
pub fn hsv_to_rgb(hsv:[f32;3],alpha:f32)->Color{
 let h=hsv[0].rem_euclid(1.0)*6.0;let s=hsv[1].clamp(0.0,1.0);let v=hsv[2].max(0.0);
 let c=v*s;let x=c*(1.0-(h.rem_euclid(2.0)-1.0).abs());let m=v-c;
 let (r,g,b)=match h as i32{0=>(c,x,0.0),1=>(x,c,0.0),2=>(0.0,c,x),
  3=>(0.0,x,c),4=>(x,0.0,c),_=>(c,0.0,x)};
 [r+m,g+m,b+m,alpha]
}
/// Defaults: Factor=1.0. Corrected color mixed by Factor.
pub fn hue_correct_pixel(color:Color,factor:f32,curves:&HueCorrectCurves)->Color{
 let hsv=rgb_to_hsv(color);
 let hue_shift=(HueCorrectCurves::sample(&curves.hue,hsv[0])-0.5)*0.5;
 let sat_scale=HueCorrectCurves::sample(&curves.saturation,hsv[0]);
 let val_scale=HueCorrectCurves::sample(&curves.value,hsv[0]);
 let corrected=hsv_to_rgb([hsv[0]+hue_shift,hsv[1]*sat_scale,hsv[2]*val_scale],color[3]);
 lerp_color(color,corrected,clamp01(factor))
}
pub fn execute(image:&Image,factor:f32,curves:&HueCorrectCurves)->Image{
 image.map_pixels(|c|hue_correct_pixel(c,factor,curves))}
pub fn gpu_material_pixel(color:Color,factor:f32,curves:&HueCorrectCurves)->Color{
 hue_correct_pixel(color,factor,curves)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_and_desaturate(){
  let curves=HueCorrectCurves::default();
  let c=[1.0,0.0,0.0,1.0];
  let out=hue_correct_pixel(c,1.0,&curves);
  assert!((out[0]-1.0).abs()<1e-5&&out[1].abs()<1e-5);
  let gray=HueCorrectCurves{saturation:vec![0.0,0.0],..Default::default()};
  let g=hue_correct_pixel(c,1.0,&gray);
  assert!((g[0]-g[1]).abs()<1e-5&&(g[1]-g[2]).abs()<1e-5);}}
