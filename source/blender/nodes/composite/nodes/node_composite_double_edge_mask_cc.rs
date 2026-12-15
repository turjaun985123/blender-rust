// Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_double_edge_mask.cc`.
//
// Node definition (socket/property tables) plus execution logic over
// local stand-in types; no upstream code copied. Self-contained: this
// file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_double_edge_mask.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 315;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeDoubleEdgeMask";
/// UI name of the node.
pub const UI_NAME: &str = "Double Edge Mask";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create a gradient between two masks";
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
 SocketDecl{name:"Outer Mask",identifier:"Outer Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Inner Mask",identifier:"Inner Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Image Edges",identifier:"Image Edges",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Only Inside Outer",identifier:"Only Inside Outer",kind:SocketKind::Bool,direction:Direction::Input},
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

/// Defaults: Outer/Inner Mask=0.8, Image Edges=false, Only Inside Outer=false.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DoubleEdgeParams{pub image_edges:bool,pub only_inside_outer:bool}
impl Default for DoubleEdgeParams{fn default()->Self{
 Self{image_edges:false,only_inside_outer:false}}}
/// Distance (BFS, pixels) from every pixel to the nearest edge pixel of
/// the thresholded mask. Image borders count as edges when requested.
/// With no edge pixels at all (e.g. a full outer mask with image edges
/// off, which upstream treats as open-ended), upstream jump flooding
/// leaves every pixel at the non-flooded sentinel texel (-1, -1), so the
/// distance is the Euclidean distance to that sentinel; this keeps the
/// gradient finite instead of infinity/infinity = NaN.
pub fn edge_distance(mask:&Mask,image_edges:bool)->Vec<f32>{
 let (w,h)=(mask.width,mask.height);
 let inside=|x:i32,y:i32|mask.get(x,y)>=0.5;
 let mut dist=vec![f32::INFINITY;w*h];
 let mut queue=std::collections::VecDeque::new();
 for y in 0..h as i32{for x in 0..w as i32{
  if !inside(x,y){continue;}
  let mut edge=[(1,0),(-1,0),(0,1),(0,-1)].iter().any(|(dx,dy)|{
   let (nx,ny)=(x+dx,y+dy);
   if nx<0||ny<0||nx>=w as i32||ny>=h as i32{image_edges}else{!inside(nx,ny)}});
  if image_edges&&(x==0||y==0||x==w as i32-1||y==h as i32-1){edge=true;}
  if edge{dist[y as usize*w+x as usize]=0.0;queue.push_back((x,y));}}}
 if queue.is_empty(){
  for y in 0..h as i32{for x in 0..w as i32{
   let (dx,dy)=((x+1) as f32,(y+1) as f32);
   dist[y as usize*w+x as usize]=(dx*dx+dy*dy).sqrt();}}
  return dist;}
 while let Some((x,y))=queue.pop_front(){
  let d=dist[y as usize*w+x as usize];
  for (dx,dy) in [(1,0),(-1,0),(0,1),(0,-1)]{
   let (nx,ny)=(x+dx,y+dy);
   if nx>=0&&ny>=0&&nx<w as i32&&ny<h as i32{
    let idx=ny as usize*w+nx as usize;
    if dist[idx]>d+1.0{dist[idx]=d+1.0;queue.push_back((nx,ny));}}}}
 dist
}
/// Gradient between the masks: 0 at the outer edge, 1 at/inside the
/// inner mask, proportional to relative edge distances in between.
pub fn execute(outer:&Mask,inner:&Mask,params:DoubleEdgeParams)->Mask{
 let (w,h)=(outer.width,outer.height);
 let d_outer=edge_distance(outer,params.image_edges);
 let d_inner=edge_distance(inner,params.image_edges);
 let mut out=Mask::new(w,h,0.0);
 for y in 0..h as i32{for x in 0..w as i32{
  let idx=y as usize*w+x as usize;
  let in_outer=outer.get(x,y)>=0.5;let in_inner=inner.get(x,y)>=0.5;
  out.data[idx]=if in_inner&&(!params.only_inside_outer||in_outer){1.0}
   else if !in_outer{0.0}
   else{
    // Upstream gradient: distance_to_outer / (distance_to_outer +
    // distance_to_inner). Both distances are finite (seedless
    // boundaries use the (-1, -1) sentinel, see edge_distance), and
    // b >= 1 here since the nearest inner-boundary pixel is inside
    // the inner mask while this pixel is not.
    let a=d_outer[idx];let b=d_inner[idx];
    if a+b>0.0{clamp01(a/(a+b))}else{0.0}};}}
 out
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn gradient(){
  let outer=Mask::new(7,7,1.0);
  let mut inner=Mask::new(7,7,0.0);inner.data[3*7+3]=1.0;
  let out=execute(&outer,&inner,DoubleEdgeParams::default());
  assert_eq!(out.get(3,3),1.0);
  assert!(out.get(3,1)>0.0&&out.get(3,1)<1.0);}}
