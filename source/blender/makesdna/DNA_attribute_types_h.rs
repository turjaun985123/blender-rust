//! Rust port of `source/blender/makesdna/DNA_attribute_types.h` (Blender makesdna DNA definitions).
//!
//! Data definitions only: struct field order, names, types, padding fields,
//! default values and enum/flag values follow the original so layouts stay
//! .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
//! handles (raw pointers for `void *` / `char *`); flag enums with bitwise
//! operators become transparent wrapper structs so combinations are valid
//! values. Neighbour types used by value are duplicated locally; pointer-only
//! neighbours are opaque handles. C++ defaulted copy/constructors from
//! DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_attribute_types.h";
pub const ORIGINAL_LINES: usize = 78;
pub const STATUS: &str = "written-partial: AttributeStorage methods not ported: wrap";


/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AttributeStorageRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ImplicitSharingInfoHandle { pub _opaque: [u8; 0] }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AttributeArray {
    pub data: *mut core::ffi::c_void,
    pub sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub size: i64,
    pub is_single: i8,
    pub _pad: [u8; 7],
}
impl Default for AttributeArray {
    fn default() -> Self {
        Self {
            data: core::ptr::null_mut(),
            sharing_info: None,
            size: 0,
            is_single: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AttributeSingle {
    pub data: *mut core::ffi::c_void,
    pub sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
}
impl Default for AttributeSingle {
    fn default() -> Self {
        Self {
            data: core::ptr::null_mut(),
            sharing_info: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Attribute {
    pub name: *mut core::ffi::c_char,
    pub data_type: i16,
    pub domain: i8,
    pub storage_type: i8,
    pub _pad: [u8; 4],
    pub data: *mut core::ffi::c_void,
}
impl Default for Attribute {
    fn default() -> Self {
        Self {
            name: core::ptr::null_mut(),
            data_type: 0,
            domain: 0,
            storage_type: 0,
            _pad: core::array::from_fn(|_| 0),
            data: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AttributeStorage {
    pub dna_attributes: Option<Box<Attribute>>,
    pub dna_attributes_num: i32,
    pub _pad: [u8; 4],
    pub runtime: Option<Box<AttributeStorageRuntime>>,
}
impl Default for AttributeStorage {
    fn default() -> Self {
        Self {
            dna_attributes: None,
            dna_attributes_num: 0,
            _pad: core::array::from_fn(|_| 0),
            runtime: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<AttributeArray>(), 32, "AttributeArray");
        assert_eq!(core::mem::size_of::<AttributeSingle>(), 16, "AttributeSingle");
        assert_eq!(core::mem::size_of::<Attribute>(), 24, "Attribute");
        assert_eq!(core::mem::size_of::<AttributeStorage>(), 24, "AttributeStorage");
    }
    #[test] fn struct_defaults() {
        assert_eq!(AttributeArray::default().size, 0);
        assert_eq!(Attribute::default().data_type, 0);
        assert_eq!(AttributeStorage::default().dna_attributes_num, 0);
    }
}
