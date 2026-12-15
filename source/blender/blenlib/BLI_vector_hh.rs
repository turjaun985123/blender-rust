// Rust equivalent of upstream Blender file `source/blender/blenlib/BLI_vector.hh`
// (upstream commit 7d892b4e): `blender::Vector<T, InlineBufferCapacity, Allocator>`,
// a dynamically growing contiguous array with cheap append and O(n) middle removal.
//
// Omitted (hence `written-partial`): the true inline (small-buffer) storage and the
// custom `Allocator` template parameter — storage is a plain `std::vec::Vec`, so
// `is_inline` reports whether the current capacity fits the nominal inline capacity
// rather than where the bytes physically live, and `release`/`from_raw` transfer a
// `Vec` instead of a raw pointer/capacity pair. `print_stats` returns a formatted
// string instead of printing through `internal::vector_print_stats`. Every other
// public operation of the original is implemented with the same semantics.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_vector.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1167;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Default inline capacity, mirroring `default_inline_buffer_capacity(sizeof(T))`:
/// enough elements to fill roughly 64 bytes, capped so large types get none.
pub const fn default_inline_buffer_capacity(element_size: usize) -> usize {
    if element_size == 0 || element_size > 64 {
        0
    } else {
        64 / element_size
    }
}

/// Ownership-transfer bundle, original: `VectorData<T, Allocator>`
/// (used by `Vector::release` / `Vector::from_raw`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorData<T> {
    pub data: Vec<T>,
    pub size: usize,
    pub capacity: usize,
}

/// Dynamically growing contiguous array, original: `blender::Vector<T, InlineBufferCapacity>`.
/// `INLINE` is the nominal small-buffer capacity (see module docs for the storage caveat).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Vector<T, const INLINE: usize = 4> {
    inner: Vec<T>,
}

impl<T, const INLINE: usize> Default for Vector<T, INLINE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const INLINE: usize> Vector<T, INLINE> {
    /// Original: `Vector()` — empty, no allocation.
    pub fn new() -> Self {
        Self { inner: Vec::new() }
    }

    /// Original: `Vector(Span<U>)` / initializer-list / array constructors (copying).
    pub fn from_slice(values: &[T]) -> Self
    where
        T: Clone,
    {
        Self {
            inner: values.to_vec(),
        }
    }

    /// Original: `Vector(InputIt first, InputIt last)`.
    pub fn from_iter_values<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self {
            inner: values.into_iter().collect(),
        }
    }

    /// Original: `explicit Vector(int64_t size)` — default-constructed elements.
    pub fn with_size(size: usize) -> Self
    where
        T: Default,
    {
        let mut inner = Vec::with_capacity(size);
        inner.resize_with(size, T::default);
        Self { inner }
    }

    /// Original: `Vector(int64_t size, const T &value)`.
    pub fn filled(size: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            inner: vec![value; size],
        }
    }

    /// Original: `Vector(const VectorData<T, Allocator> &data)` / `from_raw`.
    pub fn from_raw(data: VectorData<T>) -> Self {
        debug_assert_eq!(data.size, data.data.len());
        Self { inner: data.data }
    }

    /// Original: `release()` — hand ownership of the buffer to the caller;
    /// this vector is left empty.
    pub fn release(&mut self) -> VectorData<T> {
        let data = std::mem::take(&mut self.inner);
        let (size, capacity) = (data.len(), data.capacity());
        VectorData {
            data,
            size,
            capacity,
        }
    }

    /// Original: `size()`.
    pub fn size(&self) -> usize {
        self.inner.len()
    }
    /// Original: `is_empty()`.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    /// Original: `capacity()`.
    pub fn capacity(&self) -> usize {
        self.inner.capacity().max(INLINE)
    }
    /// Original: `is_at_capacity()`.
    pub fn is_at_capacity(&self) -> bool {
        self.size() == self.capacity()
    }
    /// Original: `is_inline()` (nominal; see module docs).
    pub fn is_inline(&self) -> bool {
        self.inner.capacity() <= INLINE
    }
    /// Original: `index_range()`.
    pub fn index_range(&self) -> Range<usize> {
        0..self.size()
    }

    /// Original: `as_span()` / `operator Span<T>()`.
    pub fn as_span(&self) -> &[T] {
        &self.inner
    }
    /// Original: `as_mutable_span()` / `operator MutableSpan<T>()`.
    pub fn as_mutable_span(&mut self) -> &mut [T] {
        &mut self.inner
    }
    /// Original: `data()`.
    pub fn data(&self) -> *const T {
        self.inner.as_ptr()
    }
    /// Original: `begin()`/`end()` as an iterator.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.inner.iter()
    }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.inner.iter_mut()
    }
    /// Original: `rbegin()`/`rend()`.
    pub fn iter_rev(&self) -> std::iter::Rev<std::slice::Iter<'_, T>> {
        self.inner.iter().rev()
    }

    /// Original: `first()`.
    pub fn first(&self) -> &T {
        &self.inner[0]
    }
    pub fn first_mut(&mut self) -> &mut T {
        &mut self.inner[0]
    }
    /// Original: `last(n)` — element `n` from the end.
    pub fn last(&self, n: usize) -> &T {
        &self.inner[self.size() - 1 - n]
    }
    pub fn last_mut(&mut self, n: usize) -> &mut T {
        let i = self.size() - 1 - n;
        &mut self.inner[i]
    }

    /// Original: `reserve(min_capacity)`.
    pub fn reserve(&mut self, min_capacity: usize) {
        if min_capacity > self.inner.capacity() {
            self.inner.reserve(min_capacity - self.inner.len());
        }
    }

    /// Original: `resize(new_size)` — default-constructed growth.
    pub fn resize(&mut self, new_size: usize)
    where
        T: Default,
    {
        self.inner.resize_with(new_size, T::default);
    }

    /// Original: `resize(new_size, value)`.
    pub fn resize_with_value(&mut self, new_size: usize, value: T)
    where
        T: Clone,
    {
        self.inner.resize(new_size, value);
    }

    /// Original: `reinitialize(new_size)` — drop all, then resize.
    pub fn reinitialize(&mut self, new_size: usize)
    where
        T: Default,
    {
        self.inner.clear();
        self.resize(new_size);
    }

    /// Original: `clear()` — size 0, capacity kept.
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Original: `clear_and_shrink()` — size 0, memory freed.
    pub fn clear_and_shrink(&mut self) {
        self.inner = Vec::new();
    }

    /// Original: `append(value)` / `append_as(...)`.
    pub fn append(&mut self, value: T) {
        self.inner.push(value);
    }

    /// Original: `append_and_get_index(value)`.
    pub fn append_and_get_index(&mut self, value: T) -> usize {
        let index = self.size();
        self.append(value);
        index
    }

    /// Original: `append_non_duplicates(value)` — linear search; small vectors only.
    pub fn append_non_duplicates(&mut self, value: T)
    where
        T: PartialEq,
    {
        if !self.contains(&value) {
            self.append(value);
        }
    }

    /// Original: `append_unchecked(value)` — caller reserved capacity beforehand.
    /// Panics in debug builds if that contract is broken (the C++ is UB there).
    pub fn append_unchecked(&mut self, value: T) {
        debug_assert!(self.size() < self.capacity());
        self.inner.push(value);
    }

    /// Original: `append_n_times(value, n)`.
    pub fn append_n_times(&mut self, value: &T, n: usize)
    where
        T: Clone,
    {
        self.reserve(self.size() + n);
        for _ in 0..n {
            self.inner.push(value.clone());
        }
    }

    /// Original: `extend(Span<T>)`.
    pub fn extend(&mut self, values: &[T])
    where
        T: Clone,
    {
        self.inner.extend_from_slice(values);
    }

    /// Original: `extend(Vector &&other)` — move elements out of `other`, leaving it empty.
    pub fn extend_moving(&mut self, other: &mut Self) {
        self.inner.append(&mut other.inner);
    }

    /// Original: `extend(InputIt first, InputIt last)`.
    pub fn extend_iter<I: IntoIterator<Item = T>>(&mut self, values: I) {
        self.inner.extend(values);
    }

    /// Original: `extend_non_duplicates(Span<T>)`.
    pub fn extend_non_duplicates(&mut self, values: &[T])
    where
        T: Clone + PartialEq,
    {
        for value in values {
            self.append_non_duplicates(value.clone());
        }
    }

    /// Original: `extend_unchecked(Span<T>)`.
    pub fn extend_unchecked(&mut self, values: &[T])
    where
        T: Clone,
    {
        debug_assert!(self.size() + values.len() <= self.capacity());
        self.extend(values);
    }

    /// Original: `insert(index, value)` / `insert(index, Span<T>)`.
    pub fn insert(&mut self, index: usize, value: T) {
        self.inner.insert(index, value);
    }
    pub fn insert_slice(&mut self, index: usize, values: &[T])
    where
        T: Clone,
    {
        let tail: Vec<T> = self.inner.drain(index..).collect();
        self.inner.extend_from_slice(values);
        self.inner.extend(tail);
    }

    /// Original: `prepend(value)` / `prepend(Span<T>)`.
    pub fn prepend(&mut self, value: T) {
        self.insert(0, value);
    }
    pub fn prepend_slice(&mut self, values: &[T])
    where
        T: Clone,
    {
        self.insert_slice(0, values);
    }

    /// Original: `remove_last()`.
    pub fn remove_last(&mut self) {
        self.inner.pop();
    }

    /// Original: `pop_last()`.
    pub fn pop_last(&mut self) -> T {
        self.inner.pop().expect("pop_last on empty Vector")
    }

    /// Original: `remove_and_reorder(index)` — swap with last, O(1), order not preserved.
    pub fn remove_and_reorder(&mut self, index: usize) {
        self.inner.swap_remove(index);
    }

    /// Original: `remove_first_occurrence_and_reorder(value)`.
    pub fn remove_first_occurrence_and_reorder(&mut self, value: &T)
    where
        T: PartialEq,
    {
        if let Some(index) = self.first_index_of_try(value) {
            self.remove_and_reorder(index);
        }
    }

    /// Original: `remove(index)` — order-preserving, O(n).
    pub fn remove(&mut self, index: usize) {
        self.inner.remove(index);
    }

    /// Original: `remove(start_index, amount)`.
    pub fn remove_range(&mut self, start_index: usize, amount: usize) {
        self.inner.drain(start_index..start_index + amount);
    }

    /// Original: `remove_if(predicate)` — returns how many were removed.
    pub fn remove_if<F: FnMut(&T) -> bool>(&mut self, mut predicate: F) -> usize {
        let before = self.size();
        self.inner.retain(|v| !predicate(v));
        before - self.size()
    }

    /// Original: `first_index_of_try(value)` (`-1` becomes `None`).
    pub fn first_index_of_try(&self, value: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.inner.iter().position(|v| v == value)
    }

    /// Original: `first_index_of(value)` — asserts presence.
    pub fn first_index_of(&self, value: &T) -> usize
    where
        T: PartialEq,
    {
        self.first_index_of_try(value)
            .expect("first_index_of: value not in Vector")
    }

    /// Original: `contains(value)`.
    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.inner.contains(value)
    }

    /// Original: `fill(value)`.
    pub fn fill(&mut self, value: &T)
    where
        T: Clone,
    {
        for slot in &mut self.inner {
            *slot = value.clone();
        }
    }

    /// Original: `hash()` / `hash_as(Span<T>)`.
    pub fn hash(&self) -> u64
    where
        T: Hash,
    {
        Self::hash_as(&self.inner)
    }
    pub fn hash_as(values: &[T]) -> u64
    where
        T: Hash,
    {
        let mut hasher = DefaultHasher::new();
        values.hash(&mut hasher);
        hasher.finish()
    }

    /// Original: `print_stats(name)` — here returns the report instead of printing it.
    pub fn print_stats(&self, name: &str) -> String {
        format!(
            "Vector {name}: size={}, capacity={}, inline_capacity={}, memory={} bytes",
            self.size(),
            self.capacity(),
            INLINE,
            self.capacity() * std::mem::size_of::<T>()
        )
    }
}

impl<T, const INLINE: usize> Deref for Vector<T, INLINE> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.inner
    }
}
impl<T, const INLINE: usize> DerefMut for Vector<T, INLINE> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.inner
    }
}
impl<T, const INLINE: usize> Index<usize> for Vector<T, INLINE> {
    type Output = T;
    fn index(&self, index: usize) -> &T {
        &self.inner[index]
    }
}
impl<T, const INLINE: usize> IndexMut<usize> for Vector<T, INLINE> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.inner[index]
    }
}
impl<T, const INLINE: usize> FromIterator<T> for Vector<T, INLINE> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_iter_values(iter)
    }
}
impl<T, const INLINE: usize> IntoIterator for Vector<T, INLINE> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}
impl<'a, T, const INLINE: usize> IntoIterator for &'a Vector<T, INLINE> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_insert_remove() {
        let mut v: Vector<i32> = Vector::from_slice(&[3, 4, 5]);
        assert_eq!(v.append_and_get_index(6), 3);
        v.prepend(2);
        v.insert_slice(0, &[0, 1]);
        assert_eq!(v.as_span(), &[0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(v.pop_last(), 6);
        v.remove(0);
        v.remove_and_reorder(0);
        assert_eq!(v.size(), 4);
        assert!(v.contains(&5));
        // remove_and_reorder swaps the last element into the hole (upstream): [5,2,3,4]
        assert_eq!(v.first_index_of(&5), 0);
    }

    #[test]
    fn resize_fill_remove_if() {
        let mut v: Vector<i32> = Vector::filled(4, 7);
        v.resize_with_value(6, 1);
        assert_eq!(v.as_span(), &[7, 7, 7, 7, 1, 1]);
        assert_eq!(v.remove_if(|x| *x == 7), 4);
        v.fill(&9);
        assert_eq!(v.as_span(), &[9, 9]);
        v.clear_and_shrink();
        assert!(v.is_empty() && v.is_inline());
    }

    #[test]
    fn non_duplicates_and_release() {
        let mut v: Vector<i32> = Vector::new();
        v.extend_non_duplicates(&[1, 2, 2, 3, 1]);
        assert_eq!(v.as_span(), &[1, 2, 3]);
        let data = v.release();
        assert_eq!(data.data, vec![1, 2, 3]);
        assert!(v.is_empty());
        let v2: Vector<i32> = Vector::from_raw(data);
        assert_eq!(v2.as_span(), &[1, 2, 3]);
    }
}
