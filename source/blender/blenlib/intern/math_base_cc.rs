//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_base.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_base.cc";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";

pub fn pow_i(base: i32, mut exp: i32) -> i32 { debug_assert!(exp >= 0);
  let (mut result, mut base) = (1i32, base);
  while exp != 0 { if exp & 1 != 0 { result = result.wrapping_mul(base); }
    exp >>= 1; base = base.wrapping_mul(base); } result }
/// Round half to even at the given decimal digit position.
pub fn double_round(x: f64, ndigits: i32) -> f64 {
  let (pow1, y) = if ndigits >= 0 { let p = 10.0f64.powi(ndigits); (p, x * p) }
    else { let p = 10.0f64.powi(-ndigits); (p, x / p) };
  if ndigits >= 0 && !y.is_finite() { return x; }
  let mut z = y.round();
  if (y - z).abs() == 0.5 { z = 2.0 * (y / 2.0).round(); }
  if ndigits >= 0 { z / pow1 } else { z * pow1 } }
pub fn floor_power_of_10(f: f32) -> f32 { debug_assert!(f >= 0.0);
  if f != 0.0 { 1.0 / 10.0f32.powf((1.0 / f).log10().ceil()) } else { 0.0 } }
pub fn ceil_power_of_10(f: f32) -> f32 { debug_assert!(f >= 0.0);
  if f != 0.0 { 1.0 / 10.0f32.powf((1.0 / f).log10().floor()) } else { 0.0 } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn base() { assert_eq!(pow_i(3,4),81); assert_eq!(double_round(3.5,0),4.0);
   assert_eq!(floor_power_of_10(250.0),100.0); assert_eq!(ceil_power_of_10(250.0),1000.0); } }
