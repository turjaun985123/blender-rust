// Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_pool_test.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
// Self-contained minimal local subject (Pool with chunked stable slots and
// slot reuse, so a reused slot has the same address as upstream) below the
// header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_pool_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

const CHUNK_SIZE: usize = 32;

pub struct Pool<T> {
    // Boxed chunks keep slot addresses stable as the pool grows.
    chunks: Vec<Box<[Option<T>; CHUNK_SIZE]>>,
    free: Vec<usize>,
    next_index: usize,
    size: usize,
}

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self { chunks: Vec::new(), free: Vec::new(), next_index: 0, size: 0 }
    }
}

impl<T> Pool<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn size(&self) -> usize {
        self.size
    }
    fn slot_mut(&mut self, index: usize) -> &mut Option<T> {
        &mut self.chunks[index / CHUNK_SIZE][index % CHUNK_SIZE]
    }
    /// Constructs a value in the pool and returns a pointer to it, reusing a
    /// freed slot (and thus its address) when one is available.
    pub fn construct(&mut self, value: T) -> *mut T {
        let index = if let Some(index) = self.free.pop() {
            index
        } else {
            let index = self.next_index;
            self.next_index += 1;
            if index / CHUNK_SIZE >= self.chunks.len() {
                self.chunks.push(Box::new(std::array::from_fn(|_| None)));
            }
            index
        };
        let slot = self.slot_mut(index);
        *slot = Some(value);
        // Take the raw pointer first: it ends the mutable borrow of
        // `self` through `slot`, so `self.size` can be updated after.
        let ptr = slot.as_mut().expect("just filled") as *mut T;
        self.size += 1;
        ptr
    }
    /// Destructs the value at `ptr`, making its slot available for reuse.
    pub fn destruct(&mut self, ptr: *mut T) {
        for chunk_index in 0..self.chunks.len() {
            for offset in 0..CHUNK_SIZE {
                let slot = &mut self.chunks[chunk_index][offset];
                if let Some(value) = slot {
                    if std::ptr::eq(value, ptr) {
                        *slot = None;
                        self.free.push(chunk_index * CHUNK_SIZE + offset);
                        self.size -= 1;
                        return;
                    }
                }
            }
        }
        panic!("Pool::destruct of pointer not owned by this pool");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_constructor() {
        let pool = Pool::<i32>::new();
        assert_eq!(pool.size(), 0);
    }

    #[test]
    fn allocation() {
        let mut ptrs: Vec<*mut i32> = Vec::new();
        let mut pool = Pool::<i32>::new();
        for i in 0..100 {
            ptrs.push(pool.construct(i));
        }
        assert_eq!(pool.size(), 100);
        for ptr in ptrs {
            pool.destruct(ptr);
        }
        assert_eq!(pool.size(), 0);
    }

    #[test]
    fn reuse() {
        let mut ptrs: Vec<*mut i32> = Vec::new();
        let mut pool = Pool::<i32>::new();
        for i in 0..32 {
            ptrs.push(pool.construct(i));
        }
        let freed_ptr = ptrs[6];
        pool.destruct(freed_ptr);
        ptrs[6] = pool.construct(0);
        assert_eq!(ptrs[6], freed_ptr);
        for ptr in ptrs {
            pool.destruct(ptr);
        }
    }
}
