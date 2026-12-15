// Rust port of upstream Blender file `source/blender/blenlib/BLI_generic_array.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 262;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Owning array whose element type is only known at runtime (`GArray`).
// No small-buffer optimization, unlike the typed `Array`.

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

use std::alloc::{alloc, dealloc, Layout};

pub struct GArray {
    ty: Option<&'static CppType>,
    data: *mut u8,
    size: i64,
    layout: Option<Layout>,
}
impl Default for GArray {
    /// Empty array with no type yet; assign a typed array before use.
    fn default() -> Self { Self { ty: None, data: std::ptr::null_mut(), size: 0, layout: None } }
}

impl GArray {
    fn allocate(ty: &CppType, size: i64) -> (*mut u8, Option<Layout>) {
        if size == 0 { return (std::ptr::null_mut(), None); }
        let layout = Layout::from_size_align((ty.size * size) as usize, ty.alignment as usize)
            .expect("invalid layout");
        // SAFETY: layout valid; failure aborts like MEM_*.
        let ptr = unsafe { alloc(layout) };
        (if ptr.is_null() { std::alloc::handle_alloc_error(layout) } else { ptr }, Some(layout))
    }
    /// Array of `size` default-constructed elements.
    pub fn new(ty: &'static CppType, size: i64) -> Self {
        let mut array = Self::new_uninitialized(ty, size);
        if size > 0 {
            // SAFETY: fresh storage for `size` elements.
            unsafe { ty.default_construct_n(array.data, size) }
        }
        array.size = size;
        array
    }
    /// Array of `size` uninitialized elements (`NoInitialization` upstream).
    pub fn new_uninitialized(ty: &'static CppType, size: i64) -> Self {
        assert!(size >= 0);
        let (data, layout) = Self::allocate(ty, size);
        Self { ty: Some(ty), data, size, layout }
    }
    /// Empty array that only carries a type.
    pub fn with_type(ty: &'static CppType) -> Self {
        Self { ty: Some(ty), ..Self::default() }
    }
    /// Take ownership of `buffer` holding `size` initialized elements.
    /// # Safety: buffer must come from the global allocator with layout
    /// `(ty.size * size, ty.alignment)` (or be null when size is 0).
    pub unsafe fn from_buffer(ty: &'static CppType, buffer: *mut u8, size: i64) -> Self {
        assert!(size >= 0 && (!buffer.is_null() || size == 0));
        assert!(buffer.is_null() || ty.pointer_has_valid_alignment(buffer));
        let layout = if size == 0 { None } else {
            Some(Layout::from_size_align((ty.size * size) as usize, ty.alignment as usize).unwrap())
        };
        Self { ty: Some(ty), data: buffer, size, layout }
    }
    /// Copy values from a generic span.
    pub fn from_span(span: GSpan) -> Self {
        let array = Self::new(span.ty(), span.size());
        if span.size() > 0 {
            // SAFETY: destination default-constructed above, same type/size.
            unsafe { span.ty().copy_assign_n(span.data(), array.data, span.size()) }
        }
        array
    }
    pub fn ty(&self) -> &'static CppType { self.ty.expect("array has a type") }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn size(&self) -> i64 { self.size }
    pub fn data(&self) -> *const u8 { self.data }
    pub fn data_mut(&mut self) -> *mut u8 { self.data }
    pub fn get(&self, index: i64) -> *const u8 {
        assert!(index >= 0 && index < self.size);
        // SAFETY: index inside the array.
        unsafe { self.data.add((index * self.ty().size) as usize) }
    }
    pub fn get_mut(&mut self, index: i64) -> *mut u8 {
        assert!(index >= 0 && index < self.size);
        // SAFETY: index inside the array.
        unsafe { self.data.add((index * self.ty().size) as usize) }
    }
    pub fn as_span(&self) -> GSpan { GSpan::new(self.ty(), self.data, self.size) }
    pub fn as_mutable_span(&mut self) -> GMutableSpan {
        GMutableSpan::new(self.ty(), self.data, self.size)
    }
    /// Destruct current values and default-construct `new_size` new ones,
    /// reusing the buffer when it is large enough.
    pub fn reinitialize(&mut self, new_size: i64) {
        assert!(new_size >= 0);
        let ty = self.ty();
        let old_size = self.size;
        if !self.data.is_null() {
            // SAFETY: `size` initialized elements.
            unsafe { ty.destruct_n(self.data, self.size) }
        }
        self.size = 0;
        if new_size <= old_size {
            if new_size > 0 {
                // SAFETY: buffer still holds room for old_size >= new_size.
                unsafe { ty.default_construct_n(self.data, new_size) }
            }
        } else {
            let (new_data, new_layout) = Self::allocate(ty, new_size);
            // SAFETY: fresh storage.
            unsafe { ty.default_construct_n(new_data, new_size) }
            if let Some(layout) = self.layout.take() {
                // SAFETY: old buffer allocated with this layout, now empty.
                unsafe { dealloc(self.data, layout) }
            }
            self.data = new_data;
            self.layout = new_layout;
        }
        self.size = new_size;
    }
}
impl Clone for GArray {
    fn clone(&self) -> Self {
        match self.ty {
            None => Self::default(),
            Some(_) => Self::from_span(self.as_span()),
        }
    }
}
impl Drop for GArray {
    fn drop(&mut self) {
        if !self.data.is_null() {
            if let Some(ty) = self.ty {
                // SAFETY: `size` initialized elements, destructed once.
                unsafe { ty.destruct_n(self.data, self.size) }
            }
            if let Some(layout) = self.layout.take() {
                // SAFETY: allocated with this layout.
                unsafe { dealloc(self.data, layout) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generic_array_lifecycle() {
        let mut a = GArray::new(CppType::of::<String>(), 2);
        // SAFETY: elements are initialized Strings.
        unsafe { *a.get_mut(0).cast::<String>() = String::from("one") };
        let b = a.clone();
        assert_eq!(unsafe { &*b.get(0).cast::<String>() }, "one");
        a.reinitialize(1);
        assert_eq!(a.size(), 1);
        assert_eq!(unsafe { &*a.get(0).cast::<String>() }, "");
        a.reinitialize(5);
        assert_eq!(a.size(), 5);
        assert!(GArray::default().is_empty());
    }
}
