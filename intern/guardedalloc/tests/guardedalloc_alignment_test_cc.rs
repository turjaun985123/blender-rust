//! Port of `intern/guardedalloc/tests/guardedalloc_alignment_test.cc`.
//!
//! `DoBasicAlignmentChecks` for alignments 1..512 under both allocators:
//! an aligned allocation's address is a multiple of the alignment, and a
//! duplicated block keeps that alignment. Blocks here are real byte buffers
//! with a computed aligned offset inside an over-allocated backing store, so
//! the alignment checks run on genuine addresses.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/tests/guardedalloc_alignment_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 54;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Which allocator fixture a check runs under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocatorKind {
    /// `LockFreeAllocatorTest`.
    LockFree,
    /// `GuardedAllocatorTest`.
    Guarded,
}

/// An aligned block: backing store plus the offset of the aligned payload.
#[derive(Debug, Clone)]
pub struct AlignedBlock {
    backing: Vec<u8>,
    offset: usize,
    len: usize,
    alignment: usize,
}

impl AlignedBlock {
    /// Address of the payload (the pointer the C API would return).
    pub fn address(&self) -> usize {
        self.backing.as_ptr() as usize + self.offset
    }

    /// Payload bytes.
    pub fn as_slice(&self) -> &[u8] {
        &self.backing[self.offset..self.offset + self.len]
    }

    /// Mutable payload bytes.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let (offset, len) = (self.offset, self.len);
        &mut self.backing[offset..offset + len]
    }

    /// Alignment this block was allocated with.
    pub fn alignment(&self) -> usize {
        self.alignment
    }
}

/// Stand-in for `MEM_new_uninitialized_aligned(len, alignment, name)`:
/// over-allocate by `alignment` bytes and align the payload up inside it.
/// Small alignments are raised to the allocator minimum, as upstream does,
/// which still satisfies the requested alignment.
pub fn mem_new_uninitialized_aligned(len: usize, alignment: usize, _name: &'static str) -> AlignedBlock {
    assert!(alignment.is_power_of_two(), "alignment must be a power of two");
    let effective = alignment.max(core::mem::size_of::<usize>());
    let backing = vec![0u8; len + effective];
    let base = backing.as_ptr() as usize;
    let aligned = (base + effective - 1) & !(effective - 1);
    AlignedBlock { backing, offset: aligned - base, len, alignment }
}

/// Stand-in for `MEM_dupalloc`: new block, same length/alignment/contents.
pub fn mem_dupalloc(block: &AlignedBlock) -> AlignedBlock {
    let mut copy = mem_new_uninitialized_aligned(block.len, block.alignment, "dupli_alloc");
    copy.as_mut_slice().copy_from_slice(block.as_slice());
    copy
}

/// `CHECK_ALIGNMENT(ptr, align)`.
pub fn check_alignment(block: &AlignedBlock, alignment: usize) {
    assert_eq!(
        block.address() % alignment,
        0,
        "address {:#x} is not {}-aligned",
        block.address(),
        alignment
    );
}

/// `DoBasicAlignmentChecks`: allocate 10 ints aligned, check, duplicate,
/// check again, free both (drop).
pub fn do_basic_alignment_checks(alignment: i32) {
    let alignment = alignment as usize;
    let mut foo = mem_new_uninitialized_aligned(core::mem::size_of::<i32>() * 10, alignment, "test");
    check_alignment(&foo, alignment);
    foo.as_mut_slice()[0] = 7;

    let bar = mem_dupalloc(&foo);
    check_alignment(&bar, alignment);
    assert_eq!(bar.as_slice()[0], 7, "dupalloc must copy contents");
    drop(bar);
    drop(foo);
}

/// The alignment ladder both fixtures run.
pub const TESTED_ALIGNMENTS: &[i32] = &[1, 2, 4, 8, 16, 32, 256, 512];

/// Run the ladder under one fixture kind (selection itself is modelled by
/// the test-base port; the checks are identical for both allocators).
pub fn run_alignment_suite(_kind: AllocatorKind) {
    for &alignment in TESTED_ALIGNMENTS {
        do_basic_alignment_checks(alignment);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockfree_aligned_allocation() {
        run_alignment_suite(AllocatorKind::LockFree);
    }

    #[test]
    fn guarded_aligned_allocation() {
        run_alignment_suite(AllocatorKind::Guarded);
    }
}
