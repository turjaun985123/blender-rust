//! Port of upstream Blender file `extern/gmock/src/gmock-cardinalities.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 155 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock-cardinalities.cc";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: CardinalityInterface vtable/DescribeTo ostream plumbing simplified to String";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CardinalityKind { Exactly, AtLeast, AtMost, Between, AnyNumber }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Cardinality { pub kind:CardinalityKind, pub lo:i32, pub hi:i32 }
pub const INFINITE_CARDINALITY: i32 = i32::MAX;
impl Cardinality {
 pub fn exactly(n:i32)->Self{Self{kind:CardinalityKind::Exactly,lo:n,hi:n}}
 pub fn at_least(n:i32)->Self{Self{kind:CardinalityKind::AtLeast,lo:n,hi:INFINITE_CARDINALITY}}
 pub fn at_most(n:i32)->Self{Self{kind:CardinalityKind::AtMost,lo:0,hi:n}}
 pub fn between(lo:i32,hi:i32)->Self{Self{kind:CardinalityKind::Between,lo,hi}}
 pub fn any_number()->Self{Self{kind:CardinalityKind::AnyNumber,lo:0,hi:INFINITE_CARDINALITY}}
 pub fn conservative_lower_bound(&self)->i32{self.lo}
 pub fn conservative_upper_bound(&self)->i32{self.hi}
 pub fn is_satisfied_by_call_count(&self,n:i32)->bool{n>=self.lo && n<=self.hi}
 pub fn is_saturated_by_call_count(&self,n:i32)->bool{n>=self.hi}
 pub fn is_over_saturated_by_call_count(&self,n:i32)->bool{n>self.hi}
 pub fn describe(&self)->String{match self.kind{
  CardinalityKind::Exactly=>if self.lo==1{"expected once".into()}else{format!("expected {} times",self.lo)},
  CardinalityKind::AtLeast=>format!("expected at least {} times",self.lo),
  CardinalityKind::AtMost=>format!("expected at most {} times",self.hi),
  CardinalityKind::Between=>format!("expected between {} and {} times",self.lo,self.hi),
  CardinalityKind::AnyNumber=>"expected any number of times".into()}}
 pub fn describe_call_count(&self,n:i32)->String{format!("{} (actual: {})",self.describe(),n)}
}
pub fn exactly(n:i32)->Cardinality{Cardinality::exactly(n)}
pub fn at_least(n:i32)->Cardinality{Cardinality::at_least(n)}
pub fn at_most(n:i32)->Cardinality{Cardinality::at_most(n)}
pub fn between(lo:i32,hi:i32)->Cardinality{Cardinality::between(lo,hi)}
pub fn any_number()->Cardinality{Cardinality::any_number()}
#[cfg(test)] mod tests{use super::*;#[test]fn card(){assert!(exactly(2).is_satisfied_by_call_count(2));assert!(at_least(1).is_saturated_by_call_count(i32::MAX));assert!(!between(1,2).is_satisfied_by_call_count(3));assert!(any_number().is_satisfied_by_call_count(99));}}
