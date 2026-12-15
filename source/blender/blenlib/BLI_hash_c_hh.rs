//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash_c.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash_c.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Jenkins Lookup3-style integer hashing plus small helpers.

#[inline]
fn final_mix(mut a: u32, mut b: u32, mut c: u32) -> u32 {
    // Lookup3 finalisation rounds (rotate amounts from the algorithm spec).
    c ^= b; c = c.wrapping_sub(b.rotate_left(14));
    a ^= c; a = a.wrapping_sub(c.rotate_left(11));
    b ^= a; b = b.wrapping_sub(a.rotate_left(25));
    c ^= b; c = c.wrapping_sub(b.rotate_left(16));
    a ^= c; a = a.wrapping_sub(c.rotate_left(4));
    b ^= a; b = b.wrapping_sub(a.rotate_left(14));
    c ^= b; c = c.wrapping_sub(b.rotate_left(24));
    c
}
pub fn bli_hash_int_3d(kx: u32, ky: u32, kz: u32) -> u32 {
    let init = 0xdeadbeefu32.wrapping_add(3 << 2).wrapping_add(13);
    final_mix(init.wrapping_add(kx), init.wrapping_add(ky), init.wrapping_add(kz))
}
pub fn bli_hash_int_2d(kx: u32, ky: u32) -> u32 {
    let init = 0xdeadbeefu32.wrapping_add(2 << 2).wrapping_add(13);
    final_mix(init.wrapping_add(kx), init.wrapping_add(ky), init)
}
/// Polynomial string hash (`i = i*37 + c` over bytes up to the NUL terminator).
pub fn bli_hash_string(s: &str) -> u32 { bli_hash_bytes(s.as_bytes()) }
pub fn bli_hash_bytes(bytes: &[u8]) -> u32 {
    bytes.iter().take_while(|&&c| c != 0)
        .fold(0u32, |i, &c| i.wrapping_mul(37).wrapping_add(c as u32))
}
pub fn bli_hash_int_2d_to_float(kx: u32, ky: u32) -> f32 {
    bli_hash_int_2d(kx, ky) as f32 / u32::MAX as f32
}
pub fn bli_hash_int_3d_to_float(kx: u32, ky: u32, kz: u32) -> f32 {
    bli_hash_int_3d(kx, ky, kz) as f32 / u32::MAX as f32
}
pub fn bli_hash_int(k: u32) -> u32 { bli_hash_int_2d(k, 0) }
pub fn bli_hash_int_01(k: u32) -> f32 { bli_hash_int(k) as f32 * (1.0 / u32::MAX as f32) }
/// Derive an RGB colour (each 0..=255) from a pointer value.
pub fn bli_hash_pointer_to_color<T>(ptr: *const T) -> (i32, i32, i32) {
    let val = ptr as usize;
    let hash_a = bli_hash_int((val & 0xffff) as u32) as usize;
    let hash_b = bli_hash_int(((val & 0xffff_0000) >> 16) as u32) as usize;
    let hash = hash_a ^ hash_b.wrapping_add(0x9e37_79b9)
        .wrapping_add(hash_a << 6).wrapping_add(hash_a >> 2);
    (((hash & 0xff_0000) >> 16) as i32, ((hash & 0xff00) >> 8) as i32, (hash & 0xff) as i32)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deterministic_and_in_range() {
        assert_eq!(bli_hash_int_2d(1, 2), bli_hash_int_2d(1, 2));
        assert_ne!(bli_hash_int_2d(1, 2), bli_hash_int_2d(2, 1));
        assert!((0.0..=1.0).contains(&bli_hash_int_01(42)));
        assert_eq!(bli_hash_string(""), 0);
        assert_eq!(bli_hash_string("a"), 97);
    }
}
