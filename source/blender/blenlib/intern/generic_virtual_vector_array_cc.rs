//! Rust port of upstream Blender file `source/blender/blenlib/intern/generic_virtual_vector_array.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/generic_virtual_vector_array.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Adapters exposing vector arrays as virtual arrays and vice versa.
//! Omission: upstream is type-erased (`GVArray`/`GSpan`); typed equivalents.

/// Read-only virtual vector array (see virtual-vector-array module).
pub trait VVectorArray<T> {
    fn size(&self) -> i64;
    fn get_vector_size(&self, index: i64) -> i64;
    fn get_vector_element(&self, index: i64, index_in_vector: i64) -> T;
    fn is_single_vector(&self) -> bool { self.size() == 1 }
}
/// One vector of a vector array, viewed as a flat virtual array.
pub struct VArrayForVVectorArrayIndex<'a, T, A: VVectorArray<T>> {
    pub vector_array: &'a A,
    pub index: i64,
    marker: std::marker::PhantomData<T>,
}
impl<'a, T, A: VVectorArray<T>> VArrayForVVectorArrayIndex<'a, T, A> {
    pub fn new(vector_array: &'a A, index: i64) -> Self {
        Self { vector_array, index, marker: std::marker::PhantomData }
    }
    pub fn size(&self) -> i64 { self.vector_array.get_vector_size(self.index) }
    pub fn get(&self, index_in_vector: i64) -> T {
        self.vector_array.get_vector_element(self.index, index_in_vector)
    }
    /// Upstream default-constructs then overwrites; same result here.
    pub fn get_to_uninitialized(&self, index_in_vector: i64) -> T
    where T: Default {
        let _default = T::default();
        self.get(index_in_vector)
    }
}
/// A single flat array repeated at every index.
pub struct VVectorArrayForSingleVArray<T> { pub size: i64, pub varray: Vec<T> }
impl<T: Clone> VVectorArray<T> for VVectorArrayForSingleVArray<T> {
    fn size(&self) -> i64 { self.size }
    fn get_vector_size(&self, _index: i64) -> i64 { self.varray.len() as i64 }
    fn get_vector_element(&self, _index: i64, j: i64) -> T { self.varray[j as usize].clone() }
    fn is_single_vector(&self) -> bool { true }
}
/// A single span repeated at every index.
pub struct VVectorArrayForSingleSpan<'a, T> { pub size: i64, pub span: &'a [T] }
impl<T: Clone> VVectorArray<T> for VVectorArrayForSingleSpan<'_, T> {
    fn size(&self) -> i64 { self.size }
    fn get_vector_size(&self, _index: i64) -> i64 { self.span.len() as i64 }
    fn get_vector_element(&self, _index: i64, j: i64) -> T { self.span[j as usize].clone() }
    fn is_single_vector(&self) -> bool { true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn adapters() {
        let single = VVectorArrayForSingleVArray { size: 3, varray: vec![10, 20] };
        assert!(single.is_single_vector());
        let view = VArrayForVVectorArrayIndex::new(&single, 2);
        assert_eq!(view.size(), 2);
        assert_eq!(view.get(1), 20);
        let span = VVectorArrayForSingleSpan { size: 2, span: &[5, 6] };
        assert_eq!(span.get_vector_element(0, 0), 5);
    }
}
