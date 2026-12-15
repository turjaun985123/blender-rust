// Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_span.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_span.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 281;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Generic spans: like `&[T]`, but the element type is known only at runtime.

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

/// Read-only generic span (`GSpan`).
#[derive(Clone, Copy, Debug, Default)]
pub struct GSpan {
    ty: Option<&'static CppType>,
    data: *const u8,
    size: i64,
}
impl GSpan {
    pub fn new(ty: Option<&'static CppType>, data: *const u8, size: i64) -> Self {
        assert!(size >= 0);
        assert!(!data.is_null() || size == 0);
        assert!(size == 0 || ty.is_some());
        if let Some(t) = ty { assert!(data.is_null() || t.pointer_has_valid_alignment(data)); }
        Self { ty, data, size }
    }
    pub fn from_slice<T: 'static + Default + Clone>(values: &[T]) -> Self {
        Self::new(Some(CppType::of::<T>()), values.as_ptr() as *const u8, values.len() as i64)
    }
    pub fn ty(&self) -> &'static CppType { self.ty.expect("span has a type") }
    pub fn ty_ptr(&self) -> Option<&'static CppType> { self.ty }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn size(&self) -> i64 { self.size }
    pub fn size_in_bytes(&self) -> i64 { self.ty().size * self.size }
    pub fn data(&self) -> *const u8 { self.data }
    /// Pointer to element `index`.
    pub fn get(&self, index: i64) -> *const u8 {
        assert!(index >= 0 && index < self.size);
        // SAFETY: index is inside the span the caller vouched for.
        unsafe { self.data.add((index * self.ty().size) as usize) }
    }
    /// # Safety: element type must be `T` (checked) and the span must
    /// actually reference `size` initialized `T`s for the slice lifetime.
    pub unsafe fn typed<T: 'static>(&self) -> &[T] {
        assert!(self.size == 0 || self.ty.is_some());
        assert!(self.ty.is_none_or(|t| t.is::<T>()));
        if self.size == 0 { return &[]; }
        // SAFETY: forwarded from caller.
        unsafe { std::slice::from_raw_parts(self.data.cast::<T>(), self.size as usize) }
    }
    pub fn slice(&self, start: i64, size: i64) -> Self {
        assert!(start >= 0 && size >= 0);
        assert!(start + size <= self.size || size == 0);
        let data = if self.data.is_null() { self.data } else {
            // SAFETY: start is within (or one past) the span.
            unsafe { self.data.add((start * self.ty().size) as usize) }
        };
        Self::new(self.ty, data, size)
    }
    pub fn slice_range(&self, range: std::ops::Range<i64>) -> Self {
        self.slice(range.start, range.end - range.start)
    }
    pub fn drop_front(&self, n: i64) -> Self {
        assert!(n >= 0);
        self.slice(n.min(self.size), (self.size - n).max(0))
    }
    pub fn drop_back(&self, n: i64) -> Self {
        assert!(n >= 0);
        Self::new(self.ty, self.data, (self.size - n).max(0))
    }
    pub fn take_front(&self, n: i64) -> Self {
        assert!(n >= 0);
        Self::new(self.ty, self.data, self.size.min(n))
    }
    pub fn take_back(&self, n: i64) -> Self {
        assert!(n >= 0);
        let new_size = self.size.min(n);
        self.slice(self.size - new_size, new_size)
    }
}

/// Mutable generic span (`GMutableSpan`).
#[derive(Clone, Copy, Debug, Default)]
pub struct GMutableSpan {
    ty: Option<&'static CppType>,
    data: *mut u8,
    size: i64,
}
impl GMutableSpan {
    pub fn new(ty: Option<&'static CppType>, data: *mut u8, size: i64) -> Self {
        assert!(size >= 0);
        assert!(!data.is_null() || size == 0);
        assert!(size == 0 || ty.is_some());
        if let Some(t) = ty { assert!(data.is_null() || t.pointer_has_valid_alignment(data)); }
        Self { ty, data, size }
    }
    pub fn from_slice<T: 'static + Default + Clone>(values: &mut [T]) -> Self {
        Self::new(Some(CppType::of::<T>()), values.as_mut_ptr() as *mut u8, values.len() as i64)
    }
    pub fn ty(&self) -> &'static CppType { self.ty.expect("span has a type") }
    pub fn ty_ptr(&self) -> Option<&'static CppType> { self.ty }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn size(&self) -> i64 { self.size }
    pub fn size_in_bytes(&self) -> i64 { self.ty().size * self.size }
    pub fn data(&self) -> *mut u8 { self.data }
    pub fn get(&self, index: i64) -> *mut u8 {
        assert!(index >= 0 && index < self.size);
        // SAFETY: index is inside the span.
        unsafe { self.data.add((index * self.ty().size) as usize) }
    }
    /// # Safety: as [`GSpan::typed`], plus no aliasing mutable references.
    pub unsafe fn typed<T: 'static>(&self) -> &mut [T] {
        assert!(self.size == 0 || self.ty.is_some());
        assert!(self.ty.is_none_or(|t| t.is::<T>()));
        if self.size == 0 { return &mut []; }
        // SAFETY: forwarded from caller.
        unsafe { std::slice::from_raw_parts_mut(self.data.cast::<T>(), self.size as usize) }
    }
    pub fn slice(&self, start: i64, size: i64) -> Self {
        assert!(start >= 0 && size >= 0);
        assert!(start + size <= self.size || size == 0);
        let data = if self.data.is_null() { self.data } else {
            // SAFETY: start is within (or one past) the span.
            unsafe { self.data.add((start * self.ty().size) as usize) }
        };
        Self::new(self.ty, data, size)
    }
    pub fn slice_range(&self, range: std::ops::Range<i64>) -> Self {
        self.slice(range.start, range.end - range.start)
    }
    pub fn drop_front(&self, n: i64) -> Self {
        assert!(n >= 0);
        self.slice(n.min(self.size), (self.size - n).max(0))
    }
    pub fn drop_back(&self, n: i64) -> Self {
        assert!(n >= 0);
        Self::new(self.ty, self.data, (self.size - n).max(0))
    }
    pub fn take_front(&self, n: i64) -> Self {
        assert!(n >= 0);
        Self::new(self.ty, self.data, self.size.min(n))
    }
    pub fn take_back(&self, n: i64) -> Self {
        assert!(n >= 0);
        let new_size = self.size.min(n);
        self.slice(self.size - new_size, new_size)
    }
    /// Copy-assign all values from `values` (same type and size).
    /// Destination elements must already be initialized.
    pub fn copy_from(&self, values: GSpan) {
        assert_eq!(self.ty_ptr(), values.ty_ptr());
        assert_eq!(self.size, values.size());
        // SAFETY: both spans hold `size` initialized elements of this type.
        unsafe { self.ty().copy_assign_n(values.data(), self.data, self.size) }
    }
}
impl From<GMutableSpan> for GSpan {
    fn from(span: GMutableSpan) -> Self { GSpan::new(span.ty, span.data, span.size) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn span_ops() {
        let values = [10i32, 20, 30, 40];
        let span = GSpan::from_slice(&values);
        assert_eq!(span.size(), 4);
        assert_eq!(span.size_in_bytes(), 16);
        // SAFETY: span was built from an i32 slice that outlives this.
        assert_eq!(unsafe { span.drop_front(1).take_front(2).typed::<i32>() }, &[20, 30]);
        assert_eq!(unsafe { span.take_back(1).typed::<i32>() }, &[40]);
        let mut dst = [0i32; 4];
        GMutableSpan::from_slice(&mut dst).copy_from(span);
        assert_eq!(dst, values);
    }
}
