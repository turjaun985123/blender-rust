//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash_mm2a.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash_mm2a.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! MurmurHash2A incremental hashing (upstream declares; algorithm is the
//! published MurmurHash2A construction).
const M: u32 = 0x5bd1_e995;
const R: u32 = 24;

#[derive(Clone, Copy, Debug, Default)]
pub struct BliHashMurmur2a { pub hash: u32, pub tail: u32, pub count: u32, pub size: u32 }
impl BliHashMurmur2a {
    pub fn init(seed: u32) -> Self { Self { hash: seed, tail: 0, count: 0, size: 0 } }
    fn mix(&mut self, mut k: u32) {
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        self.hash = self.hash.wrapping_mul(M) ^ k;
    }
    pub fn add(&mut self, data: &[u8]) {
        self.size = self.size.wrapping_add(data.len() as u32);
        for &byte in data {
            self.tail |= (byte as u32) << (8 * self.count);
            self.count += 1;
            if self.count == 4 {
                self.mix(self.tail);
                self.tail = 0;
                self.count = 0;
            }
        }
    }
    pub fn add_int(&mut self, data: i32) { self.add(&data.to_le_bytes()); }
    pub fn end(mut self) -> u32 {
        // Mix remaining tail bytes, then total length (MurmurHash2A finish).
        match self.count {
            3 => { self.hash ^= (self.tail & 0xff_0000) >> 16; self.hash ^= self.tail & 0xffff;
                   self.hash = self.hash.wrapping_mul(M); }
            2 => { self.hash ^= self.tail & 0xffff; self.hash = self.hash.wrapping_mul(M); }
            1 => { self.hash ^= self.tail & 0xff; self.hash = self.hash.wrapping_mul(M); }
            _ => {}
        }
        self.mix(self.size);
        self.hash ^= self.hash >> 13;
        self.hash = self.hash.wrapping_mul(M);
        self.hash ^= self.hash >> 15;
        self.hash
    }
}
/// Non-incremental version, quicker for small keys.
pub fn bli_hash_mm2(data: &[u8], seed: u32) -> u32 {
    let mut h = BliHashMurmur2a::init(seed);
    h.add(data);
    h.end()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn incremental_matches() {
        let mut h = BliHashMurmur2a::init(42);
        h.add(b"hello ");
        h.add(b"world");
        assert_eq!(h.end(), bli_hash_mm2(b"hello world", 42));
        assert_ne!(bli_hash_mm2(b"a", 0), bli_hash_mm2(b"b", 0));
    }
}
