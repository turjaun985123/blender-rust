//! Rust port of upstream Blender file `source/blender/blenlib/BLI_stack_c.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_stack_c.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Homogeneous chunked stack (upstream `BLI_Stack`, type-erased by element
//! size; typed here, with a byte-stack variant preserving `elem_size`).

#[derive(Clone, Debug)]
pub struct BliStack<T> {
    items: Vec<T>,
    pub description: String,
    pub chunk_size: usize,
}
impl<T> BliStack<T> {
    pub fn new_ex(description: &str, chunk_size: usize) -> Self {
        Self { items: Vec::with_capacity(chunk_size), description: description.into(), chunk_size }
    }
    pub fn new(description: &str) -> Self { Self::new_ex(description, 64) }
    /// Push and return a mutable reference to the new top (upstream `push_r`:
    /// caller fills uninitialised memory; here a default value is filled).
    pub fn push_r(&mut self) -> &mut T where T: Default {
        self.items.push(T::default());
        self.items.last_mut().expect("just pushed")
    }
    pub fn push(&mut self, value: T) { self.items.push(value); }
    /// Pop `n` items; first returned is the last pushed.
    pub fn pop_n(&mut self, n: usize) -> Vec<T> {
        assert!(n <= self.items.len());
        let mut out = self.items.split_off(self.items.len() - n);
        out.reverse(); out
    }
    /// Pop `n` items in original push order.
    pub fn pop_n_reverse(&mut self, n: usize) -> Vec<T> {
        assert!(n <= self.items.len());
        self.items.split_off(self.items.len() - n)
    }
    pub fn pop(&mut self) -> Option<T> { self.items.pop() }
    pub fn peek(&mut self) -> Option<&mut T> { self.items.last_mut() }
    pub fn discard(&mut self) { self.items.pop(); }
    /// Discard all elements without freeing capacity.
    pub fn clear(&mut self) { self.items.clear(); }
    pub fn count(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}
/// Byte-element stack mirroring the C API's `elem_size` semantics.
#[derive(Clone, Debug)]
pub struct BliByteStack { pub elem_size: usize, data: Vec<u8> }
impl BliByteStack {
    pub fn new(elem_size: usize) -> Self { Self { elem_size, data: Vec::new() } }
    pub fn push(&mut self, src: &[u8]) {
        assert_eq!(src.len(), self.elem_size);
        self.data.extend_from_slice(src);
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        if self.data.is_empty() { return None; }
        Some(self.data.split_off(self.data.len() - self.elem_size))
    }
    pub fn count(&self) -> usize { self.data.len() / self.elem_size.max(1) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stack_ops() {
        let mut s = BliStack::<i32>::new("test");
        *s.push_r() = 1; s.push(2); s.push(3);
        assert_eq!(s.count(), 3);
        assert_eq!(s.pop_n(2), vec![3, 2]);
        s.push(4); s.push(5);
        assert_eq!(s.pop_n_reverse(2), vec![4, 5]);
        assert_eq!(s.pop(), Some(1));
        assert!(s.is_empty());
    }
}
