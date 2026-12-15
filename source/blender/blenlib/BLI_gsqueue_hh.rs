//! Rust port of upstream Blender file `source/blender/blenlib/BLI_gsqueue.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_gsqueue.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Growable FIFO queue (upstream `GSQueue`, element-size type-erased;
//! typed here with a byte variant).
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct GsQueue<T> { items: VecDeque<T> }
impl<T> Default for GsQueue<T> { fn default() -> Self { Self::new() } }
impl<T> GsQueue<T> {
    pub fn new() -> Self { Self { items: VecDeque::new() } }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn len(&self) -> usize { self.items.len() }
    /// Copy `item` onto the end of the queue.
    pub fn push(&mut self, item: T) { self.items.push_back(item); }
    /// Remove and return the first element; capacity is retained.
    pub fn pop(&mut self) -> Option<T> { self.items.pop_front() }
}
/// Byte-element queue mirroring `elem_size` semantics.
#[derive(Clone, Debug)]
pub struct GsByteQueue { pub elem_size: usize, items: VecDeque<Vec<u8>> }
impl GsByteQueue {
    pub fn new(elem_size: usize) -> Self { Self { elem_size, items: VecDeque::new() } }
    pub fn push(&mut self, item: &[u8]) {
        assert_eq!(item.len(), self.elem_size);
        self.items.push_back(item.to_vec());
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> { self.items.pop_front() }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fifo() {
        let mut q = GsQueue::new();
        q.push(1); q.push(2);
        assert_eq!(q.pop(), Some(1));
        assert_eq!(q.len(), 1);
        assert!(!q.is_empty());
    }
}
