//! Rust port of upstream Blender file `source/blender/blenlib/BLI_link_utils.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_link_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Single linked-list utilities for nodes carrying their own `next`
//! pointer (upstream `BLI_LINKS_*` macros), as safe owning lists.

/// Node with an intrusive `next` link.
pub trait LinkNode: Sized {
    fn next(&self) -> Option<&Self>;
    fn next_mut(&mut self) -> &mut Option<Box<Self>>;
}

/// Head-only list (`BLI_LINKS_PREPEND` / `BLI_LINKS_FREE`).
#[derive(Debug, Default)]
pub struct SingleLinkList<T: LinkNode> {
    pub first: Option<Box<T>>,
}
impl<T: LinkNode> SingleLinkList<T> {
    pub fn new() -> Self { Self { first: None } }
    /// `BLI_LINKS_PREPEND`.
    pub fn prepend(&mut self, mut link: Box<T>) {
        *link.next_mut() = self.first.take();
        self.first = Some(link);
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.first.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next();
            Some(node)
        })
    }
    /// `BLI_LINKS_FREE`: drop every node, return how many there were.
    /// Iterative, so long lists cannot overflow the stack on drop.
    pub fn free(&mut self) -> usize {
        let mut count = 0;
        let mut cur = self.first.take();
        while let Some(mut node) = cur {
            cur = node.next_mut().take();
            count += 1;
        }
        count
    }
}

/// Head+tail list (`BLI_LINKS_APPEND` / `BLI_LINKS_INSERT_AFTER`).
/// Tail is tracked by length + walk on append would be O(n); instead
/// nodes are kept in insertion order in the chain and `last` is the
/// final node reached through `first`, so append walks. For the small
/// intrusive lists upstream uses this for, that is acceptable; the
/// semantics (order, insert-after) match exactly.
#[derive(Debug, Default)]
pub struct FirstLastLinkList<T: LinkNode> {
    pub first: Option<Box<T>>,
}
impl<T: LinkNode> FirstLastLinkList<T> {
    pub fn new() -> Self { Self { first: None } }
    pub fn last(&self) -> Option<&T> {
        let mut cur = self.first.as_deref()?;
        while let Some(next) = cur.next() {
            cur = next;
        }
        Some(cur)
    }
    /// `BLI_LINKS_APPEND`.
    pub fn append(&mut self, mut link: Box<T>) {
        *link.next_mut() = None;
        match &mut self.first {
            None => self.first = Some(link),
            Some(head) => {
                let mut cur: &mut T = head;
                while cur.next().is_some() {
                    cur = cur.next_mut().as_deref_mut().expect("checked above");
                }
                *cur.next_mut() = Some(link);
            }
        }
    }
    /// `BLI_LINKS_INSERT_AFTER` by index (0-based) of the node to
    /// insert after; returns false if the index is out of range.
    pub fn insert_after(&mut self, index: usize, mut link: Box<T>) -> bool {
        let mut cur = match &mut self.first {
            Some(head) => head.as_mut(),
            None => return false,
        };
        for _ in 0..index {
            match cur.next_mut().as_deref_mut() {
                Some(next) => cur = next,
                None => return false,
            }
        }
        *link.next_mut() = cur.next_mut().take();
        *cur.next_mut() = Some(link);
        true
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut cur = self.first.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next();
            Some(node)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug)]
    struct Node { value: i32, next: Option<Box<Node>> }
    impl LinkNode for Node {
        fn next(&self) -> Option<&Self> { self.next.as_deref() }
        fn next_mut(&mut self) -> &mut Option<Box<Self>> { &mut self.next }
    }
    fn node(v: i32) -> Box<Node> { Box::new(Node { value: v, next: None }) }
    #[test]
    fn prepend_and_free() {
        let mut list = SingleLinkList::new();
        list.prepend(node(1));
        list.prepend(node(2));
        assert_eq!(list.iter().map(|n| n.value).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(list.free(), 2);
        assert_eq!(list.iter().count(), 0);
    }
    #[test]
    fn append_and_insert_after() {
        let mut list = FirstLastLinkList::new();
        list.append(node(1));
        list.append(node(3));
        assert!(list.insert_after(0, node(2)));
        assert!(!list.insert_after(9, node(9)));
        assert_eq!(list.iter().map(|n| n.value).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(list.last().map(|n| n.value), Some(3));
    }
}
