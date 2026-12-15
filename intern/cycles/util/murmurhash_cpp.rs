//! Rust conversion of upstream Blender file `intern/cycles/util/murmurhash.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/murmurhash.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// MurmurHash3 x86 32-bit, matching the upstream constants.
pub fn util_murmur_hash3(key:&[u8], seed:u32)->u32{
 const C1:u32=0xcc9e2d51; const C2:u32=0x1b873593;
 let mut h=seed; let nblocks=key.len()/4;
 for i in 0..nblocks {
  let mut k=u32::from_le_bytes([key[4*i],key[4*i+1],key[4*i+2],key[4*i+3]]);
  k=k.wrapping_mul(C1); k=k.rotate_left(15); k=k.wrapping_mul(C2);
  h^=k; h=h.rotate_left(13); h=h.wrapping_mul(5).wrapping_add(0xe6546b64);
 }
 let tail=&key[nblocks*4..]; let mut k:u32=0;
 if tail.len()==3 { k^=(tail[2] as u32)<<16; }
 if tail.len()>=2 { k^=(tail[1] as u32)<<8; }
 if !tail.is_empty() { k^=tail[0] as u32; k=k.wrapping_mul(C1); k=k.rotate_left(15); k=k.wrapping_mul(C2); h^=k; }
 h^=key.len() as u32;
 h^=h>>16; h=h.wrapping_mul(0x85ebca6b); h^=h>>13; h=h.wrapping_mul(0xc2b2ae35); h^=h>>16; h
}
/// Reinterpret a hash as a finite float by clamping the exponent field.
pub fn util_hash_to_float(hash:u32)->f32{
 let mantissa=hash & ((1<<23)-1);
 let mut exponent=(hash>>23)&0xff; exponent=exponent.clamp(1,254);
 let sign=hash & 0x8000_0000;
 f32::from_bits(sign|(exponent<<23)|mantissa)
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn stable(){assert_eq!(util_murmur_hash3(b"",0),0);
  assert_ne!(util_murmur_hash3(b"cycles",42),util_murmur_hash3(b"cycles",43));
  assert!(util_hash_to_float(0x7f80_0000).is_finite());}}
