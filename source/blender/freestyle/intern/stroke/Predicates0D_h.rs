//! Rust port of `source/blender/freestyle/intern/stroke/Predicates0D.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Predicates0D.h";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";
#[derive(Clone,Debug,Default)] pub struct Interface0D{pub point2d:[f64;2],pub point3d:[f64;3],pub qi:u32,pub shape_id:u32,pub timestamp:u32}
pub trait UnaryPredicate0D{fn call(&mut self,p:&Interface0D)->bool;}
pub trait BinaryPredicate0D{fn call(&mut self,a:&Interface0D,b:&Interface0D)->bool;}
pub struct TrueUp0d; impl UnaryPredicate0D for TrueUp0d{fn call(&mut self,_:&Interface0D)->bool{true}}
pub struct FalseUp0d; impl UnaryPredicate0D for FalseUp0d{fn call(&mut self,_:&Interface0D)->bool{false}}
pub struct QuantitativeInvisibilityUp0d(pub u32); impl UnaryPredicate0D for QuantitativeInvisibilityUp0d{fn call(&mut self,p:&Interface0D)->bool{p.qi==self.0}}
pub struct WithinImageBoundaryUp0d{pub w:f64,pub h:f64} impl UnaryPredicate0D for WithinImageBoundaryUp0d{fn call(&mut self,p:&Interface0D)->bool{p.point2d[0]>=0.0&&p.point2d[0]<=self.w&&p.point2d[1]>=0.0&&p.point2d[1]<=self.h}}
pub struct SameShapeIdBp0d; impl BinaryPredicate0D for SameShapeIdBp0d{fn call(&mut self,a:&Interface0D,b:&Interface0D)->bool{a.shape_id==b.shape_id}}
impl<F:FnMut(&Interface0D)->bool> UnaryPredicate0D for F{fn call(&mut self,p:&Interface0D)->bool{self(p)}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert!(TrueUp0d.call(&Interface0D::default()));}}
