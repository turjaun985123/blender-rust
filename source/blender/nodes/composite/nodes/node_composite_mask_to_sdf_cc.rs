//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_mask_to_sdf.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_mask_to_sdf.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 230;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU jump-flooding path omitted; exact CPU nearest-boundary search provided";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeMaskToSDF";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Mask To SDF";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Computes a signed distance field from the given mask";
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
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"SDF",identifier:"SDF",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Nearest Pixel",identifier:"Nearest Pixel",kind:SocketKind::IntVector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Debug,PartialEq)]
pub struct BoolMask{pub width:usize,pub height:usize,pub values:Vec<bool>}
impl BoolMask{pub fn get(&self,x:i32,y:i32)->bool{
 if x<0||y<0||x>=self.width as i32||y>=self.height as i32{return false;}
 self.values[y as usize*self.width+x as usize]}}
/// Boundary pixels: masked with at least one unmasked 8-neighbour
/// (out-of-bounds counts as unmasked).
pub fn boundary_pixels(mask:&BoolMask)->Vec<[i32;2]>{
 let mut out=Vec::new();
 for y in 0..mask.height as i32{for x in 0..mask.width as i32{
  if !mask.get(x,y){continue;}
  let mut has_unmasked=false;
  for dy in -1..=1{for dx in -1..=1{
   if dx==0&&dy==0{continue;}
   if !mask.get(x+dx,y+dy){has_unmasked=true;}}}
  if has_unmasked{out.push([x,y]);}}}
 out}
#[derive(Clone,Debug,PartialEq)]
pub struct SdfOutput{pub sdf:Vec<f32>,pub nearest_pixel:Vec<[i32;2]>,
 pub width:usize,pub height:usize}
/// Signed distance: negative inside the mask, positive outside,
/// magnitude = Euclidean distance to nearest boundary pixel.
/// Single-value input upstream yields 0 / (0,0); empty mask here
/// yields empty fields, mask with no boundary yields +inf distances
/// with nearest (0,0).
pub fn execute(mask:&BoolMask)->SdfOutput{
 let boundary=boundary_pixels(mask);
 let mut sdf=Vec::with_capacity(mask.width*mask.height);
 let mut nearest=Vec::with_capacity(mask.width*mask.height);
 for y in 0..mask.height as i32{for x in 0..mask.width as i32{
  let mut best=f32::INFINITY;let mut best_pixel=[0,0];
  for b in &boundary{
   let dx=(x-b[0]) as f32;let dy=(y-b[1]) as f32;
   let d=(dx*dx+dy*dy).sqrt();
   if d<best{best=d;best_pixel=*b;}}
  let signed=if mask.get(x,y){-best}else{best};
  sdf.push(signed);nearest.push(best_pixel);}}
 SdfOutput{sdf,nearest_pixel:nearest,width:mask.width,height:mask.height}}
pub fn execute_single_value()->(f32,[i32;2]){(0.0,[0,0])}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn sdf_signs(){
  // 3x3 block centered in 5x5.
  let mut values=vec![false;25];
  for y in 1..4{for x in 1..4{values[y*5+x]=true;}}
  let mask=BoolMask{width:5,height:5,values};
  let out=execute(&mask);
  assert_eq!(out.sdf[2*5+2],-1.0); // center, 1px from boundary ring
  assert_eq!(out.sdf[0],(2.0f32).sqrt()); // corner to (1,1)
  assert_eq!(out.nearest_pixel[0],[1,1]);
  assert_eq!(boundary_pixels(&mask).len(),8);}}
