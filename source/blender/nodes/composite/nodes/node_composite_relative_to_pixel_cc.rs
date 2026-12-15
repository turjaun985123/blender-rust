//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_relative_to_pixel.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_relative_to_pixel.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 448;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node-tree socket visibility update (node_update) represented as data, not live RNA";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeRelativeToPixel";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Relative To Pixel";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Converts values that are relative to the image size to be in terms of pixels";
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
 SocketDecl{name:"Value",identifier:"Vector Value",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Float Value",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Value",identifier:"Float Value",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Value",identifier:"Vector Value",kind:SocketKind::Vector,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["data_type", "reference_dimension"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DataType{Float,Vector}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenceDimension{PerDimension,X,Y,Greater,Smaller,Diagonal}
pub const DATA_TYPE_ITEMS:&[(DataType,&str,&str)]=&[
 (DataType::Float,"FLOAT","Float"),(DataType::Vector,"VECTOR","Vector")];
pub const REFERENCE_ITEMS:&[(ReferenceDimension,&str,&str)]=&[
 (ReferenceDimension::PerDimension,"PER_DIMENSION","Per Dimension"),
 (ReferenceDimension::X,"X","X"),(ReferenceDimension::Y,"Y","Y"),
 (ReferenceDimension::Greater,"GREATER","Greater"),
 (ReferenceDimension::Smaller,"SMALLER","Smaller"),
 (ReferenceDimension::Diagonal,"DIAGONAL","Diagonal")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RelativeToPixelNode{pub data_type:DataType,
 pub reference:ReferenceDimension}
impl Default for RelativeToPixelNode{fn default()->Self{
 // node_init: float type, X reference.
 Self{data_type:DataType::Float,reference:ReferenceDimension::X}}}
impl RelativeToPixelNode{
 /// Which sockets are visible for the current configuration
 /// (node_update): float mode shows float in/out and hides the
 /// per-dimension reference; vector mode shows vector in/out.
 pub fn visible_sockets(&self)->(&'static str,&'static str,bool){
  match self.data_type{
   DataType::Float=>("Value (Float)","Value (Float)",
    self.reference!=ReferenceDimension::PerDimension),
   DataType::Vector=>("Value (Vector)","Value (Vector)",true)}}
 /// Reference size in pixels for an image domain.
 pub fn reference_size(&self,image_size:[f32;2])->[f32;2]{
  match self.reference{
   ReferenceDimension::PerDimension=>image_size,
   ReferenceDimension::X=>[image_size[0],image_size[0]],
   ReferenceDimension::Y=>[image_size[1],image_size[1]],
   ReferenceDimension::Greater=>{
    let m=image_size[0].max(image_size[1]);[m,m]}
   ReferenceDimension::Smaller=>{
    let m=image_size[0].min(image_size[1]);[m,m]}
   ReferenceDimension::Diagonal=>{
    let d=(image_size[0]*image_size[0]+image_size[1]*image_size[1]).sqrt();
    [d,d]}}}
 pub fn execute_float(&self,value:f32,image_size:[f32;2])->f32{
  value*self.reference_size(image_size)[0]}
 pub fn execute_vector(&self,value:[f32;2],image_size:[f32;2])->[f32;2]{
  let r=self.reference_size(image_size);
  [value[0]*r[0],value[1]*r[1]]}}
/// Inverse helper (pixel to relative) for round-trip checks.
pub fn pixel_to_relative(value:f32,reference:f32)->f32{
 if reference==0.0{0.0}else{value/reference}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn convert(){
  let n=RelativeToPixelNode::default();
  assert_eq!(n.execute_float(0.5,[1920.0,1080.0]),960.0);
  let diag=RelativeToPixelNode{data_type:DataType::Vector,
   reference:ReferenceDimension::Diagonal};
  let out=diag.execute_vector([1.0,0.0],[3.0,4.0]);
  assert_eq!(out,[5.0,0.0]);
  let per=RelativeToPixelNode{data_type:DataType::Vector,
   reference:ReferenceDimension::PerDimension};
  assert_eq!(per.execute_vector([0.5,0.5],[100.0,50.0]),[50.0,25.0]);
  assert_eq!(pixel_to_relative(960.0,1920.0),0.5);}}
