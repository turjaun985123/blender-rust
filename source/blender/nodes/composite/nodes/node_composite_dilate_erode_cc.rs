//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_dilate_erode.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_dilate_erode.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 581;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDilateErode";
/// UI name of the node.
pub const UI_NAME: &str = "Dilate/Erode";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Expand and shrink masks";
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
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Falloff Size",identifier:"Falloff Size",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Falloff",identifier:"Falloff",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Output},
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
pub enum DilateErodeType{Step,Threshold,Distance,Feather}
pub const TYPE_ITEMS:&[(DilateErodeType,&str,&str)]=&[
 (DilateErodeType::Step,"STEP","Steps"),
 (DilateErodeType::Threshold,"THRESHOLD","Threshold"),
 (DilateErodeType::Distance,"DISTANCE","Distance"),
 (DilateErodeType::Feather,"FEATHER","Feather")];
/// Defaults: Size=0 (positive dilates, negative erodes), Type=Steps,
/// Falloff Size=0, Falloff=Smooth. Falloff inputs only used by Feather.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DilateErodeParams{pub size:i32,pub kind:DilateErodeType,pub falloff_size:f32}
impl Default for DilateErodeParams{fn default()->Self{
 Self{size:0,kind:DilateErodeType::Step,falloff_size:0.0}}}
/// Signed distance (pixels) to the mask boundary via multi-source BFS
/// on the thresholded mask; positive inside.
pub fn signed_distance(mask:&Mask)->Vec<f32>{
 let (w,h)=(mask.width,mask.height);
 let inside=|x:i32,y:i32|mask.get(x,y)>=0.5;
 let mut dist=vec![f32::INFINITY;w*h];
 let mut queue=std::collections::VecDeque::new();
 for y in 0..h as i32{for x in 0..w as i32{
  let boundary=[(1,0),(-1,0),(0,1),(0,-1)].iter()
   .any(|(dx,dy)|inside(x+dx,y+dy)!=inside(x,y));
  if boundary{dist[y as usize*w+x as usize]=0.5;queue.push_back((x,y));}}}
 while let Some((x,y))=queue.pop_front(){
  let d=dist[y as usize*w+x as usize];
  for (dx,dy) in [(1,0),(-1,0),(0,1),(0,-1)]{
   let (nx,ny)=(x+dx,y+dy);
   if nx>=0&&ny>=0&&nx<w as i32&&ny<h as i32{
    let idx=ny as usize*w+nx as usize;
    if dist[idx]>d+1.0{dist[idx]=d+1.0;queue.push_back((nx,ny));}}}}
 for y in 0..h as i32{for x in 0..w as i32{
  let idx=y as usize*w+x as usize;
  if !inside(x,y){dist[idx]=-dist[idx];}}}
 dist
}
fn smoothstep(t:f32)->f32{let t=clamp01(t);t*t*(3.0-2.0*t)}
pub fn execute(mask:&Mask,params:DilateErodeParams)->Mask{
 if params.size==0&&params.kind==DilateErodeType::Step{return mask.clone();}
 let sd=signed_distance(mask);
 let mut out=Mask::new(mask.width,mask.height,0.0);
 for i in 0..mask.data.len(){
  let d=sd[i]+params.size as f32;
  out.data[i]=match params.kind{
   DilateErodeType::Step|DilateErodeType::Threshold=>{
    if d>0.0{mask.data[i].max(1.0)}else{0.0}}
   DilateErodeType::Distance=>clamp01(d),
   DilateErodeType::Feather=>{
    let f=params.falloff_size.abs().max(1.0);
    smoothstep(0.5+d/f)}};}
 // Step mode preserves interior values; only the band changes.
 if params.kind==DilateErodeType::Step{
  for i in 0..mask.data.len(){
   if sd[i]>0.0&&params.size>=0{out.data[i]=mask.data[i];}}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn dilate_and_erode(){
  let mut m=Mask::new(5,5,0.0);m.data[2*5+2]=1.0;
  let d=execute(&m,DilateErodeParams{size:1,..Default::default()});
  assert_eq!(d.get(2,1),1.0);assert_eq!(d.get(0,0),0.0);
  let e=execute(&d,DilateErodeParams{size:-1,..Default::default()});
  assert_eq!(e.get(2,1),0.0);}}
