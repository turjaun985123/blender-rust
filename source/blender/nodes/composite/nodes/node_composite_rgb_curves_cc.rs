//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_rgb_curves.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_rgb_curves.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: CurveMapping storage evaluation approximated by piecewise-linear curve points";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeCurveRGB";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "RGB Curves";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform level adjustments on each color channel of an image";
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
 SocketDecl{name:"Black Level",identifier:"Black Level",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"White Level",identifier:"White Level",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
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

/// One curve: sorted (x,y) control points in 0..1.
#[derive(Clone,Debug,PartialEq)]
pub struct Curve{pub points:Vec<[f32;2]>}
impl Default for Curve{fn default()->Self{
 Self{points:vec![[0.0,0.0],[1.0,1.0]]}}}
impl Curve{
 pub fn evaluate(&self,x:f32)->f32{
  if self.points.is_empty(){return x;}
  let x=x.clamp(self.points[0][0],self.points[self.points.len()-1][0]);
  for w in self.points.windows(2){
   if x>=w[0][0]&&x<=w[1][0]{
    let span=(w[1][0]-w[0][0]).max(1e-6);
    let t=(x-w[0][0])/span;
    // Smoothstep interpolation approximates the spline upstream.
    let s=t*t*(3.0-2.0*t);
    return lerp(w[0][1],w[1][1],s);}}
  self.points[self.points.len()-1][1]}}
/// Combined + per-channel curves (CurveMapping with 4 curves).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct RgbCurves{pub combined:Curve,pub red:Curve,
 pub green:Curve,pub blue:Curve}
impl RgbCurves{
 pub fn apply_pixel(&self,color:Color,factor:f32,
  black_level:Color,white_level:Color)->Color{
  let f=clamp01(factor);
  let curves=[&self.red,&self.green,&self.blue];
  let mut out=color;
  for i in 0..3{
   // Level remap between black/white points, then channel curve,
   // then combined curve.
   let range=(white_level[i]-black_level[i]).max(1e-6);
   let leveled=((color[i]-black_level[i])/range).clamp(0.0,1.0);
   let curved=self.combined.evaluate(curves[i].evaluate(leveled));
   out[i]=lerp(color[i],curved,f);}
  out}}
pub fn execute(image:&Image,curves:&RgbCurves,factor:f32,
 black_level:Color,white_level:Color)->Image{
 image.map_pixels(|c|curves.apply_pixel(c,factor,black_level,white_level))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_and_lift(){
  let img=Image::new(1,1,[0.25,0.5,0.75,1.0]);
  let identity=RgbCurves::default();
  let out=execute(&img,&identity,1.0,[0.0,0.0,0.0,1.0],[1.0,1.0,1.0,1.0]);
  assert!((out.get(0,0)[1]-0.5).abs()<1e-6);
  let lifted=RgbCurves{combined:Curve{points:vec![[0.0,0.2],[1.0,1.0]]},
   ..Default::default()};
  let out=execute(&img,&lifted,1.0,[0.0,0.0,0.0,1.0],[1.0,1.0,1.0,1.0]);
  assert!(out.get(0,0)[0]>0.25);
  // Factor 0 passes through.
  assert_eq!(execute(&img,&lifted,0.0,[0.0;4],[1.0;4]).get(0,0),
   [0.25,0.5,0.75,1.0]);}}
