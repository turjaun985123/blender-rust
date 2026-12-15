//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_memory_counter_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (MemoryCounter with shared-identity
//! deduplication) below the header consts. Implicit-sharing info pointers
//! are represented by small integer identities; allocations stay alive.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_memory_counter_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

#[derive(Default)]
pub struct MemoryCount {
    pub total_bytes: i64,
}

pub struct MemoryCounter<'a> {
    count: &'a mut MemoryCount,
    seen_shared: std::collections::HashSet<u64>,
}

impl<'a> MemoryCounter<'a> {
    pub fn new(count: &'a mut MemoryCount) -> Self {
        Self { count, seen_shared: std::collections::HashSet::new() }
    }
    pub fn add(&mut self, bytes: i64) {
        self.count.total_bytes += bytes;
    }
    /// Counts `bytes` only the first time this sharing identity is seen;
    /// `None` (no sharing info) always counts.
    pub fn add_shared(&mut self, sharing: Option<u64>, bytes: i64) {
        self.add_shared_with(sharing, |shared_memory| shared_memory.add(bytes));
    }
    pub fn add_shared_with<F: FnOnce(&mut MemoryCounter)>(
        &mut self,
        sharing: Option<u64>,
        f: F,
    ) {
        match sharing {
            Some(id) => {
                if self.seen_shared.insert(id) {
                    f(self);
                }
            }
            None => f(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        let mut memory_count = MemoryCount::default();
        let mut memory = MemoryCounter::new(&mut memory_count);
        assert_eq!(memory.count.total_bytes, 0);
        memory.add(10);
        assert_eq!(memory.count.total_bytes, 10);
        memory.add(10);
        assert_eq!(memory.count.total_bytes, 20);

        const ALLOC_SIZE: usize = 100;
        let data1 = vec![0u8; ALLOC_SIZE];
        let data2 = vec![0u8; ALLOC_SIZE];
        let sharing_info1: u64 = 1;
        let sharing_info2: u64 = 2;
        let _ = (&data1, &data2);

        memory.add_shared(Some(sharing_info1), ALLOC_SIZE as i64);
        assert_eq!(memory.count.total_bytes, 120);

        memory.add_shared_with(Some(sharing_info1), |_shared_memory| {
            panic!("FAIL: already-counted shared memory must not be counted again");
        });
        assert_eq!(memory.count.total_bytes, 120);

        memory.add_shared_with(Some(sharing_info2), |shared_memory| {
            shared_memory.add(ALLOC_SIZE as i64);
        });
        assert_eq!(memory.count.total_bytes, 220);

        memory.add_shared(None, 1000);
        assert_eq!(memory.count.total_bytes, 1220);

        memory.add_shared(None, 1000);
        assert_eq!(memory.count.total_bytes, 2220);
    }
}
