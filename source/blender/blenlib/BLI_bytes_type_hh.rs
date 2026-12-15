//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bytes_type.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bytes_type.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! "Bytes types": trivial types with the same size/alignment as an
//! original type, so move-only code (copy/gather/fill) can be generated
//! once per layout instead of once per type. Scalars are used where size
//! equals alignment; otherwise arrays of the largest unsigned integer
//! the alignment allows.
//!
//! Omission: Rust has no type-level size/alignment computation or
//! specialization, so `BytesType<T>`/`to_copy_type<T>` become the
//! [`Layout`] value plus concrete aligned storage types and a runtime
//! [`bytes_type_for`] classification.

/// Size + alignment of a type; all that matters for its bytes type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Layout {
    pub size: i64,
    pub alignment: i64,
}

impl Layout {
    pub const fn new(size: i64, alignment: i64) -> Self {
        Self { size, alignment }
    }
    /// `Layout::of<T>()`.
    pub const fn of<T>() -> Self {
        Self { size: std::mem::size_of::<T>() as i64, alignment: std::mem::align_of::<T>() as i64 }
    }
    /// Size of the scalar elements in the bytes type:
    /// `min(alignment, 8)` (`BytesTypeArray::ValueSize`).
    pub const fn value_size(&self) -> i64 {
        if self.alignment < 8 { self.alignment } else { 8 }
    }
    /// True when the bytes type is a plain unsigned scalar
    /// (size == alignment in {1, 2, 4, 8}).
    pub const fn is_scalar(&self) -> bool {
        self.size == self.alignment
            && (self.size == 1 || self.size == 2 || self.size == 4 || self.size == 8)
    }
}

/// Classification of a layout's bytes type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BytesTypeKind {
    /// `uint8_t` / `uint16_t` / `uint32_t` / `uint64_t` by size.
    Scalar { size: i64 },
    /// Array of `count` unsigned integers of `value_size` bytes,
    /// with the layout's alignment.
    Array { value_size: i64, count: i64, alignment: i64 },
}

pub const fn bytes_type_for(layout: Layout) -> BytesTypeKind {
    if layout.is_scalar() {
        BytesTypeKind::Scalar { size: layout.size }
    } else {
        let value_size = layout.value_size();
        BytesTypeKind::Array {
            value_size,
            count: layout.size / value_size,
            alignment: layout.alignment,
        }
    }
}

/// Unsigned integer type for a byte size (`UIntForSize`), as a name.
pub const fn uint_for_size_name(size: i64) -> Option<&'static str> {
    match size {
        1 => Some("u8"),
        2 => Some("u16"),
        4 => Some("u32"),
        8 => Some("u64"),
        _ => None,
    }
}

// Concrete aligned storage for the common layouts (see
// BLI_bytes_type_common.hh). Each is trivially copyable with the size
// and alignment of the types it stands in for.

#[repr(C, align(1))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes1(pub [u8; 1]);
#[repr(C, align(2))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes2(pub [u16; 1]);
#[repr(C, align(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes4(pub [u32; 1]);
#[repr(C, align(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes8Align4(pub [u32; 2]);
#[repr(C, align(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes12Align4(pub [u32; 3]);
#[repr(C, align(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes16Align4(pub [u32; 4]);
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bytes64Align16(pub [u64; 8]);

/// Copy the raw bytes of a value into same-layout storage and back.
/// This is the operation bytes types exist to enable.
///
/// # Safety
/// `T` must be trivially copyable (no `Drop`, any bit pattern valid for
/// the round trip) and `storage` must have `Layout::of::<T>()`.
pub unsafe fn copy_as_bytes<T: Copy>(value: &T, storage: &mut [u8]) {
    debug_assert_eq!(storage.len(), std::mem::size_of::<T>());
    // SAFETY: caller guarantees layout/triviality; lengths match.
    unsafe {
        std::ptr::copy_nonoverlapping(
            value as *const T as *const u8,
            storage.as_mut_ptr(),
            storage.len(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts() {
        assert_eq!(Layout::of::<f32>(), Layout::new(4, 4));
        assert_eq!(Layout::of::<[f32; 3]>(), Layout::new(12, 4));
        assert_eq!(bytes_type_for(Layout::of::<f32>()), BytesTypeKind::Scalar { size: 4 });
        assert_eq!(
            bytes_type_for(Layout::of::<[f32; 3]>()),
            BytesTypeKind::Array { value_size: 4, count: 3, alignment: 4 }
        );
        assert_eq!(Layout::of::<Bytes64Align16>(), Layout::new(64, 16));
        assert_eq!(Layout::of::<Bytes12Align4>(), Layout::new(12, 4));
        assert_eq!(uint_for_size_name(8), Some("u64"));
        assert_eq!(uint_for_size_name(3), None);
    }
    #[test]
    fn raw_copy_round_trip() {
        let value = [1.5f32, -2.5, 3.5];
        let mut storage = [0u8; 12];
        // SAFETY: [f32; 3] is trivially copyable, storage size matches.
        unsafe { copy_as_bytes(&value, &mut storage) };
        let mut back = [0f32; 3];
        // SAFETY: same layout both ways.
        unsafe {
            std::ptr::copy_nonoverlapping(storage.as_ptr(), back.as_mut_ptr() as *mut u8, 12);
        }
        assert_eq!(back, value);
    }
}
