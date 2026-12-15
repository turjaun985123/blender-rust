//! Rust port of upstream Blender file `source/blender/blenlib/BLI_unique_hash.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_unique_hash.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 75;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! 128-bit unique hash + byte collector. Omission: final digesting of the
//! collected bytes into `UniqueHash` lives outside this header upstream;
//! `finish` here uses two independent FNV-1a passes as a stand-in.

/// Hash uniquely identifying data; enough bits to make collisions
/// practically impossible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UniqueHash { pub v1: u64, pub v2: u64 }
impl UniqueHash {
    pub fn hash(&self) -> u64 { self.v1 }
}
/// Collects bytes to build a [`UniqueHash`]; inline capacity 256 upstream.
#[derive(Clone, Debug, Default)]
pub struct UniqueHashBytes { pub data: Vec<u8> }
impl UniqueHashBytes {
    pub fn new() -> Self { Self { data: Vec::with_capacity(256) } }
    /// Add the object representation of a trivially-copyable value. Does not
    /// account for non-unique representations (float -0/+0, padding).
    pub fn add_bytes(&mut self, bytes: &[u8]) { self.data.extend_from_slice(bytes); }
    pub fn add<T: Copy>(&mut self, value: &T) {
        // SAFETY: T is Copy (trivially copyable); reading its bytes is valid
        // for the duration of the copy into `data`.
        let bytes = unsafe {
            std::slice::from_raw_parts(value as *const T as *const u8, size_of::<T>())
        };
        self.add_bytes(bytes);
    }
    pub fn finish(&self) -> UniqueHash {
        let pass = |seed: u64| self.data.iter().fold(seed, |h, &b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
        });
        UniqueHash { v1: pass(0xcbf2_9ce4_8422_2325), v2: pass(0x8422_2325_cbf2_9ce4) }
    }
}
/// Default unique-hashing for a value (upstream `hash_unique_default`).
pub trait HashUniqueDefault { fn hash_unique_default(&self, hash: &mut UniqueHashBytes); }
macro_rules! impl_int { ($($t:ty),*) => { $(impl HashUniqueDefault for $t {
    fn hash_unique_default(&self, hash: &mut UniqueHashBytes) { hash.add(self); }
})* } }
impl_int!(i8, i16, i32, i64, u8, u16, u32, u64, usize, isize, bool, char);
macro_rules! impl_float { ($($t:ty),*) => { $(impl HashUniqueDefault for $t {
    fn hash_unique_default(&self, hash: &mut UniqueHashBytes) {
        // Normalise -0 to +0 so both hash identically.
        if *self == 0.0 { hash.add(&<$t>::default()); } else { hash.add(self); }
    }
})* } }
impl_float!(f32, f64);
impl<T: HashUniqueDefault> HashUniqueDefault for [T] {
    fn hash_unique_default(&self, hash: &mut UniqueHashBytes) {
        for v in self { v.hash_unique_default(hash); }
    }
}
pub fn hash_unique_default<T: HashUniqueDefault + ?Sized>(v: &T, h: &mut UniqueHashBytes) {
    v.hash_unique_default(h);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn neg_zero() {
        let (mut a, mut b) = (UniqueHashBytes::new(), UniqueHashBytes::new());
        hash_unique_default(&0.0f32, &mut a);
        hash_unique_default(&-0.0f32, &mut b);
        assert_eq!(a.finish(), b.finish());
        assert_eq!(a.finish().hash(), a.finish().v1);
    }
}
