//! Tolerance: epsilon comparisons for floating point, exact otherwise.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/tolerance.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/tolerance.h";
pub const ORIGINAL_LINES: u32 = 242;
pub const STATUS: &str = "written-partial: Tolerance<long double> backed by f64 (no f128); generic, float and double specialisations with base.cc default epsilons ported";
use std::sync::atomic::{AtomicU32,AtomicU64,Ordering};
/// Generic Tolerance<T>: exact comparisons (integral types).
pub trait Tolerance:Copy{
    fn less(a:Self,b:Self)->bool;
    fn different(a:Self,b:Self)->bool;
    fn positive(a:Self)->bool;
    fn negative(a:Self)->bool;
    fn non_zero(a:Self)->bool;
    fn zero()->Self;
}
macro_rules! exact_tolerance{($($t:ty),*)=>{$(impl Tolerance for $t{
    fn less(a:Self,b:Self)->bool{a<b}
    fn different(a:Self,b:Self)->bool{a!=b}
    fn positive(a:Self)->bool{0<a}
    fn negative(a:Self)->bool{a<0}
    fn non_zero(a:Self)->bool{a!=0}
    fn zero()->Self{0}})*}}
exact_tolerance!(i8,i16,i32,i64,isize,u8,u16,u32,u64,usize);
/// Tolerance<float>: epsilon comparisons, default 1e-4 (base.cc).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ToleranceF32{epsilon:f32}
static DEF_F32:AtomicU32=AtomicU32::new(0x38D1_B717); // 1e-4f bits approx, set below
impl ToleranceF32{
    pub fn new()->Self{Self{epsilon:Self::default_epsilon()}}
    pub fn with_epsilon(e:f32)->Self{Self{epsilon:e}}
    pub fn epsilon(&self)->f32{self.epsilon}
    pub fn set_epsilon(&mut self,e:f32){self.epsilon=e;}
    pub fn default_epsilon()->f32{
        let bits=DEF_F32.load(Ordering::Relaxed);
        if bits==0x38D1_B717{1e-4}else{f32::from_bits(bits)}}
    pub fn set_default_epsilon(e:f32){DEF_F32.store(e.to_bits(),Ordering::Relaxed);}
    pub fn less(&self,a:f32,b:f32)->bool{a+self.epsilon<b}
    pub fn different(&self,a:f32,b:f32)->bool{self.less(a,b)||self.less(b,a)}
    pub fn positive(&self,a:f32)->bool{self.epsilon<a}
    pub fn negative(&self,a:f32)->bool{-self.epsilon>a}
    pub fn non_zero(&self,a:f32)->bool{self.positive(a)||self.negative(a)}
    pub fn zero()->f32{0.0}
}
impl Default for ToleranceF32{fn default()->Self{Self::new()}}
/// Tolerance<double>: epsilon comparisons, default 1e-10 (base.cc).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ToleranceF64{epsilon:f64}
static DEF_F64:AtomicU64=AtomicU64::new(0);
impl ToleranceF64{
    pub fn new()->Self{Self{epsilon:Self::default_epsilon()}}
    pub fn with_epsilon(e:f64)->Self{Self{epsilon:e}}
    pub fn epsilon(&self)->f64{self.epsilon}
    pub fn set_epsilon(&mut self,e:f64){self.epsilon=e;}
    pub fn default_epsilon()->f64{
        let bits=DEF_F64.load(Ordering::Relaxed);
        if bits==0{1e-10}else{f64::from_bits(bits)}}
    pub fn set_default_epsilon(e:f64){DEF_F64.store(e.to_bits(),Ordering::Relaxed);}
    pub fn less(&self,a:f64,b:f64)->bool{a+self.epsilon<b}
    pub fn different(&self,a:f64,b:f64)->bool{self.less(a,b)||self.less(b,a)}
    pub fn positive(&self,a:f64)->bool{self.epsilon<a}
    pub fn negative(&self,a:f64)->bool{-self.epsilon>a}
    pub fn non_zero(&self,a:f64)->bool{self.positive(a)||self.negative(a)}
    pub fn zero()->f64{0.0}
}
impl Default for ToleranceF64{fn default()->Self{Self::new()}}
/// Tolerance<long double>: no f128 in Rust; backed by f64 with the
/// original default epsilon 1e-14.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ToleranceLongDouble{epsilon:f64}
static DEF_LD:AtomicU64=AtomicU64::new(0);
impl ToleranceLongDouble{
    pub fn new()->Self{Self{epsilon:Self::default_epsilon()}}
    pub fn with_epsilon(e:f64)->Self{Self{epsilon:e}}
    pub fn epsilon(&self)->f64{self.epsilon}
    pub fn set_epsilon(&mut self,e:f64){self.epsilon=e;}
    pub fn default_epsilon()->f64{
        let bits=DEF_LD.load(Ordering::Relaxed);
        if bits==0{1e-14}else{f64::from_bits(bits)}}
    pub fn set_default_epsilon(e:f64){DEF_LD.store(e.to_bits(),Ordering::Relaxed);}
    pub fn less(&self,a:f64,b:f64)->bool{a+self.epsilon<b}
    pub fn different(&self,a:f64,b:f64)->bool{self.less(a,b)||self.less(b,a)}
    pub fn positive(&self,a:f64)->bool{self.epsilon<a}
    pub fn negative(&self,a:f64)->bool{-self.epsilon>a}
    pub fn non_zero(&self,a:f64)->bool{self.positive(a)||self.negative(a)}
    pub fn zero()->f64{0.0}
}
impl Default for ToleranceLongDouble{fn default()->Self{Self::new()}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn tol(){assert!(<i32 as Tolerance>::less(1,2));
  assert!(<i32 as Tolerance>::non_zero(-3));
  let t=ToleranceF64::new();assert_eq!(t.epsilon(),1e-10);
  assert!(!t.different(1.0,1.0+1e-12));assert!(t.different(1.0,1.1));
  assert!(t.positive(1e-9));assert!(!t.positive(1e-11));
  assert!(t.negative(-1.0));assert_eq!(ToleranceF64::zero(),0.0);
  assert_eq!(ToleranceF32::new().epsilon(),1e-4);
  assert_eq!(ToleranceLongDouble::new().epsilon(),1e-14);}}
