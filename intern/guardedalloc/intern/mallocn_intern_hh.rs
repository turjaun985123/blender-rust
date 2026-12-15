//! Port of upstream Blender file `intern/guardedalloc/intern/mallocn_intern.hh`.
//!
//! Internal declarations shared by both allocator implementations: size
//! rounding/overflow helpers, alignment padding arithmetic, the aligned
//! allocation entry points, memory-usage counter prototypes, leak-detector
//! globals, and the full lock-free / guarded prototype sets (modelled here
//! as one backend trait both implementations satisfy). Platform
//! `malloc_usable_size` mapping and the `UNUSED`/`LIKELY` macros have no
//! Rust counterpart and are recorded as data/omissions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn_intern.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 223;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: platform malloc_usable_size mapping, UNUSED/LIKELY macros";

/// `SIZET_FORMAT`: printf format for `size_t` (kept for message parity).
pub const SIZET_FORMAT: &str = "%zu";

/// `SIZET_ALIGN_4`: round a length up to a multiple of 4. The two low bits
/// of every stored length are therefore free for allocator flags.
pub const fn sizet_align_4(len: usize) -> usize {
    (len + 3) & !3usize
}

/// `MEM_size_fits_with_overhead`: whether `len` still fits in `usize` after
/// 4-byte rounding and adding `overhead` bytes of allocator data.
pub const fn mem_size_fits_with_overhead(len: usize, overhead: usize) -> bool {
    len <= usize::MAX - 3 - overhead
}

/// `IS_POW2`: power-of-two test (note: 0 counts as a power of two here,
/// exactly as the macro evaluates; callers assert real alignments).
pub const fn is_pow2(a: usize) -> bool {
    (a & a.wrapping_sub(1)) == 0
}

/// `MEMHEAD_ALIGN_PADDING(alignment)`: extra padding before an aligned
/// header so the payload lands on the requested alignment, given the header
/// size. Mirrors `alignment - (sizeof(MemHeadAligned) % alignment)`.
pub const fn memhead_align_padding(alignment: usize, memhead_aligned_size: usize) -> usize {
    alignment - (memhead_aligned_size % alignment)
}

/// `ALIGNED_MALLOC_MINIMUM_ALIGNMENT`: `posix_memalign` requires the
/// alignment to be a multiple of `sizeof(void *)`.
pub const ALIGNED_MALLOC_MINIMUM_ALIGNMENT: usize = core::mem::size_of::<usize>();

/// Whether `malloc_usable_size` is available on this platform family
/// (`USE_MALLOC_USABLE_SIZE`), per the original's platform ladder.
/// `have_malloc_stats_h` corresponds to `HAVE_MALLOC_STATS_H`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsableSizeSupport {
    /// glibc-style `malloc_usable_size` from `<malloc.h>`.
    MallocUsableSize,
    /// Apple `malloc_size` / Windows `_msize`, aliased to the same name.
    AliasedPlatformFunction,
    /// NetBSD/OpenBSD/unknown: `USE_MALLOC_USABLE_SIZE` undefined.
    Unsupported,
}

/// Platform classification for the usable-size function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Linux and other `HAVE_MALLOC_STATS_H` systems.
    LinuxLike,
    /// FreeBSD (`<malloc_np.h>`).
    FreeBsd,
    /// NetBSD / OpenBSD.
    NetOrOpenBsd,
    /// macOS.
    Apple,
    /// Windows.
    Windows,
    /// Haiku (declares its own `malloc_usable_size`).
    Haiku,
    /// Anything else: compile-time message, feature off.
    Unknown,
}

/// Resolve the original's `#if` ladder for a platform.
pub fn usable_size_support(platform: Platform, have_malloc_stats_h: bool) -> UsableSizeSupport {
    if have_malloc_stats_h {
        return UsableSizeSupport::MallocUsableSize;
    }
    match platform {
        Platform::FreeBsd | Platform::Haiku => UsableSizeSupport::MallocUsableSize,
        Platform::Apple | Platform::Windows => UsableSizeSupport::AliasedPlatformFunction,
        Platform::NetOrOpenBsd | Platform::Unknown => UsableSizeSupport::Unsupported,
        Platform::LinuxLike => UsableSizeSupport::MallocUsableSize,
    }
}

/// Whether `HAVE_MALLOC_STATS` (the `malloc_stats()` dump) is defined:
/// only when the stats header was found.
pub fn have_malloc_stats(have_malloc_stats_h: bool) -> bool {
    have_malloc_stats_h
}

/// Destructor tag shared with the function-pointer header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Trivial destructor; C-style free is legal.
    Trivial,
    /// Non-trivial destructor; must use the C++ delete path.
    NonTrivial,
}

/// Opaque block handle standing in for `void *`.
pub type BlockId = u64;

/// Memory-usage counter prototypes (`memory_usage_*`).
pub trait MemoryUsageCounters {
    /// Initialize counters on the main thread.
    fn memory_usage_init(&self);
    /// Account an allocated block.
    fn memory_usage_block_alloc(&self, size: usize);
    /// Account a freed block.
    fn memory_usage_block_free(&self, size: usize);
    /// Total active blocks.
    fn memory_usage_block_num(&self) -> usize;
    /// Total bytes in use.
    fn memory_usage_current(&self) -> usize;
    /// Approximate peak since last reset (threshold-bounded error).
    fn memory_usage_peak(&self) -> usize;
    /// Restart peak tracking from current usage.
    fn memory_usage_peak_reset(&self);
}

/// The prototype set every allocator backend provides: the lock-free
/// (`MEM_lockfree_*`) and guarded (`MEM_guarded_*`) declarations differ only
/// in prefix, so one trait covers both. `None` is a null result; array
/// overflow aborts upstream and is modelled by the implementations.
pub trait AllocatorBackend {
    /// `*_allocN_len`: length of a block, 0 for null.
    fn alloc_n_len(&self, block: Option<BlockId>) -> usize;
    /// `*_freeN`: free with destructor-type checking.
    fn free_n(&mut self, block: Option<BlockId>, destructor: DestructorType);
    /// `*_dupallocN`: duplicate a block, null in / null out.
    fn dupalloc_n(&mut self, block: Option<BlockId>) -> Option<BlockId>;
    /// `*_callocN`: zeroed allocation.
    fn calloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId>;
    /// `*_calloc_arrayN`: zeroed array, overflow-aborting.
    fn calloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> Option<BlockId>;
    /// `*_mallocN`: uninitialized allocation.
    fn malloc_n(&mut self, len: usize, name: &'static str) -> Option<BlockId>;
    /// `*_malloc_arrayN`: uninitialized array, overflow-aborting.
    fn malloc_array_n(&mut self, len: usize, size: usize, name: &'static str) -> Option<BlockId>;
    /// `*_mallocN_aligned`: aligned allocation with destructor tag.
    fn malloc_n_aligned(
        &mut self,
        len: usize,
        alignment: usize,
        name: &'static str,
        destructor: DestructorType,
    ) -> Option<BlockId>;
    /// `*_malloc_arrayN_aligned`.
    fn malloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> Option<BlockId>;
    /// `*_calloc_arrayN_aligned`.
    fn calloc_array_n_aligned(
        &mut self,
        len: usize,
        size: usize,
        alignment: usize,
        name: &'static str,
    ) -> Option<BlockId>;
    /// `*_printmemlist_pydict`.
    fn printmemlist_pydict(&self) -> String;
    /// `*_printmemlist`.
    fn printmemlist(&self) -> String;
    /// `*_callbackmemlist`: call `func` on every live block.
    fn callbackmemlist(&self, func: &mut dyn FnMut(BlockId));
    /// `*_printmemlist_stats`.
    fn printmemlist_stats(&self) -> String;
    /// `*_set_error_callback`.
    fn set_error_callback(&mut self, func: Option<fn(&str)>);
    /// `*_consistency_check`: guard markers intact?
    fn consistency_check(&self) -> bool;
    /// `*_set_memory_debug`: enable debug memset behaviour.
    fn set_memory_debug(&mut self);
    /// `*_get_memory_in_use`.
    fn get_memory_in_use(&self) -> usize;
    /// `*_get_memory_blocks_in_use`.
    fn get_memory_blocks_in_use(&self) -> u32;
    /// `*_reset_peak_memory`.
    fn reset_peak_memory(&mut self);
    /// `*_get_peak_memory`.
    fn get_peak_memory(&self) -> usize;
    /// `mem_*_clearmemlist`: drop the block list (exit-time only; makes the
    /// allocator fully inconsistent, for LSAN visibility of leaks).
    fn clearmemlist(&mut self);
    /// `*_name_ptr` (debug builds): block's allocation name.
    fn name_ptr(&self, block: Option<BlockId>) -> &'static str;
    /// `*_name_ptr_set` (debug builds): rename a block.
    fn name_ptr_set(&mut self, block: Option<BlockId>, name: &'static str);
}

/// Leak-detector globals declared here (`leak_detector_has_run`,
/// `free_after_leak_detection_message`); defined by the leak detector.
pub const FREE_AFTER_LEAK_DETECTION_MESSAGE: &str =
    "Freeing memory after the leak detector has run. This can happen when using \
     static variables in C++ that are defined outside of functions. To fix this \
     error, use the 'construct on first use' idiom.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_4_rounds_up() {
        assert_eq!(sizet_align_4(0), 0);
        assert_eq!(sizet_align_4(1), 4);
        assert_eq!(sizet_align_4(4), 4);
        assert_eq!(sizet_align_4(5), 8);
        assert_eq!(sizet_align_4(10000), 10000);
    }

    #[test]
    fn fits_with_overhead_boundary() {
        assert!(mem_size_fits_with_overhead(usize::MAX - 3 - 16, 16));
        assert!(!mem_size_fits_with_overhead(usize::MAX - 3 - 16 + 1, 16));
        assert!(!mem_size_fits_with_overhead(usize::MAX, 8));
        assert!(mem_size_fits_with_overhead(0, 64));
    }

    #[test]
    fn pow2_and_padding() {
        assert!(is_pow2(1));
        assert!(is_pow2(512));
        assert!(!is_pow2(3));
        assert!(!is_pow2(24));
        // Header of 16 bytes at alignment 64 needs 48 bytes of padding;
        // a header already a multiple still pads a full alignment upstream.
        assert_eq!(memhead_align_padding(64, 16), 48);
        assert_eq!(memhead_align_padding(16, 16), 16);
        assert_eq!(memhead_align_padding(8, 16), 8);
    }

    #[test]
    fn usable_size_ladder() {
        assert_eq!(
            usable_size_support(Platform::Unknown, true),
            UsableSizeSupport::MallocUsableSize
        );
        assert_eq!(
            usable_size_support(Platform::Apple, false),
            UsableSizeSupport::AliasedPlatformFunction
        );
        assert_eq!(
            usable_size_support(Platform::NetOrOpenBsd, false),
            UsableSizeSupport::Unsupported
        );
        assert!(have_malloc_stats(true));
        assert!(!have_malloc_stats(false));
    }
}
