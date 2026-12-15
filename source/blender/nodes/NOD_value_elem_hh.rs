//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_value_elem.hh`.
//!
//! Value element types modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_value_elem.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 315;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Base primitive element: whether the value is affected.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct PrimitiveValueElem{pub affected:bool}
impl PrimitiveValueElem{
 pub fn all()->Self{Self{affected:true}}
 pub fn none()->Self{Self{affected:false}}
 pub fn is_affected(&self)->bool{self.affected}
 pub fn merge(&mut self,other:PrimitiveValueElem){
  self.affected|=other.affected;}
 pub fn intersect(&mut self,other:PrimitiveValueElem){
  self.affected&=other.affected;}
}
macro_rules! primitive_elem {
 ($name:ident) => {
  #[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
  pub struct $name{pub base:PrimitiveValueElem}
  impl $name{
   pub fn all()->Self{Self{base:PrimitiveValueElem::all()}}
   pub fn none()->Self{Self{base:PrimitiveValueElem::none()}}
   pub fn is_affected(&self)->bool{self.base.is_affected()}
   pub fn merge(&mut self,other:$name){self.base.merge(other.base);}
   pub fn intersect(&mut self,other:$name){self.base.intersect(other.base);}
  }
 }
}
primitive_elem!(BoolElem);
primitive_elem!(FloatElem);
primitive_elem!(IntElem);
/// Vector element: per-component float elements.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct VectorElem{pub x:FloatElem,pub y:FloatElem,pub z:FloatElem}
impl VectorElem{
 pub fn all()->Self{Self{x:FloatElem::all(),y:FloatElem::all(),z:FloatElem::all()}}
 pub fn is_affected(&self)->bool{
  self.x.is_affected()||self.y.is_affected()||self.z.is_affected()}
 pub fn merge(&mut self,other:VectorElem){
  self.x.merge(other.x);self.y.merge(other.y);self.z.merge(other.z);}
 pub fn intersect(&mut self,other:VectorElem){
  self.x.intersect(other.x);self.y.intersect(other.y);self.z.intersect(other.z);}
}
/// Rotation element (Euler components).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct RotationElem{pub euler:VectorElem}
impl RotationElem{
 pub fn all()->Self{Self{euler:VectorElem::all()}}
 pub fn is_affected(&self)->bool{self.euler.is_affected()}
 pub fn merge(&mut self,other:RotationElem){self.euler.merge(other.euler);}
}
/// Matrix element: affected columns.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct MatrixElem{pub columns:[VectorElem;4]}
impl MatrixElem{
 pub fn all()->Self{Self{columns:[VectorElem::all();4]}}
 pub fn is_affected(&self)->bool{
  self.columns.iter().any(|c|c.is_affected())}
 pub fn merge(&mut self,other:MatrixElem){
  for i in 0..4{self.columns[i].merge(other.columns[i]);}}
}
/// Variant over all element types.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum ElemVariant{Bool(BoolElem),Float(FloatElem),Int(IntElem),
 Vector(VectorElem),Rotation(RotationElem),Matrix(MatrixElem)}
impl ElemVariant{
 pub fn is_affected(&self)->bool{match self{
  Self::Bool(e)=>e.is_affected(),Self::Float(e)=>e.is_affected(),
  Self::Int(e)=>e.is_affected(),Self::Vector(e)=>e.is_affected(),
  Self::Rotation(e)=>e.is_affected(),Self::Matrix(e)=>e.is_affected()}}
 /// Merge two variants of the same type; mismatched types keep self.
 pub fn merge(&mut self,other:ElemVariant){
  match (self,other){
   (Self::Bool(a),Self::Bool(b))=>a.merge(b),
   (Self::Float(a),Self::Float(b))=>a.merge(b),
   (Self::Int(a),Self::Int(b))=>a.merge(b),
   (Self::Vector(a),Self::Vector(b))=>a.merge(b),
   (Self::Rotation(a),Self::Rotation(b))=>a.merge(b),
   (Self::Matrix(a),Self::Matrix(b))=>a.merge(b),
   _=>{}}}
}
/// Socket paired with its element.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SocketElem{pub socket_identifier:String,pub elem:ElemVariant}
/// Group input index paired with its element.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct GroupInputElem{pub input_index:i32,pub elem:ElemVariant}
/// Value node paired with its element.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ValueNodeElem{pub node_name:String,pub elem:ElemVariant}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn primitive_merge_intersect(){
  let mut a=FloatElem::none();a.merge(FloatElem::all());
  assert!(a.is_affected());
  a.intersect(FloatElem::none());assert!(!a.is_affected());}
 #[test]fn vector_components(){
  let mut v=VectorElem::default();
  v.x=FloatElem::all();
  assert!(v.is_affected());
  v.merge(VectorElem::all());
  assert!(v.z.is_affected());}
 #[test]fn variant_merge_same_type_only(){
  let mut a=ElemVariant::Float(FloatElem::none());
  a.merge(ElemVariant::Float(FloatElem::all()));
  assert!(a.is_affected());
  let mut b=ElemVariant::Bool(BoolElem::none());
  b.merge(ElemVariant::Float(FloatElem::all()));
  assert!(!b.is_affected());}
 #[test]fn paired_elems(){
  let s=SocketElem{socket_identifier:"Value".into(),
   elem:ElemVariant::Int(IntElem::all())};
  assert!(s.elem.is_affected());}
}
