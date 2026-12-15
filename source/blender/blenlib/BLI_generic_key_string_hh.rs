//! Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_key_string.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_key_string.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

//! `GenericStringKey`: a `GenericKey` wrapping a string. Upstream it
//! may borrow (`value_ref_` into caller storage) until `to_storable`
//! copies it; Rust `Cow` expresses exactly that.

use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Minimal `GenericKey` surface used by this key type.
pub trait GenericKey {
    fn hash(&self) -> u64;
    fn equal_to(&self, other: &dyn GenericKey) -> bool;
    fn to_storable(&self) -> Box<dyn GenericKey>;
    fn as_any(&self) -> &dyn std::any::Any;
}

/// String generic key (`GenericStringKey`, non-movable upstream).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenericStringKey<'a> {
    value: Cow<'a, str>,
}

impl<'a> GenericStringKey<'a> {
    pub fn new(value: &'a str) -> Self {
        Self { value: Cow::Borrowed(value) }
    }
    pub fn owned(value: String) -> Self {
        Self { value: Cow::Owned(value) }
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    /// Owned copy that no longer borrows (`to_storable`).
    pub fn to_storable_key(&self) -> GenericStringKey<'static> {
        GenericStringKey::owned(self.value.clone().into_owned())
    }
}

impl<'a: 'static> GenericKey for GenericStringKey<'a> {
    fn hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.value.hash(&mut h);
        h.finish()
    }
    fn equal_to(&self, other: &dyn GenericKey) -> bool {
        other
            .as_any()
            .downcast_ref::<GenericStringKey<'static>>()
            .is_some_and(|o| self.value == o.value)
    }
    fn to_storable(&self) -> Box<dyn GenericKey> {
        Box::new(self.to_storable_key())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borrow_then_store() {
        let k = GenericStringKey::new("abc");
        let stored = k.to_storable_key();
        assert_eq!(k, GenericStringKey::new("abc"));
        assert!(k.equal_to(&stored));
        assert_eq!(k.hash(), stored.hash());
    }
}
