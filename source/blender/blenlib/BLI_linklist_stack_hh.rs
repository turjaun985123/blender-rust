//! Rust port of upstream Blender file `source/blender/blenlib/BLI_linklist_stack.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_linklist_stack.hh";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written";

//! Pointer stacks built on `LinkNode`: the mempool-backed
//! `BLI_LINKSTACK_*` macros and the alloca-backed `BLI_SMALLSTACK_*`
//! macros (free-list node reuse). Both become typed stacks here;
//! `SmallStack` keeps the node free-list so pops/pushes reuse nodes.

struct Node<T> {
    link: Option<T>,
    next: Option<Box<Node<T>>>,
}

/// Mempool stack (`BLI_LINKSTACK_DECLARE/INIT/PUSH/POP/...`).
#[derive(Default)]
pub struct LinkStack<T> {
    top: Option<Box<Node<T>>>,
    size: usize,
}
impl<T> LinkStack<T> {
    pub fn new() -> Self {
        Self { top: None, size: 0 }
    }
    /// `BLI_LINKSTACK_SIZE`.
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    /// `BLI_LINKSTACK_PUSH`.
    pub fn push(&mut self, ptr: T) {
        self.top = Some(Box::new(Node { link: Some(ptr), next: self.top.take() }));
        self.size += 1;
    }
    /// `BLI_LINKSTACK_POP` (null when empty upstream).
    pub fn pop(&mut self) -> Option<T> {
        let mut node = self.top.take()?;
        self.top = node.next.take();
        self.size -= 1;
        node.link.take()
    }
    /// `BLI_LINKSTACK_POP_DEFAULT`.
    pub fn pop_default(&mut self, default: T) -> T {
        self.pop().unwrap_or(default)
    }
    pub fn peek(&self) -> Option<&T> {
        self.top.as_ref().and_then(|n| n.link.as_ref())
    }
    /// `BLI_LINKSTACK_SWAP`.
    pub fn swap(&mut self, other: &mut Self) {
        std::mem::swap(self, other);
    }
    /// `BLI_LINKSTACK_FREE`.
    pub fn free(&mut self) {
        self.top = None;
        self.size = 0;
    }
    /// Iterate last-added-first (`BLI_SMALLSTACK_ITER_*` shape).
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.top.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            node.link.as_ref()
        })
    }
}

/// Alloca small stack (`BLI_SMALLSTACK_*`): popped nodes go to a
/// free-list and are reused by the next push.
#[derive(Default)]
pub struct SmallStack<T> {
    stack: Option<Box<Node<T>>>,
    free: Option<Box<Node<T>>>,
    size: usize,
}
impl<T> SmallStack<T> {
    pub fn new() -> Self {
        Self { stack: None, free: None, size: 0 }
    }
    /// `BLI_SMALLSTACK_PUSH`.
    pub fn push(&mut self, data: T) {
        let mut node = match self.free.take() {
            Some(mut n) => {
                self.free = n.next.take();
                n
            }
            None => Box::new(Node { link: None, next: None }),
        };
        node.link = Some(data);
        node.next = self.stack.take();
        self.stack = Some(node);
        self.size += 1;
    }
    /// `BLI_SMALLSTACK_POP` / `POP_EX` (free node may move stacks;
    /// here it stays in this stack's free-list).
    pub fn pop(&mut self) -> Option<T> {
        let mut node = self.stack.take()?;
        self.stack = node.next.take();
        let value = node.link.take();
        node.next = self.free.take();
        self.free = Some(node);
        self.size -= 1;
        value
    }
    /// `BLI_SMALLSTACK_PEEK`.
    pub fn peek(&self) -> Option<&T> {
        self.stack.as_ref().and_then(|n| n.link.as_ref())
    }
    /// `BLI_SMALLSTACK_IS_EMPTY`.
    pub fn is_empty(&self) -> bool {
        self.stack.is_none()
    }
    pub fn size(&self) -> usize {
        self.size
    }
    /// `BLI_SMALLSTACK_AS_TABLE`: fill `data` last-added-first.
    pub fn as_table<'a>(&'a self, data: &mut [&'a T]) {
        for (slot, item) in data.iter_mut().zip(self.iter()) {
            *slot = item;
        }
    }
    /// `BLI_SMALLSTACK_ITER_BEGIN/END`.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.stack.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            node.link.as_ref()
        })
    }
    /// `BLI_SMALLSTACK_SWAP`.
    pub fn swap(&mut self, other: &mut Self) {
        std::mem::swap(self, other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_stacks() {
        let mut s = LinkStack::new();
        s.push(1);
        s.push(2);
        assert_eq!(s.size(), 2);
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop_default(9), 1);
        assert_eq!(s.pop_default(9), 9);

        let mut ss = SmallStack::new();
        assert!(ss.is_empty());
        for v in [1, 2, 3] {
            ss.push(v);
        }
        assert_eq!(ss.peek(), Some(&3));
        assert_eq!(ss.iter().copied().collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(ss.pop(), Some(3));
        ss.push(4); // reuses the freed node
        assert_eq!(ss.pop(), Some(4));
    }
}
