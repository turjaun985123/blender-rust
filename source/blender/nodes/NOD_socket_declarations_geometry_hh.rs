//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_declarations_geometry.hh`.
//!
//! Geometry socket declaration modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_declarations_geometry.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Geometry component types a geometry socket can support.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum GeometryComponentType{Mesh,PointCloud,Curve,Instances,Volume,
 GreasePencil,Edit}
impl GeometryComponentType{
 pub fn name(self)->&'static str{match self{
  Self::Mesh=>"Mesh",Self::PointCloud=>"Point Cloud",Self::Curve=>"Curve",
  Self::Instances=>"Instances",Self::Volume=>"Volume",
  Self::GreasePencil=>"Grease Pencil",Self::Edit=>"Edit"}}
}
/// Geometry socket declaration (static socket type SOCK_GEOMETRY).
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct GeometryDeclaration{
 pub supported_types:Vec<GeometryComponentType>,
 pub only_realized_data:bool,pub only_instances:bool,
}
pub const STATIC_SOCKET_TYPE:&str="SOCK_GEOMETRY";
impl GeometryDeclaration{
 pub fn new()->Self{Self::default()}
 /// Empty supported list means all types are supported.
 pub fn supports(&self,ty:GeometryComponentType)->bool{
  self.supported_types.is_empty()||self.supported_types.contains(&ty)}
 pub fn matches_socket_idname(&self,idname:&str)->bool{
  idname=="NodeSocketGeometry"}
 pub fn can_connect(&self,idname:&str)->bool{self.matches_socket_idname(idname)}
 pub fn accepts(&self,has_instances:bool,is_realized:bool)->bool{
  if self.only_instances&&!has_instances{return false;}
  if self.only_realized_data&&!is_realized{return false;}
  true}
}
/// Fluent builder for the geometry declaration.
#[derive(Clone,Debug,Default)]
pub struct GeometryBuilder{pub declaration:GeometryDeclaration}
impl GeometryBuilder{
 pub fn new()->Self{Self::default()}
 pub fn supported_type(&mut self,ty:GeometryComponentType)->&mut Self{
  if !self.declaration.supported_types.contains(&ty){
   self.declaration.supported_types.push(ty);}self}
 pub fn supported_types(&mut self,types:&[GeometryComponentType])->&mut Self{
  for ty in types{self.supported_type(*ty);}self}
 pub fn only_realized_data(&mut self,value:bool)->&mut Self{
  self.declaration.only_realized_data=value;self}
 pub fn only_instances(&mut self,value:bool)->&mut Self{
  self.declaration.only_instances=value;self}
 pub fn build(self)->GeometryDeclaration{self.declaration}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn builder_and_support(){
  let mut b=GeometryBuilder::new();
  b.supported_type(GeometryComponentType::Mesh)
   .supported_type(GeometryComponentType::Mesh)
   .only_realized_data(true);
  let decl=b.build();
  assert_eq!(decl.supported_types.len(),1);
  assert!(decl.supports(GeometryComponentType::Mesh));
  assert!(!decl.supports(GeometryComponentType::Volume));
  assert!(decl.accepts(false,true));assert!(!decl.accepts(false,false));}
 #[test]fn default_supports_all(){
  let decl=GeometryDeclaration::new();
  assert!(decl.supports(GeometryComponentType::Volume));
  assert!(decl.can_connect("NodeSocketGeometry"));
  assert!(!decl.can_connect("NodeSocketFloat"));}
}
