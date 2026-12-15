// Rust port of `source/blender/makesdna/DNA_listBase.h`.
//
// The foundation of every doubly-linked list in the library system:
// a list head is exactly two pointers, and every element begins with
// a next/prev pointer pair. The size and shape of `ListBase` must
// never change — SDNA generation derives the pointer size from it,
// and the layout is written into .blend files (8-byte alignment on
// 64-bit platforms comes from the pointers themselves).
//
// `ListBaseT<T>` is the type-tagged spelling of the same head; it is
// serialized as the untyped `ListBase`. Elements are raw pointers,
// as in the original: ownership lives with the containing data-block,
// not with the list head.

// #![allow(non_camel_case_types, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_listBase.h";
pub const ORIGINAL_LINES: usize = 201;
pub const STATUS: &str = "written-partial: ListBaseT::free_no_destruct needs the guarded allocator (MEM_delete) and is represented by free_no_destruct_with taking a deleter callback; iterators yield raw element pointers instead of C++ references";

/// Generic list element header: every struct placed in a DNA linked
/// list begins with this next/prev pair.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub next: *mut Link,
    pub prev: *mut Link,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
        }
    }
}

/// List element carrying an untyped payload pointer, for cases where
/// a dedicated element struct is not worthwhile.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct LinkData {
    pub next: *mut LinkData,
    pub prev: *mut LinkData,
    pub data: *mut core::ffi::c_void,
}

impl Default for LinkData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            data: core::ptr::null_mut(),
        }
    }
}

/// The basic double linked-list head: first and last element, both
/// untyped. Never change the size or definition of this struct.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}

impl Default for ListBase {
    fn default() -> Self {
        Self {
            first_: core::ptr::null_mut(),
            last_: core::ptr::null_mut(),
        }
    }
}

impl ListBase {
    pub fn is_empty(&self) -> bool {
        self.first_.is_null()
    }

    pub fn is_single(&self) -> bool {
        !self.first_.is_null() && self.last_ == self.first_
    }

    /// Forget all elements without freeing them.
    pub fn clear_no_delete(&mut self) {
        self.first_ = core::ptr::null_mut();
        self.last_ = core::ptr::null_mut();
    }
}

/// Type-tagged list head with the identical two-pointer layout as
/// `ListBase`; written to .blend files as an untyped list head.
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}

impl<T> Default for ListBaseT<T> {
    fn default() -> Self {
        Self {
            first_: core::ptr::null_mut(),
            last_: core::ptr::null_mut(),
        }
    }
}

impl<T> Clone for ListBaseT<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for ListBaseT<T> {}
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::fmt::Debug for ListBaseT<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ListBaseT")
            .field("first_", &self.first_)
            .field("last_", &self.last_)
            .finish()
    }
}

/// Read the `next` pointer of a list element. Every DNA list element
/// begins with a next/prev pair, so `next` is the first word.
///
/// # Safety
/// `elem` must be null or point to a live element whose first word is
/// its `next` pointer, as the DNA list convention guarantees.
unsafe fn elem_next<T>(elem: *mut T) -> *mut T {
    if elem.is_null() {
        return core::ptr::null_mut();
    }
    // SAFETY: per the contract above, the first word is `next`.
    unsafe { *(elem as *const *mut T) }
}

/// Read the `prev` pointer of a list element (second word).
///
/// # Safety
/// Same contract as `elem_next`.
unsafe fn elem_prev<T>(elem: *mut T) -> *mut T {
    if elem.is_null() {
        return core::ptr::null_mut();
    }
    // SAFETY: per the contract above, the second word is `prev`.
    unsafe { *((elem as *const *mut T).add(1)) }
}

impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool {
        self.first_.is_null()
    }

    pub fn is_single(&self) -> bool {
        !self.first_.is_null() && self.last_ == self.first_
    }

    /// Forget all elements without freeing them.
    pub fn clear_no_delete(&mut self) {
        self.first_ = core::ptr::null_mut();
        self.last_ = core::ptr::null_mut();
    }

    /// Free every element through `delete`, then clear the head.
    /// This stands in for the C++ version that frees through the
    /// guarded allocator without running destructors; the caller
    /// supplies the matching deleter for however the elements were
    /// allocated.
    pub fn free_no_destruct_with(&mut self, mut delete: impl FnMut(*mut T)) {
        let mut cur = self.first_;
        while !cur.is_null() {
            // SAFETY: elements follow the DNA next/prev convention;
            // `next` is read before the element is handed to `delete`.
            let next = unsafe { elem_next(cur) };
            delete(cur);
            cur = next;
        }
        self.clear_no_delete();
    }

    /// Number of elements; walks the whole list.
    pub fn count(&self) -> i32 {
        let mut count = 0i32;
        let mut cur = self.first_;
        while !cur.is_null() {
            count += 1;
            // SAFETY: DNA list elements begin with a next/prev pair.
            cur = unsafe { elem_next(cur) };
        }
        count
    }

    pub fn first(&self) -> *mut T {
        self.first_
    }

    pub fn last(&self) -> *mut T {
        self.last_
    }

    /// First element reinterpreted as another element type (for
    /// opaque types and C-style subclasses sharing the list layout).
    pub fn first_as<U>(&self) -> *mut U {
        self.first_ as *mut U
    }

    pub fn last_as<U>(&self) -> *mut U {
        self.last_ as *mut U
    }

    /// Reinterpret the whole head as a list of another element type.
    /// The layout is identical; only the tag changes.
    pub fn cast<U>(&self) -> ListBaseT<U> {
        ListBaseT {
            first_: self.first_ as *mut U,
            last_: self.last_ as *mut U,
        }
    }

    /// View as the untyped head that is written to .blend files.
    pub fn as_list_base(&self) -> ListBase {
        ListBase {
            first_: self.first_ as *mut core::ffi::c_void,
            last_: self.last_ as *mut core::ffi::c_void,
        }
    }

    pub fn begin(&self) -> ListBaseTIterator<T> {
        ListBaseTIterator { cur: self.first_ }
    }

    /// Forward iteration over element pointers.
    pub fn items(&self) -> ListBaseTIterator<T> {
        self.begin()
    }

    /// Forward iteration with a running index, for loops that need
    /// the position without tracking it by hand.
    pub fn enumerate(&self) -> ListBaseEnumerateWrapper<T> {
        ListBaseEnumerateWrapper {
            iter: self.begin(),
            index: 0,
        }
    }

    /// Forward iteration intended for mutation of the elements.
    pub fn items_mutable(&self) -> ListBaseMutableWrapper<T> {
        ListBaseMutableWrapper { iter: self.begin() }
    }

    /// Backward iteration, from the last element to the first.
    pub fn items_reversed(&self) -> ListBaseBackwardWrapper<T> {
        ListBaseBackwardWrapper { cur: self.last_ }
    }

    pub fn items_reversed_mutable(&self) -> ListBaseMutableBackwardWrapper<T> {
        ListBaseMutableBackwardWrapper {
            iter: self.items_reversed(),
        }
    }
}

/// Forward iterator over DNA list elements, yielding raw pointers.
/// The list must stay well-formed and unmodified (except through the
/// yielded elements' payloads) while iterating.
pub struct ListBaseTIterator<T> {
    cur: *mut T,
}

impl<T> Iterator for ListBaseTIterator<T> {
    type Item = *mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cur.is_null() {
            return None;
        }
        let item = self.cur;
        // SAFETY: DNA list elements begin with a next/prev pair, and
        // the iterator contract keeps the list well-formed.
        self.cur = unsafe { elem_next(item) };
        Some(item)
    }
}

pub struct ListBaseEnumerateWrapper<T> {
    iter: ListBaseTIterator<T>,
    index: i32,
}

impl<T> Iterator for ListBaseEnumerateWrapper<T> {
    type Item = (i32, *mut T);

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.iter.next()?;
        let index = self.index;
        self.index += 1;
        Some((index, item))
    }
}

pub struct ListBaseMutableWrapper<T> {
    iter: ListBaseTIterator<T>,
}

impl<T> Iterator for ListBaseMutableWrapper<T> {
    type Item = *mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

pub struct ListBaseBackwardWrapper<T> {
    cur: *mut T,
}

impl<T> Iterator for ListBaseBackwardWrapper<T> {
    type Item = *mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cur.is_null() {
            return None;
        }
        let item = self.cur;
        // SAFETY: DNA list elements begin with a next/prev pair, and
        // the iterator contract keeps the list well-formed.
        self.cur = unsafe { elem_prev(item) };
        Some(item)
    }
}

pub struct ListBaseMutableBackwardWrapper<T> {
    iter: ListBaseBackwardWrapper<T>,
}

impl<T> Iterator for ListBaseMutableBackwardWrapper<T> {
    type Item = *mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct Node {
        next: *mut Node,
        prev: *mut Node,
        value: i32,
    }

    fn node(value: i32) -> *mut Node {
        Box::into_raw(Box::new(Node {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            value,
        }))
    }

    #[test]
    fn list_base_is_two_pointers() {
        assert_eq!(
            core::mem::size_of::<ListBase>(),
            2 * core::mem::size_of::<usize>()
        );
        assert_eq!(
            core::mem::size_of::<ListBaseT<Node>>(),
            core::mem::size_of::<ListBase>()
        );
        assert!(ListBase::default().is_empty());
    }

    #[test]
    fn iterate_count_and_reverse() {
        let (a, b, c) = (node(1), node(2), node(3));
        // SAFETY: freshly allocated nodes, wired into a valid list.
        unsafe {
            (*a).next = b;
            (*b).prev = a;
            (*b).next = c;
            (*c).prev = b;
        }
        let mut list = ListBaseT {
            first_: a,
            last_: c,
        };
        assert!(!list.is_empty());
        assert!(!list.is_single());
        assert_eq!(list.count(), 3);
        assert_eq!(list.first(), a);
        assert_eq!(list.last(), c);
        let values: Vec<i32> = list
            .items()
            // SAFETY: elements are the live nodes created above.
            .map(|n| unsafe { (*n).value })
            .collect();
        assert_eq!(values, [1, 2, 3]);
        let reversed: Vec<i32> = list
            .items_reversed()
            // SAFETY: elements are the live nodes created above.
            .map(|n| unsafe { (*n).value })
            .collect();
        assert_eq!(reversed, [3, 2, 1]);
        let indexed: Vec<i32> = list.enumerate().map(|(i, _)| i).collect();
        assert_eq!(indexed, [0, 1, 2]);

        let mut freed = 0;
        list.free_no_destruct_with(|n| {
            freed += 1;
            // SAFETY: nodes came from Box::into_raw above, freed once.
            drop(unsafe { Box::from_raw(n) });
        });
        assert_eq!(freed, 3);
        assert!(list.is_empty());
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for LinkData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data }
    }
}
impl PartialEq for LinkData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data
    }
}
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
