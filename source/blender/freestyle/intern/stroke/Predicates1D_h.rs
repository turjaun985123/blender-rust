//! Rust port of `source/blender/freestyle/intern/stroke/Predicates1D.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Predicates1D.h";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: nature bit values are local stand-ins; gradient norm approximated by length";
#[derive(Clone,Debug,Default)] pub struct Interface1D{pub qi:u32,pub shape_id:u32,pub timestamp:u32,pub chaining_timestamp:u32,pub nature:u32,pub length:f64,pub bbox:([f64;2],[f64;2])}
pub const NATURE_CONTOUR:u32=1; pub const NATURE_EXTERNAL_CONTOUR:u32=2; pub const NATURE_CREASE:u32=4; pub const NATURE_BORDER:u32=8;
pub trait UnaryPredicate1D{fn call(&mut self,e:&Interface1D)->bool;}
pub trait BinaryPredicate1D{fn call(&mut self,a:&Interface1D,b:&Interface1D)->bool;}
macro_rules! up{($n:ident,$e:expr)=>{pub struct $n; impl UnaryPredicate1D for $n{fn call(&mut self,e:&Interface1D)->bool{let _=e;$e}}}}
up!(TrueUp1d,true); up!(FalseUp1d,false);
up!(ContourUp1d,e.nature&NATURE_CONTOUR!=0); up!(ExternalContourUp1d,e.nature&NATURE_EXTERNAL_CONTOUR!=0);
pub struct QuantitativeInvisibilityUp1d(pub u32); impl UnaryPredicate1D for QuantitativeInvisibilityUp1d{fn call(&mut self,e:&Interface1D)->bool{e.qi==self.0}}
pub struct EqualToTimeStampUp1d(pub u32); impl UnaryPredicate1D for EqualToTimeStampUp1d{fn call(&mut self,e:&Interface1D)->bool{e.timestamp==self.0}}
pub struct EqualToChainingTimeStampUp1d(pub u32); impl UnaryPredicate1D for EqualToChainingTimeStampUp1d{fn call(&mut self,e:&Interface1D)->bool{e.chaining_timestamp==self.0}}
pub struct ShapeUp1d(pub u32); impl UnaryPredicate1D for ShapeUp1d{fn call(&mut self,e:&Interface1D)->bool{e.shape_id==self.0}}
pub struct WithinImageBoundaryUp1d{pub w:f64,pub h:f64} impl UnaryPredicate1D for WithinImageBoundaryUp1d{fn call(&mut self,e:&Interface1D)->bool{e.bbox.0[0]>=0.0&&e.bbox.1[0]<=self.w&&e.bbox.0[1]>=0.0&&e.bbox.1[1]<=self.h}}
pub struct TrueBp1d; impl BinaryPredicate1D for TrueBp1d{fn call(&mut self,_:&Interface1D,_:&Interface1D)->bool{true}}
pub struct FalseBp1d; impl BinaryPredicate1D for FalseBp1d{fn call(&mut self,_:&Interface1D,_:&Interface1D)->bool{false}}
pub struct SameShapeIdBp1d; impl BinaryPredicate1D for SameShapeIdBp1d{fn call(&mut self,a:&Interface1D,b:&Interface1D)->bool{a.shape_id==b.shape_id}}
pub struct ViewMapGradientNormBp1d; impl BinaryPredicate1D for ViewMapGradientNormBp1d{fn call(&mut self,a:&Interface1D,b:&Interface1D)->bool{a.length<b.length}}
impl<F:FnMut(&Interface1D)->bool> UnaryPredicate1D for F{fn call(&mut self,e:&Interface1D)->bool{self(e)}}
#[cfg(test)] mod tests{use super::*;#[test] fn c(){let e=Interface1D{nature:NATURE_CONTOUR,..Default::default()};assert!(ContourUp1d.call(&e));}}
