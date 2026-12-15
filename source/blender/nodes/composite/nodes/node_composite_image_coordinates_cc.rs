//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_image_coordinates.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_image_coordinates.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 104;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeImageCoordinates";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Image Coordinates";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Returns the coordinates of the pixels of an image";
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
 SocketDecl{name:"Uniform",identifier:"Uniform",kind:SocketKind::Vector,direction:Direction::Output},
 SocketDecl{name:"Normalized",identifier:"Normalized",kind:SocketKind::Vector,direction:Direction::Output},
 SocketDecl{name:"Pixel",identifier:"Pixel",kind:SocketKind::IntVector,direction:Direction::Output},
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
pub struct Domain{pub width:usize,pub height:usize,pub transformation:[[f32;3];3]}
impl Domain{pub fn new(width:usize,height:usize)->Self{
 Self{width,height,transformation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}}
/// Pixel coordinate of texel (x,y): identity grid.
pub fn pixel_coordinate(x:usize,y:usize)->[i32;2]{[x as i32,y as i32]}
/// Normalized: (texel+0.5)/size, half-pixel offset, in 0..1.
pub fn normalized_coordinate(x:usize,y:usize,d:&Domain)->[f32;2]{
 if d.width==0||d.height==0{return [0.0,0.0];}
 [(x as f32+0.5)/d.width as f32,(y as f32+0.5)/d.height as f32]}
/// Uniform: zero-centered, normalized along the larger dimension so
/// scaling is uniform (aspect preserved); range about -0.5..0.5 on
/// the long axis, smaller on the short axis.
pub fn uniform_coordinate(x:usize,y:usize,d:&Domain)->[f32;2]{
 let larger=d.width.max(d.height) as f32;
 if larger<=0.0{return [0.0,0.0];}
 [((x as f32+0.5)-d.width as f32*0.5)/larger,
  ((y as f32+0.5)-d.height as f32*0.5)/larger]}
#[derive(Clone,Debug,PartialEq)]
pub struct Coordinates{pub uniform:Vec<[f32;2]>,pub normalized:Vec<[f32;2]>,
 pub pixel:Vec<[i32;2]>,pub transformation:[[f32;3];3]}
/// Single-value input yields default (empty) outputs upstream; here an
/// empty domain likewise yields empty coordinate fields.
pub fn execute(domain:Option<&Domain>)->Coordinates{
 let empty=Coordinates{uniform:vec![],normalized:vec![],pixel:vec![],
  transformation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]};
 let Some(d)=domain else{return empty};
 let mut out=Coordinates{uniform:Vec::with_capacity(d.width*d.height),
  normalized:Vec::with_capacity(d.width*d.height),
  pixel:Vec::with_capacity(d.width*d.height),transformation:d.transformation};
 for y in 0..d.height{for x in 0..d.width{
  out.uniform.push(uniform_coordinate(x,y,d));
  out.normalized.push(normalized_coordinate(x,y,d));
  out.pixel.push(pixel_coordinate(x,y));}}
 out}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn coords(){let d=Domain::new(4,2);
  assert_eq!(normalized_coordinate(0,0,&d),[0.125,0.25]);
  assert_eq!(uniform_coordinate(3,1,&d),[0.375,0.125]);
  assert_eq!(execute(Some(&d)).pixel.len(),8);
  assert!(execute(None).uniform.is_empty());}}
