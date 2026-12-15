//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_memblock.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_memblock.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Dead-simple fast allocator for many same-size elements: elements are
//! bump-allocated from zero-initialized 32-byte-aligned chunks, never
//! moved, and only released wholesale by clear/destroy. This mirrors the
//! upstream bookkeeping (`elem_next`, `elem_last`, chunk list growth in
//! steps of 16) including its clear-time free-callback range.

use std::alloc::{alloc_zeroed, dealloc, Layout};

pub const BLI_MEM_BLOCK_CHUNK_SIZE: usize = 1 << 15;
const CHUNK_LIST_SIZE: usize = 16;

pub type MemblockValFreeFn = fn(*mut u8);

pub struct MemBlock {
    chunk_list: Vec<Option<*mut u8>>,
    elem_size: usize,
    elem_next: usize,
    elem_last: i64,
    elem_next_ofs: usize,
    chunk_max_ofs: usize,
    chunk_next: usize,
    chunk_size: usize,
}

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size, 32).expect("invalid chunk layout")
}
fn new_chunk(size: usize) -> *mut u8 {
    // SAFETY: valid non-zero layout; null becomes an alloc error abort.
    let ptr = unsafe { alloc_zeroed(layout(size)) };
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout(size));
    }
    ptr
}

/// `BLI_memblock_create_ex`.
pub fn bli_memblock_create_ex(elem_size: usize, chunk_size: usize) -> MemBlock {
    assert!(elem_size > 0 && elem_size < chunk_size);
    let mut chunk_list = vec![None; CHUNK_LIST_SIZE];
    chunk_list[0] = Some(new_chunk(chunk_size));
    MemBlock {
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

/// `BLI_memblock_create`.
pub fn bli_memblock_create(elem_size: usize) -> MemBlock {
    bli_memblock_create_ex(elem_size, BLI_MEM_BLOCK_CHUNK_SIZE)
}

impl MemBlock {
    fn elem_per_chunk(&self) -> usize {
        self.chunk_size / self.elem_size
    }
    fn ptr_at(&self, index: usize) -> *mut u8 {
        let per = self.elem_per_chunk();
        let chunk = self.chunk_list[index / per].expect("chunk allocated");
        // SAFETY: index is inside an allocated chunk.
        unsafe { chunk.add((index % per) * self.elem_size) }
    }
    pub fn len(&self) -> usize {
        self.elem_next
    }
    pub fn is_empty(&self) -> bool {
        self.elem_next == 0
    }
    fn free_chunk(&mut self, idx: usize) {
        if let Some(chunk) = self.chunk_list[idx].take() {
            // SAFETY: chunk came from new_chunk with chunk_size.
            unsafe { dealloc(chunk, layout(self.chunk_size)) };
        }
    }
}

/// `BLI_memblock_alloc`.
pub fn bli_memblock_alloc(mblk: &mut MemBlock) -> *mut u8 {
    mblk.elem_last = mblk.elem_last.max(mblk.elem_next as i64);
    mblk.elem_next += 1;
    let chunk = mblk.chunk_list[mblk.chunk_next].expect("current chunk");
    // SAFETY: offset within chunk by construction.
    let ptr = unsafe { chunk.add(mblk.elem_next_ofs) };
    mblk.elem_next_ofs += mblk.elem_size;
    if mblk.elem_next_ofs == mblk.chunk_max_ofs {
        mblk.elem_next_ofs = 0;
        mblk.chunk_next += 1;
        if mblk.chunk_next >= mblk.chunk_list.len() {
            mblk.chunk_list.resize(mblk.chunk_list.len() + CHUNK_LIST_SIZE, None);
        }
        if mblk.chunk_list[mblk.chunk_next].is_none() {
            mblk.chunk_list[mblk.chunk_next] = Some(new_chunk(mblk.chunk_size));
        }
    }
    ptr
}

/// `BLI_memblock_clear`: reset count to 0, keep chunks needed for at
/// least the previous count. The free callback runs on elements from
/// `elem_last` down to the (pre-reset) `elem_next`, as upstream.
pub fn bli_memblock_clear(mblk: &mut MemBlock, free_callback: Option<MemblockValFreeFn>) {
    let per = mblk.elem_per_chunk();
    let last_used_chunk = mblk.elem_next / per;
    if let Some(free) = free_callback {
        let mut i = mblk.elem_last;
        while i >= mblk.elem_next as i64 {
            free(mblk.ptr_at(i as usize));
            i -= 1;
        }
    }
    for idx in (last_used_chunk + 1)..mblk.chunk_list.len() {
        mblk.free_chunk(idx);
    }
    if last_used_chunk + 1 + CHUNK_LIST_SIZE < mblk.chunk_list.len() {
        let new_len = mblk.chunk_list.len() - CHUNK_LIST_SIZE;
        mblk.chunk_list.truncate(new_len);
    }
    mblk.elem_last = mblk.elem_next as i64 - 1;
    mblk.elem_next = 0;
    mblk.elem_next_ofs = 0;
    mblk.chunk_next = 0;
}

/// `BLI_memblock_destroy`.
pub fn bli_memblock_destroy(mut mblk: MemBlock, free_callback: Option<MemblockValFreeFn>) {
    if let Some(free) = free_callback {
        let mut i = 0i64;
        while i <= mblk.elem_last {
            free(mblk.ptr_at(i as usize));
            i += 1;
        }
    }
    for idx in 0..mblk.chunk_list.len() {
        mblk.free_chunk(idx);
    }
    // Drop runs with all chunks taken.
}

impl Drop for MemBlock {
    fn drop(&mut self) {
        for idx in 0..self.chunk_list.len() {
            self.free_chunk(idx);
        }
    }
}

/// Iterator state (`BLI_memblock_iter`): snapshot of the block layout.
pub struct MemBlockIter<'a> {
    mblk: &'a MemBlock,
    cur_index: usize,
    end_index: usize,
    chunk_idx: usize,
    elem_ofs: usize,
}

/// `BLI_memblock_iternew`.
pub fn bli_memblock_iternew(mblk: &MemBlock) -> MemBlockIter<'_> {
    MemBlockIter { mblk, cur_index: 0, end_index: mblk.elem_next, chunk_idx: 0, elem_ofs: 0 }
}

/// `BLI_memblock_iterstep`.
pub fn bli_memblock_iterstep(iter: &mut MemBlockIter<'_>) -> Option<*mut u8> {
    if iter.cur_index == iter.end_index {
        return None;
    }
    iter.cur_index += 1;
    let chunk = iter.mblk.chunk_list[iter.chunk_idx].expect("chunk allocated");
    // SAFETY: elem_ofs within chunk.
    let ptr = unsafe { chunk.add(iter.elem_ofs) };
    iter.elem_ofs += iter.mblk.elem_size;
    if iter.elem_ofs == iter.mblk.chunk_max_ofs {
        iter.elem_ofs = 0;
        iter.chunk_idx += 1;
    }
    Some(ptr)
}

/// `BLI_memblock_elem_get`: `chunk` may be 0 with an absolute `elem`.
pub fn bli_memblock_elem_get(mblk: &MemBlock, chunk: usize, elem: usize) -> *mut u8 {
    debug_assert!(chunk < mblk.chunk_list.len());
    mblk.ptr_at(chunk * mblk.elem_per_chunk() + elem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static FREED: AtomicUsize = AtomicUsize::new(0);
    fn count_free(_: *mut u8) {
        FREED.fetch_add(1, Ordering::SeqCst);
    }
    #[test]
    fn alloc_iter_destroy() {
        FREED.store(0, Ordering::SeqCst);
        let mut mb = bli_memblock_create_ex(16, 128); // 8 per chunk
        for i in 0..25u64 {
            let p = bli_memblock_alloc(&mut mb) as *mut u64;
            // SAFETY: fresh zeroed slot, 16 bytes.
            unsafe {
                assert_eq!(p.read(), 0);
                p.write(i);
            }
        }
        let mut iter = bli_memblock_iternew(&mb);
        let mut count = 0;
        while let Some(p) = bli_memblock_iterstep(&mut iter) {
            // SAFETY: iterated slots hold the written u64s.
            assert_eq!(unsafe { *(p as *const u64) }, count);
            count += 1;
        }
        assert_eq!(count, 25);
        assert_eq!(
            bli_memblock_elem_get(&mb, 0, 24),
            bli_memblock_elem_get(&mb, 3, 0)
        );
        bli_memblock_destroy(mb, Some(count_free));
        assert_eq!(FREED.load(Ordering::SeqCst), 25);
    }
    #[test]
    fn clear_reuses() {
        let mut mb = bli_memblock_create(8);
        let first = bli_memblock_alloc(&mut mb);
        bli_memblock_alloc(&mut mb);
        bli_memblock_clear(&mut mb, None);
        assert!(mb.is_empty());
        assert_eq!(bli_memblock_alloc(&mut mb), first);
    }
}
