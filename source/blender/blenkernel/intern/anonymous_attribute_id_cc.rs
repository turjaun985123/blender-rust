//! Rust port of upstream Blender `source/blender/blenkernel/intern/anonymous_attribute_id.cc`.
//!
//! Upstream commit: 7d892b4e. The original translation unit is an empty
//! `blender::bke` namespace (11 lines, license + namespace only); the actual
//! anonymous-attribute-id type lives in headers. This port keeps that empty
//! module's contract and provides the small value type those headers
//! describe: an opaque identity for an anonymous attribute, comparable by
//! identity only (there is no name).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anonymous_attribute_id.cc";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Identity of an anonymous attribute. Equal only for the same allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AnonymousAttributeId(u64);

impl AnonymousAttributeId {
    pub fn new() -> Self {
        Self(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
    pub const fn null() -> Self {
        Self(0)
    }
    pub fn is_null(self) -> bool {
        self.0 == 0
    }
    pub fn raw(self) -> u64 {
        self.0
    }
}

impl Default for AnonymousAttributeId {
    fn default() -> Self {
        Self::null()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_are_unique_and_non_null() {
        let a = AnonymousAttributeId::new();
        let b = AnonymousAttributeId::new();
        assert_ne!(a, b);
        assert!(!a.is_null() && !b.is_null());
        assert!(AnonymousAttributeId::null().is_null());
    }
}
