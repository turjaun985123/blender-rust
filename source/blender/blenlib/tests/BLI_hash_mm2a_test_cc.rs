//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_hash_mm2a_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (MurmurHash2A, ported from
//! `intern/hash_mm2a.cc`, little-endian word loads as upstream on LE) below
//! the header consts. Reference results are from the reference implementation
//! (C++ code, CMurmurHash2A variant), as noted upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_hash_mm2a_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

const MM2A_M: u32 = 0x5bd1e995;

fn mm2a_mix(h: &mut u32, mut k: u32) {
    k = k.wrapping_mul(MM2A_M);
    k ^= k >> 24;
    k = k.wrapping_mul(MM2A_M);
    *h = h.wrapping_mul(MM2A_M) ^ k;
}

#[derive(Default)]
pub struct BliHashMurmur2a {
    hash: u32,
    tail: u32,
    count: u32,
    size: u32,
}

impl BliHashMurmur2a {
    pub fn init(&mut self, seed: u32) {
        self.hash = seed;
        self.tail = 0;
        self.count = 0;
        self.size = 0;
    }

    fn mix_tail(&mut self, data: &mut &[u8]) {
        while !data.is_empty() && (data.len() < 4 || self.count != 0) {
            self.tail |= u32::from(data[0]) << (self.count * 8);
            self.count += 1;
            *data = &data[1..];
            if self.count == 4 {
                let tail = self.tail;
                mm2a_mix(&mut self.hash, tail);
                self.tail = 0;
                self.count = 0;
            }
        }
    }

    pub fn add(&mut self, data: &[u8]) {
        self.size = self.size.wrapping_add(data.len() as u32);
        let mut rest = data;
        self.mix_tail(&mut rest);
        while rest.len() >= 4 {
            let k = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
            mm2a_mix(&mut self.hash, k);
            rest = &rest[4..];
        }
        self.mix_tail(&mut rest);
    }

    pub fn add_int(&mut self, data: i32) {
        self.add(&data.to_le_bytes());
    }

    pub fn end(&mut self) -> u32 {
        let tail = self.tail;
        mm2a_mix(&mut self.hash, tail);
        let size = self.size;
        mm2a_mix(&mut self.hash, size);
        // MM2A_MIX_FINALIZE
        self.hash ^= self.hash >> 13;
        self.hash = self.hash.wrapping_mul(MM2A_M);
        self.hash ^= self.hash >> 15;
        self.hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mm2a_basic() {
        let mut mm2 = BliHashMurmur2a::default();
        let data = "Blender";
        mm2.init(0);
        mm2.add(data.as_bytes());
        // NOTE: this is endianness-sensitive.
        // On BE systems, the expected value would be 959283772.
        assert_eq!(mm2.end(), 1633988145);
    }

    #[test]
    fn mm2a_concatenate_strings() {
        let mut mm2 = BliHashMurmur2a::default();
        let data1 = "Blender";
        let data2 = " is ";
        let data3 = "FaNtAsTiC";
        let data123 = "Blender is FaNtAsTiC";

        mm2.init(0);
        mm2.add(data1.as_bytes());
        mm2.add(data2.as_bytes());
        mm2.add(data3.as_bytes());
        let hash = mm2.end();
        mm2.init(0);
        mm2.add(data123.as_bytes());
        // NOTE: this is endianness-sensitive.
        // On BE systems, the expected value would be 2604964730.
        assert_eq!(hash, 1545105348);
        assert_eq!(mm2.end(), hash);
    }

    #[test]
    fn mm2a_integers() {
        let mut mm2 = BliHashMurmur2a::default();
        let ints: [i32; 4] = [1, 2, 3, 4];

        mm2.init(0);
        mm2.add_int(ints[0]);
        mm2.add_int(ints[1]);
        mm2.add_int(ints[2]);
        mm2.add_int(ints[3]);
        let hash = mm2.end();
        mm2.init(0);
        let mut bytes = [0u8; 16];
        for (i, value) in ints.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        mm2.add(&bytes);
        // NOTE: this is endianness-sensitive.
        // Actually, same hash here on little and big endian.
        assert_eq!(hash, 405493096);
        assert_eq!(mm2.end(), hash);
    }
}
