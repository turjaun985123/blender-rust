//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_memarena.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_memarena.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 251;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Memory arena (`BLI_memarena_*`): many small allocations freed all at
//! once. Individual allocations are never freed during the arena's life.

pub struct MemArena {
    bufs: Vec<Vec<u8>>,
    /// Index of the current buffer in `bufs` (the most recently added).
    cur: Option<usize>,
    cur_offset: usize,
    cursize: usize,
    bufsize: usize,
    align: usize,
    use_calloc: bool,
    pub name: &'static str,
}

fn padup(num: usize, amt: usize) -> usize {
    (num + (amt - 1)) & !(amt - 1)
}

impl MemArena {
    pub fn new(bufsize: usize, name: &'static str) -> Self {
        Self {
            bufs: Vec::new(),
            cur: None,
            cur_offset: 0,
            cursize: 0,
            bufsize,
            align: 8,
            use_calloc: false,
            name,
        }
    }
    pub fn use_calloc(&mut self) { self.use_calloc = true; }
    pub fn use_malloc(&mut self) { self.use_calloc = false; }
    pub fn use_align(&mut self, align: usize) {
        assert!(align.is_power_of_two());
        self.align = align;
    }
    fn curbuf_ptr(&mut self) -> *mut u8 {
        let cur = self.cur.expect("buffer exists");
        // SAFETY: cur_offset stays within the current buffer.
        unsafe { self.bufs[cur].as_mut_ptr().add(self.cur_offset) }
    }
    fn align_curbuf(&mut self) {
        let ptr = self.curbuf_ptr() as usize;
        let aligned = padup(ptr, self.align);
        let delta = aligned - ptr;
        self.cursize -= delta;
        self.cur_offset += delta;
    }
    /// Allocate `size` bytes (rounded up to the arena alignment).
    /// Memory is uninitialized unless `use_calloc` was set.
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        let size = padup(size, self.align);
        if size > self.cursize {
            if size > self.bufsize - (self.align - 1) {
                self.cursize = padup(size + 1, self.align);
            } else {
                self.cursize = self.bufsize;
            }
            // Extra slack so alignment of the buffer start cannot shrink
            // the usable size below `cursize`.
            let buffer = vec![0u8; self.cursize + self.align];
            self.bufs.push(buffer);
            self.cur = Some(self.bufs.len() - 1);
            self.cur_offset = 0;
            self.align_curbuf();
        }
        let ptr = self.curbuf_ptr();
        self.cur_offset += size;
        self.cursize -= size;
        ptr
    }
    /// Allocate zeroed memory. Upstream asserts calloc mode is off
    /// (otherwise this would be redundant).
    pub fn calloc(&mut self, size: usize) -> *mut u8 {
        debug_assert!(!self.use_calloc);
        let ptr = self.alloc(size);
        // SAFETY: ptr has room for the padded size >= size.
        unsafe { std::ptr::write_bytes(ptr, 0, size) }
        ptr
    }
    /// Merge `src` into `self`; arenas must be compatible. `src` is left
    /// empty but usable. Allocation pointers stay valid.
    pub fn merge(&mut self, src: &mut MemArena) {
        assert_eq!(self.align, src.align);
        assert_eq!(self.use_calloc, src.use_calloc);
        assert_eq!(self.bufsize, src.bufsize);
        if src.bufs.is_empty() {
            return;
        }
        if self.bufs.is_empty() {
            self.bufs = std::mem::take(&mut src.bufs);
            self.cur = src.cur;
            self.cur_offset = src.cur_offset;
            self.cursize = src.cursize;
        } else {
            // Keep self's current buffer current; append src's buffers
            // after it. Buffer allocations themselves do not move.
            let src_bufs = std::mem::take(&mut src.bufs);
            self.bufs.extend(src_bufs);
        }
        src.cur = None;
        src.cur_offset = 0;
        src.cursize = 0;
    }
    /// Free all but the most recent buffer and reset it for reuse.
    /// Pointers into freed buffers dangle, as upstream.
    pub fn clear(&mut self) {
        if let Some(cur) = self.cur {
            let buffer = self.bufs.swap_remove(cur);
            self.bufs.clear();
            self.bufs.push(buffer);
            self.cur = Some(0);
            let used = self.cur_offset;
            self.cur_offset = 0;
            self.align_curbuf();
            self.cursize += used;
            if self.use_calloc {
                let ptr = self.curbuf_ptr();
                // SAFETY: `used` bytes from the aligned start were used.
                unsafe { std::ptr::write_bytes(ptr, 0, used) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arena_alloc_and_clear() {
        let mut arena = MemArena::new(64, "test");
        let a = arena.alloc(10);
        let b = arena.alloc(10);
        assert_eq!(b as usize - a as usize, 16); // padded to align 8
        let big = arena.alloc(1000);
        assert!(!big.is_null());
        let zeroed = arena.calloc(32);
        // SAFETY: zeroed allocation of 32 bytes.
        assert_eq!(unsafe { std::slice::from_raw_parts(zeroed, 32) }, &[0u8; 32]);
        arena.clear();
        let c = arena.alloc(8);
        assert!(!c.is_null());
    }
    #[test]
    fn arena_merge() {
        let mut dst = MemArena::new(64, "dst");
        let mut src = MemArena::new(64, "src");
        let p = src.alloc(8);
        // SAFETY: fresh allocation.
        unsafe { p.cast::<u64>().write(42) }
        dst.merge(&mut src);
        // SAFETY: pointer stays valid after merge.
        assert_eq!(unsafe { p.cast::<u64>().read() }, 42);
        assert!(!src.alloc(8).is_null());
    }
}
