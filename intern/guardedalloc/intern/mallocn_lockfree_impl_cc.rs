//! Port of `intern/guardedalloc/intern/mallocn_lockfree_impl.cc`.
//!
//! The lock-free (counted) allocator: each block carries a minimal header
//! whose length field packs two flag bits (aligned allocation, non-trivial
//! destructor) into the low bits freed by 4-byte size rounding. Names are
//! not tracked; only block/byte counters and peak usage are maintained (via
//! the memory-usage counters, modelled inline). Misuse — freeing null,
//! C-style free or duplication of a C++ object — is reported through the
//! error callback. Debug mode memsets freed/fresh memory with 255.
//!
//! Stand-ins: blocks live in a registry keyed by id instead of raw
//! malloc/calloc/aligned_malloc memory; valgrind annotations, PRF profiling,
//! ASan error triggering, and `malloc_stats()` are named omissions.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn_lockfree_impl.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 540;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: raw malloc/calloc/aligned_malloc, valgrind \
     annotations, PRF profiling, ASan error triggering, malloc_stats dump";

/// Destructor tag recorded in the header flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Trivial destructor.
    Trivial,
    /// Non-trivial destructor (C++ object).
    NonTrivial,
}

/// Block handle standing in for the payload pointer.
pub type BlockId = u64;

/// `MEMHEAD_FLAG_ALIGN`: block used aligned allocation (`MemHeadAligned`).
pub const MEMHEAD_FLAG_ALIGN: usize = 1 << 0;
/// `MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR`: C++ object; C-style free is misuse.
pub const MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR: usize = 1 << 1;
/// Mask of flag bits packed into the length's low bits.
pub const MEMHEAD_FLAG_MASK: usize = (1 << 2) - 1;

/// Conservative default alignment (`MEM_MIN_CPP_ALIGNMENT`).
pub const MEM_MIN_CPP_ALIGNMENT: usize = core::mem::align_of::<usize>();
/// Minimum alignment for OS aligned allocation.
pub const ALIGNED_MALLOC_MINIMUM_ALIGNMENT: usize = core::mem::size_of::<usize>();
/// Header size for unaligned blocks (`sizeof(MemHead)` = one `size_t`).
pub const MEMHEAD_SIZE: usize = core::mem::size_of::<usize>();
/// Header size for aligned blocks (`MemHeadAligned`: short + size_t,
/// padded to `size_t` alignment).
pub const MEMHEAD_ALIGNED_SIZE: usize = 2 * core::mem::size_of::<usize>();

/// Round up to a multiple of 4 (`SIZET_ALIGN_4`).
fn sizet_align_4(len: usize) -> usize {
    (len + 3) & !3usize
}

/// Whether `len` fits after rounding plus `overhead`.
fn size_fits_with_overhead(len: usize, overhead: usize) -> bool {
    len <= usize::MAX - 3 - overhead
}

/// Safe multiply; `None` is the upstream abort point for array sizes.
fn size_safe_multiply(a: usize, b: usize) -> Option<usize> {
    a.checked_mul(b)
}

/// Extra padding before an aligned header (`MEMHEAD_ALIGN_PADDING`).
fn memhead_align_padding(alignment: usize) -> usize {
    alignment - (MEMHEAD_ALIGNED_SIZE % alignment)
}

/// One live block: packed header plus payload.
#[derive(Debug, Clone)]
struct Block {
    /// Length with flag bits packed in the low two bits (`MemHead::len`).
    packed_len: usize,
    /// Stored alignment for aligned blocks (`MemHeadAligned::alignment`).
    alignment: i16,
    /// Payload bytes (length = unpacked header length).
    data: Vec<u8>,
}

impl Block {
    /// `MEMHEAD_LEN`: payload length with flags masked out.
    fn len(&self) -> usize {
        self.packed_len & !MEMHEAD_FLAG_MASK
    }
    /// `MEMHEAD_IS_ALIGNED`.
    fn is_aligned(&self) -> bool {
        self.packed_len & MEMHEAD_FLAG_ALIGN != 0
    }
    /// `MEMHEAD_HAS_NONTRIVIAL_DESTRUCTOR`.
    fn has_nontrivial_destructor(&self) -> bool {
        self.packed_len & MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR != 0
    }
}

/// Outcome of an allocation that can abort upstream on size overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocResult {
    /// Block allocated.
    Block(BlockId),
    /// Null returned (overflow of header overhead, or allocation failure).
    Null,
    /// Array-size multiplication overflow: process aborts upstream.
    Aborted,
}

/// The lock-free allocator state: block registry, counters, error sink.
#[derive(Default)]
pub struct LockfreeAllocator {
    blocks: HashMap<BlockId, Block>,
    next_id: BlockId,
    /// Bytes in use (memory-usage counter stand-in).
    mem_in_use: usize,
    /// Peak bytes in use.
    peak_mem: usize,
    /// `malloc_debug_memset`: fill fresh/freed memory with 255.
    debug_memset: bool,
    /// `error_callback`; messages also land in `errors` for inspection.
    error_callback: Option<fn(&str)>,
    /// Every error message reported, in order.
    pub errors: Vec<String>,
    /// Leak detector has run (frees after that are reported).
    pub leak_detector_has_run: bool,
}

impl LockfreeAllocator {
    /// Fresh allocator with no blocks.
    pub fn new() -> Self {
        Self::default()
    }

    /// `print_error`: format to a 512-byte buffer, deliver to the callback.
    fn print_error(&mut self, message: String) {
        let mut buf = message.into_bytes();
        buf.truncate(511);
        let text = String::from_utf8_lossy(&buf).into_owned();
        if let Some(callback) = self.error_callback {
            callback(&text);
        }
        self.errors.push(text);
    }

    /// `report_error_on_address`: report, then trigger the sanitizer error
    /// on the whole allocation (header + payload + alignment padding).
    /// Returns the (address stand-in, size) that would be poisoned.
    fn report_error_on_address(
        &mut self,
        block: Option<BlockId>,
        message: String,
    ) -> Option<(BlockId, usize)> {
        self.print_error(message);
        let id = block?;
        let (len, aligned, alignment) = match self.blocks.get(&id) {
            Some(b) => (b.len(), b.is_aligned(), b.alignment),
            None => return None,
        };
        let size = if aligned {
            len + MEMHEAD_ALIGNED_SIZE + memhead_align_padding(alignment as usize)
        } else {
            len + MEMHEAD_SIZE
        };
        Some((id, size))
    }

    fn account_alloc(&mut self, len: usize) {
        self.mem_in_use += len;
        self.peak_mem = self.peak_mem.max(self.mem_in_use);
    }

    fn insert(&mut self, block: Block) -> BlockId {
        self.next_id += 1;
        let id = self.next_id;
        self.account_alloc(block.len());
        self.blocks.insert(id, block);
        id
    }

    /// `MEM_lockfree_allocN_len`: payload length, 0 for null/unknown.
    pub fn alloc_n_len(&self, block: Option<BlockId>) -> usize {
        block
            .and_then(|id| self.blocks.get(&id))
            .map_or(0, Block::len)
    }

    /// `MEM_lockfree_freeN`.
    pub fn free_n(&mut self, block: Option<BlockId>, destructor: DestructorType) {
        if self.leak_detector_has_run {
            self.print_error(format!("{}\n", FREE_AFTER_LEAK_DETECTION_MESSAGE));
        }
        let id = match block {
            Some(id) if self.blocks.contains_key(&id) => id,
            _ => {
                self.report_error_on_address(None, "Attempt to free nullptr pointer\n".into());
                return;
            }
        };
        let (len, nontrivial) = {
            let b = &self.blocks[&id];
            (b.len(), b.has_nontrivial_destructor())
        };
        if destructor != DestructorType::NonTrivial && nontrivial {
            self.report_error_on_address(
                Some(id),
                "Attempt to use C-style MEM_delete_void on a pointer created with \
                 CPP-style MEM_new or new\n"
                    .into(),
            );
        }
        self.mem_in_use -= len;
        if self.debug_memset && len != 0 {
            if let Some(b) = self.blocks.get_mut(&id) {
                b.data.fill(255);
            }
        }
        // Aligned blocks go through aligned_free, others plain free; both
        // are just removal from the registry here.
        self.blocks.remove(&id);
    }

    /// `MEM_lockfree_dupallocN`: duplicate, preserving alignment; null in,
    /// null out. Duplicating a C++ object is reported.
    pub fn dupalloc_n(&mut self, block: Option<BlockId>) -> Option<BlockId> {
        let id = block?;
        let (prev_size, nontrivial, aligned, alignment, contents) = {
            let b = self.blocks.get(&id)?;
            (
                b.len(),
                b.has_nontrivial_destructor(),
                b.is_aligned(),
                b.alignment,
                b.data.clone(),
            )
        };
        if nontrivial {
            self.report_error_on_address(
                Some(id),
                "Attempt to use MEM_dupalloc on a pointer created with \
                 CPP-style MEM_new or new\n"
                    .into(),
            );
        }
        let new_id = if aligned {
            self.malloc_n_aligned(prev_size, alignment as usize, "dupli_malloc", DestructorType::Trivial)
        } else {
            self.malloc_n(prev_size, "dupli_malloc")
        }?;
        if let Some(new_block) = self.blocks.get_mut(&new_id) {
            new_block.data.copy_from_slice(&contents);
        }
        Some(new_id)
    }

    /// `MEM_lockfree_callocN`: zeroed block, null on overflow/failure.
    pub fn calloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId> {
        if !size_fits_with_overhead(len, MEMHEAD_SIZE) {
            self.print_error(format!(
                "Calloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        Some(self.insert(Block {
            packed_len: len,
            alignment: 0,
            data: vec![0u8; len],
        }))
    }

    /// `MEM_lockfree_calloc_arrayN`: overflow of `len * size` aborts.
    pub fn calloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> AllocResult {
        match size_safe_multiply(len, size) {
            Some(total) => match self.calloc_n(total, name) {
                Some(id) => AllocResult::Block(id),
                None => AllocResult::Null,
            },
            None => {
                self.print_error(format!(
                    "Calloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                AllocResult::Aborted
            }
        }
    }

    /// `MEM_lockfree_mallocN`: uninitialized block (contents unspecified;
    /// 255-filled in debug mode, modelled zeroed otherwise).
    pub fn malloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId> {
        if !size_fits_with_overhead(len, MEMHEAD_SIZE) {
            self.print_error(format!(
                "Malloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        let fill = if self.debug_memset { 255 } else { 0 };
        Some(self.insert(Block {
            packed_len: len,
            alignment: 0,
            data: vec![fill; len],
        }))
    }

    /// `MEM_lockfree_malloc_arrayN`: overflow of `len * size` aborts.
    pub fn malloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> AllocResult {
        match size_safe_multiply(len, size) {
            Some(total) => match self.malloc_n(total, name) {
                Some(id) => AllocResult::Block(id),
                None => AllocResult::Null,
            },
            None => {
                self.print_error(format!(
                    "Malloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                AllocResult::Aborted
            }
        }
    }

    /// `MEM_lockfree_mallocN_aligned`.
    pub fn malloc_n_aligned(
        &mut self,
        len: usize,
        alignment: usize,
        name: &'static str,
        destructor: DestructorType,
    ) -> Option<BlockId> {
        // Huge alignments would not fit the header's `short`.
        assert!(alignment < 1024, "alignment too large for MemHead");
        assert!(alignment.is_power_of_two(), "alignment must be a power of two");
        let alignment = alignment.max(ALIGNED_MALLOC_MINIMUM_ALIGNMENT);
        let extra_padding = memhead_align_padding(alignment);
        if !size_fits_with_overhead(len, extra_padding + MEMHEAD_ALIGNED_SIZE) {
            self.print_error(format!(
                "aligned_malloc returns null due to integer overflow: len={} in {}, total {}\n",
                len, name, self.mem_in_use
            ));
            return None;
        }
        let len = sizet_align_4(len);
        let fill = if self.debug_memset { 255 } else { 0 };
        let packed_len = len
            | MEMHEAD_FLAG_ALIGN
            | if destructor == DestructorType::NonTrivial {
                MEMHEAD_FLAG_NONTRIVIAL_DESTRUCTOR
            } else {
                0
            };
        Some(self.insert(Block {
            packed_len,
            alignment: alignment as i16,
            data: vec![fill; len],
        }))
    }

    /// Shared aligned-array core (`mem_lockfree_malloc_arrayN_aligned`):
    /// small alignments take the plain path; returns id + byte count.
    fn malloc_array_n_aligned_inner(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> (AllocResult, usize) {
        let bytes = match size_safe_multiply(len, size) {
            Some(bytes) => bytes,
            None => {
                self.print_error(format!(
                    "Calloc array aborted due to integer overflow: len={}x{} in {}, total {}\n",
                    len, size, name, self.mem_in_use
                ));
                return (AllocResult::Aborted, 0);
            }
        };
        let id = if alignment <= MEM_MIN_CPP_ALIGNMENT {
            self.malloc_n(bytes, name)
        } else {
            self.malloc_n_aligned(bytes, alignment, name, DestructorType::Trivial)
        };
        (
            id.map_or(AllocResult::Null, AllocResult::Block),
            bytes,
        )
    }

    /// `MEM_lockfree_malloc_arrayN_aligned`.
    pub fn malloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> AllocResult {
        self.malloc_array_n_aligned_inner(len, size, alignment, name).0
    }

    /// `MEM_lockfree_calloc_arrayN_aligned`: no aligned calloc exists, so
    /// above the default alignment it allocates then memsets to zero.
    pub fn calloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> AllocResult {
        if alignment <= MEM_MIN_CPP_ALIGNMENT {
            return self.calloc_array_n(len, size, name);
        }
        let (result, _bytes) = self.malloc_array_n_aligned_inner(len, size, alignment, name);
        if let AllocResult::Block(id) = result {
            if let Some(block) = self.blocks.get_mut(&id) {
                block.data.fill(0);
            }
        }
        result
    }

    /// `MEM_lockfree_printmemlist_pydict`: no-op (names untracked).
    pub fn printmemlist_pydict(&self) -> String {
        String::new()
    }

    /// `MEM_lockfree_printmemlist`: no-op.
    pub fn printmemlist(&self) -> String {
        String::new()
    }

    /// `mem_lockfree_clearmemlist`: no-op.
    pub fn clearmemlist(&mut self) {}

    /// `MEM_lockfree_callbackmemlist`: callback ignored.
    pub fn callbackmemlist(&self, _func: &mut dyn FnMut(BlockId)) {}

    /// `MEM_lockfree_printmemlist_stats`.
    pub fn printmemlist_stats(&self) -> String {
        format!(
            "\ntotal memory len: {:.3} MB\npeak memory len: {:.3} MB\n\
             \nFor more detailed per-block statistics run Blender with memory debugging \
             command line argument.\n",
            self.mem_in_use as f64 / (1024.0 * 1024.0),
            self.peak_mem as f64 / (1024.0 * 1024.0)
        )
    }

    /// `MEM_lockfree_set_error_callback`.
    pub fn set_error_callback(&mut self, func: Option<fn(&str)>) {
        self.error_callback = func;
    }

    /// `MEM_lockfree_consistency_check`: always true (no guard tags).
    pub fn consistency_check(&self) -> bool {
        true
    }

    /// `MEM_lockfree_set_memory_debug`: enable the 255 memset.
    pub fn set_memory_debug(&mut self) {
        self.debug_memset = true;
    }

    /// `MEM_lockfree_get_memory_in_use`.
    pub fn get_memory_in_use(&self) -> usize {
        self.mem_in_use
    }

    /// `MEM_lockfree_get_memory_blocks_in_use`.
    pub fn get_memory_blocks_in_use(&self) -> u32 {
        self.blocks.len() as u32
    }

    /// `MEM_lockfree_reset_peak_memory`.
    pub fn reset_peak_memory(&mut self) {
        self.peak_mem = self.mem_in_use;
    }

    /// `MEM_lockfree_get_peak_memory`.
    pub fn get_peak_memory(&self) -> usize {
        self.peak_mem
    }

    /// `MEM_lockfree_name_ptr` (debug): names are not tracked.
    pub fn name_ptr(&self, block: Option<BlockId>) -> &'static str {
        if block.is_some() {
            "unknown block name ptr"
        } else {
            "MEM_lockfree_name_ptr(nullptr)"
        }
    }

    /// `MEM_lockfree_name_ptr_set` (debug): no-op.
    pub fn name_ptr_set(&mut self, _block: Option<BlockId>, _name: &'static str) {}

    /// Payload access for tests/callers modelling pointer dereference.
    pub fn block_data(&self, id: BlockId) -> Option<&[u8]> {
        self.blocks.get(&id).map(|b| b.data.as_slice())
    }

    /// Mutable payload access.
    pub fn block_data_mut(&mut self, id: BlockId) -> Option<&mut [u8]> {
        self.blocks.get_mut(&id).map(|b| b.data.as_mut_slice())
    }

    /// Stored alignment of a block (0 when unaligned).
    pub fn block_alignment(&self, id: BlockId) -> Option<i16> {
        self.blocks.get(&id).map(|b| b.alignment)
    }
}

/// Message for frees after leak detection (shared with the leak detector).
pub const FREE_AFTER_LEAK_DETECTION_MESSAGE: &str =
    "Freeing memory after the leak detector has run. This can happen when using \
     static variables in C++ that are defined outside of functions. To fix this \
     error, use the 'construct on first use' idiom.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malloc_calloc_free_accounting() {
        let mut alloc = LockfreeAllocator::new();
        let a = alloc.malloc_n(100, "a").expect("a");
        let b = alloc.calloc_n(50, "b").expect("b");
        // Lengths round up to a multiple of 4.
        assert_eq!(alloc.alloc_n_len(Some(a)), 100);
        assert_eq!(alloc.alloc_n_len(Some(b)), 52);
        assert_eq!(alloc.alloc_n_len(None), 0);
        assert!(alloc.block_data(b).expect("data").iter().all(|&x| x == 0));
        assert_eq!(alloc.get_memory_in_use(), 152);
        assert_eq!(alloc.get_memory_blocks_in_use(), 2);
        assert_eq!(alloc.get_peak_memory(), 152);
        alloc.free_n(Some(a), DestructorType::Trivial);
        alloc.free_n(Some(b), DestructorType::Trivial);
        assert_eq!(alloc.get_memory_in_use(), 0);
        assert_eq!(alloc.get_peak_memory(), 152);
        alloc.reset_peak_memory();
        assert_eq!(alloc.get_peak_memory(), 0);
    }

    #[test]
    fn overflow_paths() {
        let mut alloc = LockfreeAllocator::new();
        assert!(alloc.malloc_n(usize::MAX, "huge").is_none());
        assert!(alloc.calloc_n(usize::MAX, "huge").is_none());
        assert_eq!(alloc.malloc_array_n(usize::MAX, 2, "x"), AllocResult::Aborted);
        assert_eq!(alloc.calloc_array_n(7, usize::MAX, "x"), AllocResult::Aborted);
        assert_eq!(alloc.malloc_array_n(1, usize::MAX, "x"), AllocResult::Null);
        assert!(!alloc.errors.is_empty());
    }

    #[test]
    fn aligned_and_dupalloc_preserve_alignment() {
        let mut alloc = LockfreeAllocator::new();
        let a = alloc
            .malloc_n_aligned(40, 256, "aligned", DestructorType::Trivial)
            .expect("aligned");
        assert_eq!(alloc.block_alignment(a), Some(256));
        alloc.block_data_mut(a).expect("data")[0] = 3;
        let copy = alloc.dupalloc_n(Some(a)).expect("copy");
        assert_eq!(alloc.block_alignment(copy), Some(256));
        assert_eq!(alloc.block_data(copy).expect("data")[0], 3);
        assert!(alloc.dupalloc_n(None).is_none());
        // Small alignment is raised to the OS minimum.
        let small = alloc
            .malloc_n_aligned(40, 1, "small", DestructorType::Trivial)
            .expect("small");
        assert_eq!(
            alloc.block_alignment(small),
            Some(ALIGNED_MALLOC_MINIMUM_ALIGNMENT as i16)
        );
    }

    #[test]
    fn misuse_is_reported() {
        let mut alloc = LockfreeAllocator::new();
        alloc.free_n(None, DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("free nullptr")));
        let obj = alloc
            .malloc_n_aligned(32, 16, "obj", DestructorType::NonTrivial)
            .expect("obj");
        let _ = alloc.dupalloc_n(Some(obj));
        assert!(alloc.errors.iter().any(|e| e.contains("MEM_dupalloc")));
        alloc.free_n(Some(obj), DestructorType::Trivial);
        assert!(alloc.errors.iter().any(|e| e.contains("MEM_delete_void")));
    }

    #[test]
    fn debug_memset_and_stats() {
        let mut alloc = LockfreeAllocator::new();
        alloc.set_memory_debug();
        let a = alloc.malloc_n(16, "dbg").expect("dbg");
        assert!(alloc.block_data(a).expect("data").iter().all(|&x| x == 255));
        let zeroed = alloc.calloc_array_n_aligned(4, 4, 64, "z");
        let AllocResult::Block(z) = zeroed else { panic!("expected block") };
        assert!(alloc.block_data(z).expect("data").iter().all(|&x| x == 0));
        assert!(alloc.printmemlist_stats().contains("total memory len"));
        assert!(alloc.consistency_check());
        assert_eq!(alloc.name_ptr(Some(a)), "unknown block name ptr");
        assert_eq!(alloc.name_ptr(None), "MEM_lockfree_name_ptr(nullptr)");
        assert!(alloc.printmemlist().is_empty());
    }
}
