//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_levels.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_levels.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 192;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeLevels";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Levels";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Compute average and standard deviation of pixel values";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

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
 SocketDecl{name:"Channel",identifier:"Channel",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Mean",identifier:"Mean",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Standard Deviation",identifier:"Standard Deviation",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Minimum",identifier:"Minimum",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Maximum",identifier:"Maximum",kind:SocketKind::Float,direction:Direction::Output},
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
pub enum Channel{CombinedRgb,Red,Green,Blue,Luminance}
pub const CHANNEL_ITEMS:&[(Channel,&str,&str)]=&[
 (Channel::CombinedRgb,"COMBINED_RGB","Combined"),
 (Channel::Red,"RED","Red"),(Channel::Green,"GREEN","Green"),
 (Channel::Blue,"BLUE","Blue"),(Channel::Luminance,"LUMINANCE","Luminance")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Levels{pub mean:f32,pub standard_deviation:f32,
 pub minimum:f32,pub maximum:f32}
impl Default for Levels{fn default()->Self{Self{mean:0.0,
 standard_deviation:0.0,minimum:0.0,maximum:0.0}}}
fn channel_values(c:Color,channel:Channel)->Vec<f32>{
 match channel{Channel::CombinedRgb=>vec![c[0],c[1],c[2]],
  Channel::Red=>vec![c[0]],Channel::Green=>vec![c[1]],
  Channel::Blue=>vec![c[2]],Channel::Luminance=>vec![luminance(c)]}}
/// Mean / population standard deviation / min / max over the chosen
/// channel (combined pools all three RGB channels).
pub fn execute(image:&Image,channel:Channel)->Levels{
 let mut values:Vec<f32>=Vec::new();
 for p in &image.pixels{values.extend(channel_values(*p,channel));}
 if values.is_empty(){return Levels::default();}
 let n=values.len() as f64;
 let mean=values.iter().map(|v|*v as f64).sum::<f64>()/n;
 let variance=values.iter().map(|v|{let d=*v as f64-mean;d*d}).sum::<f64>()/n;
 Levels{mean:mean as f32,standard_deviation:variance.sqrt() as f32,
  minimum:values.iter().cloned().fold(f32::INFINITY,f32::min),
  maximum:values.iter().cloned().fold(f32::NEG_INFINITY,f32::max)}}
/// Histogram with `bins` buckets over [minimum,maximum] (preview aid).
pub fn histogram(image:&Image,channel:Channel,bins:usize)->Vec<usize>{
 if bins==0{return vec![];}
 let levels=execute(image,channel);
 let range=(levels.maximum-levels.minimum).max(1e-6);
 let mut out=vec![0usize;bins];
 for p in &image.pixels{for v in channel_values(*p,channel){
  let idx=(((v-levels.minimum)/range)*bins as f32) as usize;
  out[idx.min(bins-1)]+=1;}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn stats(){let img=Image{width:2,height:1,
   pixels:vec![[0.0,0.0,0.0,1.0],[1.0,1.0,1.0,1.0]]};
  let l=execute(&img,Channel::Red);
  assert_eq!(l.mean,0.5);assert_eq!(l.minimum,0.0);assert_eq!(l.maximum,1.0);
  assert!((l.standard_deviation-0.5).abs()<1e-6);
  assert_eq!(histogram(&img,Channel::Red,2),vec![1,1]);}}
