//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_base_inline.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_base_inline.cc";
pub const ORIGINAL_LINES: u32 = 603;
pub const STATUS: &str = "written";

pub const NAN_FLT: f32 = f32::NAN;
pub const BLI_ASSERT_UNIT_EPSILON: f32 = 0.0002;
pub const BLI_ASSERT_UNIT_EPSILON_DB: f64 = 0.0002;
pub fn pow2f(x: f32) -> f32 { x * x }
pub fn pow3f(x: f32) -> f32 { pow2f(x) * x }
pub fn pow4f(x: f32) -> f32 { pow2f(pow2f(x)) }
pub fn pow5f(x: f32) -> f32 { pow4f(x) * x }
pub fn pow7f(x: f32) -> f32 { pow2f(pow3f(x)) * x }
pub fn sqrt3f(f: f32) -> f32 { if f == 0.0 { 0.0 }
  else if f < 0.0 { -((-f as f64).ln() / 3.0).exp() as f32 }
  else { ((f as f64).ln() / 3.0).exp() as f32 } }
pub fn sqrt3d(d: f64) -> f64 { if d == 0.0 { 0.0 }
  else if d < 0.0 { -((-d).ln() / 3.0).exp() } else { (d.ln() / 3.0).exp() } }
pub fn sqrtf_signed(f: f32) -> f32 { if f >= 0.0 { f.sqrt() } else { -(-f).sqrt() } }
pub fn ratiof(min: f32, max: f32, pos: f32) -> f32 {
  let r = max - min; if r == 0.0 { 0.0 } else { (pos - min) / r } }
pub fn ratiod(min: f64, max: f64, pos: f64) -> f64 {
  let r = max - min; if r == 0.0 { 0.0 } else { (pos - min) / r } }
pub fn square_s(a: i16) -> i32 { a as i32 * a as i32 }
pub fn square_i(a: i32) -> i32 { a.wrapping_mul(a) }
pub fn square_uint(a: u32) -> u32 { a.wrapping_mul(a) }
pub fn square_f(a: f32) -> f32 { a * a }
pub fn cube_i(a: i32) -> i32 { a.wrapping_mul(a).wrapping_mul(a) }
pub fn cube_f(a: f32) -> f32 { a * a * a }
pub fn min_ff(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
pub fn max_ff(a: f32, b: f32) -> f32 { if a > b { a } else { b } }
pub fn min_dd(a: f64, b: f64) -> f64 { if a < b { a } else { b } }
pub fn max_dd(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
pub fn min_ii(a: i32, b: i32) -> i32 { a.min(b) }
pub fn max_ii(a: i32, b: i32) -> i32 { a.max(b) }
pub fn min_uu(a: u32, b: u32) -> u32 { a.min(b) }
pub fn max_uu(a: u32, b: u32) -> u32 { a.max(b) }
pub fn min_ulul(a: u64, b: u64) -> u64 { a.min(b) }
pub fn max_ulul(a: u64, b: u64) -> u64 { a.max(b) }
pub fn min_zz(a: usize, b: usize) -> usize { a.min(b) }
pub fn max_zz(a: usize, b: usize) -> usize { a.max(b) }
pub fn clamp_i(v: i32, min: i32, max: i32) -> i32 { min_ii(max_ii(v, min), max) }
pub fn clamp_f(v: f32, min: f32, max: f32) -> f32 {
  if v > max { max } else if v < min { min } else { v } }
pub fn smoothminf(a: f32, b: f32, c: f32) -> f32 { if c != 0.0 {
    let h = max_ff(c - (a - b).abs(), 0.0) / c; min_ff(a, b) - h * h * h * c / 6.0
  } else { min_ff(a, b) } }
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
  if x < edge0 { 0.0 } else if x >= edge1 { 1.0 }
  else { let t = (x - edge0) / (edge1 - edge0); (3.0 - 2.0 * t) * t * t } }
pub fn compare_ff(a: f32, b: f32, max_diff: f32) -> bool { (a - b).abs() <= max_diff }
pub fn ulp_diff_ff(a: f32, b: f32) -> u32 {
  const SIGN: u32 = 0x8000_0000; const INF: u32 = 0x7f80_0000;
  let (ua, ub) = (a.to_bits(), b.to_bits());
  let (a_abs, b_abs) = (ua & !SIGN, ub & !SIGN);
  if a_abs > INF || b_abs > INF { return 0xffff_ffff; }
  if ua & SIGN == ub & SIGN { a_abs.max(b_abs) - a_abs.min(b_abs) } else { a_abs + b_abs } }
pub fn compare_ff_relative(a: f32, b: f32, max_diff: f32, max_ulps: i32) -> bool {
  debug_assert!((0..(1 << 22)).contains(&max_ulps));
  (a - b).abs() <= max_diff || ulp_diff_ff(a, b) <= max_ulps as u32 }
pub fn compare_threshold_relative(v1: f32, v2: f32, thresh: f32) -> bool {
  let d = (v1 - v2).abs(); if v2.abs() < 1.0 { d > thresh } else { d > thresh * v2.abs() } }
pub fn increment_ulp(v: f32) -> f32 { if !v.is_finite() { return v; }
  let bits = v.to_bits();
  f32::from_bits(if v > 0.0 { bits + 1 } else if v < 0.0 { bits - 1 } else { 1 }) }
pub fn decrement_ulp(v: f32) -> f32 { if !v.is_finite() { return v; }
  let bits = v.to_bits();
  f32::from_bits(if v > 0.0 { bits - 1 } else if v < 0.0 { bits + 1 } else { 0x8000_0001 }) }
pub fn signf(f: f32) -> f32 { if f < 0.0 { -1.0 } else { 1.0 } }
pub fn compatible_signf(f: f32) -> f32 { if f > 0.0 { 1.0 } else if f < 0.0 { -1.0 } else { 0.0 } }
pub fn signum_i_ex(a: f32, eps: f32) -> i32 { if a > eps { 1 } else if a < -eps { -1 } else { 0 } }
pub fn signum_i(a: f32) -> i32 { signum_i_ex(a, 0.0) }
pub fn power_of_2(val: f32) -> f32 { (2.0f64).powf((val as f64).ln() / std::f64::consts::LN_2).ceil() as f32 }
pub fn integer_digits_f(f: f32) -> i32 { if f == 0.0 { 0 } else { (f.abs() as f64).log10().floor() as i32 + 1 } }
pub fn integer_digits_d(d: f64) -> i32 { if d == 0.0 { 0 } else { d.abs().log10().floor() as i32 + 1 } }
pub fn integer_digits_i(i: i32) -> i32 { (i as f64).log10() as i32 + 1 }
pub fn is_power_of_2_i(n: i32) -> bool { n & (n - 1) == 0 }
pub fn log2_floor_u(x: u32) -> u32 { if x <= 1 { 0 } else { 1 + log2_floor_u(x >> 1) } }
pub fn log2_ceil_u(x: u32) -> u32 {
  if is_power_of_2_i(x as i32) { log2_floor_u(x) } else { log2_floor_u(x) + 1 } }
pub fn power_of_2_max_i(mut n: i32) -> i32 { if is_power_of_2_i(n) { return n; }
  loop { n &= n - 1; if is_power_of_2_i(n) { break; } } n * 2 }
pub fn power_of_2_min_i(mut n: i32) -> i32 { while !is_power_of_2_i(n) { n &= n - 1; } n }
pub fn power_of_2_max_u(mut x: u32) -> u32 { x = x.wrapping_sub(1);
  x |= x >> 1; x |= x >> 2; x |= x >> 4; x |= x >> 8; x |= x >> 16; x.wrapping_add(1) }
pub fn divide_round_i(a: i32, b: i32) -> i32 { (2 * a + b) / (2 * b) }
pub fn divide_floor_i(a: i32, b: i32) -> i32 { let d = a / b; let r = a % b;
  if r != 0 { d - ((a < 0) ^ (b < 0)) as i32 } else { d } }
pub fn divide_ceil_u(a: u32, b: u32) -> u32 { (a + b - 1) / b }
pub fn divide_ceil_ul(a: u64, b: u64) -> u64 { (a + b - 1) / b }
pub fn ceil_to_multiple_u(a: u32, b: u32) -> u32 { divide_ceil_u(a, b) * b }
pub fn ceil_to_multiple_ul(a: u64, b: u64) -> u64 { divide_ceil_ul(a, b) * b }
pub fn mod_i(i: i32, n: i32) -> i32 { (i % n + n) % n }
pub fn floored_fmod(f: f32, n: f32) -> f32 { f - n * (f / n).floor() }
pub fn fractf(a: f32) -> f32 { a - a.floor() }
pub fn wrapf(value: f32, max: f32, min: f32) -> f32 { let range = max - min;
  if range != 0.0 { value - range * ((value - min) / range).floor() } else { min } }
pub fn pingpongf(value: f32, scale: f32) -> f32 { if scale == 0.0 { 0.0 } else {
  (fractf((value - scale) / (scale * 2.0)) * scale * 2.0 - scale).abs() } }
pub fn round_to_even(f: f32) -> f32 { (f * 0.5).round() * 2.0 }
fn round_clamp_f(v: f32, lo: f64, hi: f64) -> f64 { let r = (v + 0.5).floor() as f64;
  if r <= lo { lo } else if r >= hi { hi } else { r } }
fn round_clamp_d(v: f64, lo: f64, hi: f64) -> f64 { let r = (v + 0.5).floor();
  if r <= lo { lo } else if r >= hi { hi } else { r } }
pub fn round_fl_to_uchar(a: f32) -> u8 { (a + 0.5).floor() as u8 }
pub fn round_fl_to_short(a: f32) -> i16 { (a + 0.5).floor() as i16 }
pub fn round_fl_to_int(a: f32) -> i32 { (a + 0.5).floor() as i32 }
pub fn round_fl_to_uint(a: f32) -> u32 { (a + 0.5).floor() as u32 }
pub fn round_db_to_int(a: f64) -> i32 { (a + 0.5).floor() as i32 }
pub fn round_fl_to_uchar_clamp(a: f32) -> u8 { round_clamp_f(a, 0.0, 255.0) as u8 }
pub fn round_fl_to_int_clamp(a: f32) -> i32 { round_clamp_f(a, i32::MIN as f64, i32::MAX as f64) as i32 }
pub fn round_db_to_uchar_clamp(a: f64) -> u8 { round_clamp_d(a, 0.0, 255.0) as u8 }
pub fn round_db_to_short_clamp(a: f64) -> i16 { round_clamp_d(a, i16::MIN as f64, i16::MAX as f64) as i16 }
pub fn round_db_to_int_clamp(a: f64) -> i32 { round_clamp_d(a, i32::MIN as f64, i32::MAX as f64) as i32 }
pub fn unit_float_to_uchar_clamp(val: f32) -> u8 {
  if val <= 0.0 { 0 } else if val > 1.0 - 0.5 / 255.0 { 255 } else { (255.0 * val + 0.5) as u8 } }
pub fn unit_float_to_ushort_clamp(val: f32) -> u16 {
  if val >= 1.0 - 0.5 / 65535.0 { 65535 } else if val <= 0.0 { 0 } else { (val * 65535.0 + 0.5) as u16 } }
pub fn unit_ushort_to_uchar(val: u16) -> u8 {
  if val >= 65535 - 128 { 255 } else { ((val as u32 + 128) >> 8) as u8 } }
pub fn unit_float_to_uchar_clamp_v3(v: [f32; 3]) -> [u8; 3] {
  [unit_float_to_uchar_clamp(v[0]), unit_float_to_uchar_clamp(v[1]), unit_float_to_uchar_clamp(v[2])] }
pub fn unit_float_to_uchar_clamp_v4(v: [f32; 4]) -> [u8; 4] {
  [unit_float_to_uchar_clamp(v[0]), unit_float_to_uchar_clamp(v[1]),
   unit_float_to_uchar_clamp(v[2]), unit_float_to_uchar_clamp(v[3])] }
pub fn pow_i(base: i32, mut exp: i32) -> i32 { debug_assert!(exp >= 0);
  let (mut result, mut base) = (1i32, base);
  while exp != 0 { if exp & 1 != 0 { result = result.wrapping_mul(base); }
    exp >>= 1; base = base.wrapping_mul(base); } result }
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
pub fn assert_unit_v2(v: [f32; 2]) { debug_assert!(((v[0]*v[0]+v[1]*v[1]) - 1.0).abs() < BLI_ASSERT_UNIT_EPSILON
  || (v[0]*v[0]+v[1]*v[1]).abs() < BLI_ASSERT_UNIT_EPSILON); }
pub fn assert_unit_v3(v: [f32; 3]) { let l = v[0]*v[0]+v[1]*v[1]+v[2]*v[2];
  debug_assert!((l - 1.0).abs() < BLI_ASSERT_UNIT_EPSILON || l.abs() < BLI_ASSERT_UNIT_EPSILON); }
#[cfg(test)] mod tests { use super::*;
 #[test] fn base_c() { assert_eq!(pow_i(2,10),1024); assert_eq!(mod_i(-1,4),3);
   assert_eq!(round_fl_to_uchar_clamp(300.0),255); assert_eq!(power_of_2_max_u(5),8);
   assert_eq!(double_round(2.5,0),2.0); assert_eq!(ulp_diff_ff(1.0,1.0),0);
   assert!(increment_ulp(1.0) > 1.0); } }
