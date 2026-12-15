//! Rust port of upstream Blender file `source/blender/blenlib/BLI_stack.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_stack.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 417;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! `Stack<T>`: FILO container with small-buffer optimization. Elements
//! live in a doubly linked list of chunks whose capacities grow
//! exponentially; the first chunk is inline. Unlike a vector, growing
//! never copies previously pushed elements.

use std::mem::MaybeUninit;

struct Chunk<T> {
    buffer: Vec<MaybeUninit<T>>,
    /// Number of initialized elements in this chunk.
    len: usize,
}
impl<T> Chunk<T> {
    fn with_capacity(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        buffer.resize_with(capacity, MaybeUninit::uninit);
        Self { buffer, len: 0 }
    }
    fn capacity(&self) -> usize { self.buffer.len() }
}

pub struct Stack<T, const INLINE_BUFFER_CAPACITY: usize = 4> {
    /// Bottom chunk is the inline buffer; further chunks are heap chunks.
    /// `chunks[top_chunk]` is active; chunks above it are kept for reuse.
    chunks: Vec<Chunk<T>>,
    top_chunk: usize,
    size: i64,
}
impl<T, const N: usize> Default for Stack<T, N> { fn default() -> Self { Self::new() } }

impl<T, const INLINE_BUFFER_CAPACITY: usize> Stack<T, INLINE_BUFFER_CAPACITY> {
    pub fn new() -> Self {
        Self {
            chunks: vec![Chunk::with_capacity(INLINE_BUFFER_CAPACITY)],
            top_chunk: 0,
            size: 0,
        }
    }
    pub fn from_slice(values: &[T]) -> Self where T: Clone {
        let mut stack = Self::new();
        stack.push_multiple(values);
        stack
    }
    pub fn push(&mut self, value: T) {
        if self.chunks[self.top_chunk].len == self.chunks[self.top_chunk].capacity() {
            self.activate_next_chunk(1);
        }
        let chunk = &mut self.chunks[self.top_chunk];
        chunk.buffer[chunk.len].write(value);
        chunk.len += 1;
        self.size += 1;
    }
    /// Remove and return the top element. Panics when empty.
    pub fn pop(&mut self) -> T {
        assert!(self.size > 0);
        let chunk = &mut self.chunks[self.top_chunk];
        chunk.len -= 1;
        // SAFETY: slot was initialized by push and is now vacated.
        let value = unsafe { chunk.buffer[chunk.len].assume_init_read() };
        self.size -= 1;
        if self.chunks[self.top_chunk].len == 0 && self.top_chunk > 0 {
            self.top_chunk -= 1;
        }
        value
    }
    pub fn peek(&self) -> &T {
        assert!(self.size > 0);
        let chunk = &self.chunks[self.top_chunk];
        // SAFETY: top slot is initialized when size > 0.
        unsafe { chunk.buffer[chunk.len - 1].assume_init_ref() }
    }
    pub fn peek_mut(&mut self) -> &mut T {
        assert!(self.size > 0);
        let chunk = &mut self.chunks[self.top_chunk];
        let len = chunk.len;
        // SAFETY: as above.
        unsafe { chunk.buffer[len - 1].assume_init_mut() }
    }
    pub fn push_multiple(&mut self, values: &[T]) where T: Clone {
        let mut remaining = values;
        while !remaining.is_empty() {
            if self.chunks[self.top_chunk].len == self.chunks[self.top_chunk].capacity() {
                self.activate_next_chunk(remaining.len());
            }
            let chunk = &mut self.chunks[self.top_chunk];
            let amount = remaining.len().min(chunk.capacity() - chunk.len);
            for value in &remaining[..amount] {
                chunk.buffer[chunk.len].write(value.clone());
                chunk.len += 1;
            }
            self.size += amount as i64;
            remaining = &remaining[amount..];
        }
    }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn size(&self) -> i64 { self.size }
    /// Remove all elements; chunk memory is kept for reuse.
    pub fn clear(&mut self) {
        self.destruct_all_elements();
        self.top_chunk = 0;
    }
    /// Remove all elements and free chunk memory.
    pub fn clear_and_shrink(&mut self) {
        self.destruct_all_elements();
        self.chunks = vec![Chunk::with_capacity(INLINE_BUFFER_CAPACITY)];
        self.top_chunk = 0;
    }
    /// Invariant check for unit tests, as upstream.
    pub fn is_invariant_maintained(&self) -> bool {
        if self.size == 0 {
            self.top_chunk == 0 && self.chunks[0].len == 0
        } else {
            self.chunks[self.top_chunk].len > 0
        }
    }
    fn activate_next_chunk(&mut self, size_hint: usize) {
        debug_assert_eq!(self.chunks[self.top_chunk].len,
                         self.chunks[self.top_chunk].capacity());
        if self.top_chunk + 1 == self.chunks.len() {
            let new_capacity = size_hint.max(self.chunks[self.top_chunk].capacity() * 2 + 10);
            self.chunks.push(Chunk::with_capacity(new_capacity));
        }
        self.top_chunk += 1;
    }
    fn destruct_all_elements(&mut self) {
        for chunk in &mut self.chunks {
            for slot in &mut chunk.buffer[..chunk.len] {
                // SAFETY: first `len` slots are initialized; len reset
                // below prevents double destruction.
                unsafe { slot.assume_init_drop() }
            }
            chunk.len = 0;
        }
        self.size = 0;
    }
}
impl<T: Clone, const N: usize> Clone for Stack<T, N> {
    fn clone(&self) -> Self {
        let mut stack = Self::new();
        for chunk in &self.chunks[..=self.top_chunk] {
            // SAFETY: first `len` slots of each chunk are initialized.
            let values: Vec<T> = chunk.buffer[..chunk.len].iter()
                .map(|slot| unsafe { slot.assume_init_ref() }.clone()).collect();
            stack.push_multiple(&values);
        }
        stack
    }
}
impl<T, const N: usize> Drop for Stack<T, N> {
    fn drop(&mut self) { self.destruct_all_elements(); }
}

/// Stack without the guarded allocator (for static storage upstream;
/// identical behavior in this port).
pub type RawStack<T, const N: usize = 4> = Stack<T, N>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_pop_across_chunks() {
        let mut stack: Stack<i32, 4> = Stack::new();
        for i in 0..50 { stack.push(i); }
        assert_eq!(stack.size(), 50);
        assert_eq!(stack.peek(), &49);
        for i in (0..50).rev() { assert_eq!(stack.pop(), i); }
        assert!(stack.is_empty() && stack.is_invariant_maintained());
        // Chunks are reused after clear.
        stack.push_multiple(&[1, 2, 3]);
        stack.clear();
        assert!(stack.is_empty());
        stack.push(9);
        assert_eq!(stack.pop(), 9);
    }
    #[test]
    fn clone_and_strings() {
        let mut stack: Stack<String, 2> = Stack::new();
        stack.push(String::from("a"));
        stack.push(String::from("b"));
        stack.push(String::from("c"));
        let cloned = stack.clone();
        assert_eq!(cloned.peek(), "c");
        assert_eq!(stack.pop(), "c");
        stack.clear_and_shrink();
        assert!(stack.is_empty());
    }
}
