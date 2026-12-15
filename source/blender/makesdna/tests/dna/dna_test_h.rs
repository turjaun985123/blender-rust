// Rust port of upstream `source/blender/makesdna/tests/dna/dna_test.h`.
//
// DNA definitions used only by the makesdna test. Layout is part of
// the contract (`.blend` serialization), so every struct is
// `#[repr(C)]`, field order and explicit `_pad` members are kept, and
// sizes/offsets are asserted in the tests below.

use std::ffi::c_void;

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/tests/dna/dna_test.h";
pub const ORIGINAL_LINES: usize = 79;
pub const STATUS: &str = "written";

/// Forward-declared upstream; opaque here.
#[repr(C)]
#[derive(Debug)]
pub struct Library {
    _private: [u8; 0],
}

/// Marked with `# #` upstream, so it is skipped from SDNA entirely.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimeStruct {
    pub foo: i32,
}

/// True when a struct is excluded from SDNA by the `# #` marker.
pub const RUNTIME_STRUCT_SKIPPED_FROM_SDNA: bool = true;

/// Must exist for an SDNA blob to be considered valid: the reader
/// derives the file pointer size as half of this struct's size.
/// Member ids are `first_`/`last_` in source, stored as `first`/`last`.
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase {
    pub first_: *mut c_void,
    pub last_: *mut c_void,
}

/// `MAX_ID_NAME` in the original member comment.
pub const MAX_ID_NAME: usize = 258;

#[repr(C)]
#[derive(Copy, Debug)]
pub struct TestStruct {
    pub next: *mut c_void,
    pub prev: *mut c_void,
    /// `char name[258]`; C `char` is signed on the target platforms.
    pub name: [i8; MAX_ID_NAME],
    pub flag: i16,
    pub _pad1: i32,
    pub some_list: ListBase,
    pub tag: i32,
    pub _pad2: i32,
}

impl Default for TestStruct {
    fn default() -> Self {
        Self {
            next: std::ptr::null_mut(),
            prev: std::ptr::null_mut(),
            name: [0; MAX_ID_NAME],
            flag: 0,
            _pad1: 0,
            some_list: ListBase::default(),
            tag: 0,
            _pad2: 0,
        }
    }
}

/// C++ `int2`/`float3`/`float4x4` members. In SDNA these become
/// `int my_int2[2]`, `float my_float3[3]`, `float my_matrix[4][4]`;
/// the matrix type is 16-byte aligned, hence `_pad` before it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StructWithVectorMatrixTypes {
    pub my_int2: [i32; 2],
    pub my_float3: [f32; 3],
    pub _pad: [f32; 3],
    pub my_matrix: [[f32; 4]; 4],
}

#[repr(i8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum8 {
    #[default]
    A = 0,
    B = 1,
}

#[repr(i16)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum16 {
    #[default]
    TestEnum16A = 0,
    TestEnum16B = 1,
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestEnum32 {
    #[default]
    A = 0,
    B = 1,
}

/// Enum members are stored in SDNA under their underlying integer
/// types (`int8_t`, `short`, `int`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StructWithEnumMembers {
    pub my_enum8: TestEnum8,
    pub _pad0: i8,
    pub my_enum16: TestEnum16,
    pub my_enum32: TestEnum32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn enum_underlying_sizes_and_values() {
        assert_eq!(size_of::<TestEnum8>(), 1);
        assert_eq!(size_of::<TestEnum16>(), 2);
        assert_eq!(size_of::<TestEnum32>(), 4);
        assert_eq!(TestEnum8::B as i8, 1);
        assert_eq!(TestEnum16::TestEnum16B as i16, 1);
        assert_eq!(TestEnum32::B as i32, 1);
    }

    #[test]
    fn list_base_is_two_pointers() {
        assert_eq!(size_of::<ListBase>(), 2 * size_of::<*mut c_void>());
        assert_eq!(offset_of!(ListBase, last_), size_of::<*mut c_void>());
    }

    #[test]
    fn test_struct_layout_64_bit() {
        // Offsets asserted for the 64-bit layout the test targets.
        if size_of::<*mut c_void>() == 8 {
            assert_eq!(offset_of!(TestStruct, next), 0);
            assert_eq!(offset_of!(TestStruct, prev), 8);
            assert_eq!(offset_of!(TestStruct, name), 16);
            assert_eq!(offset_of!(TestStruct, flag), 274);
            assert_eq!(offset_of!(TestStruct, _pad1), 276);
            assert_eq!(offset_of!(TestStruct, some_list), 280);
            assert_eq!(offset_of!(TestStruct, tag), 296);
            assert_eq!(size_of::<TestStruct>(), 304);
        }
    }

    #[test]
    fn vector_matrix_and_enum_layout() {
        assert_eq!(offset_of!(StructWithVectorMatrixTypes, my_int2), 0);
        assert_eq!(offset_of!(StructWithVectorMatrixTypes, my_float3), 8);
        assert_eq!(offset_of!(StructWithVectorMatrixTypes, my_matrix), 32);
        assert_eq!(size_of::<StructWithVectorMatrixTypes>(), 96);
        // The C++ matrix type itself is 16-byte aligned; the explicit
        // `_pad[3]` places the member on that boundary.
        assert_eq!(offset_of!(StructWithVectorMatrixTypes, my_matrix) % 16, 0);

        assert_eq!(offset_of!(StructWithEnumMembers, my_enum8), 0);
        assert_eq!(offset_of!(StructWithEnumMembers, my_enum16), 2);
        assert_eq!(offset_of!(StructWithEnumMembers, my_enum32), 4);
        assert_eq!(size_of::<StructWithEnumMembers>(), 8);
        assert_eq!(align_of::<StructWithEnumMembers>(), 4);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl Clone for TestStruct {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, name: self.name.clone(), flag: self.flag.clone(), _pad1: self._pad1.clone(), some_list: self.some_list.clone(), tag: self.tag.clone(), _pad2: self._pad2.clone() }
    }
}
impl PartialEq for TestStruct {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.name == other.name && self.flag == other.flag && self._pad1 == other._pad1 && self.some_list == other.some_list && self.tag == other.tag && self._pad2 == other._pad2
    }
}
