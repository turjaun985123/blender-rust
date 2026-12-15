//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_half.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_half.cc";
pub const ORIGINAL_LINES: u32 = 495;
pub const STATUS: &str = "written-partial";

/// IEEE-754 binary16 conversion, round-to-nearest-even, subnormals preserved.
pub fn float_to_half(v: f32) -> u16 {
  let bits = v.to_bits(); let sign = ((bits >> 16) & 0x8000) as u16;
  let exp = ((bits >> 23) & 0xff) as i32; let frac = bits & 0x7f_ffff;
  if exp == 0xff { return sign | 0x7c00 | if frac != 0 { 0x0200 } else { 0 }; }
  let e = exp - 127 + 15;
  if e >= 31 { return sign | 0x7c00; }
  if e <= 0 {
    if e < -10 { return sign; }
    let m = frac | 0x80_0000; let shift = (14 - e) as u32;
    let mut h = m >> shift; let rem = m & ((1u32 << shift) - 1);
    let halfway = 1u32 << (shift - 1);
    if rem > halfway || (rem == halfway && h & 1 == 1) { h += 1; }
    return sign | h as u16;
  }
  let mut h = ((e as u32) << 10) | (frac >> 13);
  let rem = frac & 0x1fff;
  if rem > 0x1000 || (rem == 0x1000 && h & 1 == 1) { h += 1; }
  sign | h as u16
}
pub fn float_to_half_make_finite(v: f32) -> u16 {
  if v.is_nan() { 0 } else if v == f32::INFINITY { 0x7bff }
  else if v == f32::NEG_INFINITY { 0xfbff } else { float_to_half(v) }
}
pub fn half_to_float(v: u16) -> f32 {
  let sign = ((v as u32 & 0x8000) << 16); let exp = (v >> 10) & 0x1f; let frac = (v & 0x3ff) as u32;
  let bits = match exp {
    0 if frac == 0 => sign,
    0 => { // subnormal: normalize
      let mut e = -14i32; let mut f = frac;
      while f & 0x400 == 0 { f <<= 1; e -= 1; }
      sign | (((e + 127) as u32) << 23) | ((f & 0x3ff) << 13) }
    31 => sign | 0x7f80_0000 | (frac << 13),
    _ => sign | (((exp as u32) + 112) << 23) | (frac << 13),
  };
  f32::from_bits(bits)
}
pub fn float_to_half_array(src: &[f32], dst: &mut [u16]) {
  for (d, s) in dst.iter_mut().zip(src) { *d = float_to_half(*s); } }
pub fn float_to_half_clamp_array(src: &[f32], dst: &mut [u16], min_value: f32, max_value: f32) {
  for (d, s) in dst.iter_mut().zip(src) { *d = float_to_half(s.clamp(min_value, max_value)); } }
pub fn float_to_half_make_finite_array(src: &[f32], dst: &mut [u16]) {
  for (d, s) in dst.iter_mut().zip(src) { *d = float_to_half_make_finite(*s); } }
pub fn half_to_float_array(src: &[u16], dst: &mut [f32]) {
  for (d, s) in dst.iter_mut().zip(src) { *d = half_to_float(*s); } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn half() { assert_eq!(float_to_half(1.0),0x3c00); assert_eq!(float_to_half(-2.0),0xc000);
   assert_eq!(half_to_float(0x3c00),1.0); assert_eq!(float_to_half(65504.0),0x7bff);
   assert!(half_to_float(float_to_half(f32::INFINITY)).is_infinite());
   assert_eq!(float_to_half_make_finite(f32::NAN),0);
   assert!((half_to_float(float_to_half(0.1))-0.1).abs()<1e-3); } }

// Omission: SIMD (F16C/NEON/SSE) array fast paths; scalar paths are bit-identical in result.
