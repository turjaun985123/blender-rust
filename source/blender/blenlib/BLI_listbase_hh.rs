// Rust port of upstream Blender file `source/blender/blenlib/BLI_listbase.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_listbase.hh";
pub const ORIGINAL_LINES: u32 = 405;
pub const STATUS: &str = "written-partial";

// Doubly linked `ListBase` operations (`BLI_addtail`, `BLI_remlink`,
// find/insert/move/sort/rotate/...). Upstream nodes are intrusive
// `Link`s and several lookups read a string/pointer at a byte
// offset inside the node; here payloads are owned and offset
// lookups take an extractor closure. Omitted: raw byte-offset
// access and circular-iteration macros (iterator equivalents given).

use std::cmp::Ordering;

#[derive(Debug)]
struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

/// `ListBase` / `ListBaseT<T>`: first/last chain (last = tail walk).
#[derive(Debug, Default)]
pub struct ListBase<T> {
    first: Option<Box<Node<T>>>,
    len: usize,
}

/// Payload with a name, for `BLI_findstring`-style lookups.
pub trait Named {
    fn name(&self) -> &str;
}

impl<T> ListBase<T> {
    pub fn new() -> Self {
        Self { first: None, len: 0 }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// `BLI_listbase_is_single`.
    pub fn is_single(&self) -> bool {
        self.len == 1
    }
    /// `BLI_listbase_clear` (links forgotten upstream; dropped here).
    pub fn clear(&mut self) {
        self.first = None;
        self.len = 0;
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.first.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            Some(&node.data)
        })
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let mut cur = self.first.as_deref_mut();
        std::iter::from_fn(move || {
            let node = cur.take()?;
            cur = node.next.as_deref_mut();
            Some(&mut node.data)
        })
    }
    /// Circular forward iteration (`LISTBASE_CIRCULAR_FORWARD_*`):
    /// start at `start`, wrap once.
    pub fn iter_circular_from(&self, start: usize) -> Vec<&T> {
        let items: Vec<&T> = self.iter().collect();
        if items.is_empty() {
            return items;
        }
        let start = start % items.len();
        items[start..].iter().chain(&items[..start]).copied().collect()
    }

    /// `BLI_addtail`.
    pub fn add_tail(&mut self, data: T) {
        let mut cur = &mut self.first;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(Node { data, next: None }));
        self.len += 1;
    }
    /// `BLI_addhead`.
    pub fn add_head(&mut self, data: T) {
        self.first = Some(Box::new(Node { data, next: self.first.take() }));
        self.len += 1;
    }
    /// `BLI_pophead`.
    pub fn pop_head(&mut self) -> Option<T> {
        let head = self.first.take()?;
        self.first = head.next;
        self.len -= 1;
        Some(head.data)
    }
    /// `BLI_poptail`.
    pub fn pop_tail(&mut self) -> Option<T> {
        if self.len <= 1 {
            return self.pop_head();
        }
        let mut cur = self.first.as_mut().unwrap();
        while cur.next.as_ref().is_some_and(|n| n.next.is_some()) {
            cur = cur.next.as_mut().unwrap();
        }
        self.len -= 1;
        cur.next.take().map(|n| n.data)
    }
    /// `BLI_findlink` (0-based, negative = not found upstream NULL).
    pub fn find_link(&self, number: i32) -> Option<&T> {
        usize::try_from(number).ok().and_then(|i| self.iter().nth(i))
    }
    /// `BLI_rfindlink`: nth from the end.
    pub fn rfind_link(&self, number: i32) -> Option<&T> {
        let n = usize::try_from(number).ok()?;
        if n >= self.len {
            return None;
        }
        self.iter().nth(self.len - 1 - n)
    }
    /// `BLI_findlinkfrom`: element `step` links from index `start`.
    pub fn find_link_from(&self, start: usize, step: i32) -> Option<&T> {
        let idx = i64::try_from(start).ok()? + i64::from(step);
        usize::try_from(idx).ok().and_then(|i| self.iter().nth(i))
    }
    /// `BLI_findindex` by identity.
    pub fn find_index(&self, vlink: &T) -> i32 {
        self.iter()
            .position(|v| std::ptr::eq(v, vlink))
            .map_or(-1, |i| i as i32)
    }
    /// `BLI_listbase_count` / `_at_most` / `_is_equal_to`.
    pub fn count(&self) -> i32 {
        self.len as i32
    }
    pub fn count_at_most(&self, count_max: i32) -> i32 {
        self.count().min(count_max)
    }
    pub fn count_is_equal_to(&self, count_cmp: i32) -> bool {
        self.count() == count_cmp
    }
    /// `BLI_listbase_validate`: chain length matches bookkeeping.
    pub fn validate(&self) -> bool {
        self.iter().count() == self.len
    }
    /// `BLI_listbase_equal` / `operator==`: same node identities.
    pub fn equal(&self, other: &Self) -> bool {
        self.len == other.len
            && self.iter().zip(other.iter()).all(|(a, b)| std::ptr::eq(a, b))
    }

    fn drain_to_vec(&mut self) -> Vec<T> {
        let mut vec = Vec::with_capacity(self.len);
        while let Some(v) = self.pop_head() {
            vec.push(v);
        }
        vec
    }
    fn rebuild(&mut self, vec: Vec<T>) {
        self.clear();
        for v in vec {
            self.add_tail(v);
        }
    }
    /// `BLI_insertlinkbefore` (before index; end = append).
    pub fn insert_before(&mut self, index: usize, data: T) {
        let mut vec = self.drain_to_vec();
        vec.insert(index.min(vec.len()), data);
        self.rebuild(vec);
    }
    /// `BLI_insertlinkafter`.
    pub fn insert_after(&mut self, index: usize, data: T) {
        self.insert_before(index + 1, data);
    }
    /// `BLI_insertlinkreplace`: swap node at index, return old.
    pub fn insert_replace(&mut self, index: usize, data: T) -> Option<T> {
        if index >= self.len {
            return None;
        }
        let mut vec = self.drain_to_vec();
        let old = std::mem::replace(&mut vec[index], data);
        self.rebuild(vec);
        Some(old)
    }
    /// `BLI_remlink` / `BLI_remlink_safe` / `BLI_freelinkN` by index.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.len {
            return None;
        }
        let mut vec = self.drain_to_vec();
        let old = vec.remove(index);
        self.rebuild(vec);
        Some(old)
    }
    pub fn remove_safe(&mut self, index: usize) -> bool {
        self.remove(index).is_some()
    }
    /// `BLI_freelistN` / `BLI_freelist`: drop all nodes.
    pub fn free_list(&mut self) {
        self.clear();
    }
    /// `BLI_listbase_sort` / `_sort_r`.
    pub fn sort(&mut self, mut cmp: impl FnMut(&T, &T) -> Ordering) {
        let mut vec = self.drain_to_vec();
        vec.sort_by(|a, b| cmp(a, b));
        self.rebuild(vec);
    }
    /// `BLI_listbase_link_move`: move node at index by `step`.
    pub fn link_move(&mut self, index: usize, step: i32) -> bool {
        let target = i64::try_from(index).unwrap_or(-1) + i64::from(step);
        if index >= self.len || target < 0 || target as usize >= self.len {
            return false;
        }
        self.move_index(index, target as usize)
    }
    /// `BLI_listbase_move_index`.
    pub fn move_index(&mut self, from: usize, to: usize) -> bool {
        if from >= self.len || to >= self.len {
            return false;
        }
        let mut vec = self.drain_to_vec();
        let item = vec.remove(from);
        vec.insert(to, item);
        self.rebuild(vec);
        true
    }
    /// `BLI_listbase_swaplinks`.
    pub fn swap_links(&mut self, a: usize, b: usize) {
        if a < self.len && b < self.len {
            let mut vec = self.drain_to_vec();
            vec.swap(a, b);
            self.rebuild(vec);
        }
    }
    /// `BLI_movelisttolist`: append all of `src`, emptying it.
    pub fn move_list_to_list(&mut self, src: &mut Self) {
        for v in src.drain_to_vec() {
            self.add_tail(v);
        }
    }
    /// `BLI_movelisttolist_reverse`.
    pub fn move_list_to_list_reverse(&mut self, src: &mut Self) {
        for v in src.drain_to_vec().into_iter().rev() {
            self.add_tail(v);
        }
    }
    /// `BLI_listbase_split_after`: nodes after `index` move out.
    pub fn split_after(&mut self, index: usize) -> Self {
        let mut vec = self.drain_to_vec();
        let tail = if index + 1 < vec.len() {
            vec.split_off(index + 1)
        } else {
            Vec::new()
        };
        self.rebuild(vec);
        let mut other = Self::new();
        other.rebuild(tail);
        other
    }
    /// `BLI_listbase_reverse`.
    pub fn reverse(&mut self) {
        let mut vec = self.drain_to_vec();
        vec.reverse();
        self.rebuild(vec);
    }
    /// `BLI_listbase_rotate_first`: node at index becomes first.
    pub fn rotate_first(&mut self, index: usize) {
        if index < self.len {
            let mut vec = self.drain_to_vec();
            vec.rotate_left(index);
            self.rebuild(vec);
        }
    }
    /// `BLI_listbase_rotate_last`: node at index becomes last.
    pub fn rotate_last(&mut self, index: usize) {
        if index < self.len {
            let mut vec = self.drain_to_vec();
            vec.rotate_left(index + 1);
            self.rebuild(vec);
        }
    }
    /// `BLI_listbase_find` with predicate.
    pub fn find_with(&self, mut predicate: impl FnMut(&T) -> bool) -> Option<&T> {
        self.iter().find(|v| predicate(v))
    }
}

impl<T: Clone> ListBase<T> {
    /// `BLI_duplicatelist`.
    pub fn duplicate(&self) -> Self {
        let mut out = Self::new();
        for v in self.iter() {
            out.add_tail(v.clone());
        }
        out
    }
}

impl<T: Named> ListBase<T> {
    /// `BLI_findstring` (offset = name field upstream).
    pub fn find_string(&self, id: &str) -> Option<&T> {
        self.iter().find(|v| v.name() == id)
    }
    /// `BLI_rfindstring`.
    pub fn rfind_string(&self, id: &str) -> Option<&T> {
        // `iter()` is a forward-only `from_fn` iterator (no
        // `DoubleEndedIterator`), so scan forward keeping the last match.
        self.iter().filter(|v| v.name() == id).last()
    }
    /// `BLI_findstringindex`.
    pub fn find_string_index(&self, id: &str) -> i32 {
        self.iter().position(|v| v.name() == id).map_or(-1, |i| i as i32)
    }
    /// `BLI_listbase_findafter_string`: search after index.
    pub fn find_after_string(&self, after: usize, id: &str) -> Option<&T> {
        self.iter().skip(after + 1).find(|v| v.name() == id)
    }
}

/// Offset-lookup family with an extractor instead of a byte offset:
/// `BLI_findptr`, `BLI_listbase_bytes_find`,
/// `BLI_listbase_string_or_index_find` and reverse forms.
impl<T> ListBase<T> {
    pub fn find_ptr<U: PartialEq>(&self, extract: impl Fn(&T) -> &U, ptr: &U) -> Option<&T> {
        self.iter().find(|v| extract(v) == ptr)
    }
    pub fn rfind_ptr<U: PartialEq>(&self, extract: impl Fn(&T) -> &U, ptr: &U) -> Option<&T> {
        self.iter().filter(|v| extract(v) == ptr).last()
    }
    pub fn bytes_find(&self, extract: impl Fn(&T) -> &[u8], bytes: &[u8]) -> Option<&T> {
        self.iter().find(|v| extract(v) == bytes)
    }
    pub fn bytes_rfind(&self, extract: impl Fn(&T) -> &[u8], bytes: &[u8]) -> Option<&T> {
        self.iter().filter(|v| extract(v) == bytes).last()
    }
    /// Name match, else `#<index>` style index match upstream.
    pub fn string_or_index_find(&self, extract: impl Fn(&T) -> &str, id: &str) -> Option<&T> {
        if let Some(v) = self.iter().find(|v| extract(v) == id) {
            return Some(v);
        }
        id.parse::<usize>().ok().and_then(|i| self.iter().nth(i))
    }
}

/// `BLI_genericNodeN`: node wrapping a payload pointer — here the
/// payload itself in a one-element list.
pub fn bli_generic_node<T>(data: T) -> ListBase<T> {
    let mut lb = ListBase::new();
    lb.add_tail(data);
    lb
}

/// `BLI_listbase_from_link`: whole list containing a node — with
/// owned nodes this is the list itself; provided for API parity.
pub fn bli_listbase_from_link<T>(list: &ListBase<T>) -> &ListBase<T> {
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone, Debug, PartialEq)]
    struct Item(String);
    impl Named for Item {
        fn name(&self) -> &str {
            &self.0
        }
    }
    #[test]
    fn listbase_ops() {
        let mut lb = ListBase::new();
        for n in ["a", "b", "c"] {
            lb.add_tail(Item(n.into()));
        }
        lb.add_head(Item("z".into()));
        assert_eq!(lb.count(), 4);
        assert_eq!(lb.find_string("b").unwrap().0, "b");
        assert_eq!(lb.find_string_index("c"), 3);
        assert_eq!(lb.rfind_link(0).unwrap().0, "c");
        lb.rotate_first(2);
        assert_eq!(lb.iter().map(|i| i.0.as_str()).collect::<Vec<_>>(), ["b", "c", "z", "a"]);
        lb.reverse();
        assert_eq!(lb.pop_head().unwrap().0, "a");
        let tail = lb.split_after(0);
        assert_eq!(tail.len(), 2);
        assert!(lb.validate());
    }
}
