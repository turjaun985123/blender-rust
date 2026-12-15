//! Rust port of upstream Blender file `source/blender/blenlib/intern/stack.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/stack.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 261;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! C-style byte stack (`BLI_stack_*`): fixed-size elements in 64 KiB
//! chunks (at least 32 elements per chunk), freed chunks are reused.

pub const CHUNK_SIZE_DEFAULT: usize = 1 << 16;
pub const CHUNK_ELEM_MIN: usize = 32;
/// `MEM_SIZE_OVERHEAD` from the guarded allocator.
pub const MEM_SIZE_OVERHEAD: usize = std::mem::size_of::<usize>();

fn chunk_elem_max_calc(elem_size: usize, mut chunk_size: usize) -> usize {
    assert!(elem_size != 0 && chunk_size != 0);
    let elem_size_min = elem_size * CHUNK_ELEM_MIN;
    while chunk_size <= elem_size_min {
        chunk_size <<= 1;
    }
    // Account for slop space: chunk header (one pointer) plus overhead.
    chunk_size -= std::mem::size_of::<usize>() + MEM_SIZE_OVERHEAD;
    chunk_size / elem_size
}

pub struct BliStack {
    /// Active chunks, bottom first; the last is current.
    chunks: Vec<Vec<u8>>,
    /// Freed chunks kept for reuse.
    free_chunks: Vec<Vec<u8>>,
    chunk_index: usize,
    chunk_elem_max: usize,
    elem_size: usize,
    elem_num: usize,
}

impl BliStack {
    pub fn new(elem_size: usize) -> Self {
        Self::new_ex(elem_size, CHUNK_SIZE_DEFAULT)
    }
    pub fn new_ex(elem_size: usize, chunk_size: usize) -> Self {
        let chunk_elem_max = chunk_elem_max_calc(elem_size, chunk_size);
        Self {
            chunks: Vec::new(),
            free_chunks: Vec::new(),
            // Force chunk allocation on first push.
            chunk_index: chunk_elem_max - 1,
            chunk_elem_max,
            elem_size,
            elem_num: 0,
        }
    }
    pub fn elem_size(&self) -> usize { self.elem_size }
    pub fn chunk_elem_max(&self) -> usize { self.chunk_elem_max }
    /// Push uninitialized element; returns a mutable slice to fill.
    pub fn push_r(&mut self) -> &mut [u8] {
        self.chunk_index += 1;
        if self.chunk_index == self.chunk_elem_max {
            let chunk = self.free_chunks.pop()
                .unwrap_or_else(|| vec![0; self.elem_size * self.chunk_elem_max]);
            self.chunks.push(chunk);
            self.chunk_index = 0;
        }
        self.elem_num += 1;
        let (start, end) = (self.chunk_index * self.elem_size,
                            (self.chunk_index + 1) * self.elem_size);
        &mut self.chunks.last_mut().unwrap()[start..end]
    }
    pub fn push(&mut self, src: &[u8]) {
        assert_eq!(src.len(), self.elem_size);
        self.push_r().copy_from_slice(src);
    }
    pub fn peek(&mut self) -> &mut [u8] {
        assert!(!self.is_empty());
        let (start, end) = (self.chunk_index * self.elem_size,
                            (self.chunk_index + 1) * self.elem_size);
        &mut self.chunks.last_mut().unwrap()[start..end]
    }
    pub fn discard(&mut self) {
        assert!(!self.is_empty());
        self.elem_num -= 1;
        if self.chunk_index == 0 {
            let chunk = self.chunks.pop().unwrap();
            self.free_chunks.push(chunk);
            self.chunk_index = self.chunk_elem_max - 1;
        } else {
            self.chunk_index -= 1;
        }
    }
    /// Pop into `dst` (length must equal elem_size).
    pub fn pop(&mut self, dst: &mut [u8]) {
        assert_eq!(dst.len(), self.elem_size);
        dst.copy_from_slice(&self.peek().to_vec());
        self.discard();
    }
    /// Pop `n` elements into `dst` in pop order.
    pub fn pop_n(&mut self, dst: &mut [u8], n: usize) {
        assert!(n <= self.count());
        for i in 0..n {
            let (head, _) = dst.split_at_mut((i + 1) * self.elem_size);
            self.pop(&mut head[i * self.elem_size..]);
        }
    }
    /// Pop `n` elements into `dst` in original push order.
    pub fn pop_n_reverse(&mut self, dst: &mut [u8], n: usize) {
        assert!(n <= self.count());
        for i in (0..n).rev() {
            let (head, _) = dst.split_at_mut((i + 1) * self.elem_size);
            self.pop(&mut head[i * self.elem_size..]);
        }
    }
    pub fn clear(&mut self) {
        if self.elem_num == 0 { return; }
        self.elem_num = 0;
        self.chunk_index = self.chunk_elem_max - 1;
        // Move all used chunks to the free list.
        self.free_chunks.append(&mut self.chunks);
    }
    pub fn count(&self) -> usize { self.elem_num }
    pub fn is_empty(&self) -> bool {
        debug_assert_eq!(self.chunks.is_empty(), self.elem_num == 0);
        self.chunks.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_stack() {
        // Tiny chunks: elem_max = max(32, ...) with chunk doubling.
        let mut stack = BliStack::new_ex(4, 64);
        assert!(stack.chunk_elem_max() >= 32);
        for i in 0..100i32 {
            stack.push(&i.to_ne_bytes());
        }
        assert_eq!(stack.count(), 100);
        let mut out = [0u8; 4];
        stack.pop(&mut out);
        assert_eq!(i32::from_ne_bytes(out), 99);
        let mut buf = vec![0u8; 4 * 3];
        stack.pop_n_reverse(&mut buf, 3);
        let values: Vec<i32> = buf.chunks(4)
            .map(|c| i32::from_ne_bytes(c.try_into().unwrap())).collect();
        assert_eq!(values, vec![96, 97, 98]);
        stack.clear();
        assert!(stack.is_empty());
        stack.push(&7i32.to_ne_bytes());
        assert_eq!(i32::from_ne_bytes(stack.peek().try_into().unwrap()), 7);
    }
}
