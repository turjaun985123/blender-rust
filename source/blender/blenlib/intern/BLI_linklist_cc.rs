//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_linklist.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_linklist.cc";
pub const ORIGINAL_LINES: u32 = 344;
pub const STATUS: &str = "written";

//! Singly linked list implementation (`BLI_linklist_*`). Arena,
//! mempool and alloca node sources collapse into owned boxes;
//! sort is the same stable merge-sort semantics via `sort_by`.

/// Node (`LinkNode`).
#[derive(Debug)]
pub struct LinkNode<T> {
    pub link: T,
    pub next: Option<Box<LinkNode<T>>>,
}

/// Head+last pair for append (`LinkNodePair`).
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
    pub fn count(&self) -> i32 {
        self.len as i32
    }
    /// `BLI_linklist_index` (-1 when absent).
    pub fn index(&self, ptr: &T) -> i32
    where
        T: PartialEq,
    {
        self.iter().position(|v| v == ptr).map_or(-1, |i| i as i32)
    }
    /// `BLI_linklist_find`.
    pub fn find(&self, index: i32) -> Option<&T> {
        usize::try_from(index).ok().and_then(|i| self.iter().nth(i))
    }
    /// `BLI_linklist_find_last`.
    pub fn find_last(&self) -> Option<&T> {
        self.iter().last()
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
    pub fn move_item(&mut self, curr_index: i32, new_index: i32) {
        let (Ok(curr), Ok(new)) = (usize::try_from(curr_index), usize::try_from(new_index))
        else {
            return;
        };
        if curr == new || curr >= self.len || new >= self.len {
            return;
        }
        let mut vec = self.drain_to_vec();
        let item = vec.remove(curr);
        vec.insert(new, item);
        self.rebuild(vec);
    }
    /// `BLI_linklist_prepend` and `_nlink`/`_arena`/`_pool` forms.
    pub fn prepend(&mut self, ptr: T) {
        self.head = Some(Box::new(LinkNode { link: ptr, next: self.head.take() }));
        self.len += 1;
    }
    /// `BLI_linklist_append` and `_nlink`/`_arena`/`_pool` forms.
    pub fn append(&mut self, ptr: T) {
        let mut cur = &mut self.head;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(LinkNode { link: ptr, next: None }));
        self.len += 1;
    }
    /// `BLI_linklist_pop` and `_pool` form.
    pub fn pop(&mut self) -> Option<T> {
        let head = self.head.take()?;
        self.head = head.next;
        self.len -= 1;
        Some(head.link)
    }
    /// `BLI_linklist_insert_after`: after the head node.
    pub fn insert_after(&mut self, ptr: T) {
        match &mut self.head {
            None => self.prepend(ptr),
            Some(head) => {
                head.next = Some(Box::new(LinkNode { link: ptr, next: head.next.take() }));
                self.len += 1;
            }
        }
    }
    /// `BLI_linklist_free` / `freeN` / `free_pool`.
    pub fn free(&mut self, mut free_func: impl FnMut(T)) {
        while let Some(v) = self.pop() {
            free_func(v);
        }
    }
    /// `BLI_linklist_apply` (userdata = closure capture).
    pub fn apply(&mut self, mut f: impl FnMut(&mut T)) {
        let mut cur = self.head.as_deref_mut();
        while let Some(node) = cur {
            f(&mut node.link);
            cur = node.next.as_deref_mut();
        }
    }
    /// `BLI_linklist_sort`.
    pub fn sort(&mut self, mut cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
        let mut vec = self.drain_to_vec();
        vec.sort_by(|a, b| cmp(a, b));
        self.rebuild(vec);
    }
    /// `BLI_linklist_sort_r` (thunk = closure capture).
    pub fn sort_r(&mut self, cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
        self.sort(cmp)
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.head.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            Some(&node.link)
        })
    }
    fn drain_to_vec(&mut self) -> Vec<T> {
        let mut vec = Vec::with_capacity(self.len);
        while let Some(v) = self.pop() {
            vec.push(v);
        }
        vec
    }
    fn rebuild(&mut self, vec: Vec<T>) {
        for v in vec.into_iter().rev() {
            self.prepend(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linklist_ops() {
        let mut l = LinkList::new();
        for v in [3, 1, 2] {
            l.append(v);
        }
        assert_eq!(l.count(), 3);
        assert_eq!(l.index(&1), 1);
        assert_eq!(l.find(2), Some(&2));
        l.sort(|a, b| a.cmp(b));
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
        l.move_item(0, 2);
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), vec![2, 3, 1]);
        l.reverse();
        assert_eq!(l.pop(), Some(1));
        let mut freed = Vec::new();
        l.free(|v| freed.push(v));
        assert_eq!(freed, vec![3, 2]);
    }
}
