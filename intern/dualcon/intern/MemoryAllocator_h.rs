//! Chunked pool allocator for dual contouring: fixed-size (`N`-byte)
//! objects carved from heap blocks of `1 << HEAP_BASE` slots, with a
//! free-stack of deallocated slots for reuse.
//!
//! Dual-contouring conversion (write-only batch DUA2): upstream hands
//! out raw `void *` into `malloc`'d blocks and tracks free slots on a
//! segmented pointer stack. Here slots are boxed `[u8; N]` values and
//! the free-stack is a `Vec` of recycled boxes; block/stack counters
//! and the query formulas (`getAllocated`/`getAll`/`getBytes`,
//! `printInfo`) keep upstream semantics. Fresh slots are materialized
//! lazily instead of pre-carving a whole block. `HEAP_UNIT` is a const
//! parameter (defaulting to the upstream `1 << HEAP_BASE`) so tests can
//! exercise block growth with a tiny unit. `MEM_CXX_CLASS_ALLOC_FUNCS`
//! is omitted.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/MemoryAllocator.h";
pub const ORIGINAL_LINES: u32 = 200;
pub const STATUS: &str = "written-partial: raw malloc blocks/pointer stack replaced by boxed slots and a recycle Vec; MEM alloc funcs omitted";

/// `HEAP_BASE`: slots per heap block are `1 << HEAP_BASE`.
pub const HEAP_BASE: u32 = 16;
/// Default slots per block (`HEAP_UNIT` upstream).
pub const HEAP_UNIT: usize = 1 << HEAP_BASE;
/// Index mask within a block (`HEAP_MASK` upstream).
pub const HEAP_MASK: usize = HEAP_UNIT - 1;

/// Abstract pool allocator (`VirtualMemoryAllocator`). Objects are
/// `N`-byte slots; the concrete [`MemoryAllocator`] is the only
/// upstream implementation.
pub trait VirtualMemoryAllocator<const N: usize> {
    /// Take a slot (recycled if one is free, else fresh).
    fn allocate(&mut self) -> Box<[u8; N]>;
    /// Return a slot to the free-stack for reuse.
    fn deallocate(&mut self, obj: Box<[u8; N]>);
    /// Release all blocks and recycled slots.
    fn destroy(&mut self);
    /// `Bytes/Used/Allocated/Maxfree` summary (upstream prints it).
    fn print_info(&self) -> String;
    /// Slots currently handed out: `HEAP_UNIT * datablocks - available`.
    fn get_allocated(&self) -> i32;
    /// Total slot capacity: `HEAP_UNIT * datablocks`.
    fn get_all(&self) -> i32;
    /// Bytes per object (`N`).
    fn get_bytes(&self) -> i32;
}

/// Dynamic pool allocator for `N`-byte objects: allocation and
/// deallocation in any order, growing by one heap block whenever the
/// free-stack runs dry.
pub struct MemoryAllocator<const N: usize, const UNIT: usize = HEAP_UNIT> {
    /// Recycled slots (upstream segmented pointer stack).
    free: Vec<Box<[u8; N]>>,
    /// Number of data blocks carved so far.
    datablocknum: i32,
    /// Number of stack blocks (free-stack capacity segments).
    stackblocknum: i32,
    /// Free-stack capacity (`stacksize`): grows by `UNIT` when a
    /// deallocation would overflow it.
    stacksize: i32,
    /// Slots available to hand out without growing.
    available: i32,
}

impl<const N: usize, const UNIT: usize> MemoryAllocator<N, UNIT> {
    /// One initial data block and one stack block, all slots free
    /// (materialized lazily here, pre-carved upstream).
    pub fn new() -> Self {
        Self {
            free: Vec::new(),
            datablocknum: 1,
            stackblocknum: 1,
            stacksize: UNIT as i32,
            available: UNIT as i32,
        }
    }

    /// Grow by one data block when no slot is available
    /// (`allocateDataBlock` upstream).
    fn allocate_data_block(&mut self) {
        self.datablocknum += 1;
        self.available = UNIT as i32;
    }

    /// Grow free-stack capacity by one segment
    /// (`allocateStackBlock` upstream).
    fn allocate_stack_block(&mut self) {
        self.stackblocknum += 1;
        self.stacksize += UNIT as i32;
    }

    pub fn datablock_num(&self) -> i32 {
        self.datablocknum
    }
    pub fn stackblock_num(&self) -> i32 {
        self.stackblocknum
    }
    pub fn available(&self) -> i32 {
        self.available
    }
}

impl<const N: usize, const UNIT: usize> Default for MemoryAllocator<N, UNIT> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize, const UNIT: usize> VirtualMemoryAllocator<N>
    for MemoryAllocator<N, UNIT>
{
    fn allocate(&mut self) -> Box<[u8; N]> {
        if self.available == 0 {
            self.allocate_data_block();
        }
        self.available -= 1;
        // Recycled slot if one was deallocated, else a fresh zeroed
        // slot (upstream memory is uninitialized).
        self.free.pop().unwrap_or_else(|| Box::new([0u8; N]))
    }

    fn deallocate(&mut self, obj: Box<[u8; N]>) {
        if self.available == self.stacksize {
            self.allocate_stack_block();
        }
        self.free.push(obj);
        self.available += 1;
    }

    fn destroy(&mut self) {
        self.free.clear();
        self.datablocknum = 0;
        self.stackblocknum = 0;
        self.stacksize = 0;
        self.available = 0;
    }

    fn print_info(&self) -> String {
        format!(
            "Bytes: {} Used: {} Allocated: {} Maxfree: {}",
            self.get_bytes(),
            self.get_allocated(),
            self.get_all(),
            self.stacksize
        )
    }

    fn get_allocated(&self) -> i32 {
        UNIT as i32 * self.datablocknum - self.available
    }

    fn get_all(&self) -> i32 {
        UNIT as i32 * self.datablocknum
    }

    fn get_bytes(&self) -> i32 {
        N as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(HEAP_BASE, 16);
        assert_eq!(HEAP_UNIT, 65536);
        assert_eq!(HEAP_MASK, 65535);
    }

    #[test]
    fn allocate_deallocate_recycle_and_grow() {
        // Tiny unit so block growth is exercised.
        let mut pool = MemoryAllocator::<8, 2>::new();
        assert_eq!(pool.get_bytes(), 8);
        assert_eq!(pool.get_all(), 2);
        assert_eq!(pool.get_allocated(), 0);

        let mut a = pool.allocate();
        a[0] = 42;
        let b = pool.allocate();
        assert_eq!(pool.get_allocated(), 2);
        assert_eq!(pool.available(), 0);

        // Third allocation grows a second data block.
        let c = pool.allocate();
        assert_eq!(pool.datablock_num(), 2);
        assert_eq!(pool.get_all(), 4);
        assert_eq!(pool.get_allocated(), 3);

        // Deallocate then re-allocate: the recycled slot comes back.
        pool.deallocate(a);
        assert_eq!(pool.get_allocated(), 2);
        let a2 = pool.allocate();
        assert_eq!(a2[0], 42);
        pool.deallocate(a2);
        pool.deallocate(b);
        pool.deallocate(c);
        assert_eq!(pool.get_allocated(), 0);
        assert!(pool.print_info().starts_with("Bytes: 8 Used: 0"));

        pool.destroy();
        assert_eq!(pool.get_all(), 0);
        assert_eq!(pool.get_allocated(), 0);
    }

    #[test]
    fn stack_grows_on_overflow_deallocate() {
        let mut pool = MemoryAllocator::<4, 1>::new();
        let a = pool.allocate();
        let b = pool.allocate(); // grows data block 2
        pool.deallocate(a); // available 1 == stacksize 1? no: grows stack first
        pool.deallocate(b);
        assert!(pool.stackblock_num() >= 2);
        assert_eq!(pool.get_allocated(), 0);
    }
}
