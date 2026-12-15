// Rust port of upstream Blender file `source/blender/blenlib/BLI_linear_allocator.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_linear_allocator.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 316;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Bump allocator: hands out consecutive buffers, never reuses or frees
// individual allocations. Everything is released when the allocator drops.
// Small allocations are packed into growing buffers (up to 4 KiB); larger
// ones get a dedicated buffer so they do not waste packing space.

/// Runtime type descriptor: the Rust stand-in for `CPPType`, defined locally
/// so this file is self-contained. Function pointers operate on raw storage;
/// each is only called under the documented preconditions of the method
/// that wraps it.
#[derive(Clone, Copy)]
pub struct CppType {
    pub name: &'static str,
    pub size: i64,
    pub alignment: i64,
    pub is_trivially_destructible: bool,
    type_id: std::any::TypeId,
    default_construct_fn: unsafe fn(*mut u8),
    copy_construct_fn: unsafe fn(*const u8, *mut u8),
    move_construct_fn: unsafe fn(*mut u8, *mut u8),
    copy_assign_fn: unsafe fn(*const u8, *mut u8),
    move_assign_fn: unsafe fn(*mut u8, *mut u8),
    destruct_fn: unsafe fn(*mut u8),
}
impl std::fmt::Debug for CppType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CppType({})", self.name)
    }
}
impl PartialEq for CppType { fn eq(&self, other: &Self) -> bool { self.type_id == other.type_id } }
impl Eq for CppType {}

impl CppType {
    /// Descriptor for a concrete Rust type. `T: Default + Clone` covers the
    /// default/copy operations Blender requires of generic element types.
    pub fn of<T: 'static + Default + Clone>() -> &'static CppType {
        // One descriptor per type, leaked once (like the process-wide
        // CPPType registry upstream). A plain `static` here would be
        // shared by every monomorphization of `of::<T>` (statics are not
        // generic), so descriptors are keyed by `TypeId` in a registry.
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        static REGISTRY: OnceLock<Mutex<HashMap<std::any::TypeId, &'static CppType>>> =
            OnceLock::new();
        let registry = REGISTRY.get_or_init(|| Mutex::new(HashMap::new()));
        let mut map = registry.lock().unwrap();
        if let Some(ty) = map.get(&std::any::TypeId::of::<T>()) {
            return *ty;
        }
        let ty: &'static CppType = Box::leak(Box::new(CppType {
            name: std::any::type_name::<T>(),
            size: std::mem::size_of::<T>() as i64,
            alignment: std::mem::align_of::<T>() as i64,
            is_trivially_destructible: !std::mem::needs_drop::<T>(),
            type_id: std::any::TypeId::of::<T>(),
            // SAFETY (all): callers guarantee dst/src point to storage of
            // this type in the state each operation requires.
            default_construct_fn: |dst| unsafe { dst.cast::<T>().write(T::default()) },
            copy_construct_fn: |src, dst| unsafe { dst.cast::<T>().write((*src.cast::<T>()).clone()) },
            move_construct_fn: |src, dst| unsafe { dst.cast::<T>().write(std::ptr::read(src.cast::<T>())) },
            copy_assign_fn: |src, dst| unsafe { *dst.cast::<T>() = (*src.cast::<T>()).clone() },
            move_assign_fn: |src, dst| unsafe { *dst.cast::<T>() = std::mem::take(&mut *src.cast::<T>()) },
            destruct_fn: |ptr| unsafe { std::ptr::drop_in_place(ptr.cast::<T>()) },
        }));
        map.insert(std::any::TypeId::of::<T>(), ty);
        ty
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == std::any::TypeId::of::<T>() }
    pub fn pointer_has_valid_alignment(&self, ptr: *const u8) -> bool {
        (ptr as usize) & (self.alignment as usize - 1) == 0
    }
    fn offset(&self, ptr: *mut u8, i: i64) -> *mut u8 {
        // SAFETY: callers keep i within the allocation they own.
        unsafe { ptr.add((i * self.size) as usize) }
    }
    /// # Safety: `dst` is uninitialized storage for one element.
    pub unsafe fn default_construct(&self, dst: *mut u8) { unsafe { (self.default_construct_fn)(dst) } }
    /// # Safety: `dst` is uninitialized storage for `n` elements.
    pub unsafe fn default_construct_n(&self, dst: *mut u8, n: i64) {
        for i in 0..n { unsafe { self.default_construct(self.offset(dst, i)) } }
    }
    /// # Safety: `src` initialized, `dst` uninitialized storage.
    pub unsafe fn copy_construct(&self, src: *const u8, dst: *mut u8) {
        unsafe { (self.copy_construct_fn)(src, dst) }
    }
    /// # Safety: `src` initialized, `dst` uninitialized; `src` is consumed.
    pub unsafe fn move_construct(&self, src: *mut u8, dst: *mut u8) {
        unsafe { (self.move_construct_fn)(src, dst) }
    }
    /// # Safety: both initialized.
    pub unsafe fn copy_assign(&self, src: *const u8, dst: *mut u8) {
        unsafe { (self.copy_assign_fn)(src, dst) }
    }
    /// # Safety: both initialized, `n` elements each.
    pub unsafe fn copy_assign_n(&self, src: *const u8, dst: *mut u8, n: i64) {
        for i in 0..n {
            // SAFETY: forwarded per-element.
            unsafe { self.copy_assign(src.add((i * self.size) as usize), self.offset(dst, i)) }
        }
    }
    /// # Safety: `ptr` initialized; it must not be used afterwards.
    pub unsafe fn destruct(&self, ptr: *mut u8) { unsafe { (self.destruct_fn)(ptr) } }
    /// # Safety: `ptr` holds `n` initialized elements.
    pub unsafe fn destruct_n(&self, ptr: *mut u8, n: i64) {
        if self.is_trivially_destructible { return; }
        for i in 0..n { unsafe { self.destruct(self.offset(ptr, i)) } }
    }
    /// Move-assign into initialized `dst`, then destruct `src`.
    /// # Safety: both initialized; `src` must not be used afterwards.
    pub unsafe fn relocate_assign(&self, src: *mut u8, dst: *mut u8) {
        // SAFETY: forwarded; src destructed after the move.
        unsafe { (self.move_assign_fn)(src, dst); self.destruct(src) }
    }
    /// Move-construct into uninitialized `dst`, leaving `src` consumed.
    /// # Safety: `src` initialized, `dst` uninitialized storage.
    pub unsafe fn relocate_construct(&self, src: *mut u8, dst: *mut u8) {
        unsafe { self.move_construct(src, dst) }
    }
    /// # Safety: `src` holds `n` initialized, `dst` uninitialized storage.
    pub unsafe fn relocate_construct_n(&self, src: *mut u8, dst: *mut u8, n: i64) {
        for i in 0..n {
            // SAFETY: forwarded per-element.
            unsafe { self.relocate_construct(self.offset(src, i), self.offset(dst, i)) }
        }
    }
}

use std::alloc::{alloc, dealloc, Layout};

/// Buffers larger than this are not packed with smaller allocations.
pub const LARGE_BUFFER_THRESHOLD: i64 = 4096;

struct OwnedBuffer { ptr: *mut u8, layout: Layout }

pub struct LinearAllocator {
    owned_buffers: Vec<OwnedBuffer>,
    current_begin: usize,
    current_end: usize,
    /// Debug accounting (`BLI_DEBUG_LINEAR_ALLOCATOR_SIZE` upstream), always kept.
    pub user_requested_size: i64,
    pub owned_allocation_size: i64,
}
impl Default for LinearAllocator { fn default() -> Self { Self::new() } }

impl LinearAllocator {
    pub fn new() -> Self {
        Self { owned_buffers: Vec::new(), current_begin: 0, current_end: 0,
               user_requested_size: 0, owned_allocation_size: 0 }
    }

    /// Allocate `size` bytes at `alignment` (power of two). The memory is
    /// uninitialized and lives until this allocator is dropped.
    pub fn allocate(&mut self, size: i64, alignment: i64) -> *mut u8 {
        // `is_power_of_two` exists only on unsigned ints; the `alignment >= 1`
        // guard (short-circuiting) makes the cast exact for accepted values.
        assert!(size >= 0 && alignment >= 1 && (alignment as u64).is_power_of_two());
        let mask = (alignment - 1) as usize;
        let begin = (self.current_begin + mask) & !mask;
        let end = begin + size as usize;
        if end <= self.current_end {
            self.user_requested_size += size;
            self.current_begin = end;
            return begin as *mut u8;
        }
        if size <= LARGE_BUFFER_THRESHOLD {
            self.allocate_new_buffer(size + alignment, alignment);
            return self.allocate(size, alignment);
        }
        self.user_requested_size += size;
        self.allocated_owned(size, alignment)
    }
    /// Allocate storage for one `T` (uninitialized).
    pub fn allocate_t<T>(&mut self) -> *mut T {
        self.allocate(std::mem::size_of::<T>() as i64, std::mem::align_of::<T>() as i64).cast::<T>()
    }
    /// Allocate storage for a runtime-typed value (uninitialized).
    pub fn allocate_type(&mut self, ty: &CppType) -> *mut u8 { self.allocate(ty.size, ty.alignment) }
    /// Allocate storage for `size` elements of `T` (uninitialized).
    pub fn allocate_array<T>(&mut self, size: i64) -> *mut T {
        assert!(size >= 0);
        self.allocate(std::mem::size_of::<T>() as i64 * size, std::mem::align_of::<T>() as i64)
            .cast::<T>()
    }
    pub fn allocate_array_type(&mut self, ty: &CppType, size: i64) -> *mut u8 {
        self.allocate(ty.size * size, ty.alignment)
    }
    /// Construct one `T` in allocator memory. The value is destructed when
    /// the returned guard drops; the memory itself is never freed early.
    pub fn construct<T>(&mut self, value: T) -> DestructPtr<T> {
        let ptr = self.allocate_t::<T>();
        // SAFETY: ptr is fresh storage for one T.
        unsafe { ptr.write(value) };
        DestructPtr { ptr }
    }
    /// Construct `size` copies of `value` (cloned) in allocator memory.
    /// Caller is responsible for destructing them (see `destruct_array`).
    pub fn construct_array<T: Clone>(&mut self, size: i64, value: &T) -> *mut T {
        let array = self.allocate_array::<T>(size);
        for i in 0..size {
            // SAFETY: i is within the fresh array storage.
            unsafe { array.add(i as usize).write(value.clone()) };
        }
        array
    }
    /// Copy `src` into allocator memory; empty input yields a null pointer
    /// with length 0, matching upstream's empty span.
    pub fn construct_array_copy<T: Clone>(&mut self, src: &[T]) -> (*mut T, i64) {
        if src.is_empty() { return (std::ptr::null_mut(), 0); }
        let dst = self.allocate_array::<T>(src.len() as i64);
        for (i, v) in src.iter().enumerate() {
            // SAFETY: i is within the fresh array storage.
            unsafe { dst.add(i).write(v.clone()) };
        }
        (dst, src.len() as i64)
    }
    /// Copy a string into allocator memory, NUL-terminated.
    pub fn copy_string(&mut self, s: &str) -> *const u8 {
        let buffer = self.allocate(s.len() as i64 + 1, 1);
        // SAFETY: buffer holds s.len() + 1 bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(s.as_ptr(), buffer, s.len());
            *buffer.add(s.len()) = 0;
        }
        buffer
    }
    /// Allocate `amount` elements plus an array of pointers to them.
    /// Returns the pointer array; elements are uninitialized.
    pub fn allocate_elements_and_pointer_array(
        &mut self, amount: i64, element_size: i64, element_alignment: i64,
    ) -> *mut *mut u8 {
        let pointers = self.allocate(amount * 8, 8).cast::<*mut u8>();
        let elements = self.allocate(amount * element_size, element_alignment);
        for i in 0..amount {
            // SAFETY: both arrays have room for `amount` entries.
            unsafe { *pointers.add(i as usize) = elements.add((i * element_size) as usize) };
        }
        pointers
    }
    /// Like above, but constructs each element from a clone of `value`.
    pub fn construct_elements_and_pointer_array<T: Clone>(
        &mut self, n: i64, value: &T,
    ) -> *mut *mut T {
        let pointers = self.allocate_elements_and_pointer_array(
            n, std::mem::size_of::<T>() as i64, std::mem::align_of::<T>() as i64)
            .cast::<*mut T>();
        for i in 0..n {
            // SAFETY: element storage is fresh and correctly aligned.
            unsafe { (*pointers.add(i as usize)).write(value.clone()) };
        }
        pointers
    }
    /// Use up `buffer` before allocating new memory. Only valid before any
    /// owned buffer exists. The buffer must outlive this allocator.
    ///
    /// # Safety: `buffer` must be valid for `size` bytes for the allocator's
    /// whole lifetime, and handed-out memory is uninitialized.
    pub unsafe fn provide_buffer(&mut self, buffer: *mut u8, size: i64) {
        assert!(self.owned_buffers.is_empty());
        self.current_begin = buffer as usize;
        self.current_end = self.current_begin + size as usize;
    }
    /// Give back the tail of the most recent (small) allocation, from
    /// `free_after` onwards, so later allocations can reuse it.
    pub fn free_end_of_previous_allocation(&mut self, original_size: i64, free_after: *const u8) {
        if original_size <= LARGE_BUFFER_THRESHOLD {
            let new_begin = free_after as usize;
            assert!(new_begin <= self.current_begin);
            if self.current_begin > new_begin { self.current_begin = new_begin; }
        }
    }
    /// Take ownership of `other`'s buffers; `other` is reset to empty.
    /// Buffers provided to `other` via `provide_buffer` must outlive `self`.
    pub fn transfer_ownership_from(&mut self, other: &mut LinearAllocator) {
        self.owned_buffers.append(&mut other.owned_buffers);
        self.user_requested_size += other.user_requested_size;
        self.owned_allocation_size += other.owned_allocation_size;
        *other = LinearAllocator::new();
    }

    fn allocate_new_buffer(&mut self, min_size: i64, min_alignment: i64) {
        let mut size = min_size;
        if size <= LARGE_BUFFER_THRESHOLD {
            // Grow gradually: 64, 128, ... capped by the threshold.
            let grow = 1i64 << (self.owned_buffers.len() as i64 + 6).min(20);
            size = LARGE_BUFFER_THRESHOLD.min(size.max(grow));
        }
        let buffer = self.allocated_owned(size, min_alignment);
        self.current_begin = buffer as usize;
        self.current_end = self.current_begin + size as usize;
    }
    fn allocated_owned(&mut self, size: i64, alignment: i64) -> *mut u8 {
        let layout = Layout::from_size_align((size.max(1)) as usize, alignment as usize)
            .expect("invalid layout");
        // SAFETY: layout is valid; failure aborts like MEM_*.
        let ptr = unsafe { alloc(layout) };
        let ptr = if ptr.is_null() { std::alloc::handle_alloc_error(layout) } else { ptr };
        self.owned_buffers.push(OwnedBuffer { ptr, layout });
        self.owned_allocation_size += size;
        ptr
    }
}
impl Drop for LinearAllocator {
    fn drop(&mut self) {
        for buffer in self.owned_buffers.drain(..) {
            // SAFETY: each buffer was allocated with this exact layout and
            // is freed exactly once here. Elements inside are the caller's
            // responsibility, as upstream.
            unsafe { dealloc(buffer.ptr, buffer.layout) }
        }
    }
}

/// Owns destruction (not freeing) of a value in allocator memory:
/// `destruct_ptr<T>` upstream.
pub struct DestructPtr<T> { ptr: *mut T }
impl<T> DestructPtr<T> {
    pub fn get(&self) -> *mut T { self.ptr }
    /// Release without destructing; caller takes over that duty.
    pub fn release(mut self) -> *mut T {
        let ptr = self.ptr;
        self.ptr = std::ptr::null_mut();
        ptr
    }
}
impl<T> std::ops::Deref for DestructPtr<T> {
    type Target = T;
    // SAFETY: ptr holds a live T until this guard drops.
    fn deref(&self) -> &T { unsafe { &*self.ptr } }
}
impl<T> std::ops::DerefMut for DestructPtr<T> {
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.ptr } }
}
impl<T> Drop for DestructPtr<T> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: value was constructed by `construct` and not yet dropped.
            unsafe { std::ptr::drop_in_place(self.ptr) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packing_and_large() {
        let mut a = LinearAllocator::new();
        let p1 = a.allocate(10, 8);
        let p2 = a.allocate(10, 8);
        assert_eq!(p2 as usize - p1 as usize, 16); // aligned up
        let big = a.allocate(8192, 64);
        assert_eq!(big as usize % 64, 0);
        // Small allocation after a large one still packs into the old buffer.
        let p3 = a.allocate(8, 8);
        assert_eq!(p3 as usize - p2 as usize, 16);
        let v = a.construct(String::from("x"));
        assert_eq!(&*v, "x");
        let s = a.copy_string("abc");
        // SAFETY: s is NUL-terminated allocator memory.
        assert_eq!(unsafe { std::ffi::CStr::from_ptr(s.cast()) }.to_str().unwrap(), "abc");
    }
    #[test]
    fn free_end_reuses() {
        let mut a = LinearAllocator::new();
        let p = a.allocate(64, 8);
        // SAFETY: p+16 is inside the allocation just made.
        a.free_end_of_previous_allocation(64, unsafe { p.add(16) });
        assert_eq!(a.allocate(8, 8) as usize, p as usize + 16);
    }
}
