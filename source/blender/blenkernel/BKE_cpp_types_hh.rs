//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_cpp_types.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! `BKE_cpp_types_init`: registers blenkernel's C++ types (geometry
//! attribute types etc.) with the global type registry at startup.
/// Here: an idempotent registry of the type names blenkernel provides.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_cpp_types.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeSet;
use std::sync::Mutex;

#[derive(Clone, Debug, Default)]
pub struct CppTypeRegistry { types: BTreeSet<&'static str>, initialized: bool }
impl CppTypeRegistry {
    pub fn register(&mut self, name: &'static str) -> bool { self.types.insert(name) }
    pub fn contains(&self, name: &str) -> bool { self.types.contains(name) }
    pub fn len(&self) -> usize { self.types.len() }
    pub fn is_empty(&self) -> bool { self.types.is_empty() }
    pub fn names(&self) -> Vec<&'static str> { self.types.iter().copied().collect() }
}

/// Types blenkernel registers (attribute value types used across
/// geometry, curves, grease pencil and simulation data).
pub const BKE_CPP_TYPES: &[&str] = &[
    "bool", "int32_t", "float", "float2", "float3", "float4",
    "ColorGeometry4f", "ColorGeometry4b", "int8_t", "int16_t",
    "float4x4", "Quaternion", "StringRef",
];

static REGISTRY: Mutex<Option<CppTypeRegistry>> = Mutex::new(None);

/// Idempotent, like upstream: safe to call more than once.
pub fn cpp_types_init() -> usize {
    let mut guard = REGISTRY.lock().unwrap();
    let registry = guard.get_or_insert_with(CppTypeRegistry::default);
    if !registry.initialized {
        for name in BKE_CPP_TYPES { registry.register(name); }
        registry.initialized = true;
    }
    registry.len()
}
pub fn cpp_type_is_registered(name: &str) -> bool {
    cpp_types_init();
    REGISTRY.lock().unwrap().as_ref().map_or(false, |r| r.contains(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_idempotent() {
        assert_eq!(cpp_types_init(), BKE_CPP_TYPES.len());
        assert_eq!(cpp_types_init(), BKE_CPP_TYPES.len());
        assert!(cpp_type_is_registered("float3"));
        assert!(!cpp_type_is_registered("nope"));
    }
}
