//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_tone_map.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_tone_map.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 469;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader path omitted; CPU simple/photoreceptor math provided";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeTonemap";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Tonemap";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Map one set of colors to another in order to approximate the appearance of high dynamic range";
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
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Key",identifier:"Key",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Balance",identifier:"Balance",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Intensity",identifier:"Intensity",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast",identifier:"Contrast",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Light Adaptation",identifier:"Light Adaptation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Chromatic Adaptation",identifier:"Chromatic Adaptation",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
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
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0,0.0,0.0,0.0];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ToneMapType{Photoreceptor,Simple}
pub const TYPE_ITEMS:&[(ToneMapType,&str,&str)]=&[
 (ToneMapType::Photoreceptor,"PHOTORECEPTOR","Photoreceptor"),
 (ToneMapType::Simple,"SIMPLE","Simple")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ToneMapSettings{pub kind:ToneMapType,pub key:f32,
 pub balance:f32,pub gamma:f32,pub intensity:f32,pub contrast:f32,
 pub light_adaptation:f32,pub chromatic_adaptation:f32}
impl Default for ToneMapSettings{fn default()->Self{Self{
 kind:ToneMapType::Photoreceptor,key:0.18,balance:1.0,gamma:1.0,
 intensity:0.0,contrast:0.0,light_adaptation:0.0,
 chromatic_adaptation:0.0}}}
impl ToneMapSettings{pub fn clamped(mut self)->Self{
 self.key=self.key.max(0.0);self.balance=self.balance.max(0.0);
 self.gamma=self.gamma.max(0.0);self.contrast=self.contrast.max(0.0);
 self.light_adaptation=clamp01(self.light_adaptation);
 self.chromatic_adaptation=clamp01(self.chromatic_adaptation);self}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ImageStatistics{pub log_average_luminance:f32,
 pub maximum_luminance:f32,pub minimum_luminance:f32,
 pub average_color:Color}
pub fn statistics(image:&Image)->ImageStatistics{
 if image.pixels.is_empty(){return ImageStatistics{
  log_average_luminance:0.0,maximum_luminance:0.0,
  minimum_luminance:0.0,average_color:[0.0,0.0,0.0,1.0]};}
 let mut log_sum=0.0f64;let mut max_l=0.0f32;let mut min_l=f32::INFINITY;
 let mut acc=[0.0f64;4];
 for p in &image.pixels{
  let l=luminance(*p).max(1e-5);
  log_sum+=(l as f64).ln();max_l=max_l.max(l);min_l=min_l.min(l);
  for i in 0..4{acc[i]+=p[i] as f64;}}
 let n=image.pixels.len() as f64;
 ImageStatistics{log_average_luminance:(log_sum/n).exp() as f32,
  maximum_luminance:max_l,minimum_luminance:min_l,
  average_color:[(acc[0]/n)as f32,(acc[1]/n)as f32,(acc[2]/n)as f32,1.0]}}
/// Simple (Reinhard-style key/balance/gamma):
/// scaled = color * key / log_average; mapped = scaled/(balance+scaled);
/// then gamma correction.
pub fn simple_pixel(color:Color,s:&ToneMapSettings,stats:&ImageStatistics)
 ->Color{
 let avg=stats.log_average_luminance.max(1e-5);
 let scale=s.key/avg;
 let inverse_gamma=if s.gamma>0.0{1.0/s.gamma}else{1.0};
 let mut out=color;
 for i in 0..3{
  let scaled=(color[i]*scale).max(0.0);
  let mapped=scaled/(s.balance.max(1e-5)+scaled);
  out[i]=mapped.max(0.0).powf(inverse_gamma);}
 out}
/// Photoreceptor: adaptation from intensity/contrast and light /
/// chromatic adaptation toward the average color.
pub fn photoreceptor_pixel(color:Color,s:&ToneMapSettings,
 stats:&ImageStatistics)->Color{
 let avg=stats.log_average_luminance.max(1e-5);
 let intensity_scale=(s.intensity).exp();
 let contrast=1.0+s.contrast;
 let mut out=color;
 for i in 0..3{
  let adapted=lerp(color[i],stats.average_color[i],
   s.chromatic_adaptation);
  let normalized=(adapted*intensity_scale/avg).max(0.0);
  let light=lerp(normalized,normalized/avg.max(1e-5),
   s.light_adaptation);
  out[i]=light.powf(contrast)/(1.0+light.powf(contrast));}
 out}
pub fn execute(image:&Image,settings:&ToneMapSettings)->Image{
 let s=settings.clamped();
 let stats=statistics(image);
 image.map_pixels(|c|match s.kind{
  ToneMapType::Simple=>simple_pixel(c,&s,&stats),
  ToneMapType::Photoreceptor=>photoreceptor_pixel(c,&s,&stats)})}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn tonemap_range(){
  let img=Image{width:2,height:1,
   pixels:vec![[0.1,0.1,0.1,1.0],[10.0,10.0,10.0,1.0]]};
  for kind in [ToneMapType::Simple,ToneMapType::Photoreceptor]{
   let s=ToneMapSettings{kind,..Default::default()};
   let out=execute(&img,&s);
   assert!(out.get(1,0)[0]>out.get(0,0)[0]);
   assert!(out.get(1,0)[0]<=1.0);}
  let stats=statistics(&img);
  assert!(stats.maximum_luminance>9.0);}}
