//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_image_info.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_image_info.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 128;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeImageInfo";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Image Info";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Returns information about an image";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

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
 SocketDecl{name:"Dimensions",identifier:"Dimensions",kind:SocketKind::IntVector,direction:Direction::Output},
 SocketDecl{name:"Resolution",identifier:"Resolution",kind:SocketKind::IntVector,direction:Direction::Output},
 SocketDecl{name:"Pixel Size",identifier:"Pixel Size",kind:SocketKind::Vector,direction:Direction::Output},
 SocketDecl{name:"Location",identifier:"Location",kind:SocketKind::Vector,direction:Direction::Output},
 SocketDecl{name:"Rotation",identifier:"Rotation",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Scale",identifier:"Scale",kind:SocketKind::Vector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Domain{pub data_size:[i32;2],pub pixel_size:[f32;2],
 /// Row-major 3x3 transformation (location/rotation/scale).
 pub transformation:[[f32;3];3]}
impl Default for Domain{fn default()->Self{Self{data_size:[0,0],
 pixel_size:[1.0,1.0],transformation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ImageInfo{pub dimensions:[i32;2],pub resolution:[i32;2],
 pub pixel_size:[f32;2],pub location:[f32;2],pub rotation:f32,pub scale:[f32;2]}
/// Decompose transformation into location, rotation (radians), scale.
pub fn to_loc_rot_scale(m:[[f32;3];3])->([f32;2],f32,[f32;2]){
 let location=[m[0][2],m[1][2]];
 let scale_x=(m[0][0]*m[0][0]+m[1][0]*m[1][0]).sqrt();
 let scale_y=(m[0][1]*m[0][1]+m[1][1]*m[1][1]).sqrt();
 // Negative determinant (mirror) flips the y scale sign convention.
 let det=m[0][0]*m[1][1]-m[0][1]*m[1][0];
 let scale=[scale_x,if det<0.0{-scale_y}else{scale_y}];
 let rotation=m[1][0].atan2(m[0][0]);
 (location,rotation,scale)}
/// Dimensions after realizing the transformation: bounding box of the
/// transformed corners, rounded up.
pub fn realized_dimensions(d:&Domain)->[i32;2]{
 let (w,h)=(d.data_size[0] as f32,d.data_size[1] as f32);
 let corners=[[0.0,0.0],[w,0.0],[0.0,h],[w,h]];
 let mut min=[f32::INFINITY;2];let mut max=[f32::NEG_INFINITY;2];
 for c in corners{
  let p=[d.transformation[0][0]*c[0]+d.transformation[0][1]*c[1]+d.transformation[0][2],
         d.transformation[1][0]*c[0]+d.transformation[1][1]*c[1]+d.transformation[1][2]];
  for i in 0..2{min[i]=min[i].min(p[i]);max[i]=max[i].max(p[i]);}}
 [(max[0]-min[0]).ceil() as i32,(max[1]-min[1]).ceil() as i32]}
/// Single-value input -> default outputs (all zero / unit pixel size).
pub fn execute(domain:Option<&Domain>)->ImageInfo{
 let Some(d)=domain else{return ImageInfo{dimensions:[0,0],resolution:[0,0],
  pixel_size:[1.0,1.0],location:[0.0,0.0],rotation:0.0,scale:[1.0,1.0]}};
 let (location,rotation,scale)=to_loc_rot_scale(d.transformation);
 ImageInfo{dimensions:realized_dimensions(d),resolution:d.data_size,
  pixel_size:d.pixel_size,location,rotation,scale}}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn info(){let d=Domain{data_size:[100,50],pixel_size:[0.5,1.0],
   transformation:[[2.0,0.0,10.0],[0.0,2.0,20.0],[0.0,0.0,1.0]]};
  let i=execute(Some(&d));
  assert_eq!(i.dimensions,[200,100]);assert_eq!(i.resolution,[100,50]);
  assert_eq!(i.location,[10.0,20.0]);assert_eq!(i.scale,[2.0,2.0]);
  assert_eq!(execute(None).dimensions,[0,0]);}}
