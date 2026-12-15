//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash_mm3.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash_mm3.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 17;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! MurmurHash3 x86 32-bit (upstream declares; published algorithm).

pub fn bli_hash_mm3(data: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let mut h = seed;
    let mut chunks = data.chunks_exact(4);
    for chunk in &mut chunks {
        let mut k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    let tail = chunks.remainder();
    let mut k = 0u32;
    for (i, &byte) in tail.iter().enumerate().rev() {
        k |= (byte as u32) << (8 * i);
    }
    if !tail.is_empty() {
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
    }
    h ^= data.len() as u32;
    // fmix32 finaliser.
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn known_empty() {
        assert_eq!(bli_hash_mm3(b"", 0), 0);
        assert_ne!(bli_hash_mm3(b"hello", 0), bli_hash_mm3(b"hellp", 0));
    }
}
