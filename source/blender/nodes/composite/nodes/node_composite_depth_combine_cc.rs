//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_depth_combine.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_depth_combine.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 441;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeZcombine";
/// UI name of the node.
pub const UI_NAME: &str = "Z Combine";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Combine two images using depth maps";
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
 SocketDecl{name:"A",identifier:"A",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Depth A",identifier:"Depth A",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"B",identifier:"B",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Depth B",identifier:"Depth B",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Use Alpha",identifier:"Use Alpha",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Anti-Alias",identifier:"Anti-Alias",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Result",identifier:"Result",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Depth",identifier:"Depth",kind:SocketKind::Float,direction:Direction::Output},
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

/// Defaults: Depth A/B=1.0 (0..10000), Use Alpha=false, Anti-Alias=true.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ZCombineParams{pub use_alpha:bool,pub anti_alias:bool}
impl Default for ZCombineParams{fn default()->Self{Self{use_alpha:false,anti_alias:true}}}
/// Per-pixel combine: nearer depth wins. With Use Alpha, A's alpha is
/// the mixing factor where A is nearer and result alpha is the max.
pub fn combine_pixel(a:Color,depth_a:f32,b:Color,depth_b:f32,use_alpha:bool)->(Color,f32){
 if depth_a<=depth_b{
  if use_alpha{
   let t=clamp01(a[3]);let mut c=lerp_color(b,a,t);c[3]=a[3].max(b[3]);
   (c,depth_a)
  }else{(a,depth_a)}
 }else if use_alpha{
  let mut c=b;c[3]=a[3].max(b[3]);(c,depth_b)
 }else{(b,depth_b)}
}
pub struct ZCombineOutput{pub result:Image,pub depth:Mask}
pub fn execute(a:&Image,depth_a:&Mask,b:&Image,depth_b:&Mask,
 params:ZCombineParams)->ZCombineOutput{
 let (w,h)=(a.width.max(b.width),a.height.max(b.height));
 let mut result=Image::new(w,h,[0.0;4]);let mut depth=Mask::new(w,h,0.0);
 // Anti-aliasing softens the depth comparison near equal depths.
 for y in 0..h as i32{for x in 0..w as i32{
  let da=depth_a.get_extend(x,y);let db=depth_b.get_extend(x,y);
  let (c,d)=if params.anti_alias&&(da-db).abs()<1e-3{
   let t=0.5;let mut c=lerp_color(a.get_extend(x,y),b.get_extend(x,y),t);
   if params.use_alpha{c[3]=a.get_extend(x,y)[3].max(b.get_extend(x,y)[3]);}
   (c,da.min(db))
  }else{combine_pixel(a.get_extend(x,y),da,b.get_extend(x,y),db,params.use_alpha)};
  result.set(x as usize,y as usize,c);
  depth.data[y as usize*w+x as usize]=d;}}
 ZCombineOutput{result,depth}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn nearer_wins(){
  let (c,d)=combine_pixel([1.0,0.0,0.0,1.0],1.0,[0.0,0.0,1.0,1.0],5.0,false);
  assert_eq!(c,[1.0,0.0,0.0,1.0]);assert_eq!(d,1.0);
  let (c2,_)=combine_pixel([1.0,0.0,0.0,0.5],1.0,[0.0,0.0,1.0,0.25],5.0,true);
  assert_eq!(c2,[0.5,0.0,0.5,0.5]);}}
