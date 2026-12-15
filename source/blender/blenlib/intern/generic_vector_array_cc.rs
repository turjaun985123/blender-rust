//! Rust port of upstream Blender file `source/blender/blenlib/intern/generic_vector_array.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/generic_vector_array.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Array of variable-length vectors. Omission: upstream is type-erased
//! (`CPPType` + raw buffers); this is the typed equivalent with the same
//! append/extend/clear/reallocation behaviour.

/// `GVectorArray`: `array_size` vectors, each independently growable.
#[derive(Clone, Debug)]
pub struct GVectorArray<T> { items: Vec<Vec<T>> }
impl<T: Clone> GVectorArray<T> {
    pub fn new(array_size: i64) -> Self {
        assert!(array_size >= 0);
        Self { items: vec![Vec::new(); array_size as usize] }
    }
    pub fn size(&self) -> i64 { self.items.len() as i64 }
    pub fn append(&mut self, index: i64, value: T) {
        let item = &mut self.items[index as usize];
        if item.len() == item.capacity() {
            // Upstream reallocates to max(capacity+1, length*2).
            let want = (item.capacity() + 1).max(item.len() * 2);
            item.reserve(want - item.len());
        }
        item.push(value);
    }
    pub fn extend(&mut self, index: i64, values: &[T]) {
        for v in values { self.append(index, v.clone()); }
    }
    /// Extend each masked index from the corresponding vector of `values`.
    pub fn extend_masked(&mut self, mask: &[i64], values: &GVectorArray<T>) {
        for &i in mask {
            let src = values[i].to_vec();
            self.extend(i, &src);
        }
    }
    pub fn clear(&mut self, mask: &[i64]) {
        for &i in mask { self.items[i as usize].clear(); }
    }
    pub fn vector_size(&self, index: i64) -> i64 { self.items[index as usize].len() as i64 }
}
impl<T> std::ops::Index<i64> for GVectorArray<T> {
    type Output = [T];
    fn index(&self, i: i64) -> &[T] { &self.items[i as usize] }
}
impl<T> std::ops::IndexMut<i64> for GVectorArray<T> {
    fn index_mut(&mut self, i: i64) -> &mut [T] { &mut self.items[i as usize] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn append_extend_clear() {
        let mut a = GVectorArray::<i32>::new(2);
        a.append(0, 1); a.extend(0, &[2, 3]); a.append(1, 9);
        assert_eq!(&a[0], &[1, 2, 3]);
        a.clear(&[0]);
        assert!(a[0].is_empty() && a.vector_size(1) == 1);
    }
}
