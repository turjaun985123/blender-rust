//! Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_key.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_key.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Heterogeneous keys usable in one set/map via dynamic dispatch.
use std::any::Any;
use std::hash::{Hash, Hasher};

pub trait GenericKey {
    fn hash(&self) -> u64;
    /// Usually involves a downcast to check the other key has the same type.
    fn equal_to(&self, other: &dyn GenericKey) -> bool;
    /// Convert to a heap-allocated version that can be stored safely.
    fn to_storable(&self) -> Box<dyn GenericKey>;
    fn as_any(&self) -> &dyn Any;
}
/// Equality with upstream's symmetry assertion (debug builds).
pub fn generic_key_eq(a: &dyn GenericKey, b: &dyn GenericKey) -> bool {
    let equal = a.equal_to(b);
    debug_assert_eq!(equal, b.equal_to(a));
    equal
}
fn hash_of<T: Hash>(v: &T) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h); h.finish()
}
macro_rules! impl_key { ($name:ident, $t:ty) => {
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct $name(pub $t);
    impl GenericKey for $name {
        fn hash(&self) -> u64 { hash_of(&self.0) }
        fn equal_to(&self, other: &dyn GenericKey) -> bool {
            other.as_any().downcast_ref::<$name>() == Some(self)
        }
        fn to_storable(&self) -> Box<dyn GenericKey> { Box::new(self.clone()) }
        fn as_any(&self) -> &dyn Any { self }
    }
} }
impl_key!(StringKey, String);
impl_key!(IntKey, i64);
impl_key!(BytesKey, Vec<u8>);
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn heterogeneous() {
        let a = StringKey("x".into());
        let b = a.to_storable();
        assert!(generic_key_eq(&a, &*b));
        assert!(!generic_key_eq(&a, &IntKey(1)));
    }
}
