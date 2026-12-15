//! Port of upstream Blender file `intern/guardedalloc/MEM_guardedalloc.h`.
//!
//! The public MEM API. Guarded allocation (`--debug-memory`) encloses blocks
//! in guard pads, names every allocation for leak reporting, and prints
//! usage statistics; the lock-free allocator only counts. This header
//! declares: the untyped C-style API (function pointers rebound by the
//! allocator switch), control/statistics helpers, the type-aware
//! construction API (`MEM_new` / `MEM_new_array` / `MEM_delete`, safe-delete
//! macros, smart-pointer deleter, class alloc-func macro), the type-aware
//! raw allocation templates (`MEM_new_zeroed<T>` etc., `MEM_dupalloc<T>`),
//! and `MEM_construct_leak_detection_data`.
//!
//! Blocks are modelled as owned values (`MemBlock`, `Box<T>`, `Vec<T>`);
//! raw-pointer ABI details, placement new, operator new/delete injection,
//! and polymorphic pointer adjustment are named omissions.

use std::any::Any;
use std::sync::{Arc, Mutex, OnceLock};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/MEM_guardedalloc.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 641;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: raw C ABI function pointers, placement-new and \
     operator new/delete macros, polymorphic pointer adjustment";

/// `MEM_SIZE_OVERHEAD`: lock-free allocator overhead per block.
pub const MEM_SIZE_OVERHEAD: usize = core::mem::size_of::<usize>();

/// `MEM_SIZE_OPTIMAL(size)`: size that avoids slop space for a request.
pub const fn mem_size_optimal(size: usize) -> usize {
    size - MEM_SIZE_OVERHEAD
}

/// `MEM_MIN_CPP_ALIGNMENT`: conservative alignment from non-aligned OS
/// allocation; at or below this, non-aligned entry points are fine.
pub const MEM_MIN_CPP_ALIGNMENT: usize = {
    let default_new = core::mem::align_of::<usize>() * 2;
    let ptr = core::mem::align_of::<usize>();
    if default_new < ptr {
        default_new
    } else {
        ptr
    }
};

/// Which allocator the dispatch pointers are bound to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocatorKind {
    /// Fast counted allocator (production default).
    LockFree,
    /// Slow fully-guarded allocator (debug memory).
    Guarded,
}

/// Destructor tag distinguishing C-style from C++ allocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Trivially destructible; `MEM_delete_void` legal.
    Trivial,
    /// Non-trivial destructor; must use `MEM_delete`.
    NonTrivial,
}

/// An untyped allocation: named payload bytes with allocator metadata.
/// The name is `&'static str` because upstream stores only the pointer —
/// names must be static strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemBlock {
    name: &'static str,
    data: Vec<u8>,
    alignment: usize,
    destructor: DestructorType,
}

impl MemBlock {
    /// Allocation name (leak/statistics reporting).
    pub fn name(&self) -> &'static str {
        self.name
    }
    /// Rename (debug `MEM_name_ptr_set`; guarded allocator only upstream).
    pub fn set_name(&mut self, name: &'static str) {
        self.name = name;
    }
    /// Payload length (`MEM_allocN_len`); note upstream rounds to 4 bytes.
    pub fn len(&self) -> usize {
        self.data.len()
    }
    /// Whether the payload is empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    /// Payload bytes.
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }
    /// Mutable payload bytes.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data
    }
    /// Alignment the block was allocated with (1 = unaligned request).
    pub fn alignment(&self) -> usize {
        self.alignment
    }
    /// Destructor tag recorded at allocation.
    pub fn destructor_type(&self) -> DestructorType {
        self.destructor
    }
}

/// Safe multiply for array sizes; overflow aborts upstream, `None` here is
/// the modelled abort point for callers that check.
fn safe_multiply(a: usize, b: usize) -> Option<usize> {
    a.checked_mul(b)
}

/// `MEM_new_zeroed(len, str)`: cleared untyped block. `None` models the
/// null return on overflow / allocation failure.
pub fn mem_new_zeroed(len: usize, name: &'static str) -> Option<MemBlock> {
    // Header overhead must still fit, as in both implementations.
    if len > usize::MAX - 3 - 64 {
        return None;
    }
    Some(MemBlock {
        name,
        data: vec![0u8; len],
        alignment: 1,
        destructor: DestructorType::Trivial,
    })
}

/// `MEM_new_uninitialized(len, str)`: untyped block, contents unspecified
/// (modelled zeroed; callers must not rely on the contents either way).
pub fn mem_new_uninitialized(len: usize, name: &'static str) -> Option<MemBlock> {
    mem_new_zeroed(len, name)
}

/// `MEM_new_array_uninitialized(len, size, str)`: `len * size` bytes,
/// aborting upstream on multiplication overflow.
pub fn mem_new_array_uninitialized(
    len: usize,
    size: usize,
    name: &'static str,
) -> Option<MemBlock> {
    let total = safe_multiply(len, size).expect("array size overflow aborts");
    mem_new_uninitialized(total, name)
}

/// `MEM_new_uninitialized_aligned(len, alignment, str)`.
pub fn mem_new_uninitialized_aligned(
    len: usize,
    alignment: usize,
    name: &'static str,
) -> Option<MemBlock> {
    assert!(alignment.is_power_of_two(), "alignment must be a power of two");
    let mut block = mem_new_uninitialized(len, name)?;
    block.alignment = alignment;
    Some(block)
}

/// `MEM_new_array_uninitialized_aligned(len, size, alignment, str)`.
pub fn mem_new_array_uninitialized_aligned(
    len: usize,
    size: usize,
    alignment: usize,
    name: &'static str,
) -> Option<MemBlock> {
    let total = safe_multiply(len, size).expect("array size overflow aborts");
    mem_new_uninitialized_aligned(total, alignment, name)
}

/// `MEM_new_array_zeroed_aligned(len, size, alignment, str)`.
pub fn mem_new_array_zeroed_aligned(
    len: usize,
    size: usize,
    alignment: usize,
    name: &'static str,
) -> Option<MemBlock> {
    let total = safe_multiply(len, size).expect("array size overflow aborts");
    assert!(alignment.is_power_of_two(), "alignment must be a power of two");
    let mut block = mem_new_zeroed(total, name)?;
    block.alignment = alignment;
    Some(block)
}

/// `MEM_allocN_len(vmemh)`: payload length, 0 for null.
pub fn mem_alloc_n_len(block: Option<&MemBlock>) -> usize {
    block.map_or(0, MemBlock::len)
}

/// `MEM_delete_void(vmemh)`: free a C-style block; null is a no-op. Illegal
/// for `MEM_new` objects — modelled by rejecting non-trivial blocks.
pub fn mem_delete_void(block: Option<MemBlock>) {
    if let Some(block) = block {
        debug_assert_eq!(
            block.destructor_type(),
            DestructorType::Trivial,
            "MEM_delete_void on a MEM_new object is illegal"
        );
        drop(block);
    }
}

/// `MEM_dupalloc` (untyped core): duplicate a block, null in / null out.
/// The copy is named `dupli_alloc` upstream (guarded) / `dupli_malloc`
/// (lock-free); the guarded name is used here.
pub fn mem_dupalloc(block: Option<&MemBlock>) -> Option<MemBlock> {
    block.map(|b| MemBlock {
        name: "dupli_alloc",
        data: b.data.clone(),
        alignment: b.alignment,
        destructor: DestructorType::Trivial,
    })
}

/* ------------------------------------------------------------------ */
/* Control and statistics helpers (dispatch-pointer declarations).    */
/* ------------------------------------------------------------------ */

/// Statistics/control surface both allocators implement; the header exposes
/// these as rebound function pointers (`MEM_printmemlist`, ...).
pub trait MemControl {
    /// `MEM_printmemlist_pydict`: blocks as a Python dict listing.
    fn printmemlist_pydict(&self) -> String;
    /// `MEM_printmemlist`: name/size of every block.
    fn printmemlist(&self) -> String;
    /// `MEM_callbackmemlist`: run `func` on every block.
    fn callbackmemlist(&self, func: &mut dyn FnMut(&MemBlock));
    /// `MEM_printmemlist_stats`: aggregated usage statistics.
    fn printmemlist_stats(&self) -> String;
    /// `MEM_set_error_callback`.
    fn set_error_callback(&mut self, func: Option<fn(&str)>);
    /// `MEM_consistency_check`: guard markers intact?
    fn consistency_check(&self) -> bool;
    /// `MEM_set_memory_debug`: force debug memset behaviour.
    fn set_memory_debug(&mut self);
    /// `MEM_get_memory_in_use`.
    fn get_memory_in_use(&self) -> usize;
    /// `MEM_get_memory_blocks_in_use`.
    fn get_memory_blocks_in_use(&self) -> u32;
    /// `MEM_reset_peak_memory`.
    fn reset_peak_memory(&mut self);
    /// `MEM_get_peak_memory` (including mmap allocations upstream).
    fn get_peak_memory(&self) -> usize;
}

/// Allocator selection + leak-detection entry points declared in the header.
/// Switching allocators is only legal before any allocation (zero blocks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemRuntime {
    /// Currently selected allocator.
    pub allocator: AllocatorKind,
    /// `MEM_init_memleak_detection` has been called.
    pub leak_detection_initialized: bool,
    /// `MEM_enable_fail_on_memleak` has been called.
    pub fail_on_memleak: bool,
}

impl Default for MemRuntime {
    /// Lock-free by default, matching static initialization.
    fn default() -> Self {
        Self {
            allocator: AllocatorKind::LockFree,
            leak_detection_initialized: false,
            fail_on_memleak: false,
        }
    }
}

impl MemRuntime {
    /// `MEM_use_lockfree_allocator`: fast mode, counts only.
    pub fn use_lockfree_allocator(&mut self, blocks_in_use: u32) {
        assert_eq!(blocks_in_use, 0, "allocator switch with live blocks");
        self.allocator = AllocatorKind::LockFree;
    }

    /// `MEM_use_guarded_allocator`: slow guarded debug mode.
    pub fn use_guarded_allocator(&mut self, blocks_in_use: u32) {
        assert_eq!(blocks_in_use, 0, "allocator switch with live blocks");
        self.allocator = AllocatorKind::Guarded;
    }

    /// `MEM_init_memleak_detection`: call as early as possible.
    pub fn init_memleak_detection(&mut self) {
        self.leak_detection_initialized = true;
    }

    /// `MEM_enable_fail_on_memleak`: leaks fail the process at exit.
    pub fn enable_fail_on_memleak(&mut self) {
        self.fail_on_memleak = true;
    }
}

/* ------------------------------------------------------------------ */
/* Type-aware construction API.                                        */
/* ------------------------------------------------------------------ */

/// `is_trivial_after_construction<T>`: trivially copyable + destructible.
/// Rust has no direct trait for this; `Copy` is the closest stand-in and is
/// what the array templates below require.
pub trait TrivialAfterConstruction: Copy {}
impl<T: Copy> TrivialAfterConstruction for T {}

/// A constructed object plus its allocation metadata (`MEM_new` result).
#[derive(Debug)]
pub struct MemNew<T> {
    /// The constructed value.
    pub value: Box<T>,
    name: &'static str,
}

impl<T> MemNew<T> {
    /// Allocation name given to `MEM_new`.
    pub fn name(&self) -> &'static str {
        self.name
    }
}

/// `MEM_new<T>(name, args...)`: allocate and construct. Zero-initialization
/// must not be assumed upstream; here construction is explicit via `value`.
pub fn mem_new<T>(name: &'static str, value: T) -> MemNew<T> {
    MemNew { value: Box::new(value), name }
}

/// `MEM_new_array<T>(length, name)`: value-initialized array of trivially
/// destructible `T` (hence `Copy`); prefer higher-level vectors in new code.
pub fn mem_new_array<T: TrivialAfterConstruction + Default>(
    length: usize,
    _name: &'static str,
) -> Vec<T> {
    (0..length).map(|_| T::default()).collect()
}

/// `MEM_delete(ptr)`: destruct and deallocate; null (`None`) does nothing.
/// Illegal for C-style blocks, which is a type error in this model.
pub fn mem_delete<T>(ptr: Option<MemNew<T>>) {
    drop(ptr);
}

/// `MEM_SAFE_DELETE(v)`: delete and null the pointer.
pub fn mem_safe_delete<T>(slot: &mut Option<MemNew<T>>) {
    if let Some(value) = slot.take() {
        mem_delete(Some(value));
    }
}

/// `MEM_SAFE_DELETE_VOID(v)`: C-style delete and null the pointer.
pub fn mem_safe_delete_void(slot: &mut Option<MemBlock>) {
    if let Some(block) = slot.take() {
        mem_delete_void(Some(block));
    }
}

/// `MEM_smart_ptr_deleter<T>`: deleter adapter for smart pointers.
#[derive(Debug, Clone, Copy, Default)]
pub struct MemSmartPtrDeleter;

impl MemSmartPtrDeleter {
    /// Delete through the guarded API (null-safe).
    pub fn delete<T>(&self, ptr: Option<MemNew<T>>) {
        mem_delete(ptr);
    }
}

/// Metadata the `MEM_CXX_CLASS_ALLOC_FUNCS(id)` macro injects into a class:
/// the allocation name used by its operator new/delete overloads (`id` for
/// single objects, `id[]` for arrays).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CxxClassAllocFuncs {
    /// Base allocation id from the macro argument.
    pub id: &'static str,
}

impl CxxClassAllocFuncs {
    /// Name for single-object allocations.
    pub fn single_name(&self) -> &'static str {
        self.id
    }
    /// Name for array allocations (`id` + `[]` upstream; returned as the
    /// pair because the concatenation is not a static string here).
    pub fn array_name(&self) -> (&'static str, &'static str) {
        (self.id, "[]")
    }
    /// Destructor tag class allocations always carry.
    pub fn destructor_type(&self) -> DestructorType {
        DestructorType::NonTrivial
    }
}

/* ------------------------------------------------------------------ */
/* Type-aware raw allocation templates (no construction/destruction).  */
/* ------------------------------------------------------------------ */

/// `MEM_new_zeroed<T>(name)`: zero-initialized storage for a trivial `T`.
/// Modelled as a default-valued box; free with `MEM_delete`.
pub fn mem_new_zeroed_t<T: Default>(_name: &'static str) -> Box<T> {
    Box::new(T::default())
}

/// `MEM_new_array_zeroed<T>(length, name)`.
pub fn mem_new_array_zeroed<T: Default + Clone>(length: usize, _name: &'static str) -> Vec<T> {
    vec![T::default(); length]
}

/// `MEM_new_uninitialized<T>(name)`: storage without construction; contents
/// unspecified upstream. Free with `MEM_delete_void` in the C++ API.
pub fn mem_new_uninitialized_t<T: Default>(_name: &'static str) -> Box<T> {
    Box::new(T::default())
}

/// `MEM_new_array_uninitialized<T>(length, name)`.
pub fn mem_new_array_uninitialized_t<T: Default + Clone>(
    length: usize,
    _name: &'static str,
) -> Vec<T> {
    vec![T::default(); length]
}

/// `MEM_dupalloc<T>(other)`: duplicate a trivially-copyable value; null in,
/// null out.
pub fn mem_dupalloc_t<T: TrivialAfterConstruction>(other: Option<&T>) -> Option<T> {
    other.copied()
}

/* ------------------------------------------------------------------ */
/* Leak-detection data construction.                                   */
/* ------------------------------------------------------------------ */

fn leak_data_store() -> &'static Mutex<Vec<Box<dyn Any + Send>>> {
    static STORE: OnceLock<Mutex<Vec<Box<dyn Any + Send>>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(Vec::new()))
}

/// `MEM_construct_leak_detection_data<T>(args...)`: construct a value that
/// is only destructed after leak detection runs. Thread-safe; the returned
/// `Arc` is the caller's reference, and the static store co-owns it. The
/// value must not own `MEM_*` allocations, or they read as leaks.
pub fn mem_construct_leak_detection_data<T: Send + 'static>(value: T) -> Arc<T> {
    let shared = Arc::new(value);
    leak_data_store()
        .lock()
        .expect("leak data store poisoned")
        .push(Box::new(Arc::clone(&shared)));
    shared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untyped_alloc_free_and_len() {
        let mut block = mem_new_zeroed(100, "test").expect("block");
        assert_eq!(mem_alloc_n_len(Some(&block)), 100);
        assert_eq!(mem_alloc_n_len(None), 0);
        assert!(block.as_slice().iter().all(|&b| b == 0));
        block.as_mut_slice()[0] = 9;
        let copy = mem_dupalloc(Some(&block)).expect("copy");
        assert_eq!(copy.as_slice()[0], 9);
        assert_eq!(copy.name(), "dupli_alloc");
        assert!(mem_dupalloc(None).is_none());
        mem_delete_void(Some(block));
        mem_delete_void(None);
        mem_delete_void(Some(copy));
    }

    #[test]
    fn array_and_aligned_variants() {
        let block = mem_new_array_uninitialized(10, 4, "ints").expect("array");
        assert_eq!(block.len(), 40);
        let aligned = mem_new_array_zeroed_aligned(4, 8, 64, "aligned").expect("aligned");
        assert_eq!(aligned.alignment(), 64);
        assert_eq!(aligned.len(), 32);
        assert!(mem_new_zeroed(usize::MAX, "huge").is_none());
    }

    #[test]
    #[should_panic(expected = "array size overflow aborts")]
    fn array_overflow_aborts() {
        let _ = mem_new_array_uninitialized(usize::MAX, 2, "overflow");
    }

    #[test]
    fn typed_construction_api() {
        let mut slot = Some(mem_new("thing", vec![1, 2, 3]));
        assert_eq!(slot.as_ref().expect("value").name(), "thing");
        mem_safe_delete(&mut slot);
        assert!(slot.is_none());
        mem_delete::<i32>(None);

        let array = mem_new_array::<i32>(3, "array");
        assert_eq!(array, vec![0, 0, 0]);
        assert_eq!(mem_dupalloc_t(Some(&42i32)), Some(42));
        assert_eq!(mem_dupalloc_t::<i32>(None), None);
        assert_eq!(*mem_new_zeroed_t::<i32>("zero"), 0);
        assert_eq!(mem_new_array_zeroed::<u8>(2, "zeros"), vec![0, 0]);
    }

    #[test]
    fn runtime_switching_and_leak_flags() {
        let mut runtime = MemRuntime::default();
        assert_eq!(runtime.allocator, AllocatorKind::LockFree);
        runtime.use_guarded_allocator(0);
        assert_eq!(runtime.allocator, AllocatorKind::Guarded);
        runtime.init_memleak_detection();
        runtime.enable_fail_on_memleak();
        assert!(runtime.leak_detection_initialized && runtime.fail_on_memleak);
    }

    #[test]
    fn leak_detection_data_outlives_caller() {
        let data = mem_construct_leak_detection_data(123i32);
        assert_eq!(*data, 123);
        // Static store co-owns it.
        assert!(Arc::strong_count(&data) >= 2);
    }

    #[test]
    fn size_helpers() {
        assert_eq!(mem_size_optimal(1024), 1024 - MEM_SIZE_OVERHEAD);
        assert!(MEM_MIN_CPP_ALIGNMENT >= core::mem::align_of::<usize>());
        let funcs = CxxClassAllocFuncs { id: "MyClass" };
        assert_eq!(funcs.array_name(), ("MyClass", "[]"));
    }
}
