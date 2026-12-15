//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_bits_inline.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_bits_inline.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

// NOTE: upstream `bitscan_reverse_*` returns the count of leading zeros
// (not the bit index its comment promises); preserved for compatibility.
pub fn bitscan_forward_uint(a: u32) -> u32 { assert!(a != 0); a.trailing_zeros() }
pub fn bitscan_forward_uint64(a: u64) -> u32 { assert!(a != 0); a.trailing_zeros() }
pub fn bitscan_forward_i(a: i32) -> i32 { bitscan_forward_uint(a as u32) as i32 }
pub fn bitscan_forward_clear_uint(a: &mut u32) -> u32 { let i = bitscan_forward_uint(*a); *a &= *a - 1; i }
pub fn bitscan_forward_clear_uint64(a: &mut u64) -> u32 { let i = bitscan_forward_uint64(*a); *a &= *a - 1; i }
pub fn bitscan_forward_clear_i(a: &mut i32) -> i32 { let mut u = *a as u32; let i = bitscan_forward_clear_uint(&mut u); *a = u as i32; i as i32 }
pub fn bitscan_reverse_uint(a: u32) -> u32 { assert!(a != 0); a.leading_zeros() }
pub fn bitscan_reverse_uint64(a: u64) -> u32 { assert!(a != 0); a.leading_zeros() }
pub fn bitscan_reverse_i(a: i32) -> i32 { bitscan_reverse_uint(a as u32) as i32 }
pub fn bitscan_reverse_clear_uint(a: &mut u32) -> u32 {
  let i = bitscan_reverse_uint(*a); *a &= !(0x8000_0000u32 >> i); i }
pub fn bitscan_reverse_clear_i(a: &mut i32) -> i32 { let mut u = *a as u32; let i = bitscan_reverse_clear_uint(&mut u); *a = u as i32; i as i32 }
pub fn highest_order_bit_uint(n: u32) -> u32 {
  if n == 0 { 0 } else { 1u32 << (32 - bitscan_reverse_uint(n)) } }
pub fn highest_order_bit_s(mut n: u16) -> u16 {
  n |= n >> 1; n |= n >> 2; n |= n >> 4; n |= n >> 8; n - (n >> 1) }
pub fn count_bits_i(n: u32) -> i32 { n.count_ones() as i32 }
pub fn count_bits_uint64(a: u64) -> i32 { a.count_ones() as i32 }
pub fn float_as_int(f: f32) -> i32 { f.to_bits() as i32 }
pub fn float_as_uint(f: f32) -> u32 { f.to_bits() }
pub fn int_as_float(i: i32) -> f32 { f32::from_bits(i as u32) }
pub fn uint_as_float(i: u32) -> f32 { f32::from_bits(i) }
pub fn xor_fl(x: f32, y: i32) -> f32 { int_as_float(float_as_int(x) ^ y) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn bits() { assert_eq!(bitscan_forward_uint(0x10),4); assert_eq!(bitscan_reverse_uint(0x10),27);
   assert_eq!(highest_order_bit_uint(0x10),0x20); assert_eq!(highest_order_bit_s(0x1234),0x1000);
   assert_eq!(count_bits_uint64(0b1011),3); assert_eq!(xor_fl(1.0,0),1.0);
   let mut a=0b1010u32; assert_eq!(bitscan_forward_clear_uint(&mut a),1); assert_eq!(a,0b1000); } }
