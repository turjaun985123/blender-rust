//! Rust port of upstream Blender file `source/blender/blenlib/BLI_memory_utils.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memory_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 372;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Low-level memory helpers: construct/destruct/copy/move/fill over raw
//! storage, aligned buffers, typed buffers, and container assignment
//! helpers. In Rust most of these wrap `ptr` operations; every unsafe
//! function documents the storage state it requires.

use std::mem::MaybeUninit;

/// Whether `T` needs no destructor call (`is_trivially_destructible_extended_v`).
pub const fn is_trivially_destructible_extended<T>() -> bool { !std::mem::needs_drop::<T>() }
/// Whether `T` is plain old data for copying purposes. Rust has no trivial
/// copy trait; `Copy` is the closest sound approximation.
pub const fn is_trivial_extended<T: Copy>() -> bool { true }

/// Destruct `n` initialized elements at `ptr`.
/// # Safety: `ptr` holds `n` initialized `T`s, unused afterwards.
pub unsafe fn destruct_n<T>(ptr: *mut T, n: i64) {
    if is_trivially_destructible_extended::<T>() { return; }
    for i in 0..n {
        // SAFETY: forwarded from caller.
        unsafe { std::ptr::drop_in_place(ptr.add(i as usize)) }
    }
}
/// Default-construct `n` elements into uninitialized storage.
/// # Safety: `ptr` has room for `n` uninitialized `T`s.
pub unsafe fn default_construct_n<T: Default>(ptr: *mut T, n: i64) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { ptr.add(i as usize).write(T::default()) }
    }
}
/// Copy-assign `n` initialized elements.
/// # Safety: both ranges hold `n` initialized `T`s.
pub unsafe fn initialized_copy_n<T: Clone>(src: *const T, n: i64, dst: *mut T) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { *dst.add(i as usize) = (*src.add(i as usize)).clone() }
    }
}
/// Copy-construct `n` elements into uninitialized storage.
/// # Safety: `src` initialized, `dst` uninitialized room for `n`.
pub unsafe fn uninitialized_copy_n<T: Clone>(src: *const T, n: i64, dst: *mut T) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { dst.add(i as usize).write((*src.add(i as usize)).clone()) }
    }
}
/// Convert-construct `n` elements of another type.
/// # Safety: as `uninitialized_copy_n`, with `From: Into<To>` conversion.
pub unsafe fn uninitialized_convert_n<From: Clone, To: From<From>>(
    src: *const From, n: i64, dst: *mut To,
) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { dst.add(i as usize).write(To::from((*src.add(i as usize)).clone())) }
    }
}
/// Move-assign `n` elements; sources are left default (`take`).
/// # Safety: both ranges initialized.
pub unsafe fn initialized_move_n<T: Default>(src: *mut T, n: i64, dst: *mut T) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { *dst.add(i as usize) = std::mem::take(&mut *src.add(i as usize)) }
    }
}
/// Move-construct `n` elements into uninitialized storage; sources are
/// consumed bitwise and must not be destructed.
/// # Safety: `src` initialized, `dst` uninitialized room for `n`.
pub unsafe fn uninitialized_move_n<T>(src: *mut T, n: i64, dst: *mut T) {
    // SAFETY: forwarded; bitwise move of the whole range.
    unsafe { std::ptr::copy_nonoverlapping(src, dst, n as usize) }
}
/// Move-assign then destruct sources.
/// # Safety: both initialized; sources unused afterwards.
pub unsafe fn initialized_relocate_n<T: Default>(src: *mut T, n: i64, dst: *mut T) {
    // SAFETY: forwarded.
    unsafe { initialized_move_n(src, n, dst); destruct_n(src, n) }
}
/// Move-construct into uninitialized storage, consuming sources.
/// # Safety: `src` initialized, `dst` uninitialized room for `n`.
pub unsafe fn uninitialized_relocate_n<T>(src: *mut T, n: i64, dst: *mut T) {
    // SAFETY: bitwise move consumes the sources, so no destruct follows.
    unsafe { uninitialized_move_n(src, n, dst) }
}
/// Fill initialized storage with clones of `value`.
/// # Safety: `dst` holds `n` initialized `T`s.
pub unsafe fn initialized_fill_n<T: Clone>(dst: *mut T, n: i64, value: &T) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { *dst.add(i as usize) = value.clone() }
    }
}
/// Fill uninitialized storage with clones of `value`.
/// # Safety: `dst` has room for `n` uninitialized `T`s.
pub unsafe fn uninitialized_fill_n<T: Clone>(dst: *mut T, n: i64, value: &T) {
    for i in 0..n {
        // SAFETY: forwarded.
        unsafe { dst.add(i as usize).write(value.clone()) }
    }
}

/// Deleter that only destructs, never frees (`DestructValueAtAddress`).
pub struct DestructValueAtAddress<T>(std::marker::PhantomData<T>);
impl<T> DestructValueAtAddress<T> {
    /// # Safety: `ptr` points to an initialized `T`, unused afterwards.
    pub unsafe fn call(&self, ptr: *mut T) {
        // SAFETY: forwarded.
        unsafe { std::ptr::drop_in_place(ptr) }
    }
}
/// Like `Box`, but only destructs on drop; memory belongs to an allocator.
pub struct DestructPtr<T> { ptr: *mut T }
impl<T> DestructPtr<T> {
    /// # Safety: `ptr` points to an initialized `T` owned by the caller.
    pub unsafe fn from_raw(ptr: *mut T) -> Self { Self { ptr } }
    pub fn get(&self) -> *mut T { self.ptr }
    pub fn release(mut self) -> *mut T {
        let ptr = self.ptr;
        self.ptr = std::ptr::null_mut();
        ptr
    }
}
impl<T> std::ops::Deref for DestructPtr<T> {
    type Target = T;
    fn deref(&self) -> &T { unsafe { &*self.ptr } } // SAFETY: live T until drop.
}
impl<T> std::ops::DerefMut for DestructPtr<T> {
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.ptr } } // SAFETY: as above.
}
impl<T> Drop for DestructPtr<T> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: constructed value, destructed exactly once.
            unsafe { std::ptr::drop_in_place(self.ptr) }
        }
    }
}

/// Byte buffer with at least `SIZE` bytes and `ALIGNMENT` alignment,
/// uninitialized. Alignment is capped at 64 in this port (const generics
/// cannot express arbitrary `repr(align)`); larger requests panic.
#[repr(align(64))]
pub struct AlignedBuffer<const SIZE: usize, const ALIGNMENT: usize> {
    buffer: [MaybeUninit<u8>; SIZE],
}
impl<const SIZE: usize, const ALIGNMENT: usize> AlignedBuffer<SIZE, ALIGNMENT> {
    pub fn new() -> Self {
        assert!(ALIGNMENT.is_power_of_two() && ALIGNMENT <= 64);
        Self { buffer: [MaybeUninit::uninit(); SIZE] }
    }
    pub fn ptr(&mut self) -> *mut u8 { self.buffer.as_mut_ptr().cast::<u8>() }
    pub fn ptr_const(&self) -> *const u8 { self.buffer.as_ptr().cast::<u8>() }
}
impl<const SIZE: usize, const ALIGNMENT: usize> Default for AlignedBuffer<SIZE, ALIGNMENT> {
    fn default() -> Self { Self::new() }
}

/// Storage for `SIZE` values of `T` whose lifetime is managed manually
/// (small-buffer optimization, hash slots). Contents start uninitialized.
pub struct TypedBuffer<T, const SIZE: usize = 1> {
    buffer: [MaybeUninit<T>; SIZE],
}
impl<T, const SIZE: usize> TypedBuffer<T, SIZE> {
    pub fn new() -> Self { Self { buffer: [const { MaybeUninit::uninit() }; SIZE] } }
    pub fn ptr(&mut self) -> *mut T { self.buffer.as_mut_ptr().cast::<T>() }
    pub fn ptr_const(&self) -> *const T { self.buffer.as_ptr().cast::<T>() }
    /// # Safety: first element must be initialized.
    pub unsafe fn ref_(&self) -> &T {
        // SAFETY: forwarded from caller.
        unsafe { &*self.ptr_const() }
    }
    /// # Safety: first element must be initialized.
    pub unsafe fn ref_mut(&mut self) -> &mut T {
        // SAFETY: forwarded from caller.
        unsafe { &mut *self.ptr() }
    }
}
impl<T, const SIZE: usize> Default for TypedBuffer<T, SIZE> {
    fn default() -> Self { Self::new() }
}

/// Tag: constructor does not construct elements.
pub struct NoInitialization;
/// Tag: constructor cannot fail (exception-safety anchor upstream).
pub struct NoExceptConstructor;

/// Inline-buffer capacity heuristic: 4 for small elements, 0 for large.
pub const fn default_inline_buffer_capacity(element_size: usize) -> i64 {
    if (element_size as i64) < 100 { 4 } else { 0 }
}

/// Exception-safe copy assignment via copy-then-move.
pub fn copy_assign_container<Container: Clone>(dst: &mut Container, src: &Container) {
    if std::ptr::eq(dst, src) { return; }
    *dst = src.clone();
}
/// Move assignment (Rust moves are already non-throwing).
pub fn move_assign_container<Container>(dst: &mut Container, src: Container) {
    *dst = src;
}
/// Assign only when different; returns whether it assigned.
pub fn assign_if_different<T: PartialEq>(old: &mut T, new: T) -> bool {
    if *old != new {
        *old = new;
        true
    } else {
        false
    }
}

/// Run a closure when the guard drops (`BLI_SCOPED_DEFER`).
pub struct ScopedDefer<F: FnMut()> { func: Option<F> }
impl<F: FnMut()> ScopedDefer<F> {
    pub fn new(func: F) -> Self { Self { func: Some(func) } }
}
impl<F: FnMut()> Drop for ScopedDefer<F> {
    fn drop(&mut self) {
        if let Some(mut func) = self.func.take() { func(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_ops() {
        let mut buf: TypedBuffer<String, 2> = TypedBuffer::new();
        // SAFETY: buf has room for 2 uninitialized Strings.
        unsafe {
            uninitialized_fill_n(buf.ptr(), 2, &String::from("x"));
            assert_eq!(buf.ref_(), "x");
            destruct_n(buf.ptr(), 2);
        }
        assert_eq!(default_inline_buffer_capacity(8), 4);
        assert_eq!(default_inline_buffer_capacity(200), 0);
        let mut v = 1;
        assert!(assign_if_different(&mut v, 2));
        assert!(!assign_if_different(&mut v, 2));
        let aligned: AlignedBuffer<32, 64> = AlignedBuffer::new();
        assert_eq!(aligned.ptr_const() as usize % 64, 0);
    }
    #[test]
    fn scoped_defer_runs() {
        let cell = std::cell::Cell::new(0);
        {
            let _guard = ScopedDefer::new(|| cell.set(1));
            assert_eq!(cell.get(), 0);
        }
        assert_eq!(cell.get(), 1);
    }
}
