//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_declarations.hh`.
//!
//! Typed socket declarations and builders modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_declarations.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 896;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ID socket declarations (object/material/collection/image/texture/font) and closure/bundle signature plumbing modelled as data";

/// Property subtype tags used by numeric declarations.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PropertySubType{None,Percentage,Factor,Angle,Time,Distance,
 Power,Temperature,Unsigned,Pixel,FilePath}
/// Common declaration data shared by every typed socket.
#[derive(Clone,Debug,PartialEq)]
pub struct CommonDecl{pub name:String,pub identifier:String,
 pub is_input:bool,pub hide_value:bool,pub is_multi_input:bool}
impl CommonDecl{
 pub fn new(name:&str,is_input:bool)->Self{Self{name:name.to_string(),
  identifier:name.to_string(),is_input,hide_value:false,is_multi_input:false}}
}
macro_rules! numeric_decl {
 ($name:ident,$builder:ident,$ty:ty,$default:expr,$sock:expr) => {
  #[derive(Clone,Debug,PartialEq)]
  pub struct $name{pub common:CommonDecl,pub default_value:$ty,
   pub min_value:$ty,pub max_value:$ty,pub subtype:PropertySubType}
  impl $name{
   pub const STATIC_SOCKET_TYPE:&'static str=$sock;
   pub fn new(name:&str,is_input:bool)->Self{Self{
    common:CommonDecl::new(name,is_input),default_value:$default,
    min_value:$default,max_value:$default,subtype:PropertySubType::None}}
   pub fn clamped_default(&self)->$ty{
    if self.min_value<=self.max_value&&self.min_value!=self.max_value{
     self.default_value.clamp(self.min_value,self.max_value)}
    else{self.default_value}}
  }
  #[derive(Clone,Debug)]
  pub struct $builder{pub declaration:$name}
  impl $builder{
   pub fn new(name:&str,is_input:bool)->Self{
    Self{declaration:$name::new(name,is_input)}}
   pub fn min(&mut self,v:$ty)->&mut Self{self.declaration.min_value=v;self}
   pub fn max(&mut self,v:$ty)->&mut Self{self.declaration.max_value=v;self}
   pub fn default_value(&mut self,v:$ty)->&mut Self{
    self.declaration.default_value=v;self}
   pub fn subtype(&mut self,v:PropertySubType)->&mut Self{
    self.declaration.subtype=v;self}
   pub fn build(self)->$name{self.declaration}
  }
 }
}
numeric_decl!(FloatDecl,FloatBuilder,f32,0.0,"SOCK_FLOAT");
numeric_decl!(IntDecl,IntBuilder,i32,0,"SOCK_INT");
/// Float declaration also carries UI step/precision.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FloatUiData{pub step:f32,pub precision:i32}
impl Default for FloatUiData{fn default()->Self{Self{step:1.0,precision:3}}}
#[derive(Clone,Debug,PartialEq)]
pub struct VectorDecl{pub common:CommonDecl,pub default_value:[f32;4],
 pub dimensions:i32,pub min_value:f32,pub max_value:f32,
 pub subtype:PropertySubType}
impl VectorDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_VECTOR";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_value:[0.0;4],
  dimensions:3,min_value:f32::MIN,max_value:f32::MAX,
  subtype:PropertySubType::None}}
}
#[derive(Clone,Debug)]
pub struct VectorBuilder{pub declaration:VectorDecl}
impl VectorBuilder{
 pub fn new(name:&str,is_input:bool)->Self{Self{declaration:VectorDecl::new(name,is_input)}}
 pub fn default_value2(&mut self,v:[f32;2])->&mut Self{
  self.declaration.default_value=[v[0],v[1],0.0,0.0];self}
 pub fn default_value3(&mut self,v:[f32;3])->&mut Self{
  self.declaration.default_value=[v[0],v[1],v[2],0.0];self}
 pub fn default_value4(&mut self,v:[f32;4])->&mut Self{
  self.declaration.default_value=v;self}
 pub fn dimensions(&mut self,v:i32)->&mut Self{
  self.declaration.dimensions=v.clamp(2,4);self}
 pub fn min(&mut self,v:f32)->&mut Self{self.declaration.min_value=v;self}
 pub fn max(&mut self,v:f32)->&mut Self{self.declaration.max_value=v;self}
 pub fn subtype(&mut self,v:PropertySubType)->&mut Self{
  self.declaration.subtype=v;self}
 pub fn build(self)->VectorDecl{self.declaration}
}
#[derive(Clone,Debug,PartialEq)]
pub struct IntVectorDecl{pub common:CommonDecl,pub default_value:[i32;3],
 pub dimensions:i32,pub min_value:i32,pub max_value:i32,
 pub subtype:PropertySubType}
impl IntVectorDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_INT_VECTOR";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_value:[0;3],dimensions:3,
  min_value:i32::MIN,max_value:i32::MAX,subtype:PropertySubType::None}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct BoolDecl{pub common:CommonDecl,pub default_value:bool}
impl BoolDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_BOOLEAN";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_value:false}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct ColorDecl{pub common:CommonDecl,pub default_value:[f32;4]}
impl ColorDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_RGBA";
 /// Default color is (0.8, 0.8, 0.8, 1) in the original.
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_value:[0.8,0.8,0.8,1.0]}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct RotationDecl{pub common:CommonDecl,pub default_euler_xyz:[f32;3]}
impl RotationDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_ROTATION";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_euler_xyz:[0.0;3]}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct MatrixDecl{pub common:CommonDecl}
impl MatrixDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_MATRIX";
 pub fn new(name:&str,is_input:bool)->Self{Self{common:CommonDecl::new(name,is_input)}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct StringDecl{pub common:CommonDecl,pub default_value:String,
 pub subtype:PropertySubType}
impl StringDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_STRING";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),default_value:String::new(),
  subtype:PropertySubType::None}}
}
/// One menu item: value, identifier, name, description.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MenuItem{pub value:i32,pub identifier:String,pub name:String,
 pub description:String}
#[derive(Clone,Debug,PartialEq)]
pub struct MenuDecl{pub common:CommonDecl,pub items:Vec<MenuItem>,
 pub default_value:i32}
impl MenuDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_MENU";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),items:Vec::new(),default_value:0}}
 pub fn item_by_value(&self,value:i32)->Option<&MenuItem>{
  self.items.iter().find(|i|i.value==value)}
 pub fn default_item(&self)->Option<&MenuItem>{self.item_by_value(self.default_value)}
}
#[derive(Clone,Debug)]
pub struct MenuBuilder{pub declaration:MenuDecl}
impl MenuBuilder{
 pub fn new(name:&str,is_input:bool)->Self{Self{declaration:MenuDecl::new(name,is_input)}}
 pub fn add_item(&mut self,value:i32,identifier:&str,name:&str,description:&str)->&mut Self{
  self.declaration.items.push(MenuItem{value,identifier:identifier.to_string(),
   name:name.to_string(),description:description.to_string()});self}
 pub fn default_value(&mut self,v:i32)->&mut Self{self.declaration.default_value=v;self}
 pub fn build(self)->MenuDecl{self.declaration}
}
/// Bundle/closure declarations carry a signature of named sockets.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SignatureItem{pub name:String,pub socket_type:String}
#[derive(Clone,Debug,PartialEq)]
pub struct BundleDecl{pub common:CommonDecl,pub signature:Vec<SignatureItem>}
impl BundleDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_BUNDLE";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),signature:Vec::new()}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct ClosureDecl{pub common:CommonDecl,
 pub input_signature:Vec<SignatureItem>,pub output_signature:Vec<SignatureItem>}
impl ClosureDecl{
 pub const STATIC_SOCKET_TYPE:&str="SOCK_CLOSURE";
 pub fn new(name:&str,is_input:bool)->Self{Self{
  common:CommonDecl::new(name,is_input),
  input_signature:Vec::new(),output_signature:Vec::new()}}
}
/// ID-backed socket declarations.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum IdSocketKind{Object,Material,Collection,Image,Texture,Font}
impl IdSocketKind{
 pub fn static_socket_type(self)->&'static str{match self{
  Self::Object=>"SOCK_OBJECT",Self::Material=>"SOCK_MATERIAL",
  Self::Collection=>"SOCK_COLLECTION",Self::Image=>"SOCK_IMAGE",
  Self::Texture=>"SOCK_TEXTURE",Self::Font=>"SOCK_FONT"}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct IdSocketDecl{pub common:CommonDecl,pub kind:IdSocketKind}
impl IdSocketDecl{
 pub fn new(name:&str,is_input:bool,kind:IdSocketKind)->Self{Self{
  common:CommonDecl::new(name,is_input),kind}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn float_builder_clamps(){
  let mut b=FloatBuilder::new("Factor",true);
  b.min(0.0).max(1.0).default_value(2.0).subtype(PropertySubType::Factor);
  let decl=b.build();
  assert_eq!(decl.clamped_default(),1.0);
  assert_eq!(FloatDecl::STATIC_SOCKET_TYPE,"SOCK_FLOAT");}
 #[test]fn color_default_grey(){
  assert_eq!(ColorDecl::new("Color",true).default_value,[0.8,0.8,0.8,1.0]);}
 #[test]fn menu_items(){
  let mut b=MenuBuilder::new("Type",true);
  b.add_item(0,"OVER","Over","").add_item(1,"UNDER","Under","").default_value(1);
  let decl=b.build();
  assert_eq!(decl.default_item().unwrap().identifier,"UNDER");}
 #[test]fn vector_dimensions_clamped(){
  let mut b=VectorBuilder::new("Size",true);b.dimensions(9);
  assert_eq!(b.build().dimensions,4);}
}
