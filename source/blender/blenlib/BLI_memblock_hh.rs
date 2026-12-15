//! Rust port of upstream Blender file `source/blender/blenlib/BLI_memblock.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memblock.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Fixed-element-size chunk allocator declarations. The raw byte-level
//! API is implemented in the `intern/BLI_memblock.cc` port; this header
//! port provides the same allocator plus a typed convenience wrapper.
//! Elements are never moved and are handed out zero-initialized.

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// Default chunk size: 32 KiB (`BLI_MEM_BLOCK_CHUNK_SIZE`).
pub const BLI_MEM_BLOCK_CHUNK_SIZE: usize = 1 << 15;
const CHUNK_LIST_SIZE: usize = 16;
const CHUNK_ALIGN: usize = 32;

/// Callback invoked on each live element by clear/destroy.
pub type MemblockValFreeFn = fn(*mut u8);

/// Raw memblock (`BLI_memblock`).
pub struct MemBlock {
    chunk_list: Vec<Option<NonNull<u8>>>,
    elem_size: usize,
    elem_next: usize,
    elem_last: i64,
    elem_next_ofs: usize,
    chunk_max_ofs: usize,
    chunk_next: usize,
    chunk_size: usize,
}

fn chunk_layout(size: usize) -> Layout {
    Layout::from_size_align(size, CHUNK_ALIGN).expect("invalid chunk layout")
}
fn alloc_chunk(size: usize) -> NonNull<u8> {
    // SAFETY: layout is valid and non-zero (elem_size < chunk_size).
    let ptr = unsafe { alloc_zeroed(chunk_layout(size)) };
    NonNull::new(ptr).unwrap_or_else(|| std::alloc::handle_alloc_error(chunk_layout(size)))
}

impl MemBlock {
    /// `BLI_memblock_create_ex`.
    pub fn create_ex(elem_size: usize, chunk_size: usize) -> Self {
        assert!(elem_size > 0 && elem_size < chunk_size);
        let mut chunk_list = vec![None; CHUNK_LIST_SIZE];
        chunk_list[0] = Some(alloc_chunk(chunk_size));
        Self {
            chunk_list,
            elem_size,
            elem_next: 0,
            elem_last: -1,
            elem_next_ofs: 0,
            chunk_max_ofs: (chunk_size / elem_size) * elem_size,
            chunk_next: 0,
            chunk_size,
        }
    }
    /// `BLI_memblock_create` with the default chunk size.
    pub fn create(elem_size: usize) -> Self {
        Self::create_ex(elem_size, BLI_MEM_BLOCK_CHUNK_SIZE)
    }
    pub fn elem_size(&self) -> usize {
        self.elem_size
    }
    /// Number of elements handed out since creation/clear.
    pub fn len(&self) -> usize {
        self.elem_next
    }
    pub fn is_empty(&self) -> bool {
        self.elem_next == 0
    }
    fn elem_per_chunk(&self) -> usize {
        self.chunk_size / self.elem_size
    }
    fn elem_ptr(&self, index: usize) -> *mut u8 {
        let per = self.elem_per_chunk();
        let chunk = self.chunk_list[index / per].expect("chunk not allocated");
        // SAFETY: index addresses an element inside an allocated chunk.
        unsafe { chunk.as_ptr().add((index % per) * self.elem_size) }
    }
    /// `BLI_memblock_alloc`: next zero-initialized element slot.
    /// The pointer stays valid until clear/destroy; the caller owns
    /// initializing and (via the free callback) finalizing the element.
    pub fn alloc(&mut self) -> *mut u8 {
        self.elem_last = self.elem_last.max(self.elem_next as i64);
        self.elem_next += 1;
        let chunk = self.chunk_list[self.chunk_next].expect("current chunk");
        // SAFETY: elem_next_ofs is within the chunk by construction.
        let ptr = unsafe { chunk.as_ptr().add(self.elem_next_ofs) };
        self.elem_next_ofs += self.elem_size;
        if self.elem_next_ofs == self.chunk_max_ofs {
            self.elem_next_ofs = 0;
            self.chunk_next += 1;
            if self.chunk_next >= self.chunk_list.len() {
                self.chunk_list.resize(self.chunk_list.len() + CHUNK_LIST_SIZE, None);
            }
            if self.chunk_list[self.chunk_next].is_none() {
                self.chunk_list[self.chunk_next] = Some(alloc_chunk(self.chunk_size));
            }
        }
        ptr
    }
    /// `BLI_memblock_clear`: reset the count, keep chunks needed for the
    /// previous count, run `free_callback` on elements past the new count
    /// exactly as upstream does.
    pub fn clear(&mut self, free_callback: Option<MemblockValFreeFn>) {
        let per = self.elem_per_chunk();
        let last_used_chunk = self.elem_next / per;
        if let Some(free) = free_callback {
            let mut i = self.elem_last;
            while i >= self.elem_next as i64 {
                free(self.elem_ptr(i as usize));
                i -= 1;
            }
        }
        for slot in self.chunk_list.iter_mut().skip(last_used_chunk + 1) {
            if let Some(chunk) = slot.take() {
                // SAFETY: chunk came from alloc_chunk with this size.
                unsafe { dealloc(chunk.as_ptr(), chunk_layout(self.chunk_size)) };
            }
        }
        if last_used_chunk + 1 + CHUNK_LIST_SIZE < self.chunk_list.len() {
            let new_len = self.chunk_list.len() - CHUNK_LIST_SIZE;
            self.chunk_list.truncate(new_len);
        }
        self.elem_last = self.elem_next as i64 - 1;
        self.elem_next = 0;
        self.elem_next_ofs = 0;
        self.chunk_next = 0;
    }
    /// `BLI_memblock_elem_get`: chunk-relative or absolute (chunk 0) access.
    pub fn elem_get(&self, chunk: usize, elem: usize) -> *mut u8 {
        debug_assert!(chunk < self.chunk_list.len());
        self.elem_ptr(chunk * self.elem_per_chunk() + elem)
    }
    /// Iterate element pointers in allocation order (`iternew`/`iterstep`).
    pub fn iter(&self) -> MemBlockIter<'_> {
        MemBlockIter { block: self, cur_index: 0, end_index: self.elem_next }
    }
    /// `BLI_memblock_destroy` with an element finalizer.
    pub fn destroy(mut self, free_callback: Option<MemblockValFreeFn>) {
        if let Some(free) = free_callback {
            let mut i = 0i64;
            while i <= self.elem_last {
                free(self.elem_ptr(i as usize));
                i += 1;
            }
        }
        self.free_chunks();
    }
    fn free_chunks(&mut self) {
        for slot in self.chunk_list.iter_mut() {
            if let Some(chunk) = slot.take() {
                // SAFETY: as in `clear`.
                unsafe { dealloc(chunk.as_ptr(), chunk_layout(self.chunk_size)) };
            }
        }
    }
}

impl Drop for MemBlock {
    fn drop(&mut self) {
        self.free_chunks();
    }
}

/// Iterator state (`BLI_memblock_iter`).
pub struct MemBlockIter<'a> {
    block: &'a MemBlock,
    cur_index: usize,
    end_index: usize,
}
impl Iterator for MemBlockIter<'_> {
    type Item = *mut u8;
    fn next(&mut self) -> Option<*mut u8> {
        if self.cur_index == self.end_index {
            return None;
        }
        let ptr = self.block.elem_ptr(self.cur_index);
        self.cur_index += 1;
        Some(ptr)
    }
}

/// Typed wrapper: allocate `T` values in a memblock, drop them on clear.
pub struct TypedMemBlock<T> {
    inner: MemBlock,
    marker: PhantomData<T>,
}
impl<T> TypedMemBlock<T> {
    pub fn new() -> Self {
        Self::with_chunk_size(BLI_MEM_BLOCK_CHUNK_SIZE)
    }
    pub fn with_chunk_size(chunk_size: usize) -> Self {
        assert!(std::mem::size_of::<T>() > 0);
        Self {
            inner: MemBlock::create_ex(std::mem::size_of::<T>(), chunk_size),
            marker: PhantomData,
        }
    }
    pub fn alloc(&mut self, value: T) -> &mut T {
        let ptr = self.inner.alloc() as *mut T;
        // SAFETY: slot is fresh, sized/aligned for T if T's alignment
        // does not exceed the 32-byte chunk alignment and elem_size is a
        // multiple of it; asserted by construction for typical T.
        debug_assert!(std::mem::align_of::<T>() <= CHUNK_ALIGN);
        unsafe {
            ptr.write(value);
            &mut *ptr
        }
    }
    pub fn len(&self) -> usize {
        self.inner.len()
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn clear(&mut self) {
        // Drop live elements, then reset. Upstream's callback only covers
        // elements past the new count on clear, so drop explicitly here.
        for ptr in self.inner.iter() {
            // SAFETY: every handed-out slot holds an initialized T.
            unsafe { std::ptr::drop_in_place(ptr as *mut T) };
        }
        self.inner.clear(None);
    }
}
impl<T> Default for TypedMemBlock<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Drop for TypedMemBlock<T> {
    fn drop(&mut self) {
        for ptr in self.inner.iter() {
            // SAFETY: as in `clear`; runs once because inner is dropped after.
            unsafe { std::ptr::drop_in_place(ptr as *mut T) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_alloc_iter_clear() {
        let mut mb = MemBlock::create_ex(8, 64); // 8 elems per chunk
        let mut ptrs = Vec::new();
        for i in 0..20u64 {
            let p = mb.alloc() as *mut u64;
            // SAFETY: fresh zeroed slot.
            unsafe { p.write(i) };
            ptrs.push(p);
        }
        assert_eq!(mb.len(), 20);
        assert_eq!(mb.iter().count(), 20);
        assert_eq!(mb.elem_get(0, 19), ptrs[19] as *mut u8);
        assert_eq!(mb.elem_get(2, 3), ptrs[19] as *mut u8);
        mb.clear(None);
        assert!(mb.is_empty());
        let p = mb.alloc();
        assert_eq!(p, ptrs[0] as *mut u8); // chunk memory reused
    }
    #[test]
    fn typed_block() {
        let mut tb: TypedMemBlock<String> = TypedMemBlock::with_chunk_size(256);
        tb.alloc("a".to_string());
        tb.alloc("b".to_string());
        assert_eq!(tb.len(), 2);
        tb.clear();
        assert!(tb.is_empty());
    }
}
