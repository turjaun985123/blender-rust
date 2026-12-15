// Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_vector_array.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_vector_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Fixed number of dynamically growing vectors of a runtime-known type
// (`GVectorArray`), packed into one bump allocator instead of many
// separate allocations. Reallocated vector memory is not reused.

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
        // `is_power_of_two` exists only on unsigned integers; the
        // `alignment >= 1` check short-circuits before the cast.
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

/// Read-only generic span (see `BLI_generic_span.hh`).
#[derive(Clone, Copy, Debug)]
pub struct GSpan { ty: &'static CppType, data: *const u8, size: i64 }
impl GSpan {
    pub fn new(ty: &'static CppType, data: *const u8, size: i64) -> Self {
        assert!(size >= 0 && (!data.is_null() || size == 0));
        Self { ty, data, size }
    }
    pub fn from_slice<T: 'static + Default + Clone>(v: &[T]) -> Self {
        Self::new(CppType::of::<T>(), v.as_ptr() as *const u8, v.len() as i64)
    }
    pub fn ty(&self) -> &'static CppType { self.ty }
    pub fn size(&self) -> i64 { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn data(&self) -> *const u8 { self.data }
    pub fn get(&self, i: i64) -> *const u8 {
        assert!(i >= 0 && i < self.size);
        // SAFETY: i inside the span.
        unsafe { self.data.add((i * self.ty.size) as usize) }
    }
}
/// Mutable generic span (see `BLI_generic_span.hh`).
#[derive(Clone, Copy, Debug)]
pub struct GMutableSpan { ty: &'static CppType, data: *mut u8, size: i64 }
impl GMutableSpan {
    pub fn new(ty: &'static CppType, data: *mut u8, size: i64) -> Self {
        assert!(size >= 0 && (!data.is_null() || size == 0));
        Self { ty, data, size }
    }
    pub fn ty(&self) -> &'static CppType { self.ty }
    pub fn size(&self) -> i64 { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn data(&self) -> *mut u8 { self.data }
    pub fn get(&self, i: i64) -> *mut u8 {
        assert!(i >= 0 && i < self.size);
        // SAFETY: i inside the span.
        unsafe { self.data.add((i * self.ty.size) as usize) }
    }
    /// # Safety: element type is `T` (checked) and span is valid/unique.
    /// The span is a raw-pointer view (like upstream), so the returned
    /// slice's lifetime `'a` is chosen by the caller, who must ensure
    /// the storage outlives `'a` and is not aliased during it. Tying
    /// `'a` to `&self` instead would make the slice borrow the local
    /// span value rather than the storage it points at.
    pub unsafe fn typed<'a, T: 'static>(&self) -> &'a mut [T] {
        assert!(self.ty.is::<T>());
        if self.size == 0 { return &mut []; }
        // SAFETY: forwarded from caller.
        unsafe { std::slice::from_raw_parts_mut(self.data.cast::<T>(), self.size as usize) }
    }
}
impl From<GMutableSpan> for GSpan {
    fn from(s: GMutableSpan) -> Self { GSpan::new(s.ty, s.data, s.size) }
}

struct Item {
    start: *mut u8,
    length: i64,
    capacity: i64,
}

pub struct GVectorArray {
    allocator: BumpAllocator,
    ty: &'static CppType,
    element_size: i64,
    items: Vec<Item>,
}

impl GVectorArray {
    pub fn new(ty: &'static CppType, array_size: i64) -> Self {
        assert!(array_size >= 0);
        Self {
            allocator: BumpAllocator::new(),
            ty,
            element_size: ty.size,
            items: (0..array_size)
                .map(|_| Item { start: std::ptr::null_mut(), length: 0, capacity: 0 })
                .collect(),
        }
    }
    pub fn size(&self) -> i64 { self.items.len() as i64 }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn ty(&self) -> &'static CppType { self.ty }

    /// Append a copy of the initialized value at `value` to vector `index`.
    /// # Safety: `value` points to an initialized element of `ty()`.
    pub unsafe fn append(&mut self, index: i64, value: *const u8) {
        let item = &mut self.items[index as usize];
        if item.length == item.capacity {
            let min_capacity = item.capacity + 1;
            self.realloc_to_at_least(index, min_capacity);
        }
        let item = &mut self.items[index as usize];
        // SAFETY: capacity ensured; destination slot is uninitialized.
        unsafe {
            let dst = item.start.add((self.element_size * item.length) as usize);
            self.ty.copy_construct(value, dst);
        }
        item.length += 1;
    }
    /// Append all values of a generic span to vector `index`.
    pub fn extend_span(&mut self, index: i64, values: GSpan) {
        assert_eq!(values.ty(), self.ty);
        for i in 0..values.size() {
            // SAFETY: span elements are initialized values of this type.
            unsafe { self.append(index, values.get(i)) }
        }
    }
    /// Append, for each index in `mask`, the corresponding vector of
    /// `values` (given as spans) onto this array's vector at that index.
    pub fn extend_masked(&mut self, mask: &[i64], values: &[GSpan]) {
        for &i in mask {
            self.extend_span(i, values[i as usize]);
        }
    }
    /// Destruct and clear the vectors at the masked indices.
    pub fn clear(&mut self, mask: &[i64]) {
        for &i in mask {
            let item = &mut self.items[i as usize];
            if !item.start.is_null() {
                // SAFETY: `length` initialized elements.
                unsafe { self.ty.destruct_n(item.start, item.length) }
            }
            item.length = 0;
        }
    }
    pub fn get(&self, index: i64) -> GSpan {
        let item = &self.items[index as usize];
        GSpan::new(self.ty, item.start, item.length)
    }
    pub fn get_mut(&mut self, index: i64) -> GMutableSpan {
        let item = &mut self.items[index as usize];
        GMutableSpan::new(self.ty, item.start, item.length)
    }
    fn realloc_to_at_least(&mut self, index: i64, min_capacity: i64) {
        let item = &self.items[index as usize];
        let new_capacity = min_capacity.max(item.length * 2);
        let new_buffer = self.allocator.allocate(self.element_size * new_capacity, self.ty.alignment);
        let item = &mut self.items[index as usize];
        if item.length > 0 {
            // SAFETY: old elements initialized, new buffer uninitialized;
            // old memory stays in the bump allocator, never reused.
            unsafe { self.ty.relocate_construct_n(item.start, new_buffer, item.length) }
        }
        item.start = new_buffer;
        item.capacity = new_capacity;
    }
}
impl Drop for GVectorArray {
    fn drop(&mut self) {
        if self.ty.is_trivially_destructible { return; }
        for item in &self.items {
            if !item.start.is_null() {
                // SAFETY: `length` initialized elements, destructed once.
                unsafe { self.ty.destruct_n(item.start, item.length) }
            }
        }
    }
}

/// Virtual-vector-array adapter over a `GVectorArray`
/// (`GVVectorArray_For_GVectorArray`): element access copy-assigns.
pub struct GVVectorArrayForGVectorArray<'a> {
    vector_array: &'a GVectorArray,
}
impl<'a> GVVectorArrayForGVectorArray<'a> {
    pub fn new(vector_array: &'a GVectorArray) -> Self { Self { vector_array } }
    pub fn size(&self) -> i64 { self.vector_array.size() }
    pub fn ty(&self) -> &'static CppType { self.vector_array.ty() }
    pub fn is_single(&self) -> bool { false }
    pub fn get_vector_size(&self, index: i64) -> i64 {
        self.vector_array.get(index).size()
    }
    /// Copy-assign element `element_index` of vector `index` into `dst`.
    /// # Safety: `dst` points to an initialized element of `ty()`.
    pub unsafe fn get_vector_element(&self, index: i64, element_index: i64, dst: *mut u8) {
        let span = self.vector_array.get(index);
        // SAFETY: span element and dst are initialized values of ty().
        unsafe { self.ty().copy_assign(span.get(element_index), dst) }
    }
    /// Default-construct `dst`, then copy the element into it.
    /// # Safety: `dst` points to uninitialized storage for `ty()`.
    pub unsafe fn get_vector_element_to_uninitialized(
        &self, index: i64, element_index: i64, dst: *mut u8) {
        // SAFETY: dst uninitialized per caller; then initialized for assign.
        unsafe {
            self.ty().default_construct(dst);
            self.get_vector_element(index, element_index, dst);
        }
    }
}

/// Typed mutable reference wrapper (`GVectorArray_TypedMutableRef`).
pub struct GVectorArrayTypedMutableRef<'a, T> {
    vector_array: &'a mut GVectorArray,
    _marker: std::marker::PhantomData<T>,
}
impl<'a, T: 'static + Default + Clone> GVectorArrayTypedMutableRef<'a, T> {
    pub fn new(vector_array: &'a mut GVectorArray) -> Self {
        assert!(vector_array.ty().is::<T>());
        Self { vector_array, _marker: std::marker::PhantomData }
    }
    pub fn size(&self) -> i64 { self.vector_array.size() }
    pub fn is_empty(&self) -> bool { self.vector_array.is_empty() }
    pub fn append(&mut self, index: i64, value: &T) {
        // SAFETY: value is an initialized T, matching the checked type.
        unsafe { self.vector_array.append(index, value as *const T as *const u8) }
    }
    pub fn extend(&mut self, index: i64, values: &[T]) {
        self.vector_array.extend_span(index, GSpan::from_slice(values));
    }
    pub fn get_mut(&mut self, index: i64) -> &mut [T] {
        let span = self.vector_array.get_mut(index);
        // SAFETY: type checked in `new`; span is valid and uniquely borrowed.
        unsafe { span.typed::<T>() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grows_and_clears() {
        let mut arrays = GVectorArray::new(CppType::of::<String>(), 2);
        {
            let mut typed = GVectorArrayTypedMutableRef::<String>::new(&mut arrays);
            typed.append(0, &String::from("a"));
            typed.extend(0, &[String::from("b"), String::from("c")]);
            typed.append(1, &String::from("z"));
            assert_eq!(typed.get_mut(0), &["a", "b", "c"]);
        }
        arrays.clear(&[0]);
        assert_eq!(arrays.get(0).size(), 0);
        assert_eq!(arrays.get(1).size(), 1);
    }
}
