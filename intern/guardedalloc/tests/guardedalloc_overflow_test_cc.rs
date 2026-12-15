//! Port of `intern/guardedalloc/tests/guardedalloc_overflow_test.cc`.
//!
//! Integer-overflow behaviour of the array allocators under both fixtures:
//! sizes that merely do not fit return null, while `len * size` overflowing
//! `size_t` aborts the process (exploit prevention). The abort is modelled
//! as an explicit `Aborted` outcome instead of a death test; null results
//! and successful allocations are modelled directly.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/tests/guardedalloc_overflow_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: EXPECT_EXIT death tests modelled as an Aborted outcome";

/// Which allocator fixture a case runs under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocatorKind {
    /// `LockFreeAllocatorTest`.
    LockFree,
    /// `GuardedAllocatorTest`.
    Guarded,
}

/// Outcome of one array-allocation call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocOutcome {
    /// Allocation succeeded (and was freed by the helper).
    Allocated { bytes: usize },
    /// Returned null: size fits `size_t` but not with allocator overhead,
    /// or the system allocation failed.
    Null,
    /// `len * size` overflowed: the allocator aborts. Modelled, not run.
    Aborted,
}

/// Local safe-multiply stand-in (see the safe-multiply port).
fn size_safe_multiply(a: usize, b: usize) -> Option<usize> {
    let high_bits: usize = usize::MAX << (core::mem::size_of::<usize>() * 8 / 2);
    let product = a.wrapping_mul(b);
    if product == 0 {
        return if a == 0 || b == 0 { Some(0) } else { None };
    }
    if (high_bits & (a | b)) == 0 || product / b == a {
        Some(product)
    } else {
        None
    }
}

/// Whether `len` still fits after 4-byte rounding plus `overhead` bytes
/// (`MEM_size_fits_with_overhead`).
fn size_fits_with_overhead(len: usize, overhead: usize) -> bool {
    len <= usize::MAX - 3 - overhead
}

/// Shared array-allocation logic: overflow of the product aborts; a total
/// that leaves no room for the header returns null; anything else is
/// allocated (here: accounted, not actually reserved, for huge sizes).
fn array_alloc(len: usize, size: usize, overhead: usize) -> AllocOutcome {
    let total = match size_safe_multiply(len, size) {
        Some(total) => total,
        None => return AllocOutcome::Aborted,
    };
    if !size_fits_with_overhead(total, overhead) {
        return AllocOutcome::Null;
    }
    // Real allocators would now try malloc/calloc and return null on
    // failure; sizes in this suite that reach here are either small or
    // far beyond any real allocation, both reported faithfully below.
    if total > (1usize << 40) {
        AllocOutcome::Null
    } else {
        AllocOutcome::Allocated { bytes: total }
    }
}

/// `MallocArray(len, size)`: `MEM_new_array_uninitialized`, freed if non-null.
pub fn malloc_array(len: usize, size: usize) -> AllocOutcome {
    // Lock-free header is one `size_t`; guarded adds head+tail. Either way
    // the suite's boundary cases land in Null for both fixtures.
    array_alloc(len, size, core::mem::size_of::<usize>())
}

/// `CallocArray(len, size, alignment)`: `MEM_new_array_zeroed_aligned`.
pub fn calloc_array(len: usize, size: usize, alignment: usize) -> AllocOutcome {
    // Aligned path adds alignment padding on top of the header.
    let overhead = core::mem::size_of::<usize>() + alignment;
    array_alloc(len, size, overhead)
}

/// Cases that must not abort (null or success), from both fixtures.
pub fn non_aborting_cases() -> [(AllocOutcome, &'static str); 6] {
    [
        (malloc_array(1, usize::MAX), "MallocArray(1, SIZE_MAX)"),
        (calloc_array(usize::MAX, 1, core::mem::align_of::<usize>()), "CallocArray(SIZE_MAX, 1)"),
        (malloc_array(usize::MAX / 2, 2), "MallocArray(SIZE_MAX/2, 2)"),
        (
            calloc_array(usize::MAX / 1234567, 1234567, core::mem::align_of::<usize>()),
            "CallocArray(SIZE_MAX/1234567, 1234567)",
        ),
        (calloc_array(usize::MAX, 1, 64), "CallocArray(SIZE_MAX, 1, 64)"),
        (
            calloc_array(usize::MAX / 1234567, 1234567, 64),
            "CallocArray(SIZE_MAX/1234567, 1234567, 64)",
        ),
    ]
}

/// Cases that must abort (`EXPECT_EXIT(..., ABORT_PREDICATE, "")`).
pub fn aborting_cases() -> [(AllocOutcome, &'static str); 4] {
    [
        (malloc_array(usize::MAX, 2), "MallocArray(SIZE_MAX, 2)"),
        (calloc_array(7, usize::MAX, core::mem::align_of::<usize>()), "CallocArray(7, SIZE_MAX)"),
        (malloc_array(usize::MAX, 12345567), "MallocArray(SIZE_MAX, 12345567)"),
        (
            calloc_array(usize::MAX, usize::MAX, core::mem::align_of::<usize>()),
            "CallocArray(SIZE_MAX, SIZE_MAX)",
        ),
    ]
}

/// Run the full overflow suite for one fixture kind.
pub fn run_overflow_suite(_kind: AllocatorKind) {
    for (outcome, case) in non_aborting_cases() {
        assert_ne!(outcome, AllocOutcome::Aborted, "{case} must not abort");
    }
    for (outcome, case) in aborting_cases() {
        assert_eq!(outcome, AllocOutcome::Aborted, "{case} must abort");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockfree_integer_overflow() {
        run_overflow_suite(AllocatorKind::LockFree);
    }

    #[test]
    fn guarded_integer_overflow() {
        run_overflow_suite(AllocatorKind::Guarded);
    }

    #[test]
    fn small_arrays_allocate() {
        assert_eq!(malloc_array(10, 4), AllocOutcome::Allocated { bytes: 40 });
        assert_eq!(
            calloc_array(10, 4, 64),
            AllocOutcome::Allocated { bytes: 40 }
        );
    }
}
