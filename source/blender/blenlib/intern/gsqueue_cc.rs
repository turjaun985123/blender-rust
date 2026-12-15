//! Rust port of upstream Blender file `source/blender/blenlib/intern/gsqueue.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/gsqueue.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 172;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Generic structure queue (`BLI_gsqueue_*`): FIFO of fixed-size elements
//! in 64 KiB chunks (at least 32 elements per chunk), chunks reused.

use std::collections::VecDeque;

pub const CHUNK_SIZE_DEFAULT: usize = 1 << 16;
pub const CHUNK_ELEM_MIN: usize = 32;
pub const MEM_SIZE_OVERHEAD: usize = std::mem::size_of::<usize>();

fn chunk_elem_max_calc(elem_size: usize, mut chunk_size: usize) -> usize {
    assert!(elem_size != 0 && chunk_size != 0);
    let elem_size_min = elem_size * CHUNK_ELEM_MIN;
    while chunk_size <= elem_size_min {
        chunk_size <<= 1;
    }
    chunk_size -= std::mem::size_of::<usize>() + MEM_SIZE_OVERHEAD;
    chunk_size / elem_size
}

pub struct GsQueue {
    chunks: VecDeque<Vec<u8>>,
    free_chunks: Vec<Vec<u8>>,
    chunk_first_index: usize,
    chunk_last_index: usize,
    chunk_elem_max: usize,
    elem_size: usize,
    elem_num: usize,
}

impl GsQueue {
    pub fn new(elem_size: usize) -> Self {
        let chunk_elem_max = chunk_elem_max_calc(elem_size, CHUNK_SIZE_DEFAULT);
        Self {
            chunks: VecDeque::new(),
            free_chunks: Vec::new(),
            chunk_first_index: 0,
            // Force chunk allocation on first push.
            chunk_last_index: chunk_elem_max - 1,
            chunk_elem_max,
            elem_size,
            elem_num: 0,
        }
    }
    pub fn push(&mut self, item: &[u8]) {
        assert_eq!(item.len(), self.elem_size);
        self.chunk_last_index += 1;
        self.elem_num += 1;
        if self.chunk_last_index == self.chunk_elem_max {
            let chunk = self.free_chunks.pop()
                .unwrap_or_else(|| vec![0; self.elem_size * self.chunk_elem_max]);
            self.chunks.push_back(chunk);
            self.chunk_last_index = 0;
        }
        let start = self.chunk_last_index * self.elem_size;
        self.chunks.back_mut().unwrap()[start..start + self.elem_size]
            .copy_from_slice(item);
    }
    /// Pop the oldest element into `r_item`.
    pub fn pop(&mut self, r_item: &mut [u8]) {
        assert!(!self.is_empty());
        assert_eq!(r_item.len(), self.elem_size);
        let start = self.chunk_first_index * self.elem_size;
        r_item.copy_from_slice(
            &self.chunks.front().unwrap()[start..start + self.elem_size].to_vec());
        self.chunk_first_index += 1;
        self.elem_num -= 1;
        if self.chunk_first_index == self.chunk_elem_max || self.elem_num == 0 {
            let chunk = self.chunks.pop_front().unwrap();
            self.chunk_first_index = 0;
            if self.chunks.is_empty() {
                self.chunk_last_index = self.chunk_elem_max - 1;
            }
            self.free_chunks.push(chunk);
        }
    }
    pub fn len(&self) -> usize { self.elem_num }
    pub fn is_empty(&self) -> bool { self.chunks.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fifo_order() {
        let mut queue = GsQueue::new(4);
        for i in 0..5000i32 {
            queue.push(&i.to_ne_bytes());
        }
        assert_eq!(queue.len(), 5000);
        let mut out = [0u8; 4];
        for i in 0..5000i32 {
            queue.pop(&mut out);
            assert_eq!(i32::from_ne_bytes(out), i);
        }
        assert!(queue.is_empty());
        // Reuse after draining.
        queue.push(&42i32.to_ne_bytes());
        queue.pop(&mut out);
        assert_eq!(i32::from_ne_bytes(out), 42);
    }
}
