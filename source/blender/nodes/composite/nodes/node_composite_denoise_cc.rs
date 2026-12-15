//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_denoise.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_denoise.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 397;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenImageDenoise backend omitted; guided bilateral stand-in with prefilter/quality tables";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDenoise";
/// UI name of the node.
pub const UI_NAME: &str = "Denoise";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Denoise renders from Cycles and other ray tracing renderers";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";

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
 SocketDecl{name:"Albedo",identifier:"Albedo",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Normal",identifier:"Normal",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"HDR",identifier:"HDR",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Prefilter",identifier:"Prefilter",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Quality",identifier:"Quality",kind:SocketKind::Menu,direction:Direction::Input},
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
pub enum Prefilter{None,Fast,Accurate}
pub const PREFILTER_ITEMS:&[(Prefilter,&str,&str)]=&[
 (Prefilter::None,"NONE","None"),(Prefilter::Fast,"FAST","Fast"),
 (Prefilter::Accurate,"ACCURATE","Accurate")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Quality{FollowScene,High,Balanced,Fast}
pub const QUALITY_ITEMS:&[(Quality,&str,&str)]=&[
 (Quality::FollowScene,"FOLLOW_SCENE","Follow Scene"),
 (Quality::High,"HIGH","High"),(Quality::Balanced,"BALANCED","Balanced"),
 (Quality::Fast,"FAST","Fast")];
/// Defaults: HDR=true, Prefilter=Accurate, Quality=Follow Scene.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DenoiseParams{pub hdr:bool,pub prefilter:Prefilter,pub quality:Quality}
impl Default for DenoiseParams{fn default()->Self{
 Self{hdr:true,prefilter:Prefilter::Accurate,quality:Quality::FollowScene}}}
impl Quality{pub fn radius(self)->i32{match self{
 Quality::High|Quality::FollowScene=>2,Quality::Balanced=>1,Quality::Fast=>1}}}
/// Whether the OIDN backend would be available (stand-in: always false,
/// so callers fall back to the guided filter below).
pub fn is_oidn_supported()->bool{false}
fn guide_weight(a:Color,b:Color)->f32{
 let d=(a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2);
 (-d*8.0).exp()}
/// Guided bilateral denoise: albedo (and normal, when supplied) steer
/// the weights so edges survive. Prefilter smooths the guides first.
pub fn execute(image:&Image,albedo:Option<&Image>,normal:Option<&Image>,
 params:DenoiseParams)->Image{
 let r=params.quality.radius();
 let guide=match (albedo,params.prefilter){
  (Some(a),Prefilter::None)=>Some(a.clone()),
  (Some(a),_)=>Some(box_blur(a,1)),
  (None,_)=>None};
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let center=image.get(x,y);
  let g0=guide.as_ref().map(|g|g.get_extend(x,y)).unwrap_or(center);
  let n0=normal.map(|n|n.get_extend(x,y));
  let mut acc=[0.0;4];let mut wsum=0.0;
  for dy in -r..=r{for dx in -r..=r{
   let c=image.get_extend(x+dx,y+dy);
   let g=guide.as_ref().map(|gg|gg.get_extend(x+dx,y+dy)).unwrap_or(c);
   let mut w=guide_weight(g0,g);
   if let (Some(n),Some(nc))=(normal,n0){
    let nv=n.get_extend(x+dx,y+dy);
    let dot=nc[0]*nv[0]+nc[1]*nv[1]+nc[2]*nv[2];
    w*=clamp01(dot).powi(2);}
   for i in 0..4{acc[i]+=c[i]*w;}wsum+=w;}}
  if wsum>0.0{for i in 0..4{acc[i]/=wsum;}}else{acc=center;}
  if !params.hdr{for i in 0..3{acc[i]=clamp01(acc[i]);}}
  out.set(x as usize,y as usize,acc);}}
 out
}
pub fn box_blur(image:&Image,r:i32)->Image{
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let mut acc=[0.0;4];let mut n=0.0;
  for dy in -r..=r{for dx in -r..=r{let c=image.get_extend(x+dx,y+dy);
   for i in 0..4{acc[i]+=c[i];}n+=1.0;}}
  for i in 0..4{acc[i]/=n;}out.set(x as usize,y as usize,acc);}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn flat_stays_flat(){
  let img=Image::new(3,3,[0.5,0.25,0.125,1.0]);
  let out=execute(&img,None,None,DenoiseParams::default());
  assert!((out.get(1,1)[0]-0.5).abs()<1e-6);
  assert_eq!(PREFILTER_ITEMS.len(),3);assert_eq!(QUALITY_ITEMS.len(),4);}}
