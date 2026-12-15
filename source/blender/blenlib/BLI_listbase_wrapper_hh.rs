// Rust port of upstream Blender file `source/blender/blenlib/BLI_listbase_wrapper.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_listbase_wrapper.hh";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written";

// Typed wrapper over a `ListBase` (`ListBaseWrapperTemplate`,
// `ListBaseWrapper`/`ConstListBaseWrapper`, `listbase_to_vector`).
// Nodes carry `next`/`prev` links like DNA `Link`; the wrapper
// borrows the list and yields `&T` / `&mut T`.

/// Intrusive doubly linked node (DNA `Link` + payload).
#[derive(Debug)]
pub struct LinkNode<T> {
    pub next: Option<Box<LinkNode<T>>>,
    pub data: T,
}

/// `ListBase` head/tail pair (tail cached as length here; the chain
/// itself is the source of truth).
#[derive(Debug, Default)]
pub struct ListBase<T> {
    pub first: Option<Box<LinkNode<T>>>,
    len: usize,
}

impl<T> ListBase<T> {
    pub fn new() -> Self {
        Self { first: None, len: 0 }
    }
    pub fn push_back(&mut self, data: T) {
        let mut cur = &mut self.first;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(LinkNode { next: None, data }));
        self.len += 1;
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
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
            // `take()` moves the `&mut` out of the captured `cur`
            // (a plain `cur?` would try to move out of the `FnMut`
            // closure's captured variable); `cur` is then reseated
            // on the next node, disjoint from the yielded `data`.
            let node = cur.take()?;
            cur = node.next.as_deref_mut();
            Some(&mut node.data)
        })
    }
}

/// `ListBaseWrapperTemplate<LB, T>` borrowing view.
pub struct ListBaseWrapper<'a, T> {
    listbase: &'a ListBase<T>,
}
/// Const spelling (`ConstListBaseWrapper`): same borrow in Rust.
pub type ConstListBaseWrapper<'a, T> = ListBaseWrapper<'a, T>;

impl<'a, T> ListBaseWrapper<'a, T> {
    pub fn new(listbase: &'a ListBase<T>) -> Self {
        Self { listbase }
    }
    /// Iterator `begin`/`end` (`Iterator::operator*` yields `T*`).
    pub fn iter(&self) -> impl Iterator<Item = &'a T> {
        self.listbase.iter()
    }
    /// `get(index)` (asserts in range upstream).
    pub fn get(&self, index: usize) -> &'a T {
        self.listbase.iter().nth(index).expect("ListBaseWrapper::get out of range")
    }
    /// `index_of(value)` by identity of the payload reference;
    /// upstream asserts presence, here -1 when absent.
    pub fn index_of(&self, value: &T) -> i64 {
        self.listbase
            .iter()
            .position(|v| std::ptr::eq(v, value))
            .map_or(-1, |i| i as i64)
    }
}
impl<'a, T> IntoIterator for ListBaseWrapper<'a, T> {
    type Item = &'a T;
    type IntoIter = Box<dyn Iterator<Item = &'a T> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.listbase.iter())
    }
}

/// `listbase_to_vector` (both const and mutable overloads).
pub fn listbase_to_vector<T>(list: &ListBase<T>) -> Vec<&T> {
    list.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapper_ops() {
        let mut lb = ListBase::new();
        for v in [10, 20, 30] {
            lb.push_back(v);
        }
        let w = ListBaseWrapper::new(&lb);
        assert_eq!(w.get(1), &20);
        assert_eq!(listbase_to_vector(&lb), vec![&10, &20, &30]);
        let second = w.get(1);
        assert_eq!(w.index_of(second), 1);
        assert_eq!(w.index_of(&99), -1);
    }
}
