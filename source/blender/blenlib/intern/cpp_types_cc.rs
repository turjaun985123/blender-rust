//! Rust port of upstream Blender file `source/blender/blenlib/intern/cpp_types.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/cpp_types.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Registration of the basic types. Self-contained descriptor list:
//! math/color types are represented by their component arrays (the
//! dedicated math-type ports own the real types), quaternion carries
//! the identity-default flag, and `String` gets the unique-hash
//! specialisation (hash of its bytes).

use std::any::TypeId;
use std::sync::OnceLock;

pub const FLAG_HASHABLE: u64 = 1 << 0;
pub const FLAG_PRINTABLE: u64 = 1 << 1;
pub const FLAG_EQUALITY_COMPARABLE: u64 = 1 << 2;
pub const FLAG_IDENTITY_DEFAULT_VALUE: u64 = 1 << 3;
pub const FLAG_BASIC_TYPE: u64 =
    FLAG_HASHABLE | FLAG_PRINTABLE | FLAG_EQUALITY_COMPARABLE;

#[derive(Debug, Clone, Copy)]
pub struct RegisteredType {
    pub name: &'static str,
    pub type_id: TypeId,
    pub size: usize,
    pub alignment: usize,
    pub flags: u64,
}

fn entry<T: 'static>(name: &'static str, flags: u64) -> RegisteredType {
    RegisteredType {
        name,
        type_id: TypeId::of::<T>(),
        size: core::mem::size_of::<T>(),
        alignment: core::mem::align_of::<T>(),
        flags,
    }
}

/// `hash_unique_default` specialisation for strings: append raw bytes.
pub fn hash_unique_default_string(value: &str, hash: &mut Vec<u8>) {
    hash.extend_from_slice(value.as_bytes());
}

/// Register all basic types once; returns the registry.
pub fn register_cpp_types() -> &'static [RegisteredType] {
    static REGISTRY: OnceLock<Vec<RegisteredType>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        vec![
            entry::<bool>("bool", FLAG_BASIC_TYPE),
            entry::<f32>("float", FLAG_BASIC_TYPE),
            entry::<[f32; 2]>("float2", FLAG_BASIC_TYPE),
            entry::<[f32; 3]>("float3", FLAG_BASIC_TYPE),
            entry::<[f32; 4]>("float4", FLAG_BASIC_TYPE),
            entry::<[[f32; 4]; 4]>("float4x4", FLAG_BASIC_TYPE),
            entry::<i8>("int8_t", FLAG_BASIC_TYPE),
            entry::<i16>("int16_t", FLAG_BASIC_TYPE),
            entry::<i32>("int32_t", FLAG_BASIC_TYPE),
            entry::<[i16; 2]>("short2", FLAG_BASIC_TYPE),
            entry::<[i32; 2]>("int2", FLAG_BASIC_TYPE),
            entry::<[i32; 3]>("int3", FLAG_BASIC_TYPE),
            entry::<[i32; 4]>("int4", FLAG_BASIC_TYPE),
            entry::<i64>("int64_t", FLAG_BASIC_TYPE),
            entry::<u8>("uint8_t", FLAG_BASIC_TYPE),
            entry::<u16>("uint16_t", FLAG_BASIC_TYPE),
            entry::<u32>("uint32_t", FLAG_BASIC_TYPE),
            entry::<u64>("uint64_t", FLAG_BASIC_TYPE),
            entry::<[f32; 4]>("ColorGeometry4f", FLAG_BASIC_TYPE),
            entry::<[u8; 4]>("ColorGeometry4b", FLAG_BASIC_TYPE),
            entry::<[f32; 4]>(
                "math::Quaternion",
                FLAG_BASIC_TYPE | FLAG_IDENTITY_DEFAULT_VALUE,
            ),
            entry::<String>("std::string", FLAG_BASIC_TYPE),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_contents() {
        let types = register_cpp_types();
        assert_eq!(types.len(), 22);
        assert!(core::ptr::eq(types, register_cpp_types()));
        let quat = types.iter().find(|t| t.name == "math::Quaternion").unwrap();
        assert_ne!(quat.flags & FLAG_IDENTITY_DEFAULT_VALUE, 0);
        let mut hash = Vec::new();
        hash_unique_default_string("abc", &mut hash);
        assert_eq!(hash, b"abc");
    }
}
