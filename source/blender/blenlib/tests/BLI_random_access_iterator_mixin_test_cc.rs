//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_random_access_iterator_mixin_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (DoublingIterator over a raw pointer,
//! with the mixin's arithmetic/comparison operations) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_random_access_iterator_mixin_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Iterator that doubles the pointed-to value on dereference. The mixin
/// operations used upstream (`+ size`, `!=`, prefix `++`, `*`) are provided
/// directly here.
#[derive(Clone, Copy)]
pub struct DoublingIterator {
    data: *const i32,
}
impl DoublingIterator {
    pub fn new(data: *const i32) -> Self {
        Self { data }
    }
    /// Upstream `operator*`.
    pub fn value(&self) -> i32 {
        // SAFETY: iterator points into a live array in the test.
        unsafe { *self.data * 2 }
    }
}
impl PartialEq for DoublingIterator {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl Eq for DoublingIterator {}
impl std::ops::Add<usize> for DoublingIterator {
    type Output = Self;
    fn add(self, rhs: usize) -> Self {
        Self { data: unsafe { self.data.add(rhs) } }
    }
}
impl std::ops::AddAssign<usize> for DoublingIterator {
    fn add_assign(&mut self, rhs: usize) {
        self.data = unsafe { self.data.add(rhs) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubling_iterator() {
        let my_array: [i32; 4] = [3, 6, 1, 2];

        let begin = DoublingIterator::new(my_array.as_ptr());
        let end = begin + my_array.len();

        let mut values: Vec<i32> = Vec::new();
        let mut it = begin;
        while it != end {
            values.push(it.value());
            it += 1;
        }

        assert_eq!(values.len(), 4);
        assert_eq!(values[0], 6);
        assert_eq!(values[1], 12);
        assert_eq!(values[2], 2);
        assert_eq!(values[3], 4);
    }
}
