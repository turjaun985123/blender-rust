//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_base.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_base.hh";
pub const ORIGINAL_LINES: u32 = 308;
pub const STATUS: &str = "written";

// Generic scalar math over f32/f64 (upstream templates over arithmetic T).
pub trait MathFloat: Copy + PartialOrd {
  fn zero() -> Self; fn one() -> Self; fn half() -> Self; fn pi() -> Self;
  fn abs(self) -> Self; fn floor(self) -> Self; fn ceil(self) -> Self; fn round(self) -> Self;
  fn sqrt(self) -> Self; fn sin(self) -> Self; fn cos(self) -> Self; fn tan(self) -> Self;
  fn asin(self) -> Self; fn acos(self) -> Self; fn atan(self) -> Self; fn atan2(self, x: Self) -> Self;
  fn exp(self) -> Self; fn ln(self) -> Self; fn pow(self, p: Self) -> Self; fn hypot(self, x: Self) -> Self;
  fn fmod(self, b: Self) -> Self;
  fn add(self,o:Self)->Self; fn sub(self,o:Self)->Self; fn mul(self,o:Self)->Self; fn div(self,o:Self)->Self;
  fn neg(self)->Self;
}
macro_rules! impl_mf { ($t:ty) => { impl MathFloat for $t {
  fn zero()->Self{0.0} fn one()->Self{1.0} fn half()->Self{0.5} fn pi()->Self{std::f64::consts::PI as $t}
  fn abs(self)->Self{self.abs()} fn floor(self)->Self{self.floor()} fn ceil(self)->Self{self.ceil()}
  fn round(self)->Self{self.round()} fn sqrt(self)->Self{self.sqrt()} fn sin(self)->Self{self.sin()}
  fn cos(self)->Self{self.cos()} fn tan(self)->Self{self.tan()} fn asin(self)->Self{self.asin()}
  fn acos(self)->Self{self.acos()} fn atan(self)->Self{self.atan()} fn atan2(self,x:Self)->Self{self.atan2(x)}
  fn exp(self)->Self{self.exp()} fn ln(self)->Self{self.ln()} fn pow(self,p:Self)->Self{self.powf(p)}
  fn hypot(self,x:Self)->Self{self.hypot(x)} fn fmod(self,b:Self)->Self{self % b}
  fn add(self,o:Self)->Self{self+o} fn sub(self,o:Self)->Self{self-o}
  fn mul(self,o:Self)->Self{self*o} fn div(self,o:Self)->Self{self/o} fn neg(self)->Self{-self}
} } }
impl_mf!(f32); impl_mf!(f64);
pub fn is_zero<T: MathFloat>(a: T) -> bool { a == T::zero() }
pub fn is_any_zero<T: MathFloat>(a: T) -> bool { is_zero(a) }
pub fn abs<T: MathFloat>(a: T) -> T { a.abs() }
pub fn sign<T: MathFloat>(a: T) -> T {
  if T::zero() < a { T::one() } else if a < T::zero() { T::one().neg() } else { T::zero() } }
pub fn min<T: MathFloat>(a: T, b: T) -> T { if b < a { b } else { a } }
pub fn max<T: MathFloat>(a: T, b: T) -> T { if a < b { b } else { a } }
pub fn max_inplace<T: MathFloat>(a: &mut T, b: T) { *a = max(*a, b); }
pub fn min_inplace<T: MathFloat>(a: &mut T, b: T) { *a = min(*a, b); }
pub fn clamp<T: MathFloat>(a: T, lo: T, hi: T) -> T { min(max(a, lo), hi) }
pub fn step<T: MathFloat>(edge: T, value: T) -> T { if value < edge { T::zero() } else { T::one() } }
pub fn mod_<T: MathFloat>(a: T, b: T) -> T { a.fmod(b) }
pub fn safe_mod<T: MathFloat>(a: T, b: T) -> T { if b != T::zero() { a.fmod(b) } else { T::zero() } }
pub fn floored_mod<T: MathFloat>(a: T, b: T) -> T { a.sub(a.div(b).floor().mul(b)) }
pub fn safe_floored_mod<T: MathFloat>(a: T, b: T) -> T {
  if b != T::zero() { floored_mod(a, b) } else { T::zero() } }
pub fn min_max<T: MathFloat>(value: T, lo: &mut T, hi: &mut T) {
  *lo = min(value, *lo); *hi = max(value, *hi); }
pub fn safe_divide<T: MathFloat>(a: T, b: T) -> T { if b != T::zero() { a.div(b) } else { T::zero() } }
pub fn floor<T: MathFloat>(a: T) -> T { a.floor() }
pub fn round<T: MathFloat>(a: T) -> T { a.round() }
pub fn ceil<T: MathFloat>(a: T) -> T { a.ceil() }
pub fn mod_periodic<T: MathFloat>(a: T, b: T) -> T { assert!(b != T::zero()); floored_mod(a, b) }
pub fn mod_periodic_i(a: i64, b: i64) -> i64 { assert!(b != 0); ((a % b) + b) % b }
pub fn distance<T: MathFloat>(a: T, b: T) -> T { a.sub(b).abs() }
pub fn fract<T: MathFloat>(a: T) -> T { a.sub(a.floor()) }
pub fn sqrt<T: MathFloat>(a: T) -> T { a.sqrt() }
pub fn rcp<T: MathFloat>(a: T) -> T { T::one().div(a) }
pub fn safe_rcp<T: MathFloat>(a: T) -> T { if a != T::zero() { T::one().div(a) } else { T::zero() } }
pub fn cos<T: MathFloat>(a: T) -> T { a.cos() }
pub fn sin<T: MathFloat>(a: T) -> T { a.sin() }
pub fn tan<T: MathFloat>(a: T) -> T { a.tan() }
pub fn acos<T: MathFloat>(a: T) -> T { a.acos() }
pub fn asin<T: MathFloat>(a: T) -> T { a.asin() }
pub fn atan<T: MathFloat>(a: T) -> T { a.atan() }
pub fn atan2<T: MathFloat>(y: T, x: T) -> T { y.atan2(x) }
pub fn hypot<T: MathFloat>(y: T, x: T) -> T { y.hypot(x) }
pub fn pow<T: MathFloat>(x: T, p: T) -> T { x.pow(p) }
pub fn safe_pow<T: MathFloat>(x: T, p: T) -> T {
  if x < T::zero() || (x == T::zero() && p <= T::zero()) { x } else { x.pow(p) } }
pub fn fallback_pow<T: MathFloat>(x: T, p: T, fallback: T) -> T {
  if x < T::zero() || (x == T::zero() && p <= T::zero()) { fallback } else { x.pow(p) } }
pub fn square<T: MathFloat>(a: T) -> T { a.mul(a) }
pub fn cube<T: MathFloat>(a: T) -> T { a.mul(a).mul(a) }
pub fn exp<T: MathFloat>(x: T) -> T { x.exp() }
pub fn log<T: MathFloat>(x: T) -> T { x.ln() }
pub fn safe_acos<T: MathFloat>(a: T) -> T {
  if a <= T::one().neg() { T::pi() } else if a >= T::one() { T::zero() } else { a.acos() } }
pub fn safe_acos_approx(x: f32) -> f32 {
  let f = x.abs(); let m = if f < 1.0 { 1.0 - (1.0 - f) } else { 1.0 };
  let a = (1.0 - m).sqrt() * (1.5707963267 + m * (-0.213300989 + m * (0.077980478 + m * -0.02164095)));
  if x < 0.0 { std::f32::consts::PI - a } else { a } }
pub fn interpolate<T: MathFloat>(a: T, b: T, t: T) -> T {
  a.mul(T::one().sub(t)).add(b.mul(t)) }
pub fn interpolate_i(a: i64, b: i64, t: f64) -> i64 {
  (a as f64 * (1.0 - t) + b as f64 * t).round() as i64 }
pub fn midpoint<T: MathFloat>(a: T, b: T) -> T { a.add(b).mul(T::half()) }
pub fn midpoint_i(a: i64, b: i64) -> i64 {
  let (sign, smaller, larger) = if a > b { (-1i64, b as u64, a as u64) } else { (1, a as u64, b as u64) };
  a + sign * ((larger.wrapping_sub(smaller)) / 2) as i64 }
#[cfg(test)] mod tests { use super::*;
 #[test] fn base() { assert_eq!(clamp(2.0f32,0.0,1.0),1.0); assert_eq!(sign(-3.0f64),-1.0);
   assert_eq!(midpoint_i(0,10),5); assert!((safe_acos_approx(0.0)-std::f32::consts::FRAC_PI_2).abs()<1e-3);
   assert_eq!(mod_periodic_i(-1,4),3); } }
