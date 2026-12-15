//! Rust port of `source/blender/makesdna/DNA_genfile.h`.
//!
//! This header declares the SDNA (struct DNA) machinery used by the
//! .blend file reader/writer: the primitive type tags, the built-in
//! type table, and the functions that decode, compare, look up and
//! reconstruct structs from an encoded SDNA block. The implementations
//! live in the corresponding .cc file, so here the declarations are
//! represented faithfully as data definitions plus function-pointer
//! type aliases with the same signatures; `DNAstr`/`DNAlen` (the
//! prebuilt SDNA blob for the current Blender version, generated at
//! build time) are represented by the `CurrentSdna` descriptor a
//! provider fills in.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_genfile.h";
pub const ORIGINAL_LINES: usize = 286;
pub const STATUS: &str = "written-partial: function bodies live in dna_genfile.cc (not this header) and are represented by signature type aliases; SDNA and DNA_ReconstructInfo internals are defined in intern/dna_utils.h and are opaque here; DNAstr/DNAlen build-generated blob represented by CurrentSdna descriptor; Vector/MutableSpan return/parameter types represented by raw pointer+length pairs";

/// Borrowed string view with the same layout as the C++ string
/// reference types used in these signatures (data pointer + length).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StringRef {
    pub data_: *const i8,
    pub size_: i64,
}

impl StringRef {
    pub const fn from_static(s: &'static str) -> Self {
        Self {
            data_: s.as_ptr() as *const i8,
            size_: s.len() as i64,
        }
    }
}

impl Default for StringRef {
    fn default() -> Self {
        Self {
            data_: core::ptr::null(),
            size_: 0,
        }
    }
}

/// Null-terminated variant of `StringRef`; same layout, with the
/// guarantee that `data_` points at a NUL-terminated string.
pub type StringRefNull = StringRef;

/// Primitive (non-struct, non-pointer/array) SDNA type tags.
/// Endianness-sensitive historical values: do not renumber. Tags 5
/// and 6 were the deprecated long/ulong and remain as placeholders so
/// indices stay aligned with the built-in type table.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSDNA_Type(pub i32);

impl eSDNA_Type {
    pub const SDNA_TYPE_CHAR: Self = Self(0);
    pub const SDNA_TYPE_UCHAR: Self = Self(1);
    pub const SDNA_TYPE_SHORT: Self = Self(2);
    pub const SDNA_TYPE_USHORT: Self = Self(3);
    pub const SDNA_TYPE_INT: Self = Self(4);
    pub const SDNA_TYPE_FLOAT: Self = Self(7);
    pub const SDNA_TYPE_DOUBLE: Self = Self(8);
    pub const SDNA_TYPE_INT64: Self = Self(9);
    pub const SDNA_TYPE_UINT64: Self = Self(10);
    pub const SDNA_TYPE_VOID: Self = Self(11);
    pub const SDNA_TYPE_INT8: Self = Self(12);
    /// Untyped raw byte buffers; also covers the raw data types above.
    pub const SDNA_TYPE_RAW_DATA: Self = Self(13);

    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }
    pub const fn to_raw(self) -> i32 {
        self.0
    }
}

pub const SDNA_TYPE_CHAR: eSDNA_Type = eSDNA_Type::SDNA_TYPE_CHAR;
pub const SDNA_TYPE_UCHAR: eSDNA_Type = eSDNA_Type::SDNA_TYPE_UCHAR;
pub const SDNA_TYPE_SHORT: eSDNA_Type = eSDNA_Type::SDNA_TYPE_SHORT;
pub const SDNA_TYPE_USHORT: eSDNA_Type = eSDNA_Type::SDNA_TYPE_USHORT;
pub const SDNA_TYPE_INT: eSDNA_Type = eSDNA_Type::SDNA_TYPE_INT;
pub const SDNA_TYPE_FLOAT: eSDNA_Type = eSDNA_Type::SDNA_TYPE_FLOAT;
pub const SDNA_TYPE_DOUBLE: eSDNA_Type = eSDNA_Type::SDNA_TYPE_DOUBLE;
pub const SDNA_TYPE_INT64: eSDNA_Type = eSDNA_Type::SDNA_TYPE_INT64;
pub const SDNA_TYPE_UINT64: eSDNA_Type = eSDNA_Type::SDNA_TYPE_UINT64;
pub const SDNA_TYPE_VOID: eSDNA_Type = eSDNA_Type::SDNA_TYPE_VOID;
pub const SDNA_TYPE_INT8: eSDNA_Type = eSDNA_Type::SDNA_TYPE_INT8;
pub const SDNA_TYPE_RAW_DATA: eSDNA_Type = eSDNA_Type::SDNA_TYPE_RAW_DATA;

/// One built-in SDNA type: its name as written in DNA headers, its
/// size in bytes, and its `eSDNA_Type` index.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SdnaBuiltinType {
    pub name: StringRefNull,
    pub size: i16,
    pub type_index: i32,
}

impl Default for SdnaBuiltinType {
    fn default() -> Self {
        Self {
            name: StringRef::default(),
            size: 0,
            type_index: 0,
        }
    }
}

/// All built-in types, in `eSDNA_Type` order. The long/ulong entries
/// are placeholders keeping indices aligned; their size is the int
/// size because DNA treats them as int. Sizes must agree with the
/// element-size function declared below.
pub const BUILTIN_SDNA_TYPES: [SdnaBuiltinType; 13] = [
    SdnaBuiltinType { name: StringRef::from_static("char"), size: 1, type_index: 0 },
    SdnaBuiltinType { name: StringRef::from_static("uchar"), size: 1, type_index: 1 },
    SdnaBuiltinType { name: StringRef::from_static("short"), size: 2, type_index: 2 },
    SdnaBuiltinType { name: StringRef::from_static("ushort"), size: 2, type_index: 3 },
    SdnaBuiltinType { name: StringRef::from_static("int"), size: 4, type_index: 4 },
    SdnaBuiltinType { name: StringRef::from_static("long"), size: 4, type_index: 5 },
    SdnaBuiltinType { name: StringRef::from_static("ulong"), size: 4, type_index: 6 },
    SdnaBuiltinType { name: StringRef::from_static("float"), size: 4, type_index: 7 },
    SdnaBuiltinType { name: StringRef::from_static("double"), size: 8, type_index: 8 },
    SdnaBuiltinType { name: StringRef::from_static("int64_t"), size: 8, type_index: 9 },
    SdnaBuiltinType { name: StringRef::from_static("uint64_t"), size: 8, type_index: 10 },
    SdnaBuiltinType { name: StringRef::from_static("void"), size: 0, type_index: 11 },
    SdnaBuiltinType { name: StringRef::from_static("int8_t"), size: 1, type_index: 12 },
];

/// How a struct in an old SDNA compares to the current one, used by
/// reconstruction and compare-flag computation.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSDNA_StructCompare(pub i32);

impl eSDNA_StructCompare {
    /// Struct disappeared; its values will not be loaded.
    pub const SDNA_CMP_REMOVED: Self = Self(0);
    /// Struct is identical; loadable by straight memory copy.
    pub const SDNA_CMP_EQUAL: Self = Self(1);
    /// Struct differs; needs field-by-field conversion.
    pub const SDNA_CMP_NOT_EQUAL: Self = Self(2);
    /// Temporary state while compare flags are being computed.
    pub const SDNA_CMP_UNKNOWN: Self = Self(3);

    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }
    pub const fn to_raw(self) -> i32 {
        self.0
    }
}

pub const SDNA_CMP_REMOVED: eSDNA_StructCompare = eSDNA_StructCompare::SDNA_CMP_REMOVED;
pub const SDNA_CMP_EQUAL: eSDNA_StructCompare = eSDNA_StructCompare::SDNA_CMP_EQUAL;
pub const SDNA_CMP_NOT_EQUAL: eSDNA_StructCompare = eSDNA_StructCompare::SDNA_CMP_NOT_EQUAL;
pub const SDNA_CMP_UNKNOWN: eSDNA_StructCompare = eSDNA_StructCompare::SDNA_CMP_UNKNOWN;

/// Decoded SDNA structure. Internals are defined outside this header.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SDNA {
    pub _opaque: [usize; 0],
}

/// Preprocessed reconstruction plan between two SDNA versions.
/// Internals are defined outside this header.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DNA_ReconstructInfo {
    pub _opaque: [usize; 0],
}

/// Descriptor for the prebuilt SDNA blob of the current version
/// (the `DNAstr` byte array and its `DNAlen` length in C++).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentSdna {
    pub data: *const u8,
    pub len: i32,
}

// Function declarations from the header, as signature aliases. The
// implementations are in the SDNA generation/loading source file.

/// Decode an encoded SDNA block into an `SDNA` (owned by the caller;
/// null on failure, with `r_error_message` set when provided).
pub type DNA_sdna_from_data_fn = unsafe extern "C" fn(
    data: *const core::ffi::c_void,
    data_len: i32,
    data_alloc: bool,
    do_alias: bool,
    r_error_message: *mut *const i8,
) -> *mut SDNA;

/// Access the current Blender version's SDNA.
pub type DNA_sdna_current_get_fn = unsafe extern "C" fn() -> *const SDNA;

/// Encode a compact SDNA blob containing only the structs flagged in
/// `structs_to_write` (length `structs_to_write_len`); the flag array
/// may be extended in place when more structs must be included for
/// the result to be valid. Returns the encoded bytes as a
/// pointer+length pair the caller owns.
pub type DNA_sdna_encode_subset_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    structs_to_write: *mut bool,
    structs_to_write_len: i64,
    r_len: *mut i64,
) -> *mut u8;

/// Preprocess how structs in `newsdna` are reconstructed from
/// `oldsdna`, given per-struct compare flags.
pub type DNA_reconstruct_info_create_fn = unsafe extern "C" fn(
    oldsdna: *const SDNA,
    newsdna: *const SDNA,
    compare_flags: *const i8,
) -> *mut DNA_ReconstructInfo;

pub type DNA_reconstruct_info_free_fn =
    unsafe extern "C" fn(reconstruct_info: *mut DNA_ReconstructInfo);

/// Struct index lookup by (aliased) name, with a caller-kept cache
/// of the last found index (initialise to `u32::MAX`); -1 on failure.
pub type DNA_struct_find_index_with_alias_ex_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    str_: StringRef,
    struct_index_last: *mut u32,
) -> i32;

/// Same lookup without alias resolution.
pub type DNA_struct_find_index_without_alias_ex_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    str_: StringRef,
    struct_index_last: *mut u32,
) -> i32;

/// Index of the struct with this (aliased) name, or -1. The type may
/// have no members in the SDNA if it was unused when written.
pub type DNA_struct_find_with_alias_fn =
    unsafe extern "C" fn(sdna: *const SDNA, str_: StringRef) -> i32;

pub type DNA_struct_find_index_without_alias_fn =
    unsafe extern "C" fn(sdna: *const SDNA, str_: StringRef) -> i32;

/// Byte flags, one per struct in `oldsdna`, describing how each
/// compares to `newsdna` (see `eSDNA_StructCompare`).
pub type DNA_struct_get_compareflags_fn =
    unsafe extern "C" fn(oldsdna: *const SDNA, newsdna: *const SDNA) -> *const i8;

/// Reconstruct `blocks` elements of an old struct into current
/// layout; returns an allocation the caller owns, with its byte size
/// in `r_alloc_size` when provided.
pub type DNA_struct_reconstruct_fn = unsafe extern "C" fn(
    reconstruct_info: *const DNA_ReconstructInfo,
    old_struct_index: i32,
    blocks: i32,
    old_blocks: *const core::ffi::c_void,
    alloc_name: *const i8,
    r_alloc_size: *mut i64,
) -> *mut core::ffi::c_void;

/// Offset of the named member of the named type in the named struct,
/// or -1 on failure (non-aliased names; prefer the alias version).
pub type DNA_struct_member_offset_by_name_without_alias_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    stype: StringRef,
    vartype: StringRef,
    name: StringRef,
) -> i32;

/// Offset of the named member, resolving type/member aliases.
pub type DNA_struct_member_offset_by_name_with_alias_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    stype: StringRef,
    vartype: StringRef,
    name: StringRef,
) -> i32;

/// Size in bytes of a struct member, given its type index and member
/// index (the latter carries pointer/array information).
pub type DNA_struct_member_size_fn =
    unsafe extern "C" fn(sdna: *const SDNA, type_: i16, member_index: i16) -> i32;

/// Size in bytes of a primitive SDNA type.
pub type DNA_elem_type_size_fn = unsafe extern "C" fn(elem_nr: eSDNA_Type) -> i32;

/// Size in bytes of the struct at `struct_index`.
pub type DNA_struct_size_fn =
    unsafe extern "C" fn(sdna: *const SDNA, struct_index: i32) -> i32;

/// Alignment to use when allocating memory for the struct.
pub type DNA_struct_alignment_fn =
    unsafe extern "C" fn(sdna: *const SDNA, struct_index: i32) -> i32;

/// Current (alias) type name of the struct at `struct_index`.
pub type DNA_struct_identifier_fn =
    unsafe extern "C" fn(sdna: *mut SDNA, struct_index: i32) -> StringRef;

/// Rename a struct type in the SDNA. Deprecated; only for versioning
/// renames from early 2.80 development.
pub type DNA_sdna_patch_struct_by_name_fn = unsafe extern "C" fn(
    sdna: *mut SDNA,
    old_type_name: StringRef,
    new_type_name: StringRef,
) -> bool;

/// Rename a struct member in the SDNA, preserving surrounding
/// pointer/array syntax. Deprecated, like the struct rename above.
pub type DNA_sdna_patch_struct_member_by_name_fn = unsafe extern "C" fn(
    sdna: *mut SDNA,
    type_name: StringRef,
    old_member_name: StringRef,
    new_member_name: StringRef,
) -> bool;

/// Build the alias lookup data for an SDNA.
pub type DNA_sdna_alias_data_ensure_fn = unsafe extern "C" fn(sdna: *mut SDNA);

/// Build only the struct alias map (enough for struct lookups).
pub type DNA_sdna_alias_data_ensure_structs_map_fn = unsafe extern "C" fn(sdna: *mut SDNA);

// Legacy versioning conveniences. These check the SDNA written into
// .blend files, which may be partial, so they are unreliable in new
// code; they are kept because versioning code still spells them.

pub type DNA_struct_exists_with_alias_fn =
    unsafe extern "C" fn(sdna: *const SDNA, str_: StringRef) -> bool;
pub type DNA_struct_exists_without_alias_fn =
    unsafe extern "C" fn(sdna: *const SDNA, stype: StringRef) -> bool;
pub type DNA_struct_member_exists_with_alias_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    stype: StringRef,
    vartype: StringRef,
    name: StringRef,
) -> bool;
pub type DNA_struct_member_exists_without_alias_fn = unsafe extern "C" fn(
    sdna: *const SDNA,
    stype: StringRef,
    vartype: StringRef,
    name: StringRef,
) -> bool;

/// Equivalent of the legacy `DNA_struct_exists` macro: whether the
/// aliased struct lookup finds `str_`.
pub fn dna_struct_exists(
    find_with_alias: DNA_struct_find_with_alias_fn,
    sdna: *const SDNA,
    str_: StringRef,
) -> bool {
    // SAFETY: the caller supplies the real lookup function and a
    // valid SDNA pointer, exactly as the macro required.
    unsafe { find_with_alias(sdna, str_) != -1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_table_aligns_with_type_tags() {
        assert_eq!(BUILTIN_SDNA_TYPES.len(), 13);
        for (i, entry) in BUILTIN_SDNA_TYPES.iter().enumerate() {
            assert_eq!(entry.type_index, i as i32);
        }
        assert_eq!(BUILTIN_SDNA_TYPES[SDNA_TYPE_FLOAT.to_raw() as usize].size, 4);
        assert_eq!(BUILTIN_SDNA_TYPES[SDNA_TYPE_DOUBLE.to_raw() as usize].size, 8);
        assert_eq!(BUILTIN_SDNA_TYPES[SDNA_TYPE_VOID.to_raw() as usize].size, 0);
        assert_eq!(SDNA_TYPE_RAW_DATA.to_raw(), 13);
    }

    #[test]
    fn compare_flag_values() {
        assert_eq!(SDNA_CMP_REMOVED.to_raw(), 0);
        assert_eq!(SDNA_CMP_EQUAL.to_raw(), 1);
        assert_eq!(SDNA_CMP_NOT_EQUAL.to_raw(), 2);
        assert_eq!(SDNA_CMP_UNKNOWN.to_raw(), 3);
    }

    #[test]
    fn string_ref_layout_is_pointer_plus_length() {
        assert_eq!(
            core::mem::size_of::<StringRef>(),
            core::mem::size_of::<usize>() + 8
        );
        let r = StringRef::from_static("Mesh");
        assert_eq!(r.size_, 4);
    }
}
