//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_base_safe_inline.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_base_safe_inline.cc";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

pub fn safe_divide(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn safe_modf(a: f32, b: f32) -> f32 { if b != 0.0 { a % b } else { 0.0 } }
pub fn safe_floored_modf(a: f32, b: f32) -> f32 { if b != 0.0 { a - (a / b).floor() * b } else { 0.0 } }
pub fn safe_logf(a: f32, base: f32) -> f32 {
  if a <= 0.0 || base <= 0.0 { 0.0 } else { safe_divide(a.ln(), base.ln()) } }
pub fn safe_sqrtf(a: f32) -> f32 { a.max(0.0).sqrt() }
pub fn safe_inverse_sqrtf(a: f32) -> f32 { if a > 0.0 { 1.0 / a.sqrt() } else { 0.0 } }
pub fn safe_asinf(a: f32) -> f32 { a.clamp(-1.0, 1.0).asin() }
pub fn safe_acosf(a: f32) -> f32 { a.clamp(-1.0, 1.0).acos() }
pub fn safe_powf(base: f32, exponent: f32) -> f32 {
  if base < 0.0 && exponent != exponent.trunc() { 0.0 } else { base.powf(exponent) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn safe() { assert_eq!(safe_divide(1.0,0.0),0.0); assert_eq!(safe_sqrtf(-4.0),0.0);
   assert_eq!(safe_powf(-2.0,0.5),0.0); assert!((safe_logf(8.0,2.0)-3.0).abs()<1e-6); } }
