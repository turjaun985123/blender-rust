// Rust port of Blender's `source/blender/makesdna/DNA_packedFile_types.h` (DNA data definitions).
//
// Field order and the explicit `_pad*` members mirror the C++ structs
// exactly: DNA layout is part of the .blend file format, so these types
// are `#[repr(C)]` and padding is preserved rather than recomputed.
// Pointer fields stay raw pointers (non-owning, as in DNA; null by
// default), char buffers stay fixed-size `[i8; N]` arrays, and C++
// flag/plain enums become transparent newtypes over their DNA integer
// type so flag combinations and values read from older files remain
// representable. Neighbour types used by value are duplicated locally
// (marked as such) until module wiring dedupes them; pointer-only
// neighbours are opaque. Deprecated DNA members kept under
// `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_packedFile_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;

/// Conversion status of this file.
pub const STATUS: &str = "written";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ImplicitSharingInfoHandle {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_packedFile_types.h

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PackedFile {
    pub size: i32,
    pub seek: i32,
    pub data: *const core::ffi::c_void,
    pub sharing_info: *const ImplicitSharingInfoHandle,
}
impl Default for PackedFile {
    fn default() -> Self {
        Self {
            size: 0,
            seek: 0,
            data: core::ptr::null(),
            sharing_info: core::ptr::null(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        let _ = PackedFile::default();
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for PackedFile {
    fn clone(&self) -> Self {
        Self { size: self.size.clone(), seek: self.seek.clone(), data: self.data, sharing_info: self.sharing_info.clone() }
    }
}
impl PartialEq for PackedFile {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.seek == other.seek && self.data == other.data && self.sharing_info == other.sharing_info
    }
}
