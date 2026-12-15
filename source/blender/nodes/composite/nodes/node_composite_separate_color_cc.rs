//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_separate_color.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_separate_color.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 232;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: YCC/YUV use BT.601 coefficients; exact upstream color-management conversion omitted";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeSeparateColor";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Separate Color";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Split an image into its composite color channels";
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
 SocketDecl{name:"Red",identifier:"Red",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Green",identifier:"Green",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Blue",identifier:"Blue",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["mode"];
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
pub enum ColorMode{Rgb,Hsv,Hsl,Ycc,Yuv}
pub const MODE_ITEMS:&[(ColorMode,&str,&str)]=&[
 (ColorMode::Rgb,"RGB","RGB"),(ColorMode::Hsv,"HSV","HSV"),
 (ColorMode::Hsl,"HSL","HSL"),(ColorMode::Ycc,"YCC","YCC"),
 (ColorMode::Yuv,"YUV","YUV")];
/// Output socket names change with mode (dynamic declaration).
pub fn output_names(mode:ColorMode)->[&'static str;4]{
 match mode{ColorMode::Rgb=>["Red","Green","Blue","Alpha"],
  ColorMode::Hsv=>["Hue","Saturation","Value","Alpha"],
  ColorMode::Hsl=>["Hue","Saturation","Lightness","Alpha"],
  ColorMode::Ycc=>["Y","Cb","Cr","Alpha"],
  ColorMode::Yuv=>["Y","U","V","Alpha"]}}
pub fn rgb_to_hsv(c:Color)->[f32;3]{
 let max=c[0].max(c[1]).max(c[2]);let min=c[0].min(c[1]).min(c[2]);
 let delta=max-min;
 let hue=if delta<=1e-8{0.0}
  else if max==c[0]{((c[1]-c[2])/delta).rem_euclid(6.0)/6.0}
  else if max==c[1]{((c[2]-c[0])/delta+2.0)/6.0}
  else{((c[0]-c[1])/delta+4.0)/6.0};
 let saturation=if max<=1e-8{0.0}else{delta/max};
 [hue,saturation,max]}
pub fn rgb_to_hsl(c:Color)->[f32;3]{
 let max=c[0].max(c[1]).max(c[2]);let min=c[0].min(c[1]).min(c[2]);
 let lightness=(max+min)*0.5;let delta=max-min;
 if delta<=1e-8{return [0.0,0.0,lightness];}
 let hue=rgb_to_hsv(c)[0];
 let saturation=delta/(1.0-(2.0*lightness-1.0).abs()).max(1e-8);
 [hue,saturation.clamp(0.0,1.0),lightness]}
pub fn rgb_to_yuv(c:Color)->[f32;3]{
 let y=0.299*c[0]+0.587*c[1]+0.114*c[2];
 [y,(c[2]-y)*0.492,(c[0]-y)*0.877]}
pub fn rgb_to_ycc(c:Color)->[f32;3]{
 // BT.601 YCbCr, chroma centered at 0.5.
 let y=0.299*c[0]+0.587*c[1]+0.114*c[2];
 [y,(c[2]-y)*0.564+0.5,(c[0]-y)*0.713+0.5]}
pub fn separate_pixel(color:Color,mode:ColorMode)->[f32;4]{
 let parts=match mode{ColorMode::Rgb=>[color[0],color[1],color[2]],
  ColorMode::Hsv=>rgb_to_hsv(color),ColorMode::Hsl=>rgb_to_hsl(color),
  ColorMode::Ycc=>rgb_to_ycc(color),ColorMode::Yuv=>rgb_to_yuv(color)};
 [parts[0],parts[1],parts[2],color[3]]}
#[derive(Clone,Debug,PartialEq)]
pub struct SeparateOutput{pub channels:[Vec<f32>;4]}
pub fn execute(image:&Image,mode:ColorMode)->SeparateOutput{
 let mut channels:[Vec<f32>;4]=[vec![],vec![],vec![],vec![]];
 for p in &image.pixels{let s=separate_pixel(*p,mode);
  for i in 0..4{channels[i].push(s[i]);}}
 SeparateOutput{channels}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SeparateColorNode{pub mode:ColorMode}
impl Default for SeparateColorNode{fn default()->Self{
 Self{mode:ColorMode::Rgb}}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn modes(){
  assert_eq!(separate_pixel([1.0,0.0,0.0,0.5],ColorMode::Rgb),
   [1.0,0.0,0.0,0.5]);
  let hsv=separate_pixel([1.0,0.0,0.0,1.0],ColorMode::Hsv);
  assert_eq!(hsv,[0.0,1.0,1.0,1.0]);
  let hsl=separate_pixel([1.0,0.0,0.0,1.0],ColorMode::Hsl);
  assert_eq!(hsl[2],0.5);
  assert_eq!(output_names(ColorMode::Yuv),["Y","U","V","Alpha"]);
  let img=Image::new(2,1,[0.0,1.0,0.0,1.0]);
  assert_eq!(execute(&img,ColorMode::Rgb).channels[1],vec![1.0,1.0]);}}
