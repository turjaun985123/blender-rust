//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_inpaint.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_inpaint.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 374;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader path and jump-flood cache omitted; CPU diffusion equivalent provided";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeInpaint";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Inpaint";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Extend borders of an image into transparent or masked regions";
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
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Int,direction:Direction::Input},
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

/// Inpaint: extend border colors into transparent/masked regions.
/// `size` (pixels, default 0 = unbounded) caps propagation distance;
/// scaled by pixel_size like the original.
pub fn effective_size(size:i32,pixel_size:f32)->i32{
 ((size as f32*pixel_size) as i32).max(0)}
fn is_hole(c:Color)->bool{c[3]<=0.0}
/// Iterative diffusion fill: holes repeatedly adopt the average of
/// known 4-neighbours; known pixels are never modified. Runs until
/// filled or `max_distance` rings have propagated (0 = no cap).
pub fn execute(image:&Image,size:i32,pixel_size:f32)->Image{
 let max_distance=effective_size(size,pixel_size);
 let mut out=image.clone();
 if image.is_empty(){return out;}
 let mut known:Vec<bool>=image.pixels.iter().map(|p|!is_hole(*p)).collect();
 if known.iter().all(|k|*k)||known.iter().all(|k|!*k){return out;}
 let mut ring=0i32;
 loop{
  if max_distance>0&&ring>=max_distance{break;}
  ring+=1;
  let prev=out.clone();let prev_known=known.clone();
  let mut filled_any=false;
  for y in 0..image.height as i32{for x in 0..image.width as i32{
   let idx=y as usize*image.width+x as usize;
   if prev_known[idx]{continue;}
   let mut acc=[0.0f32;4];let mut n=0.0f32;
   for (dx,dy) in [(1,0),(-1,0),(0,1),(0,-1)]{
    let (nx,ny)=(x+dx,y+dy);
    if nx<0||ny<0||nx>=image.width as i32||ny>=image.height as i32{continue;}
    let nidx=ny as usize*image.width+nx as usize;
    if prev_known[nidx]{let c=prev.pixels[nidx];
     for i in 0..4{acc[i]+=c[i];}n+=1.0;}}
   if n>0.0{out.pixels[idx]=[acc[0]/n,acc[1]/n,acc[2]/n,1.0];
    known[idx]=true;filled_any=true;}}}
  if !filled_any||known.iter().all(|k|*k){break;}}
 // Remaining holes beyond the cap stay transparent.
 for (i,k) in known.iter().enumerate(){if !k{out.pixels[i]=[0.0,0.0,0.0,0.0];}}
 out}
/// Distance (in rings) each hole is from the nearest known pixel;
/// -1 for known pixels / unreachable. Mirrors the boundary-distance
/// computation used to size the blur window upstream.
pub fn distance_to_boundary(image:&Image)->Vec<i32>{
 let mut dist=vec![-1i32;image.pixels.len()];
 let mut frontier:Vec<(i32,i32)>=Vec::new();
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let idx=y as usize*image.width+x as usize;
  if !is_hole(image.pixels[idx]){dist[idx]=0;frontier.push((x,y));}}}
 let mut d=0;
 while !frontier.is_empty(){d+=1;let mut next=Vec::new();
  for (x,y) in frontier{for (dx,dy) in [(1,0),(-1,0),(0,1),(0,-1)]{
   let (nx,ny)=(x+dx,y+dy);
   if nx<0||ny<0||nx>=image.width as i32||ny>=image.height as i32{continue;}
   let idx=ny as usize*image.width+nx as usize;
   if dist[idx]<0{dist[idx]=d;next.push((nx,ny));}}}
  frontier=next;}
 dist}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn fills_hole(){let mut img=Image::new(3,1,[1.0,0.0,0.0,1.0]);
  img.set(1,0,[0.0,0.0,0.0,0.0]);img.set(2,0,[0.0,0.0,1.0,1.0]);
  let out=execute(&img,0,1.0);
  assert_eq!(out.get(1,0),[0.5,0.0,0.5,1.0]);
  assert_eq!(distance_to_boundary(&img),vec![0,1,0]);}
 #[test]fn size_caps(){let mut img=Image::new(5,1,[0.0,0.0,0.0,0.0]);
  img.set(0,0,[1.0,1.0,1.0,1.0]);
  let out=execute(&img,2,1.0);
  assert_eq!(out.get(2,0)[3],1.0);assert_eq!(out.get(4,0)[3],0.0);}}
