//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_id_mask.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_id_mask.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeIDMask";
/// UI name of the node.
pub const UI_NAME: &str = "ID Mask";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create a matte from an object or material index pass";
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
 SocketDecl{name:"ID value",identifier:"ID value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Index",identifier:"Index",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Anti-Alias",identifier:"Anti-Alias",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Output},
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

/// Defaults: ID value=1.0, Index=0 (min 0), Anti-Alias=false.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IdMaskParams{pub index:i32,pub anti_alias:bool}
impl Default for IdMaskParams{fn default()->Self{Self{index:0,anti_alias:false}}}
/// Exact index match (ID pass values are integers stored as floats).
pub fn id_matches(value:f32,index:i32)->bool{
 (value-index as f32).abs()<0.5}
pub fn execute(id_pass:&Mask,params:IdMaskParams)->Mask{
 let mut out=Mask::new(id_pass.width,id_pass.height,0.0);
 for y in 0..id_pass.height as i32{for x in 0..id_pass.width as i32{
  let m=if id_matches(id_pass.get(x,y),params.index){1.0}else{0.0};
  out.data[y as usize*id_pass.width+x as usize]=m;}}
 if params.anti_alias{
  // 3x3 binomial smoothing of the hard matte.
  let src=out.clone();
  for y in 0..id_pass.height as i32{for x in 0..id_pass.width as i32{
   let mut acc=0.0;let mut wsum=0.0;
   for dy in -1..=1{for dx in -1..=1{
    let w=if dx==0&&dy==0{4.0}else if dx==0||dy==0{2.0}else{1.0};
    acc+=src.get_extend(x+dx,y+dy)*w;wsum+=w;}}
   out.data[y as usize*id_pass.width+x as usize]=acc/wsum;}}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn mask_and_aa(){
  let mut pass=Mask::new(3,3,0.0);pass.data[4]=2.0;
  let hard=execute(&pass,IdMaskParams{index:2,anti_alias:false});
  assert_eq!(hard.get(1,1),1.0);assert_eq!(hard.get(0,0),0.0);
  let aa=execute(&pass,IdMaskParams{index:2,anti_alias:true});
  assert!(aa.get(1,1)<1.0&&aa.get(1,1)>0.0&&aa.get(0,0)>0.0);}}
