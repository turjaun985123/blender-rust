//! Rust port of upstream Blender file `source/blender/blenlib/BLI_virtual_vector_array.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_virtual_vector_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 83;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Read-only virtual array of vectors of differing sizes.

pub trait VVectorArray<T> {
    fn size(&self) -> i64;
    fn is_empty(&self) -> bool { self.size() == 0 }
    fn get_vector_size(&self, index: i64) -> i64 {
        assert!(index >= 0 && index < self.size());
        self.get_vector_size_impl(index)
    }
    fn get_vector_element(&self, index: i64, index_in_vector: i64) -> T {
        assert!(index >= 0 && index < self.size());
        assert!(index_in_vector >= 0 && index_in_vector < self.get_vector_size(index));
        self.get_vector_element_impl(index, index_in_vector)
    }
    /// True when the same vector is used at every index.
    fn is_single_vector(&self) -> bool {
        if self.size() == 1 { return true; }
        self.is_single_vector_impl()
    }
    fn get_vector_size_impl(&self, index: i64) -> i64;
    fn get_vector_element_impl(&self, index: i64, index_in_vector: i64) -> T;
    fn is_single_vector_impl(&self) -> bool { false }
}
/// Backed by owned vectors.
#[derive(Clone, Debug)]
pub struct OwnedVVectorArray<T> { vectors: Vec<Vec<T>> }
impl<T: Clone> OwnedVVectorArray<T> {
    pub fn new(vectors: Vec<Vec<T>>) -> Self { Self { vectors } }
}
impl<T: Clone> VVectorArray<T> for OwnedVVectorArray<T> {
    fn size(&self) -> i64 { self.vectors.len() as i64 }
    fn get_vector_size_impl(&self, i: i64) -> i64 { self.vectors[i as usize].len() as i64 }
    fn get_vector_element_impl(&self, i: i64, j: i64) -> T {
        self.vectors[i as usize][j as usize].clone()
    }
}
/// The same vector at every index.
#[derive(Clone, Debug)]
pub struct SingleVVectorArray<T> { size: i64, vector: Vec<T> }
impl<T: Clone> SingleVVectorArray<T> {
    pub fn new(size: i64, vector: Vec<T>) -> Self { assert!(size >= 0); Self { size, vector } }
}
impl<T: Clone> VVectorArray<T> for SingleVVectorArray<T> {
    fn size(&self) -> i64 { self.size }
    fn get_vector_size_impl(&self, _i: i64) -> i64 { self.vector.len() as i64 }
    fn get_vector_element_impl(&self, _i: i64, j: i64) -> T { self.vector[j as usize].clone() }
    fn is_single_vector_impl(&self) -> bool { true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn access() {
        let a = OwnedVVectorArray::new(vec![vec![1, 2], vec![3]]);
        assert_eq!(a.get_vector_element(0, 1), 2);
        assert!(!a.is_single_vector());
        assert!(SingleVVectorArray::new(5, vec![7]).is_single_vector());
    }
}
