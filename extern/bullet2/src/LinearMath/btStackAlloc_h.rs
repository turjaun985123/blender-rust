//! Rust port of `extern/bullet2/src/LinearMath/btStackAlloc.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btStackAlloc.h";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

/// One saved stack position (btBlock upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BtBlock { pub start: usize, pub size: usize }
/// Bump/stack allocator over an owned byte arena. Upstream hands out raw
/// pointers; here allocations are (offset, len) ranges into `data()`, which
/// keeps the same LIFO begin/end discipline without unsafe code.
#[derive(Debug)]
pub struct BtStackAlloc {
    data: Vec<u8>, used: usize, blocks: Vec<BtBlock>, owns: bool,
}
impl BtStackAlloc {
    pub fn new(size: usize) -> Self {
        Self { data: vec![0; size], used: 0, blocks: Vec::new(), owns: true } }
    pub fn with_buffer(buffer: Vec<u8>) -> Self {
        Self { data: buffer, used: 0, blocks: Vec::new(), owns: false } }
    pub fn capacity(&self) -> usize { self.data.len() }
    pub fn get_available_memory(&self) -> usize { self.data.len() - self.used }
    pub fn used(&self) -> usize { self.used }
    pub fn owns_buffer(&self) -> bool { self.owns }
    pub fn data(&self) -> &[u8] { &self.data[..self.used] }
    pub fn data_mut(&mut self) -> &mut [u8] { let u=self.used; &mut self.data[..u] }
    /// Allocate `size` bytes aligned to `align` (power of two, default 16
    /// upstream). Returns offset, or None when the arena is exhausted —
    /// upstream asserts; failing soft is the safe-Rust equivalent.
    pub fn allocate(&mut self, size: usize, align: usize) -> Option<usize> {
        let align = if align.is_power_of_two() { align } else { 16 };
        let start = (self.used + align - 1) / align * align;
        let end = start.checked_add(size)?;
        if end > self.data.len() { return None; }
        self.used = end;
        Some(start)
    }
    pub fn allocate_slice(&mut self, size: usize) -> Option<&mut [u8]> {
        let start = self.allocate(size, 16)?;
        Some(&mut self.data[start..start+size])
    }
    /// Mark the current top; allocations after it are freed by end_block.
    pub fn begin_block(&mut self) -> usize {
        self.blocks.push(BtBlock { start: self.used, size: 0 });
        self.blocks.len() - 1
    }
    pub fn end_block(&mut self) -> Option<BtBlock> {
        let mut block = self.blocks.pop()?;
        block.size = self.used - block.start;
        self.used = block.start;
        Some(block)
    }
    pub fn block_depth(&self) -> usize { self.blocks.len() }
    pub fn reset(&mut self) { self.used = 0; self.blocks.clear(); }
    /// Grow by doubling (upstream reallocates a fresh aligned block).
    pub fn reserve_more(&mut self, extra: usize) {
        let need = self.used + extra;
        if need > self.data.len() { self.data.resize(need.next_power_of_two(), 0); }
    }
}
impl Default for BtStackAlloc { fn default() -> Self { Self::new(0) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lifo_blocks() {
        let mut a = BtStackAlloc::new(256);
        let p = a.allocate(10, 16).unwrap(); assert_eq!(p % 16, 0);
        a.begin_block();
        assert!(a.allocate(100, 16).is_some());
        let freed = a.end_block().unwrap(); assert!(freed.size >= 100);
        assert_eq!(a.used(), 10);
        assert!(a.allocate(10_000, 16).is_none());
        a.reset(); assert_eq!(a.get_available_memory(), 256);
    }
}
