//! Rust port of upstream Blender file `source/blender/blenlib/intern/hash_mm3.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/hash_mm3.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 131;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! MurmurHash3 x86_32 (`BLI_hash_mm3`). Words are read in native order
//! as upstream; on little-endian platforms this is the standard hash.

fn fmix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    h
}
/// 64-bit finalizer, kept from upstream (unused there too).
pub fn fmix64(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xff51afd7ed558ccd);
    k ^= k >> 33;
    k = k.wrapping_mul(0xc4ceb9fe1a85ec53);
    k ^= k >> 33;
    k
}

pub fn hash_mm3(data: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    let nblocks = data.len() / 4;
    let mut h1 = seed;
    for i in 0..nblocks {
        let mut k1 = u32::from_ne_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
        k1 = k1.wrapping_mul(C1);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
        h1 = h1.rotate_left(13);
        h1 = h1.wrapping_mul(5).wrapping_add(0xe6546b64);
    }
    let tail = &data[nblocks * 4..];
    let mut k1 = 0u32;
    if tail.len() == 3 {
        k1 ^= (tail[2] as u32) << 16;
    }
    if tail.len() >= 2 {
        k1 ^= (tail[1] as u32) << 8;
    }
    if !tail.is_empty() {
        k1 ^= tail[0] as u32;
        k1 = k1.wrapping_mul(C1);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
    }
    h1 ^= data.len() as u32;
    fmix32(h1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_values() {
        // Reference MurmurHash3 x86_32 values (little-endian).
        assert_eq!(hash_mm3(b"", 0), 0);
        assert_eq!(hash_mm3(b"hello", 0), 0x248b_fa47);
        assert_ne!(hash_mm3(b"hello", 1), hash_mm3(b"hello", 0));
        assert_eq!(fmix64(0), 0);
    }
}
