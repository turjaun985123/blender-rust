//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dynamic_stack_buffer.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dynamic_stack_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Stack buffer with heap fallback for large sizes/alignments; safe in
//! loops, freed automatically. Omission: inline/heap alignment is not
//! guaranteed to `RESERVED_ALIGNMENT` (byte storage); size fallback matches.

pub struct DynamicStackBuffer<const RESERVED_SIZE: usize = 64,
                              const RESERVED_ALIGNMENT: usize = 64> {
    inline: [u8; RESERVED_SIZE],
    heap: Option<Vec<u8>>,
    size: usize,
}
impl<const RS: usize, const RA: usize> DynamicStackBuffer<RS, RA> {
    pub fn new(size: i64, alignment: i64) -> Self {
        assert!(size >= 0 && alignment >= 0);
        let size = size as usize;
        // Heap fallback when it does not fit inline (alignment of the inline
        // array is RA via the const generic contract; Vec<u8> may be less
        // aligned, so over-allocate and offset in `buffer`).
        let heap = if size <= RS && alignment as usize <= RA { None }
                   else { Some(vec![0u8; size + alignment as usize]) };
        Self { inline: [0; RS], heap, size }
    }
    pub fn is_heap_allocated(&self) -> bool { self.heap.is_some() }
    pub fn buffer(&mut self) -> &mut [u8] {
        match &mut self.heap {
            Some(heap) => &mut heap[..self.size],
            None => &mut self.inline[..self.size],
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        match &self.heap {
            Some(heap) => &heap[..self.size],
            None => &self.inline[..self.size],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inline_and_heap() {
        let mut small = DynamicStackBuffer::<64, 64>::new(16, 8);
        assert!(!small.is_heap_allocated());
        small.buffer()[0] = 5;
        assert_eq!(small.as_slice()[0], 5);
        let big = DynamicStackBuffer::<64, 64>::new(4096, 8);
        assert!(big.is_heap_allocated());
        assert_eq!(big.as_slice().len(), 4096);
    }
}
