//! Rust port of `source/blender/blenlib/BLI_array.hh` (commit 7d892b4e).
//! `blender::Array<T, InlineBufferCapacity, Allocator>`: fixed-size owning
//! array with small-buffer optimisation. Rust version keeps up to `N`
//! elements inline (`[MaybeUninit<T>; N]`) and spills to `Vec<T>`. The single
//! `unsafe` surface is reading/dropping the first `len` inline slots, which
//! are initialised by construction and never exposed beyond `len`.
//! Omitted: custom `Allocator` parameter and `NoInitialization` construction
//! (uninitialised elements have no safe Rust equivalent); `clear_without_destruct`
//! is provided as `clear_without_drop` via `mem::forget` semantics on elements
//! only where the caller accepts leaking them — see its docs.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 487;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};

enum Storage<T, const N: usize> {
    Inline { buf: [std::mem::MaybeUninit<T>; N], len: usize },
    Heap(Vec<T>),
}

/// `blender::Array<T, InlineBufferCapacity>`.
pub struct Array<T, const N: usize = 0> {
    storage: Storage<T, N>,
}

impl<T, const N: usize> Array<T, N> {
    pub fn new() -> Self {
        Self { storage: Storage::Inline { buf: std::array::from_fn(|_| std::mem::MaybeUninit::uninit()), len: 0 } }
    }
    /// `Array(int64_t size)` — default-constructed elements.
    pub fn with_size(size: usize) -> Self where T: Default {
        Self::from_iter((0..size).map(|_| T::default()))
    }
    /// `Array(int64_t size, const T &value)`.
    pub fn with_size_value(size: usize, value: T) -> Self where T: Clone {
        Self::from_iter(std::iter::repeat_n(value, size))
    }
    pub fn from_slice(values: &[T]) -> Self where T: Clone {
        Self::from_iter(values.iter().cloned())
    }
    pub const fn inline_buffer_capacity() -> usize { N }
    pub fn is_inline(&self) -> bool { matches!(self.storage, Storage::Inline { .. }) }
    pub fn size(&self) -> usize {
        match &self.storage {
            Storage::Inline { len, .. } => *len,
            Storage::Heap(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn as_slice(&self) -> &[T] {
        match &self.storage {
            Storage::Heap(v) => v,
            // SAFETY: first `len` slots are initialised (construction invariant).
            Storage::Inline { buf, len } => unsafe {
                std::slice::from_raw_parts(buf.as_ptr().cast::<T>(), *len)
            },
        }
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        match &mut self.storage {
            Storage::Heap(v) => v,
            // SAFETY: as above; &mut self guarantees exclusivity.
            Storage::Inline { buf, len } => unsafe {
                std::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<T>(), *len)
            },
        }
    }
    pub fn get(&self, index: usize) -> &T {
        match &self.storage {
            Storage::Heap(v) => &v[index],
            Storage::Inline { .. } => &self.as_slice()[index]
        }
    }
    pub fn get_mut(&mut self, index: usize) -> &mut T {
        &mut self.as_mut_slice()[index]
    }
    pub fn first(&self) -> &T { self.get(0) }
    pub fn last(&self, n: usize) -> &T { self.get(self.size() - 1 - n) }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn iter(&self) -> std::slice::Iter<'_, T> { self.as_slice().iter() }
    pub fn fill(&mut self, value: T) where T: Clone {
        for i in 0..self.size() { *self.get_mut(i) = value.clone(); }
    }
    /// `Array::reinitialize(new_size)`: drop contents, default-construct anew.
    pub fn reinitialize(&mut self, new_size: usize) where T: Default {
        *self = Self::with_size(new_size);
    }
    /// `Array::clear_without_destruct`: empties without dropping elements
    /// (they are leaked). Upstream uses this when ownership moved elsewhere.
    pub fn clear_without_destruct(&mut self) {
        let old = std::mem::replace(self, Self::new());
        std::mem::forget(old);
    }
    pub fn into_vec(self) -> Vec<T> {
        // Prevent Drop from running: elements are moved out below.
        let mut this = std::mem::ManuallyDrop::new(self);
        match &mut this.storage {
            Storage::Heap(v) => std::mem::take(v),
            Storage::Inline { buf, len } => {
                // SAFETY: first `len` slots initialised; read out exactly once.
                let mut out = Vec::with_capacity(*len);
                for slot in buf.iter_mut().take(*len) {
                    out.push(unsafe { slot.assume_init_read() });
                }
                out
            }
        }
    }
    /// Materialise as `Vec<T>` (the `as_span` equivalent for inline storage).
    pub fn to_vec(&self) -> Vec<T> where T: Clone { self.iter().cloned().collect() }
}

impl<T: Hash, const N: usize> Array<T, N> {
    /// `Array::hash` / `Array::hash_as`.
    pub fn hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        for v in self.iter() { v.hash(&mut h); }
        h.finish()
    }
    pub fn hash_as(values: &[T]) -> u64 {
        let mut h = DefaultHasher::new();
        values.hash(&mut h);
        h.finish()
    }
}

impl<T, const N: usize> FromIterator<T> for Array<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let values: Vec<T> = iter.into_iter().collect();
        if values.len() <= N {
            let len = values.len();
            let mut buf: [std::mem::MaybeUninit<T>; N] =
                std::array::from_fn(|_| std::mem::MaybeUninit::uninit());
            for (slot, v) in buf.iter_mut().zip(values) { slot.write(v); }
            Self { storage: Storage::Inline { buf, len } }
        } else {
            Self { storage: Storage::Heap(values) }
        }
    }
}
impl<T: Clone, const N: usize> Clone for Array<T, N> {
    fn clone(&self) -> Self { Self::from_iter(self.iter().cloned()) }
}
impl<T: PartialEq, const N: usize> PartialEq for Array<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.size() == other.size() && self.iter().eq(other.iter())
    }
}
impl<T: std::fmt::Debug, const N: usize> std::fmt::Debug for Array<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<T, const N: usize> Default for Array<T, N> {
    fn default() -> Self { Self::new() }
}
impl<T, const N: usize> Index<usize> for Array<T, N> {
    type Output = T;
    fn index(&self, i: usize) -> &T { self.get(i) }
}
impl<T, const N: usize> IndexMut<usize> for Array<T, N> {
    fn index_mut(&mut self, i: usize) -> &mut T { self.get_mut(i) }
}
impl<T, const N: usize> Deref for Array<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] { self.as_slice() }
}
impl<T, const N: usize> DerefMut for Array<T, N> {
    fn deref_mut(&mut self) -> &mut [T] { self.as_mut_slice() }
}
impl<T, const N: usize> Drop for Array<T, N> {
    fn drop(&mut self) {
        if let Storage::Inline { buf, len } = &mut self.storage {
            for slot in buf.iter_mut().take(*len) {
                // SAFETY: initialised slots, dropped exactly once here.
                unsafe { slot.assume_init_drop() };
            }
        }
    }
}
impl<'a, T, const N: usize> IntoIterator for &'a Array<T, N> {
    type Item = &'a T;
    type IntoIter = Box<dyn Iterator<Item = &'a T> + 'a>;
    fn into_iter(self) -> Self::IntoIter { Box::new(self.iter()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inline_and_heap() {
        let a: Array<i32, 4> = Array::from_slice(&[1, 2, 3]);
        assert!(a.is_inline());
        assert_eq!(a.size(), 3);
        assert_eq!(a[1], 2);
        assert_eq!(*a.last(0), 3);
        let b: Array<i32, 2> = Array::with_size_value(5, 9);
        assert!(!b.is_inline());
        assert_eq!(b.as_slice(), &[9; 5]);
        assert_eq!(a.into_vec(), vec![1, 2, 3]);
    }
    #[test]
    fn reinitialize_and_fill() {
        let mut a: Array<i32, 8> = Array::with_size(3);
        a.fill(4);
        assert_eq!(a.to_vec(), vec![4, 4, 4]);
        a.reinitialize(1);
        assert_eq!(a.to_vec(), vec![0]);
    }
}
