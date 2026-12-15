//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_distance_key.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_distance_key.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 166;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDistanceMatte";
/// UI name of the node.
pub const UI_NAME: &str = "Distance Key";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create matte based on 3D distance between colors";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";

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
 SocketDecl{name:"Matte",identifier:"Matte",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Key Color",identifier:"Key Color",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Color Space",identifier:"Color Space",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Tolerance",identifier:"Tolerance",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Falloff",identifier:"Falloff",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property / storage names exposed in the node layout.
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColorSpace{Rgb,Ycc}
pub const COLOR_SPACE_ITEMS:&[(ColorSpace,&str,&str)]=&[
 (ColorSpace::Rgb,"RGB","RGB"),(ColorSpace::Ycc,"YCC","YCC")];
/// Defaults: Key Color=white, Color Space=RGB, Tolerance=0.1, Falloff=0.1.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DistanceKeyParams{pub key_color:Color,pub color_space:ColorSpace,
 pub tolerance:f32,pub falloff:f32}
impl Default for DistanceKeyParams{fn default()->Self{Self{
 key_color:[1.0;4],color_space:ColorSpace::Rgb,tolerance:0.1,falloff:0.1}}}
pub fn to_ycc(c:Color)->[f32;3]{
 let y=0.299*c[0]+0.587*c[1]+0.114*c[2];
 [y,(c[2]-y)*0.564,(c[0]-y)*0.713]}
pub fn color_distance(a:Color,b:Color,space:ColorSpace)->f32{
 let (pa,pb)=match space{
  ColorSpace::Rgb=>([a[0],a[1],a[2]],[b[0],b[1],b[2]]),
  ColorSpace::Ycc=>(to_ycc(a),to_ycc(b))};
 ((pa[0]-pb[0]).powi(2)+(pa[1]-pb[1]).powi(2)+(pa[2]-pb[2]).powi(2)).sqrt()}
/// Matte 0 at/under tolerance from the key color, ramping to 1 across
/// the falloff band.
pub fn distance_key(color:Color,params:DistanceKeyParams)->f32{
 let d=color_distance(color,params.key_color,params.color_space);
 let tol=params.tolerance.max(0.0);let fall=params.falloff.max(0.0);
 if d<=tol{0.0}else if fall<=0.0{1.0}else{clamp01((d-tol)/fall)}
}
pub struct DistanceKeyOutput{pub image:Image,pub matte:Mask}
pub fn execute(image:&Image,params:DistanceKeyParams)->DistanceKeyOutput{
 let mut matte=Mask::new(image.width,image.height,0.0);
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let c=image.get(x,y);let m=distance_key(c,params);
  matte.data[y as usize*image.width+x as usize]=m;
  let mut oc=c;oc[3]*=m;out.set(x as usize,y as usize,oc);}}
 DistanceKeyOutput{image:out,matte}
}
pub fn gpu_material_pixel(color:Color,params:DistanceKeyParams)->(Color,f32){
 let m=distance_key(color,params);let mut c=color;c[3]*=m;(c,m)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn key_and_far(){
  let p=DistanceKeyParams::default();
  assert_eq!(distance_key([1.0;4],p),0.0);
  assert_eq!(distance_key([0.0,0.0,0.0,1.0],p),1.0);
  assert!(color_distance([1.0,0.0,0.0,1.0],[0.0,0.0,1.0,1.0],ColorSpace::Ycc)>0.0);}}
