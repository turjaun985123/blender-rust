//! Rust port of upstream Blender file `source/blender/blenlib/BLI_random_access_iterator_mixin.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_random_access_iterator_mixin.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 137;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Boilerplate-free random-access iteration. Upstream is a CRTP mixin over an
//! `iter_prop()` position (pointer or index); in Rust the same contract is a
//! trait: implementors expose their position, and get stepping, offsetting,
//! difference and ordering. Full `Iterator`/`DoubleEndedIterator` adapters
//! are provided on top of a dereference closure-free design: implementors
//! also yield their item by value (as Blender's bit/index iterators do).

use std::cmp::Ordering;

/// Position type usable by [`RandomAccessIteratorMixin`]: an index or an
/// offset into a buffer. Pointer positions are represented by their index.
pub trait IterProp: Copy + Ord {
    fn step(self, n: i64) -> Self;
    fn difference(self, other: Self) -> i64;
}
impl IterProp for i64 {
    fn step(self, n: i64) -> Self { self + n }
    fn difference(self, other: Self) -> i64 { self - other }
}
impl IterProp for usize {
    fn step(self, n: i64) -> Self { (self as i64 + n) as usize }
    fn difference(self, other: Self) -> i64 { self as i64 - other as i64 }
}

/// The mixin contract. `iter_prop` is the current position; `item_at`
/// dereferences an arbitrary position (upstream `operator[]`/`operator*`).
pub trait RandomAccessIteratorMixin: Sized + Clone {
    type Prop: IterProp;
    type Item;
    fn iter_prop(&self) -> Self::Prop;
    fn set_iter_prop(&mut self, prop: Self::Prop);
    fn item_at(&self, prop: Self::Prop) -> Self::Item;

    fn deref(&self) -> Self::Item { self.item_at(self.iter_prop()) }
    fn advance(&mut self, n: i64) { let p = self.iter_prop().step(n); self.set_iter_prop(p); }
    fn pre_inc(&mut self) -> &mut Self { self.advance(1); self }
    fn post_inc(&mut self) -> Self { let old = self.clone(); self.advance(1); old }
    fn pre_dec(&mut self) -> &mut Self { self.advance(-1); self }
    fn post_dec(&mut self) -> Self { let old = self.clone(); self.advance(-1); old }
    fn offset(&self, n: i64) -> Self { let mut c = self.clone(); c.advance(n); c }
    fn difference(&self, other: &Self) -> i64 { self.iter_prop().difference(other.iter_prop()) }
    fn index(&self, i: i64) -> Self::Item { self.offset(i).deref() }
    fn iter_cmp(&self, other: &Self) -> Ordering { self.iter_prop().cmp(&other.iter_prop()) }
}

/// Turns a mixin iterator plus an end position into a std `Iterator`.
#[derive(Clone, Debug)]
pub struct RandomAccessIter<I: RandomAccessIteratorMixin> {
    pub current: I,
    pub end: I::Prop,
}
impl<I: RandomAccessIteratorMixin> Iterator for RandomAccessIter<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current.iter_prop() >= self.end { return None; }
        let item = self.current.deref();
        self.current.advance(1);
        Some(item)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end.difference(self.current.iter_prop()).max(0) as usize;
        (n, Some(n))
    }
}
impl<I: RandomAccessIteratorMixin> ExactSizeIterator for RandomAccessIter<I> {}
impl<I: RandomAccessIteratorMixin> DoubleEndedIterator for RandomAccessIter<I> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.current.iter_prop() >= self.end { return None; }
        self.end = self.end.step(-1);
        Some(self.current.item_at(self.end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone)]
    struct Squares { pos: i64 }
    impl RandomAccessIteratorMixin for Squares {
        type Prop = i64;
        type Item = i64;
        fn iter_prop(&self) -> i64 { self.pos }
        fn set_iter_prop(&mut self, p: i64) { self.pos = p; }
        fn item_at(&self, p: i64) -> i64 { p * p }
    }
    #[test]
    fn mixin_ops() {
        let mut it = Squares { pos: 2 };
        assert_eq!(it.deref(), 4);
        assert_eq!(it.post_inc().deref(), 4);
        assert_eq!(it.deref(), 9);
        assert_eq!(it.offset(2).deref(), 25);
        assert_eq!(it.index(-1), 4);
        assert_eq!(it.difference(&Squares { pos: 0 }), 3);
        let v: Vec<_> = RandomAccessIter { current: Squares { pos: 0 }, end: 4 }.collect();
        assert_eq!(v, vec![0, 1, 4, 9]);
        let v: Vec<_> = RandomAccessIter { current: Squares { pos: 0 }, end: 4 }.rev().collect();
        assert_eq!(v, vec![9, 4, 1, 0]);
    }
}
