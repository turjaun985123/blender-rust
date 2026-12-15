// Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_virtual_vector_array.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_virtual_vector_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Generic virtual vector array: many vectors of a runtime-known type,
// accessed element by element without materializing them.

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
    pub unsafe fn typed<T: 'static>(&self) -> &mut [T] {
        assert!(self.ty.is::<T>());
        if self.size == 0 { return &mut []; }
        // SAFETY: forwarded from caller.
        unsafe { std::slice::from_raw_parts_mut(self.data.cast::<T>(), self.size as usize) }
    }
}
impl From<GMutableSpan> for GSpan {
    fn from(s: GMutableSpan) -> Self { GSpan::new(s.ty, s.data, s.size) }
}

/// The virtual interface (`GVVectorArray`). Implementors provide the two
/// `*_impl` methods; bounds-checked wrappers are provided here.
pub trait GVVectorArray {
    fn ty(&self) -> &'static CppType;
    /// Number of vectors.
    fn size(&self) -> i64;
    fn is_empty(&self) -> bool { self.size() == 0 }
    fn get_vector_size_impl(&self, index: i64) -> i64;
    /// Copy element `index_in_vector` of vector `index` into initialized
    /// storage at `r_value`.
    /// # Safety: `r_value` must point to initialized storage of `ty()`.
    unsafe fn get_vector_element_impl(&self, index: i64, index_in_vector: i64, r_value: *mut u8);
    fn is_single_vector_impl(&self) -> bool { false }

    fn get_vector_size(&self, index: i64) -> i64 {
        assert!(index >= 0 && index < self.size());
        self.get_vector_size_impl(index)
    }
    /// # Safety: `r_value` points to initialized storage of `ty()`.
    unsafe fn get_vector_element(&self, index: i64, index_in_vector: i64, r_value: *mut u8) {
        assert!(index >= 0 && index < self.size());
        assert!(index_in_vector >= 0 && index_in_vector < self.get_vector_size(index));
        // SAFETY: forwarded from caller.
        unsafe { self.get_vector_element_impl(index, index_in_vector, r_value) }
    }
    /// True when the same vector is used at every index.
    fn is_single_vector(&self) -> bool {
        if self.size() == 1 { return true; }
        self.is_single_vector_impl()
    }
}

/// One vector of a [`GVVectorArray`] viewed as a generic virtual array
/// (`GVArray_For_GVVectorArrayIndex`): `get` copy-assigns into initialized
/// storage, `get_to_uninitialized` default-constructs first.
pub struct GVArrayForGVVectorArrayIndex<'a> {
    vector_array: &'a dyn GVVectorArray,
    index: i64,
}
impl<'a> GVArrayForGVVectorArrayIndex<'a> {
    pub fn new(vector_array: &'a dyn GVVectorArray, index: i64) -> Self {
        // Validates the index like upstream's size query in the constructor.
        let _ = vector_array.get_vector_size(index);
        Self { vector_array, index }
    }
    pub fn ty(&self) -> &'static CppType { self.vector_array.ty() }
    pub fn size(&self) -> i64 { self.vector_array.get_vector_size(self.index) }
    /// # Safety: `r_value` points to initialized storage of `ty()`.
    pub unsafe fn get(&self, index_in_vector: i64, r_value: *mut u8) {
        // SAFETY: forwarded.
        unsafe { self.vector_array.get_vector_element(self.index, index_in_vector, r_value) }
    }
    /// # Safety: `r_value` points to uninitialized storage of `ty()`.
    pub unsafe fn get_to_uninitialized(&self, index_in_vector: i64, r_value: *mut u8) {
        // SAFETY: forwarded; default-construct then copy-assign.
        unsafe {
            self.ty().default_construct(r_value);
            self.vector_array.get_vector_element(self.index, index_in_vector, r_value);
        }
    }
}

/// The same generic span repeated at every index
/// (`GVVectorArray_For_SingleGSpan`).
pub struct GVVectorArrayForSingleGSpan {
    span: GSpan,
    size: i64,
}
impl GVVectorArrayForSingleGSpan {
    pub fn new(span: GSpan, size: i64) -> Self { Self { span, size } }
}
impl GVVectorArray for GVVectorArrayForSingleGSpan {
    fn ty(&self) -> &'static CppType { self.span.ty() }
    fn size(&self) -> i64 { self.size }
    fn get_vector_size_impl(&self, _index: i64) -> i64 { self.span.size() }
    unsafe fn get_vector_element_impl(&self, _index: i64, index_in_vector: i64, r_value: *mut u8) {
        // SAFETY: r_value is initialized storage per trait contract.
        unsafe { self.ty().copy_assign(self.span.get(index_in_vector), r_value) }
    }
    fn is_single_vector_impl(&self) -> bool { true }
}

/// The same generic virtual array repeated at every index
/// (`GVVectorArray_For_SingleGVArray`), represented by an element getter
/// closure plus type/size, since `GVArray` itself lives in another file.
pub struct GVVectorArrayForSingleGVArray<F> {
    ty: &'static CppType,
    vector_size: i64,
    size: i64,
    get: F,
}
impl<F> GVVectorArrayForSingleGVArray<F>
where F: Fn(i64, *mut u8) {
    pub fn new(ty: &'static CppType, vector_size: i64, size: i64, get: F) -> Self {
        Self { ty, vector_size, size, get }
    }
}
impl<F> GVVectorArray for GVVectorArrayForSingleGVArray<F>
where F: Fn(i64, *mut u8) {
    fn ty(&self) -> &'static CppType { self.ty }
    fn size(&self) -> i64 { self.size }
    fn get_vector_size_impl(&self, _index: i64) -> i64 { self.vector_size }
    unsafe fn get_vector_element_impl(&self, _index: i64, index_in_vector: i64, r_value: *mut u8) {
        (self.get)(index_in_vector, r_value)
    }
    fn is_single_vector_impl(&self) -> bool { true }
}

/// Typed view over a generic vector array (`VVectorArray_For_GVVectorArray`).
pub struct VVectorArrayForGVVectorArray<'a, T> {
    vector_array: &'a dyn GVVectorArray,
    _marker: std::marker::PhantomData<T>,
}
impl<'a, T: 'static + Default + Clone> VVectorArrayForGVVectorArray<'a, T> {
    pub fn new(vector_array: &'a dyn GVVectorArray) -> Self {
        assert!(vector_array.ty().is::<T>());
        Self { vector_array, _marker: std::marker::PhantomData }
    }
    pub fn size(&self) -> i64 { self.vector_array.size() }
    pub fn get_vector_size(&self, index: i64) -> i64 { self.vector_array.get_vector_size(index) }
    pub fn get_vector_element(&self, index: i64, index_in_vector: i64) -> T {
        let mut value = T::default();
        // SAFETY: value is initialized storage of the checked type.
        unsafe {
            self.vector_array.get_vector_element(
                index, index_in_vector, &mut value as *mut T as *mut u8)
        }
        value
    }
    pub fn is_single_vector(&self) -> bool { self.vector_array.is_single_vector() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_span_repeats() {
        let values = [3i32, 4];
        let arrays = GVVectorArrayForSingleGSpan::new(GSpan::from_slice(&values), 5);
        assert_eq!(arrays.size(), 5);
        assert!(arrays.is_single_vector());
        let typed = VVectorArrayForGVVectorArray::<i32>::new(&arrays);
        assert_eq!(typed.get_vector_size(4), 2);
        assert_eq!(typed.get_vector_element(4, 1), 4);
        let one = GVArrayForGVVectorArrayIndex::new(&arrays, 2);
        let mut out = 0i32;
        // SAFETY: out is initialized i32 storage.
        unsafe { one.get(0, &mut out as *mut i32 as *mut u8) };
        assert_eq!(out, 3);
    }
}
