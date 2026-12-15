//! Rust port of upstream Blender file `source/blender/blenlib/BLI_memarena.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memarena.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Bump arena: allocations are freed all at once (clear/merge/drop).
//! Omission: returned slices borrow the arena mutably, so unlike upstream
//! raw pointers they cannot be held across further allocations.

/// Standard buffer size: `MEM_SIZE_OPTIMAL(1 << 14)` (overhead subtracted;
/// overhead constant is allocator-specific, approximated as 16 here).
pub const BLI_MEMARENA_STD_BUFSIZE: usize = (1 << 14) - 16;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode { Malloc, Calloc }
pub struct MemArena {
    bufsize: usize,
    pub name: String,
    chunks: Vec<Box<[u8]>>,
    offset: usize,
    mode: Mode,
    align: usize,
}
impl MemArena {
    pub fn new(bufsize: usize, name: &str) -> Self {
        Self { bufsize: bufsize.max(1), name: name.into(), chunks: Vec::new(),
               offset: 0, mode: Mode::Malloc, align: 1 }
    }
    pub fn use_malloc(&mut self) { self.mode = Mode::Malloc; }
    pub fn use_calloc(&mut self) { self.mode = Mode::Calloc; }
    pub fn use_align(&mut self, align: usize) {
        assert!(align.is_power_of_two());
        self.align = align;
    }
    fn alloc_inner(&mut self, size: usize, zero: bool) -> &mut [u8] {
        let align = self.align.max(1);
        let aligned_offset = self.offset.div_ceil(align) * align;
        let fits = self.chunks.last().is_some_and(|c| aligned_offset + size <= c.len());
        if !fits {
            let chunk_size = self.bufsize.max(size + align);
            self.chunks.push(vec![0u8; chunk_size].into_boxed_slice());
            self.offset = 0;
        }
        let start = self.offset.div_ceil(align) * align;
        self.offset = start + size;
        let chunk = self.chunks.last_mut().expect("chunk exists");
        let slice = &mut chunk[start..start + size];
        if zero { slice.fill(0); }
        slice
    }
    /// Allocate `size` bytes (uninitialised unless calloc mode was set;
    /// fresh chunks are zeroed, reused-after-clear memory is not).
    pub fn alloc(&mut self, size: usize) -> &mut [u8] {
        let zero = self.mode == Mode::Calloc;
        self.alloc_inner(size, zero)
    }
    /// Allocate `size` zeroed bytes.
    pub fn calloc(&mut self, size: usize) -> &mut [u8] { self.alloc_inner(size, true) }
    /// Typed allocation of `num` trivial values, zero-initialised.
    pub fn alloc_slice<T: Copy + Default>(&mut self, num: usize) -> Vec<T> {
        // Values are returned owned; arena accounts the bytes.
        let _ = self.calloc(num * size_of::<T>());
        vec![T::default(); num]
    }
    /// Transfer all blocks from `src` into `self`, emptying `src`.
    pub fn merge(&mut self, src: &mut MemArena) {
        self.chunks.append(&mut src.chunks);
        src.offset = 0;
        self.offset = self.chunks.last().map_or(0, |c| c.len());
    }
    /// Clear for reuse without freeing chunks (keeps the largest chunk).
    pub fn clear(&mut self) {
        if let Some(largest) = self.chunks.iter().enumerate()
            .max_by_key(|(_, c)| c.len()).map(|(i, _)| i) {
            let chunk = self.chunks.swap_remove(largest);
            self.chunks.clear();
            self.chunks.push(chunk);
        }
        self.offset = 0;
    }
    pub fn chunk_count(&self) -> usize { self.chunks.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arena() {
        let mut a = MemArena::new(64, "test");
        a.use_align(8);
        assert_eq!(a.calloc(10), &[0u8; 10]);
        a.alloc(100)[0] = 7;
        let mut b = MemArena::new(64, "src");
        b.alloc(8);
        a.merge(&mut b);
        assert_eq!(b.chunk_count(), 0);
        a.clear();
        assert_eq!(a.chunk_count(), 1);
    }
}
