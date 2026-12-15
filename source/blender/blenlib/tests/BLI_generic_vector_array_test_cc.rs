//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_generic_vector_array_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (GVectorArray of i32; upstream
//! `register_cpp_types()` setup is not needed here) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_generic_vector_array_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub struct GVectorArray {
    vectors: Vec<Vec<i32>>,
}
impl GVectorArray {
    /// Upstream `GVectorArray{CPPType::get<int>(), size}`.
    pub fn new(size: usize) -> Self {
        Self { vectors: vec![Vec::new(); size] }
    }
    pub fn size(&self) -> usize {
        self.vectors.len()
    }
    pub fn is_empty(&self) -> bool {
        self.vectors.is_empty()
    }
    /// Upstream `append(index, &value)` with a type-erased pointer.
    pub fn append(&mut self, index: usize, value: &i32) {
        self.vectors[index].push(*value);
    }
    pub fn extend(&mut self, index: usize, values: &[i32]) {
        self.vectors[index].extend_from_slice(values);
    }
}
impl std::ops::Index<usize> for GVectorArray {
    type Output = Vec<i32>;
    fn index(&self, index: usize) -> &Vec<i32> {
        &self.vectors[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construct() {
        let vector_array = GVectorArray::new(4);
        assert_eq!(vector_array.size(), 4);
        assert!(!vector_array.is_empty());
    }

    #[test]
    fn append() {
        let mut vector_array = GVectorArray::new(3);
        let value1 = 2;
        vector_array.append(1, &value1);
        vector_array.append(1, &value1);
        let value2 = 3;
        vector_array.append(0, &value2);
        vector_array.append(1, &value2);

        assert_eq!(vector_array[0].len(), 1);
        assert_eq!(vector_array[1].len(), 3);
        assert_eq!(vector_array[2].len(), 0);
    }

    #[test]
    fn extend() {
        let mut vector_array = GVectorArray::new(3);
        vector_array.extend(0, &[1, 4, 6, 4]);
        vector_array.extend(1, &[]);
        vector_array.extend(0, &[10, 20, 30]);

        assert_eq!(vector_array[0].len(), 7);
        assert_eq!(vector_array[1].len(), 0);
        assert_eq!(vector_array[2].len(), 0);
    }
}
