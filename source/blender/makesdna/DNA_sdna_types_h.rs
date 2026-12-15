//! Rust port of Blender's `source/blender/makesdna/DNA_sdna_types.h`.
//!
//! These types describe the SDNA reflection data stored in a .blend file:
//! type names and sizes, struct definitions, and member names. The two
//! small view structs keep their exact C++ layout (`#[repr(C)]`, including
//! the flexible array member). The owning `SDNA` container maps Blender's
//! `Array`/`Vector`/`Map`/`StringRef` onto `Vec`/`HashMap`/`&'static str`;
//! in C++ the string views borrow from the encoded data buffer, so the
//! `'static` here is a lifetime erasure the caller must honour by keeping
//! the buffer alive (see `SDNA::data`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_sdna_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 143;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: SDNA destructor frees MEM-allocated data in C++; here only data installed via SDNA::set_owned_data is freed on drop, and StringRef lifetimes are erased to 'static";

use std::collections::HashMap;

/// Struct index representing type-less raw byte buffers. Historical
/// read/write code assumes this is 0, so it must stay 0.
pub const SDNA_RAW_DATA_STRUCT_INDEX: i32 = 0;

/// One member of an SDNA struct: indices into `SDNA::types` and
/// `SDNA::members`. This is a convenience view over raw SDNA data and must
/// not change layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
#[allow(non_camel_case_types)]
pub struct SDNA_StructMember {
    pub type_index: i16,
    pub member_index: i16,
}

/// Header of one SDNA struct definition, followed in memory by
/// `members_num` [`SDNA_StructMember`] entries (a flexible array member in
/// C++). This is a convenience view over raw SDNA data and must not change
/// layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
#[allow(non_camel_case_types)]
pub struct SDNA_Struct {
    pub type_index: i16,
    pub members_num: i16,
    /// Flexible array member: zero-length here, elements live in the
    /// allocation trailing this struct.
    pub members: [SDNA_StructMember; 0],
}

impl SDNA_Struct {
    /// View the trailing member array.
    ///
    /// # Safety
    /// `self` must point into an SDNA data buffer where `members_num`
    /// valid [`SDNA_StructMember`] entries immediately follow this header,
    /// exactly as laid out by the .blend SDNA encoding.
    pub unsafe fn members_slice(&self) -> &[SDNA_StructMember] {
        // SAFETY: guaranteed by the caller's contract above; the entries
        // are plain data with the same layout as in the encoded buffer.
        unsafe {
            core::slice::from_raw_parts(
                core::ptr::addr_of!(self.members).cast::<SDNA_StructMember>(),
                self.members_num.max(0) as usize,
            )
        }
    }
}

/// Minimal bump arena standing in for Blender's `LinearAllocator<>`, used
/// for temporary memory during DNA version patching. Allocations are
/// handed out from owned chunks and freed together with the arena.
#[derive(Debug, Default)]
pub struct LinearAllocator {
    chunks: Vec<Vec<u8>>,
    used_in_last: usize,
}

impl LinearAllocator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocate `size` zeroed bytes with the given alignment (a power of
    /// two). The returned pointer stays valid until the arena is dropped
    /// or cleared; it must not be freed individually.
    pub fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
        let alignment = alignment.max(1);
        if let Some(last) = self.chunks.last_mut() {
            let base = last.as_ptr() as usize;
            let start = (base + self.used_in_last).next_multiple_of(alignment) - base;
            if start + size <= last.len() {
                self.used_in_last = start + size;
                // SAFETY: start..start+size is inside the owned chunk and
                // was zero-initialised when the chunk was created; chunks
                // are never reallocated after creation, so the pointer is
                // stable for the arena's lifetime.
                return unsafe { last.as_mut_ptr().add(start) };
            }
        }
        let capacity = (size + alignment).max(4096);
        self.chunks.push(vec![0u8; capacity]);
        self.used_in_last = 0;
        self.allocate(size, alignment)
    }

    /// Forget all allocations, keeping the chunks for reuse.
    pub fn clear(&mut self) {
        for chunk in &mut self.chunks {
            chunk.fill(0);
        }
        self.used_in_last = 0;
    }
}

/// Runtime alias view of the SDNA data, lazily built when type/member
/// renaming is done. Aligned with the corresponding `SDNA` arrays; entries
/// are the same strings when unchanged.
#[derive(Clone, Debug, Default)]
pub struct SdnaAlias {
    pub types: Vec<&'static str>,
    pub members: Vec<&'static str>,
    pub types_to_structs_map: HashMap<&'static str, i32>,
}

/// The decoded SDNA reflection data for one .blend file (or for the
/// current build).
#[derive(Debug, Default)]
#[allow(non_camel_case_types)]
pub struct SDNA {
    /// The encoded data: a full copy when `data_alloc` is set, otherwise
    /// borrowed memory owned by the caller.
    pub data: *const i8,
    /// Length of `data` in bytes.
    pub data_size: i32,
    pub data_alloc: bool,

    /// Size of a pointer in the file this SDNA came from, in bytes.
    pub pointer_size: i32,

    /// Number of known types (basic and struct types). Not kept in sync
    /// with `structs`: basic types have no struct definition, and types
    /// can be discovered before their struct definition is parsed.
    pub types_num: i32,
    /// Type names, indexed by type index.
    pub types: Vec<&'static str>,
    /// Type sizes in bytes, indexed by type index.
    pub types_size: Vec<i16>,
    /// Alignment used when allocating pointers to each type; can be larger
    /// than the type's own alignment (a `char` pointer is 8-aligned).
    pub types_alignment: Vec<i32>,

    /// Struct definitions, indexed by struct index. Pointers into the
    /// encoded data buffer.
    pub structs: Vec<*mut SDNA_Struct>,

    /// Total number of struct members across all structs.
    pub members_num: i32,
    /// Member names (encoding pointer/array decoration, e.g. `*next`,
    /// `name[64]`), indexed by member index.
    pub members: Vec<&'static str>,
    /// Total element count of each member's array (1 when not an array),
    /// aligned with `members`.
    pub members_array_num: Vec<i16>,

    /// Mapping from type names to struct indices. Only populated when the
    /// hash-map lookup path is enabled.
    pub types_to_structs_map: HashMap<&'static str, i32>,

    pub alias: SdnaAlias,

    /// Temporary memory, currently only used for version patching DNA.
    pub mem_arena: LinearAllocator,
}

impl SDNA {
    pub fn new() -> Self {
        Self::default()
    }

    /// Install an owned copy of encoded SDNA data. The buffer is freed
    /// when this `SDNA` is dropped (the `data_alloc` path); any previously
    /// owned buffer is freed first.
    pub fn set_owned_data(&mut self, data: Vec<u8>) {
        self.free_owned_data();
        self.data_size = data.len() as i32;
        let mut boxed = data.into_boxed_slice();
        self.data = boxed.as_mut_ptr().cast::<i8>();
        core::mem::forget(boxed);
        self.data_alloc = true;
    }

    fn free_owned_data(&mut self) {
        if self.data_alloc && !self.data.is_null() {
            // SAFETY: data_alloc is only set by set_owned_data, which
            // installs a boxed slice of exactly data_size bytes; reclaiming
            // it here frees that allocation exactly once.
            unsafe {
                let slice = core::ptr::slice_from_raw_parts_mut(
                    self.data.cast_mut().cast::<u8>(),
                    self.data_size.max(0) as usize,
                );
                drop(Box::from_raw(slice));
            }
        }
        self.data = core::ptr::null();
        self.data_size = 0;
        self.data_alloc = false;
    }
}

impl Drop for SDNA {
    fn drop(&mut self) {
        self.free_owned_data();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdna_view_layouts() {
        assert_eq!(SDNA_RAW_DATA_STRUCT_INDEX, 0);
        assert_eq!(core::mem::size_of::<SDNA_StructMember>(), 4);
        assert_eq!(core::mem::size_of::<SDNA_Struct>(), 4);
        let member = SDNA_StructMember {
            type_index: 4,
            member_index: 9,
        };
        assert_eq!(member.type_index, 4);
        assert_eq!(member.member_index, 9);
    }

    #[test]
    fn sdna_owned_data_and_arena() {
        let mut sdna = SDNA::new();
        sdna.set_owned_data(vec![1, 2, 3, 4]);
        assert!(sdna.data_alloc);
        assert_eq!(sdna.data_size, 4);
        // SAFETY: data points to the owned 4-byte buffer installed above.
        let bytes = unsafe { core::slice::from_raw_parts(sdna.data.cast::<u8>(), 4) };
        assert_eq!(bytes, [1, 2, 3, 4]);

        let mut arena = LinearAllocator::new();
        let ptr = arena.allocate(24, 8);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 8, 0);
        arena.clear();
        let ptr2 = arena.allocate(24, 8);
        assert_eq!(ptr, ptr2);
    }
}
