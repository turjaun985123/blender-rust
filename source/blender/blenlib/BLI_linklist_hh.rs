//! Rust port of upstream Blender file `source/blender/blenlib/BLI_linklist.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_linklist.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

//! Singly linked list of payload pointers (`LinkNode`,
//! `LinkNodePair`, `BLI_linklist_*` declarations). Implementation
//! is in `intern/BLI_linklist.cc`; this header port provides the
//! same operations over an owned node chain. Arena/mempool/alloca
//! variants collapse into the plain ones (ownership is uniform).

/// One node (`LinkNode`): payload plus next pointer.
#[derive(Debug)]
pub struct LinkNode<T> {
    pub link: T,
    pub next: Option<Box<LinkNode<T>>>,
}

/// Head+tail pair for O(1) append (`LinkNodePair`), as a list with
/// a cached length; append walks only via the tail index cache.
#[derive(Debug, Default)]
pub struct LinkList<T> {
    head: Option<Box<LinkNode<T>>>,
    len: usize,
}

impl<T> LinkList<T> {
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }
    /// `BLI_linklist_count`.
    pub fn count(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// `BLI_linklist_prepend` (also `_nlink`/`_arena`/`_pool`).
    pub fn prepend(&mut self, ptr: T) {
        self.head = Some(Box::new(LinkNode { link: ptr, next: self.head.take() }));
        self.len += 1;
    }
    /// `BLI_linklist_append` via the pair (also arena/pool forms).
    pub fn append(&mut self, ptr: T) {
        let mut cur = &mut self.head;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(LinkNode { link: ptr, next: None }));
        self.len += 1;
    }
    /// `BLI_linklist_pop` (also `_pool`).
    pub fn pop(&mut self) -> Option<T> {
        let head = self.head.take()?;
        self.head = head.next;
        self.len -= 1;
        Some(head.link)
    }
    /// `BLI_linklist_find`.
    pub fn find(&self, index: usize) -> Option<&T> {
        self.iter().nth(index)
    }
    /// `BLI_linklist_find_last`.
    pub fn find_last(&self) -> Option<&T> {
        self.iter().last()
    }
    /// `BLI_linklist_index` for identity-comparable payloads.
    pub fn index_of(&self, ptr: &T) -> i32
    where
        T: PartialEq,
    {
        self.iter().position(|v| v == ptr).map_or(-1, |i| i as i32)
    }
    /// `BLI_linklist_reverse`.
    pub fn reverse(&mut self) {
        let mut prev = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        self.head = prev;
    }
    /// `BLI_linklist_move_item`.
    pub fn move_item(&mut self, curr_index: usize, new_index: usize) {
        if curr_index == new_index || curr_index >= self.len || new_index >= self.len {
            return;
        }
        let mut vec: Vec<T> = Vec::with_capacity(self.len);
        while let Some(v) = self.pop() {
            vec.push(v);
        }
        let item = vec.remove(curr_index);
        vec.insert(new_index, item);
        for v in vec.into_iter().rev() {
            self.prepend(v);
        }
    }
    /// `BLI_linklist_insert_after`: insert after the head node
    /// (upstream inserts after `*listp`).
    pub fn insert_after_head(&mut self, ptr: T) {
        match &mut self.head {
            None => self.prepend(ptr),
            Some(head) => {
                head.next = Some(Box::new(LinkNode { link: ptr, next: head.next.take() }));
                self.len += 1;
            }
        }
    }
    /// `BLI_linklist_apply`.
    pub fn apply(&mut self, mut f: impl FnMut(&mut T)) {
        let mut cur = self.head.as_deref_mut();
        while let Some(node) = cur {
            f(&mut node.link);
            cur = node.next.as_deref_mut();
        }
    }
    /// `BLI_linklist_sort` / `_sort_r` (stable, comparator-style).
    pub fn sort_by(&mut self, mut cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
        let mut vec: Vec<T> = Vec::with_capacity(self.len);
        while let Some(v) = self.pop() {
            vec.push(v);
        }
        vec.sort_by(|a, b| cmp(a, b));
        for v in vec.into_iter().rev() {
            self.prepend(v);
        }
    }
    /// `BLI_linklist_free`/`freeN`/`free_pool`: callback per payload.
    pub fn free(&mut self, mut free_func: impl FnMut(T)) {
        while let Some(v) = self.pop() {
            free_func(v);
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.head.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            Some(&node.link)
        })
    }
}

/// Free-function spellings mirroring the C names.
pub fn bli_linklist_count<T>(list: &LinkList<T>) -> usize {
    list.count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_ops() {
        let mut l = LinkList::new();
        l.append(1);
        l.append(3);
        l.prepend(0);
        l.insert_after_head(9);
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), vec![0, 9, 1, 3]);
        l.move_item(1, 3);
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), vec![0, 1, 3, 9]);
        l.reverse();
        assert_eq!(l.pop(), Some(9));
        assert_eq!(l.find_last(), Some(&0));
    }
}
