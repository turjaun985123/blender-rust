//! Rust port of upstream Blender file `source/blender/blenlib/intern/hash_mm2a.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/hash_mm2a.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! MurmurHash2A: fast 32-bit hash with good distribution. Not
//! endian-agnostic (words are read in native order, as upstream), so
//! hashes must not be stored in files.

pub const MM2A_M: u32 = 0x5bd1e995;

fn mix(hash: &mut u32, mut k: u32) {
    k = k.wrapping_mul(MM2A_M);
    k ^= k >> 24;
    k = k.wrapping_mul(MM2A_M);
    *hash = hash.wrapping_mul(MM2A_M) ^ k;
}
fn mix_finalize(hash: &mut u32) {
    *hash ^= *hash >> 13;
    *hash = hash.wrapping_mul(MM2A_M);
    *hash ^= *hash >> 15;
}

/// Incremental Murmur2A state (`BLI_HashMurmur2A`).
#[derive(Clone, Copy, Debug, Default)]
pub struct HashMurmur2A {
    hash: u32,
    tail: u32,
    count: u32,
    size: u32,
}
impl HashMurmur2A {
    pub fn new(seed: u32) -> Self {
        Self { hash: seed, tail: 0, count: 0, size: 0 }
    }
    fn mix_tail(&mut self, data: &mut &[u8]) {
        while !data.is_empty() && (data.len() < 4 || self.count != 0) {
            self.tail |= (data[0] as u32) << (self.count * 8);
            self.count += 1;
            *data = &data[1..];
            if self.count == 4 {
                mix(&mut self.hash, self.tail);
                self.tail = 0;
                self.count = 0;
            }
        }
    }
    pub fn add(&mut self, data: &[u8]) {
        self.size = self.size.wrapping_add(data.len() as u32);
        let mut data = data;
        self.mix_tail(&mut data);
        while data.len() >= 4 {
            let k = u32::from_ne_bytes(data[..4].try_into().unwrap());
            mix(&mut self.hash, k);
            data = &data[4..];
        }
        self.mix_tail(&mut data);
    }
    pub fn add_int(&mut self, data: i32) {
        self.add(&data.to_ne_bytes());
    }
    pub fn end(&mut self) -> u32 {
        mix(&mut self.hash, self.tail);
        mix(&mut self.hash, self.size);
        mix_finalize(&mut self.hash);
        self.hash
    }
}

/// One-shot Murmur2 (`BLI_hash_mm2`).
pub fn hash_mm2(data: &[u8], seed: u32) -> u32 {
    let mut hash = seed ^ data.len() as u32;
    let mut rest = data;
    while rest.len() >= 4 {
        let k = u32::from_ne_bytes(rest[..4].try_into().unwrap());
        mix(&mut hash, k);
        rest = &rest[4..];
    }
    // Remaining 0-3 bytes, fallthrough style.
    if rest.len() == 3 {
        hash ^= (rest[2] as u32) << 16;
    }
    if rest.len() >= 2 {
        hash ^= (rest[1] as u32) << 8;
    }
    if !rest.is_empty() {
        hash ^= rest[0] as u32;
        hash = hash.wrapping_mul(MM2A_M);
    }
    mix_finalize(&mut hash);
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incremental_matches_chunks() {
        // Same bytes fed in different chunkings give the same hash.
        let data: Vec<u8> = (0..100u8).collect();
        let mut whole = HashMurmur2A::new(0);
        whole.add(&data);
        let mut chunked = HashMurmur2A::new(0);
        for chunk in data.chunks(7) {
            chunked.add(chunk);
        }
        assert_eq!(whole.end(), chunked.end());
        assert_ne!(hash_mm2(b"hello", 0), hash_mm2(b"hellp", 0));
        assert_eq!(hash_mm2(b"", 0), hash_mm2(b"", 0));
    }
}
