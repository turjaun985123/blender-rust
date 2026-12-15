//! Rust port of upstream Blender file `source/blender/blenlib/BLI_listbase_iterator.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_listbase_iterator.hh";
pub const ORIGINAL_LINES: u32 = 330;
pub const STATUS: &str = "written";

//! Iterators over intrusive `ListBase` chains: forward
//! (`ListBaseTIterator`), enumerate, mutable (caches next so the
//! current node may be removed), backward, and mutable-backward,
//! each with its wrapper. Nodes are `Link`-shaped: next/prev links
//! plus payload. Raw-pointer iterators mirror upstream exactly;
//! safe slice-like iteration is available via `ListBase::iter`.

use std::marker::PhantomData;

/// Intrusive node (DNA `Link` + payload `T`).
#[derive(Debug)]
pub struct Link<T> {
    pub next: *mut Link<T>,
    pub prev: *mut Link<T>,
    pub data: T,
}

/// Owning doubly linked list used to build chains for iteration.
pub struct ListBase<T> {
    pub first: *mut Link<T>,
    pub last: *mut Link<T>,
    len: usize,
    _marker: PhantomData<Box<Link<T>>>,
}
impl<T> ListBase<T> {
    pub fn new() -> Self {
        Self {
            first: std::ptr::null_mut(),
            last: std::ptr::null_mut(),
            len: 0,
            _marker: PhantomData,
        }
    }
    pub fn push_back(&mut self, data: T) {
        let node = Box::into_raw(Box::new(Link {
            next: std::ptr::null_mut(),
            prev: self.last,
            data,
        }));
        // SAFETY: node is freshly allocated; last is null or owned.
        unsafe {
            if self.last.is_null() {
                self.first = node;
            } else {
                (*self.last).next = node;
            }
        }
        self.last = node;
        self.len += 1;
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn iter(&self) -> ListBaseTIterator<'_, T> {
        ListBaseTIterator { data: self.first, _marker: PhantomData }
    }
    pub fn iter_enumerate(&self) -> ListBaseEnumerateIterator<'_, T> {
        ListBaseEnumerateIterator { data: self.first, index: 0, _marker: PhantomData }
    }
    pub fn iter_mutable(&self) -> ListBaseMutableIterator<'_, T> {
        ListBaseMutableIterator::new(self.first)
    }
    pub fn iter_backward(&self) -> ListBaseBackwardIterator<'_, T> {
        ListBaseBackwardIterator { data: self.last, _marker: PhantomData }
    }
    pub fn iter_mutable_backward(&self) -> ListBaseMutableBackwardIterator<'_, T> {
        ListBaseMutableBackwardIterator::new(self.last)
    }
}
impl<T> Default for ListBase<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Drop for ListBase<T> {
    fn drop(&mut self) {
        let mut cur = self.first;
        while !cur.is_null() {
            // SAFETY: every node came from Box::into_raw in push_back
            // and is reclaimed exactly once here.
            unsafe {
                let next = (*cur).next;
                drop(Box::from_raw(cur));
                cur = next;
            }
        }
    }
}

/// Forward iterator (`ListBaseTIterator<T>`), bidirectional upstream.
pub struct ListBaseTIterator<'a, T> {
    data: *mut Link<T>,
    _marker: PhantomData<&'a T>,
}
impl<'a, T> Iterator for ListBaseTIterator<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        if self.data.is_null() {
            return None;
        }
        // SAFETY: chain owned by the borrowed ListBase.
        unsafe {
            let item = &(*self.data).data;
            self.data = (*self.data).next;
            Some(item)
        }
    }
}
// Upstream `operator--` steps to `prev`; in Rust use
// `ListBaseBackwardIterator` for reverse traversal.

/// Enumerating iterator (`ListBaseEnumerateIterator` + wrapper).
pub struct ListBaseEnumerateIterator<'a, T> {
    data: *mut Link<T>,
    index: i32,
    _marker: PhantomData<&'a T>,
}
impl<'a, T> Iterator for ListBaseEnumerateIterator<'a, T> {
    type Item = (i32, &'a T);
    fn next(&mut self) -> Option<Self::Item> {
        if self.data.is_null() {
            return None;
        }
        // SAFETY: chain owned by the borrowed ListBase.
        unsafe {
            let item = (self.index, &(*self.data).data);
            self.data = (*self.data).next;
            self.index += 1;
            Some(item)
        }
    }
}
/// `ListBaseEnumerateWrapper`.
pub struct ListBaseEnumerateWrapper<'a, T> {
    pub first: *mut Link<T>,
    _marker: PhantomData<&'a T>,
}
impl<'a, T> ListBaseEnumerateWrapper<'a, T> {
    pub fn begin(&self) -> ListBaseEnumerateIterator<'a, T> {
        ListBaseEnumerateIterator { data: self.first, index: 0, _marker: PhantomData }
    }
}

/// Removal-safe forward iterator (`ListBaseMutableIterator`):
/// caches `next` before yielding the current node.
pub struct ListBaseMutableIterator<'a, T> {
    current: *mut Link<T>,
    next: *mut Link<T>,
    _marker: PhantomData<&'a mut T>,
}
impl<'a, T> ListBaseMutableIterator<'a, T> {
    fn new(data: *mut Link<T>) -> Self {
        // SAFETY: data is null or a live node.
        let next = if data.is_null() { data } else { unsafe { (*data).next } };
        Self { current: data, next, _marker: PhantomData }
    }
}
impl<'a, T> Iterator for ListBaseMutableIterator<'a, T> {
    type Item = *mut Link<T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_null() {
            return None;
        }
        let item = self.current;
        self.current = self.next;
        // SAFETY: next was cached from a live node.
        self.next = if self.current.is_null() {
            self.current
        } else {
            unsafe { (*self.current).next }
        };
        Some(item)
    }
}
/// `ListBaseMutableWrapper`.
pub struct ListBaseMutableWrapper<'a, T> {
    pub first: *mut Link<T>,
    _marker: PhantomData<&'a mut T>,
}
impl<'a, T> ListBaseMutableWrapper<'a, T> {
    pub fn begin(&self) -> ListBaseMutableIterator<'a, T> {
        ListBaseMutableIterator::new(self.first)
    }
}

/// Backward iterator (`ListBaseBackwardIterator` + wrapper).
pub struct ListBaseBackwardIterator<'a, T> {
    data: *mut Link<T>,
    _marker: PhantomData<&'a T>,
}
impl<'a, T> Iterator for ListBaseBackwardIterator<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        if self.data.is_null() {
            return None;
        }
        // SAFETY: chain owned by the borrowed ListBase.
        unsafe {
            let item = &(*self.data).data;
            self.data = (*self.data).prev;
            Some(item)
        }
    }
}
/// `ListBaseBackwardWrapper`.
pub struct ListBaseBackwardWrapper<'a, T> {
    pub last: *mut Link<T>,
    _marker: PhantomData<&'a T>,
}
impl<'a, T> ListBaseBackwardWrapper<'a, T> {
    pub fn begin(&self) -> ListBaseBackwardIterator<'a, T> {
        ListBaseBackwardIterator { data: self.last, _marker: PhantomData }
    }
}

/// Removal-safe backward iterator
/// (`ListBaseMutableBackwardIterator` + wrapper).
pub struct ListBaseMutableBackwardIterator<'a, T> {
    current: *mut Link<T>,
    prev: *mut Link<T>,
    _marker: PhantomData<&'a mut T>,
}
impl<'a, T> ListBaseMutableBackwardIterator<'a, T> {
    fn new(data: *mut Link<T>) -> Self {
        // SAFETY: data is null or a live node.
        let prev = if data.is_null() { data } else { unsafe { (*data).prev } };
        Self { current: data, prev, _marker: PhantomData }
    }
}
impl<'a, T> Iterator for ListBaseMutableBackwardIterator<'a, T> {
    type Item = *mut Link<T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_null() {
            return None;
        }
        let item = self.current;
        self.current = self.prev;
        // SAFETY: prev was cached from a live node.
        self.prev = if self.current.is_null() {
            self.current
        } else {
            unsafe { (*self.current).prev }
        };
        Some(item)
    }
}
/// `ListBaseMutableBackwardWrapper`.
pub struct ListBaseMutableBackwardWrapper<'a, T> {
    pub last: *mut Link<T>,
    _marker: PhantomData<&'a mut T>,
}
impl<'a, T> ListBaseMutableBackwardWrapper<'a, T> {
    pub fn begin(&self) -> ListBaseMutableBackwardIterator<'a, T> {
        ListBaseMutableBackwardIterator::new(self.last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_directions() {
        let mut lb = ListBase::new();
        for v in [1, 2, 3] {
            lb.push_back(v);
        }
        assert_eq!(lb.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(
            lb.iter_enumerate().map(|(i, v)| (i, *v)).collect::<Vec<_>>(),
            vec![(0, 1), (1, 2), (2, 3)]
        );
        assert_eq!(lb.iter_backward().copied().collect::<Vec<_>>(), vec![3, 2, 1]);
        // Mutable iterators yield node pointers, removal-safe.
        let nodes: Vec<i32> = lb
            .iter_mutable()
            .map(|p| unsafe { (*p).data })
            .collect();
        assert_eq!(nodes, vec![1, 2, 3]);
        let nodes: Vec<i32> = lb
            .iter_mutable_backward()
            .map(|p| unsafe { (*p).data })
            .collect();
        assert_eq!(nodes, vec![3, 2, 1]);
    }
}
