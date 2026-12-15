// Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_value_map.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_value_map.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Map whose values have a runtime-known type (`GValueMap`). Values are
// allocated from a caller-owned bump allocator and destructed (not freed)
// when removed by dropping the map.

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

/// Minimal bump allocator (the packing `LinearAllocator` of
/// `BLI_linear_allocator.hh`, reduced to what this file needs).
pub struct BumpAllocator { buffers: Vec<(*mut u8, std::alloc::Layout)>, begin: usize, end: usize }
impl BumpAllocator {
    pub fn new() -> Self { Self { buffers: Vec::new(), begin: 0, end: 0 } }
    pub fn allocate(&mut self, size: i64, alignment: i64) -> *mut u8 {
        assert!(size >= 0 && alignment >= 1 && (alignment as u64).is_power_of_two());
        let mask = (alignment - 1) as usize;
        let begin = (self.begin + mask) & !mask;
        if begin + size as usize <= self.end {
            self.begin = begin + size as usize;
            return begin as *mut u8;
        }
        let buf_size = (size + alignment).max(4096) as usize;
        let layout = std::alloc::Layout::from_size_align(buf_size, alignment as usize).unwrap();
        // SAFETY: layout valid; failure aborts like MEM_*.
        let ptr = unsafe { std::alloc::alloc(layout) };
        let ptr = if ptr.is_null() { std::alloc::handle_alloc_error(layout) } else { ptr };
        self.buffers.push((ptr, layout));
        self.begin = ptr as usize;
        self.end = self.begin + buf_size;
        self.allocate(size, alignment)
    }
}
impl Drop for BumpAllocator {
    fn drop(&mut self) {
        for (ptr, layout) in self.buffers.drain(..) {
            // SAFETY: allocated above with this layout, freed once.
            unsafe { std::alloc::dealloc(ptr, layout) }
        }
    }
}

use std::collections::HashMap;
use std::hash::Hash;

/// Generic mutable pointer into allocator memory (see `BLI_generic_pointer.hh`).
#[derive(Clone, Copy, Debug)]
pub struct GMutablePointer { pub ty: &'static CppType, pub data: *mut u8 }
/// Generic const pointer.
#[derive(Clone, Copy, Debug)]
pub struct GPointer { pub ty: &'static CppType, pub data: *const u8 }
impl From<GMutablePointer> for GPointer {
    fn from(p: GMutablePointer) -> Self { Self { ty: p.ty, data: p.data } }
}

pub struct GValueMap<Key> {
    values: HashMap<Key, GMutablePointer>,
}
impl<Key> Default for GValueMap<Key> {
    fn default() -> Self { Self { values: HashMap::new() } }
}

impl<Key: Eq + Hash> GValueMap<Key> {
    pub fn new() -> Self { Self::default() }

    /// Insert an already-constructed value; the map destructs it on drop.
    /// Panics if the key exists (`add_new` upstream).
    pub fn add_new_direct(&mut self, key: Key, value: GMutablePointer) {
        assert!(self.values.insert(key, value).is_none(), "key already exists");
    }
    /// Move-construct a copy of `value` into allocator memory and insert it.
    /// The caller still owns (and must destruct) the source value.
    pub fn add_new_by_move(&mut self, allocator: &mut BumpAllocator, key: Key, value: GMutablePointer) {
        let buffer = allocator.allocate(value.ty.size, value.ty.alignment);
        // SAFETY: buffer is fresh storage; source stays valid (moved-from).
        unsafe { value.ty.move_construct(value.data, buffer) }
        self.add_new_direct(key, GMutablePointer { ty: value.ty, data: buffer });
    }
    /// Copy-construct `value` into allocator memory and insert it.
    pub fn add_new_by_copy(&mut self, allocator: &mut BumpAllocator, key: Key, value: GPointer) {
        let buffer = allocator.allocate(value.ty.size, value.ty.alignment);
        // SAFETY: buffer is fresh storage for this type.
        unsafe { value.ty.copy_construct(value.data, buffer) }
        self.add_new_direct(key, GMutablePointer { ty: value.ty, data: buffer });
    }
    /// Insert a typed value by copy.
    pub fn add_new<T: 'static + Default + Clone>(
        &mut self, allocator: &mut BumpAllocator, key: Key, value: &T,
    ) {
        self.add_new_by_copy(allocator, key,
            GPointer { ty: CppType::of::<T>(), data: value as *const T as *const u8 });
    }
    /// Insert a typed value by move.
    pub fn add_new_moved<T: 'static + Default + Clone>(
        &mut self, allocator: &mut BumpAllocator, key: Key, mut value: T,
    ) {
        self.add_new_by_move(allocator, key,
            GMutablePointer { ty: CppType::of::<T>(), data: &mut value as *mut T as *mut u8 });
        // `value` is now moved-from (default); dropping it is the caller's
        // destruct duty upstream, done here by scope exit.
    }
    /// Remove and return the value; caller must destruct/free it.
    pub fn extract(&mut self, key: &Key) -> GMutablePointer {
        self.values.remove(key).expect("key exists")
    }
    /// Remove and return the value as a typed `T`.
    pub fn extract_typed<T: 'static + Default>(&mut self, key: &Key) -> T {
        let value = self.extract(key);
        assert!(value.ty.is::<T>());
        let mut out = T::default();
        // SAFETY: type checked; source removed from map, destructed by relocate.
        unsafe { value.ty.relocate_assign(value.data, &mut out as *mut T as *mut u8) }
        out
    }
    pub fn lookup(&self, key: &Key) -> GPointer {
        (*self.values.get(key).expect("key exists")).into()
    }
    pub fn lookup_typed<T: 'static>(&self, key: &Key) -> &T {
        let value = self.values.get(key).expect("key exists");
        assert!(value.ty.is::<T>() && !value.data.is_null());
        // SAFETY: type checked; value lives in allocator memory owned by
        // the caller, who must keep it alive while the map is used.
        unsafe { &*value.data.cast::<T>() }
    }
    pub fn contains(&self, key: &Key) -> bool { self.values.contains_key(key) }
}
impl<Key> Drop for GValueMap<Key> {
    fn drop(&mut self) {
        for value in self.values.values() {
            // SAFETY: values still in the map are initialized and are
            // destructed exactly once here; memory belongs to the allocator.
            unsafe { value.ty.destruct(value.data) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn value_map() {
        let mut alloc = BumpAllocator::new();
        let mut map: GValueMap<&str> = GValueMap::new();
        map.add_new(&mut alloc, "name", &String::from("blender"));
        map.add_new_moved(&mut alloc, "count", 42i32);
        assert!(map.contains(&"name"));
        assert_eq!(map.lookup_typed::<String>(&"name"), "blender");
        assert_eq!(map.extract_typed::<i32>(&"count"), 42);
        assert!(!map.contains(&"count"));
    }
}
