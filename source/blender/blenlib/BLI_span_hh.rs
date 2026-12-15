//! Rust port of `source/blender/blenlib/BLI_span.hh` (commit 7d892b4e).
//! `blender::Span<T>` / `blender::MutableSpan<T>`: non-owning views. In Rust
//! these wrap slices, so bounds and lifetimes are checked by the language
//! instead of `BLI_assert`. Sizes are `usize` (upstream `int64_t`).
//! Omitted: `Span::cast<NewT>()` byte reinterpretation (needs a bytemuck-like
//! bound) and pointer-convertible constructor overloads (subsumed by slices).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_span.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 802;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Index, Range};

/// `blender::Span<T>` — read-only view over contiguous elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span<'a, T> {
    data: &'a [T],
}

/// `blender::MutableSpan<T>` — mutable view over contiguous elements.
#[derive(Debug, PartialEq, Eq)]
pub struct MutableSpan<'a, T> {
    data: &'a mut [T],
}

impl<'a, T> Span<'a, T> {
    pub const fn new(data: &'a [T]) -> Self { Self { data } }
    pub const fn empty() -> Self { Self { data: &[] } }
    pub const fn as_slice(&self) -> &'a [T] { self.data }
    pub const fn size(&self) -> usize { self.data.len() }
    pub const fn is_empty(&self) -> bool { self.data.is_empty() }
    pub const fn size_in_bytes(&self) -> usize { self.data.len() * std::mem::size_of::<T>() }
    pub fn data(&self) -> *const T { self.data.as_ptr() }
    /// `Span::slice(start, size)`; panics out of range like the upstream assert.
    pub fn slice(&self, start: usize, size: usize) -> Self {
        Self::new(&self.data[start..start + size])
    }
    pub fn slice_range(&self, range: Range<usize>) -> Self { Self::new(&self.data[range]) }
    /// `Span::slice_safe`: clamps the end to the span size.
    pub fn slice_safe(&self, start: usize, size: usize) -> Self {
        let start = start.min(self.size());
        let end = start.saturating_add(size).min(self.size());
        Self::new(&self.data[start..end])
    }
    pub fn drop_front(&self, n: usize) -> Self { Self::new(&self.data[n.min(self.size())..]) }
    pub fn drop_back(&self, n: usize) -> Self {
        Self::new(&self.data[..self.size().saturating_sub(n)])
    }
    pub fn take_front(&self, n: usize) -> Self { Self::new(&self.data[..n.min(self.size())]) }
    pub fn take_back(&self, n: usize) -> Self {
        Self::new(&self.data[self.size().saturating_sub(n)..])
    }
    pub fn first(&self) -> &T { &self.data[0] }
    /// `Span::last(n)`: element `n` places before the end.
    pub fn last(&self, n: usize) -> &T { &self.data[self.size() - 1 - n] }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn iter(&self) -> std::slice::Iter<'a, T> { self.data.iter() }
    pub fn contains_ptr(&self, ptr: *const T) -> bool {
        let start = self.data.as_ptr() as usize;
        let end = start + self.size_in_bytes();
        (start..end).contains(&(ptr as usize))
    }
}

impl<T: PartialEq> Span<'_, T> {
    pub fn contains(&self, value: &T) -> bool { self.data.contains(value) }
    pub fn count(&self, value: &T) -> usize { self.data.iter().filter(|v| *v == value).count() }
    /// `Span::has_duplicates__linear_search` (upstream asserts size < 1000).
    pub fn has_duplicates_linear_search(&self) -> bool {
        self.data.iter().enumerate().any(|(i, v)| self.data[i + 1..].contains(v))
    }
    pub fn intersects_linear_search(&self, other: Span<'_, T>) -> bool {
        self.data.iter().any(|v| other.contains(v))
    }
    pub fn first_index(&self, value: &T) -> usize {
        self.first_index_try(value).expect("value not in span")
    }
    pub fn first_index_try(&self, value: &T) -> Option<usize> {
        self.data.iter().position(|v| v == value)
    }
}

impl<T: Hash> Span<'_, T> {
    /// `Span::hash` — order-sensitive hash of all elements.
    pub fn hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.data.hash(&mut h);
        h.finish()
    }
}

impl<'a, T> From<&'a [T]> for Span<'a, T> {
    fn from(data: &'a [T]) -> Self { Self::new(data) }
}
impl<'a, T, const N: usize> From<&'a [T; N]> for Span<'a, T> {
    fn from(data: &'a [T; N]) -> Self { Self::new(data) }
}
impl<'a, T> From<&'a Vec<T>> for Span<'a, T> {
    fn from(data: &'a Vec<T>) -> Self { Self::new(data) }
}
impl<T> Index<usize> for Span<'_, T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
impl<'a, T> IntoIterator for Span<'a, T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter { self.data.iter() }
}

impl<'a, T> MutableSpan<'a, T> {
    pub fn new(data: &'a mut [T]) -> Self { Self { data } }
    pub fn as_slice(&self) -> &[T] { self.data }
    pub fn as_mut_slice(&mut self) -> &mut [T] { self.data }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn size_in_bytes(&self) -> usize { self.data.len() * std::mem::size_of::<T>() }
    pub fn data(&mut self) -> *mut T { self.data.as_mut_ptr() }
    pub fn slice(&mut self, start: usize, size: usize) -> MutableSpan<'_, T> {
        MutableSpan::new(&mut self.data[start..start + size])
    }
    pub fn slice_safe(&mut self, start: usize, size: usize) -> MutableSpan<'_, T> {
        let start = start.min(self.size());
        let end = start.saturating_add(size).min(self.size());
        MutableSpan::new(&mut self.data[start..end])
    }
    pub fn drop_front(&mut self, n: usize) -> MutableSpan<'_, T> {
        let n = n.min(self.size());
        MutableSpan::new(&mut self.data[n..])
    }
    pub fn drop_back(&mut self, n: usize) -> MutableSpan<'_, T> {
        let end = self.size().saturating_sub(n);
        MutableSpan::new(&mut self.data[..end])
    }
    pub fn take_front(&mut self, n: usize) -> MutableSpan<'_, T> {
        let n = n.min(self.size());
        MutableSpan::new(&mut self.data[..n])
    }
    pub fn take_back(&mut self, n: usize) -> MutableSpan<'_, T> {
        let start = self.size().saturating_sub(n);
        MutableSpan::new(&mut self.data[start..])
    }
    pub fn first(&mut self) -> &mut T { &mut self.data[0] }
    pub fn last(&mut self, n: usize) -> &mut T {
        let i = self.size() - 1 - n;
        &mut self.data[i]
    }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn iter(&self) -> std::slice::Iter<'_, T> { self.data.iter() }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> { self.data.iter_mut() }
    /// Conversion to `Span<T>` (`MutableSpan::operator Span<T>`).
    pub fn as_span(&self) -> Span<'_, T> { Span::new(self.data) }
    /// `MutableSpan::fill`.
    pub fn fill(&mut self, value: T) where T: Clone { self.data.fill(value); }
    /// `MutableSpan::copy_from`.
    pub fn copy_from(&mut self, other: Span<'_, T>) where T: Clone {
        assert_eq!(self.size(), other.size());
        self.data.clone_from_slice(other.as_slice());
    }
    /// `MutableSpan::fill_indices`.
    pub fn fill_indices(&mut self, indices: &[usize], value: T) where T: Clone {
        for &i in indices { self.data[i] = value.clone(); }
    }
    /// `MutableSpan::reverse`.
    pub fn reverse(&mut self) { self.data.reverse(); }
    pub fn contains(&self, value: &T) -> bool where T: PartialEq { self.data.contains(value) }
    pub fn count(&self, value: &T) -> usize where T: PartialEq {
        self.data.iter().filter(|v| *v == value).count()
    }
    /// `MutableSpan::copy_from` for `Copy` elements (memcpy path upstream).
    pub fn copy_from_copy(&mut self, other: Span<'_, T>) where T: Copy {
        assert_eq!(self.size(), other.size());
        self.data.copy_from_slice(other.as_slice());
    }
}

impl<'a, T> From<&'a mut [T]> for MutableSpan<'a, T> {
    fn from(data: &'a mut [T]) -> Self { Self::new(data) }
}
impl<T> Index<usize> for MutableSpan<'_, T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
impl<T> std::ops::IndexMut<usize> for MutableSpan<'_, T> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.data[i] }
}

/// `blender::MutableCStr` — buffer for a null-terminated string (bytes in Rust).
pub type MutableCStr<'a> = MutableSpan<'a, u8>;
/// `SPAN_OR_ARRAY_SIZE`.
pub fn span_or_array_size<T>(buffer: &[T]) -> usize { buffer.len() }
/// `SPAN_OR_ARRAY_DATA`.
pub fn span_or_array_data<T>(buffer: &[T]) -> *const T { buffer.as_ptr() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slicing_and_search() {
        let v = [1, 2, 3, 2];
        let s = Span::new(&v);
        assert_eq!(s.slice(1, 2).as_slice(), &[2, 3]);
        assert_eq!(s.slice_safe(3, 99).as_slice(), &[2]);
        assert_eq!(s.drop_front(9).size(), 0);
        assert_eq!(s.take_back(2).as_slice(), &[3, 2]);
        assert_eq!(s.first_index_try(&2), Some(1));
        assert_eq!(s.count(&2), 2);
        assert!(s.has_duplicates_linear_search());
        assert_eq!(*s.last(1), 3);
    }
    #[test]
    fn mutable_fill_and_copy() {
        let mut v = [0; 3];
        let mut m = MutableSpan::new(&mut v);
        m.fill(7);
        m.copy_from_copy(Span::new(&[1, 2, 3]));
        assert_eq!(v, [1, 2, 3]);
    }
}
