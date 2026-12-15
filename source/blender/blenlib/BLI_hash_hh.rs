//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 295;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Default hash functions for blenlib hash tables. Hashes are `u64`;
//! equal values (including heterogeneous lookup keys, e.g. `&str` for
//! `String`) must hash equally. Integer hashes are trivial on purpose:
//! the probing strategy takes all hash bits into account.

/// A type that knows its default hash (upstream: `hash()` member, or a
/// `DefaultHash<T>` specialization).
pub trait DefaultHash {
    fn default_hash(&self) -> u64;
}

macro_rules! int_hash { ($($t:ty),*) => {$( impl DefaultHash for $t {
    fn default_hash(&self) -> u64 { *self as u64 } } )*} }
int_hash!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, char);

impl DefaultHash for bool {
    fn default_hash(&self) -> u64 { (*self as u64) * 1298191 }
}
impl DefaultHash for f32 {
    fn default_hash(&self) -> u64 {
        if *self == 0.0 { 0 } else { self.to_bits() as u64 } // +0/-0 agree
    }
}
impl DefaultHash for f64 {
    fn default_hash(&self) -> u64 {
        if *self == 0.0 { 0 } else { self.to_bits() }
    }
}

/// djb2-style string hash. Bytes are treated as signed `char`, matching
/// upstream on x86 (`hash * 33 + c` with sign extension).
pub fn hash_string(s: &str) -> u64 { hash_bytes(s.as_bytes()) }
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 5381;
    for &c in bytes {
        hash = hash.wrapping_mul(33).wrapping_add(c as i8 as i64 as u64);
    }
    hash
}
impl DefaultHash for str { fn default_hash(&self) -> u64 { hash_string(self) } }
impl DefaultHash for String { fn default_hash(&self) -> u64 { hash_string(self) } }
impl<T: DefaultHash + ?Sized> DefaultHash for &T {
    fn default_hash(&self) -> u64 { (**self).default_hash() }
}
/// Pointer hash: low bits are often zero, so shift them away.
pub fn hash_pointer<T>(ptr: *const T) -> u64 { (ptr as usize >> 4) as u64 }
impl<T> DefaultHash for *const T {
    fn default_hash(&self) -> u64 { hash_pointer(*self) }
}
impl<T> DefaultHash for *mut T {
    fn default_hash(&self) -> u64 { hash_pointer(*self as *const T) }
}
impl<T: DefaultHash> DefaultHash for Box<T> {
    fn default_hash(&self) -> u64 { hash_pointer(&**self as *const T) }
}
impl<T: DefaultHash> DefaultHash for std::rc::Rc<T> {
    fn default_hash(&self) -> u64 { hash_pointer(&**self as *const T) }
}
impl<T: DefaultHash> DefaultHash for std::sync::Arc<T> {
    fn default_hash(&self) -> u64 { hash_pointer(&**self as *const T) }
}

/// Factors used to combine hashes of tuple/pair elements.
pub const DEFAULT_HASH_FACTORS: [u64; 5] =
    [19349669, 83492791, 3632623, 8789800933, 7235126189];

/// Combine the hash of `v` with up to five more values, upstream-style:
/// `hash(v) ^ (factor[0]*hash(a) ^ factor[1]*hash(b) ^ ...)`.
pub fn get_default_hash<T: DefaultHash>(v: &T, rest: &[u64]) -> u64 {
    assert!(rest.len() <= DEFAULT_HASH_FACTORS.len());
    let mut hash = v.default_hash();
    for (i, h) in rest.iter().enumerate() {
        hash ^= DEFAULT_HASH_FACTORS[i].wrapping_mul(*h);
    }
    hash
}
impl<A: DefaultHash, B: DefaultHash> DefaultHash for (A, B) {
    fn default_hash(&self) -> u64 {
        get_default_hash(&self.0, &[self.1.default_hash()])
    }
}
impl<A: DefaultHash, B: DefaultHash, C: DefaultHash> DefaultHash for (A, B, C) {
    fn default_hash(&self) -> u64 {
        get_default_hash(&self.0, &[self.1.default_hash(), self.2.default_hash()])
    }
}
/// Hash a function pointer by address.
pub fn hash_function_pointer<F>(f: F) -> u64
where F: Copy {
    let addr = unsafe { std::mem::transmute_copy::<F, usize>(&f) };
    hash_pointer(addr as *const u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_hashes() {
        assert_eq!(42i32.default_hash(), 42);
        assert_eq!((-1i32).default_hash(), u64::MAX);
        assert_eq!(true.default_hash(), 1298191);
        assert_eq!(false.default_hash(), 0);
        assert_eq!((-0.0f32).default_hash(), 0.0f32.default_hash());
        assert_eq!(hash_string(""), 5381);
        assert_eq!(hash_string("a"), 5381 * 33 + 97);
        assert_eq!(String::from("abc").default_hash(), "abc".default_hash());
        // Pair: hash(1) ^ 19349669 * hash(2)
        assert_eq!((1i32, 2i32).default_hash(), 1 ^ 19349669u64.wrapping_mul(2));
        assert_eq!(hash_pointer(0x1000usize as *const u8), 0x100);
    }
}
