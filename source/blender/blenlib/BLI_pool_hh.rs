//! Rust port of upstream Blender file `source/blender/blenlib/BLI_pool.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_pool.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Pool allocator: fast allocation/deallocation of many same-type
//! elements, compatible with non-movable types. Elements live in chunks
//! (never moved), freed slots go on a LIFO free list for reuse.
//! Upstream asserts all elements are destructed before the pool dies;
//! here `Drop` destructs any remaining live elements instead of leaking
//! or asserting, which is strictly safer.

use std::mem::MaybeUninit;

/// Default chunk length upstream.
pub const DEFAULT_CHUNK_LEN: usize = 64;

pub struct Pool<T, const CHUNK_LEN: usize = DEFAULT_CHUNK_LEN> {
    chunks: Vec<Box<[MaybeUninit<T>; CHUNK_LEN]>>,
    free_list: Vec<*mut T>,
    /// Live element pointers, for size accounting and drop cleanup.
    live: Vec<*mut T>,
}

// SAFETY: the pool owns its chunks; sending it moves ownership of the
// elements. Sync is not implemented: construct/destruct need &mut.
unsafe impl<T: Send, const N: usize> Send for Pool<T, N> {}

impl<T, const CHUNK_LEN: usize> Default for Pool<T, CHUNK_LEN> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const CHUNK_LEN: usize> Pool<T, CHUNK_LEN> {
    pub fn new() -> Self {
        assert!(CHUNK_LEN > 0);
        Self { chunks: Vec::new(), free_list: Vec::new(), live: Vec::new() }
    }
    /// Construct an element in pool memory (`construct`).
    pub fn construct(&mut self, value: T) -> &mut T {
        if self.free_list.is_empty() {
            let mut chunk: Box<[MaybeUninit<T>; CHUNK_LEN]> =
                Box::new(std::array::from_fn(|_| MaybeUninit::uninit()));
            let start = chunk.as_mut_ptr() as *mut T;
            for i in 0..CHUNK_LEN {
                // SAFETY: i is within the fresh chunk; slots are uninit.
                self.free_list.push(unsafe { start.add(i) });
            }
            self.chunks.push(chunk);
        }
        let ptr = self.free_list.pop().unwrap();
        // SAFETY: ptr is a free slot in a chunk owned by this pool,
        // valid and uninitialized; write initializes it exactly once.
        unsafe { ptr.write(value) };
        self.live.push(ptr);
        // SAFETY: just initialized; reference tied to &mut self.
        unsafe { &mut *ptr }
    }
    /// Destroy an element from this pool; its slot is reused next
    /// (`destruct`). Panics if the element is not live in this pool.
    pub fn destruct(&mut self, value: &mut T) {
        let ptr = value as *mut T;
        let pos = self
            .live
            .iter()
            .position(|&p| p == ptr)
            .expect("Pool::destruct of element not live in this pool");
        self.live.swap_remove(pos);
        // SAFETY: ptr holds a live T owned by this pool; dropped once,
        // and removed from `live` so Drop will not drop it again.
        unsafe { std::ptr::drop_in_place(ptr) };
        self.free_list.push(ptr);
    }
    /// Number of constructed elements (`size`).
    pub fn size(&self) -> usize {
        self.chunks.len() * CHUNK_LEN - self.free_list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

impl<T, const CHUNK_LEN: usize> Drop for Pool<T, CHUNK_LEN> {
    fn drop(&mut self) {
        // Upstream asserts size() == 0; destruct leftovers instead.
        for ptr in self.live.drain(..) {
            // SAFETY: each live pointer holds an initialized T in a chunk
            // that is still allocated at this point.
            unsafe { std::ptr::drop_in_place(ptr) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct Counted(i32);
    impl Drop for Counted {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }
    #[test]
    fn construct_destruct_reuse() {
        DROPS.store(0, Ordering::SeqCst);
        let mut pool: Pool<Counted, 4> = Pool::new();
        assert!(pool.is_empty());
        let a = pool.construct(Counted(1)) as *mut Counted;
        pool.construct(Counted(2));
        pool.construct(Counted(3));
        pool.construct(Counted(4));
        pool.construct(Counted(5)); // second chunk
        assert_eq!(pool.size(), 5);
        assert_eq!(pool.chunk_count(), 2);
        // SAFETY: a is live in the pool.
        pool.destruct(unsafe { &mut *a });
        assert_eq!(pool.size(), 4);
        assert_eq!(DROPS.load(Ordering::SeqCst), 1);
        // Freed slot is reused (LIFO).
        let b = pool.construct(Counted(6)) as *mut Counted;
        assert_eq!(a, b);
        drop(pool); // destructs the remaining 5
        assert_eq!(DROPS.load(Ordering::SeqCst), 6);
    }
    #[test]
    fn non_movable_values_keep_address() {
        let mut pool: Pool<Box<i32>, 2> = Pool::new();
        let first = pool.construct(Box::new(10)) as *mut Box<i32>;
        for i in 0..10 {
            pool.construct(Box::new(i));
        }
        // SAFETY: first element never moved despite chunk growth.
        assert_eq!(unsafe { **first }, 10);
    }
}
