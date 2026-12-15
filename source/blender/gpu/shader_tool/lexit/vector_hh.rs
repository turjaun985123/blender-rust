//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/vector.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! The 64-byte aligned allocation is mirrored with an aligned wrapper over
//! `Vec`; no unsafe code.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/vector.hh";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written";

#[repr(align(64))]
#[derive(Clone, Debug, Default)]
struct Aligned64<T>(T);

/// Owning aligned array pointer (64-byte alignment in the original),
/// move-only like the original.
#[derive(Debug)]
pub struct AlignedArrayPtr<T> { data: Option<Vec<Aligned64<T>>> }
impl<T: Clone + Default> AlignedArrayPtr<T> {
    pub fn new() -> Self { Self { data: None } }
    pub fn with_size(size: usize) -> Self {
        Self { data: Some(vec![Aligned64(T::default()); size]) }
    }
    pub fn len(&self) -> usize { self.data.as_ref().map_or(0, |d| d.len()) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter().flat_map(|d| d.iter().map(|a| &a.0))
    }
}
impl<T: Clone + Default> Default for AlignedArrayPtr<T> {
    fn default() -> Self { Self::new() }
}
impl<T: Clone + Default> std::ops::Index<usize> for AlignedArrayPtr<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data.as_ref().expect("null aligned ptr")[i].0 }
}
impl<T: Clone + Default> std::ops::IndexMut<usize> for AlignedArrayPtr<T> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.data.as_mut().expect("null aligned ptr")[i].0
    }
}

/// Minimal vector with the original's explicit reserve/resize semantics:
/// `reserve` keeps existing elements; `resize` sets the logical size.
/// New elements are default-initialized here instead of uninitialized.
#[derive(Clone, Debug, Default)]
pub struct Vector<T> { data: Vec<T>, size: usize }
impl<T: Clone + Default> Vector<T> {
    pub fn new() -> Self { Self { data: Vec::new(), size: 0 } }
    pub fn reserve(&mut self, new_size: usize) {
        if self.data.len() >= new_size && !self.data.is_empty() { return; }
        self.data.resize(new_size, T::default());
    }
    pub fn resize(&mut self, new_size: usize) {
        self.reserve(new_size);
        self.size = new_size;
    }
    pub fn data(&self) -> &[T] { &self.data[..self.size] }
    pub fn data_mut(&mut self) -> &mut [T] { let n = self.size; &mut self.data[..n] }
    pub fn size(&self) -> usize { self.size }
    pub fn alloc_size(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn increase_size_by_unchecked(&mut self, elem_count: usize) {
        assert!(self.size + elem_count <= self.data.len());
        self.size += elem_count;
    }
    pub fn push(&mut self, value: T) {
        if self.size == self.data.len() {
            self.reserve(if self.data.is_empty() { 1 } else { self.data.len() * 2 });
        }
        self.data[self.size] = value;
        self.size += 1;
    }
    pub fn clear(&mut self) { self.size = 0; }
}
impl<T: Clone + Default> std::ops::Index<usize> for Vector<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
impl<T: Clone + Default> std::ops::IndexMut<usize> for Vector<T> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.data[i] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semantics() {
        let mut v: Vector<i32> = Vector::new();
        v.reserve(4);
        assert_eq!((v.alloc_size(), v.size()), (4, 0));
        v.resize(2);
        v[0] = 7;
        v.increase_size_by_unchecked(1);
        assert_eq!(v.data(), &[7, 0, 0]);
        v.reserve(2);
        assert_eq!(v.alloc_size(), 4);
        let mut a = AlignedArrayPtr::<u8>::with_size(3);
        a[1] = 9;
        assert_eq!((a[1], a.len()), (9, 3));
    }
}
