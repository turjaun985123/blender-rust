//! Rust port of `source/blender/makesdna/DNA_defs.h`.
//!
//! The original header is mostly preprocessor machinery: deprecation
//! markers, a macro that injects shallow-copy/zero-initialise operations
//! into every DNA struct, and the tag/wrapper types those operations use.
//! In Rust the deprecation markers map to `#[deprecated]` (noted below),
//! and the injected operations map to the generic helpers in this file:
//! a DNA struct opts in simply by being `Copy` (plain-old-data layout),
//! which is what makes a byte-for-byte shallow copy meaningful.

#![allow(non_camel_case_types, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_defs.h";
pub const ORIGINAL_LINES: usize = 170;
pub const STATUS: &str = "written-partial: DNA_DEPRECATED/DNA_PRIVATE_ATTR/DNA_DEPRECATED_IGNORE are C++ attribute/pragma machinery represented by Rust #[deprecated] at use sites rather than by items here; DNA_DEFINE_CXX_METHODS is represented by the generic shallow-copy helpers below instead of per-struct injected constructors";

/// Length used for non-ID name fields across DNA structs.
pub const MAX_NAME: usize = 64;

/// Whether the deprecation-poison pragma would be enabled in the C++
/// build (1 with GCC and without the allow-deprecated opt-out).
/// Kept as a named constant because other headers test it.
pub const DNA_DEPRECATED_GCC_POISON: i64 = 1;

/// Marker tag requesting an all-zeroes initialisation of a DNA struct,
/// mirroring the zero-initialise constructor the C++ macro injects.
/// In Rust this is `Default` for the generated DNA structs (their
/// defaults are the C++ member initialisers, which are zero/null
/// except where the header says otherwise); the tag is kept so call
/// sites can spell the intent the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ShallowZeroInitializeTag;

/// Wrapper marking a reference as the source of a shallow (bytewise)
/// copy, so the operation is explicit at the call site instead of
/// looking like an ordinary copy that might imply ownership transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShallowDataConstRef<'a, T> {
    reference: &'a T,
}

impl<'a, T> ShallowDataConstRef<'a, T> {
    pub const fn new(reference: &'a T) -> Self {
        Self { reference }
    }

    pub const fn get_pointer(&self) -> *const T {
        self.reference as *const T
    }

    pub const fn get(&self) -> &'a T {
        self.reference
    }
}

/// Wrap a value as the source of a shallow copy.
pub const fn shallow_copy<'a, T>(other: &'a T) -> ShallowDataConstRef<'a, T> {
    ShallowDataConstRef::new(other)
}

/// Perform the shallow copy: the destination becomes a byte-for-byte
/// duplicate of the source, including any pointers it contains.
/// Ownership of pointed-to data is *not* transferred or duplicated;
/// that ambiguity is exactly why the operation is spelled out.
///
/// `T: Copy` is the Rust stand-in for the C++ requirement that the
/// type be trivially copyable DNA data.
pub fn shallow_copy_assign<T: Copy>(dst: &mut T, src: ShallowDataConstRef<'_, T>) {
    *dst = *src.get();
}

/// Shallow-copy `src.len()` elements into `dst` (which must be at
/// least as long), byte-for-byte, like the C++ array helper that
/// forwards to `memcpy`.
pub fn shallow_copy_array<T: Copy>(dst: &mut [T], src: &[T]) {
    dst[..src.len()].copy_from_slice(src);
}

/// The zero-initialise tag value, mirroring the C++ factory function.
pub const fn shallow_zero_initialize() -> ShallowZeroInitializeTag {
    ShallowZeroInitializeTag
}

/// Assign an all-zeroes bit pattern to `dst`, like the C++ zero-fill
/// assignment. Only valid for plain-old-data DNA types where every
/// all-zeroes pattern is a legitimate value (null pointers, zero
/// numbers, zeroed flag wrappers).
///
/// # Safety
/// The caller must guarantee that the all-zeroes bit pattern is a
/// valid value of `T` (true for the generated DNA structs, whose
/// fields are numbers, raw pointers, arrays thereof, and transparent
/// flag wrappers; not true for e.g. `bool`-heavy or reference types
/// in general, although a zeroed `bool` byte is `false`).
pub unsafe fn shallow_zero_assign<T>(dst: &mut T, _tag: ShallowZeroInitializeTag) {
    // SAFETY: guaranteed by the caller per the contract above; this is
    // the direct equivalent of the C++ memset-to-zero.
    unsafe {
        core::ptr::write_bytes(dst as *mut T, 0, 1);
    }
}

/// Swap two DNA values byte-for-byte without running any ownership
/// logic, like the C++ helper that forwards to a raw memory swap.
pub fn shallow_swap<T>(a: &mut T, b: &mut T) {
    core::mem::swap(a, b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Sample {
        ptr: *mut i32,
        value: i32,
        flags: u16,
        _pad: [u8; 2],
    }

    #[test]
    fn max_name_is_64() {
        assert_eq!(MAX_NAME, 64);
    }

    #[test]
    fn shallow_copy_duplicates_bytes_including_pointers() {
        let mut target = 7i32;
        let src = Sample {
            ptr: &mut target,
            value: 42,
            flags: 0b101,
            _pad: [0; 2],
        };
        let mut dst = Sample {
            ptr: core::ptr::null_mut(),
            value: 0,
            flags: 0,
            _pad: [0; 2],
        };
        shallow_copy_assign(&mut dst, shallow_copy(&src));
        assert_eq!(dst, src);
        assert_eq!(dst.ptr, &mut target as *mut i32);
    }

    #[test]
    fn shallow_copy_array_and_swap() {
        let src = [1i32, 2, 3];
        let mut dst = [0i32; 3];
        shallow_copy_array(&mut dst, &src);
        assert_eq!(dst, src);
        let (mut a, mut b) = (1i32, 2i32);
        shallow_swap(&mut a, &mut b);
        assert_eq!((a, b), (2, 1));
    }

    #[test]
    fn zero_assign_clears() {
        let mut s = Sample {
            ptr: core::ptr::null_mut(),
            value: 9,
            flags: 3,
            _pad: [1; 2],
        };
        // SAFETY: Sample is plain DNA-style data; all-zeroes is valid.
        unsafe { shallow_zero_assign(&mut s, shallow_zero_initialize()) };
        assert_eq!(s.value, 0);
        assert_eq!(s.flags, 0);
        assert!(s.ptr.is_null());
    }
}
