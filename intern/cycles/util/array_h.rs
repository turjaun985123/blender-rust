//! Rust port of upstream Blender file `intern/cycles/util/array.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/array.h";
pub const ORIGINAL_LINES: u32 = 310;
pub const STATUS: &str = "written-partial: aligned raw allocation and no-constructor semantics replaced by Vec<T> storage (alignment const retained)";

//! Simplified vector: no clearing on resize upstream, aligned storage,
//! deliberately few operations. Here backed by Vec, same operation set.
pub const MIN_ALIGNMENT_CPU_DATA_TYPES: usize = 16;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CclArray<T, const ALIGNMENT: usize = MIN_ALIGNMENT_CPU_DATA_TYPES> {
    data: Vec<T>,
    capacity_: usize,
}
impl<T: Clone + Default, const A: usize> CclArray<T, A> {
    pub fn new() -> Self { Self { data: Vec::new(), capacity_: 0 } }
    pub fn with_size(n: usize) -> Self {
        Self { data: vec![T::default(); n], capacity_: n }
    }
    pub fn from_slice(s: &[T]) -> Self { Self { data: s.to_vec(), capacity_: s.len() } }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn empty(&self) -> bool { self.data.is_empty() }
    pub fn capacity(&self) -> usize { self.capacity_.max(self.data.capacity()) }
    pub fn data(&self) -> &[T] { &self.data }
    pub fn data_mut(&mut self) -> &mut [T] { &mut self.data }
    pub fn clear(&mut self) { self.data.clear(); self.data.shrink_to_fit(); self.capacity_ = 0; }
    /// Resize; new elements are default (upstream leaves them uninitialized).
    pub fn resize(&mut self, n: usize) -> &mut [T] {
        if n == 0 { self.clear(); return &mut self.data; }
        if n > self.capacity_ { self.capacity_ = n; }
        self.data.resize(n, T::default());
        &mut self.data
    }
    pub fn resize_with(&mut self, n: usize, value: T) -> &mut [T] {
        let old = self.size();
        if n > self.capacity_ { self.capacity_ = n; }
        self.data.resize(n, T::default());
        for i in old..self.data.len() { self.data[i] = value.clone(); }
        &mut self.data
    }
    pub fn reserve(&mut self, n: usize) {
        if n > self.capacity_ {
            self.data.reserve(n - self.data.len());
            self.capacity_ = n;
        }
    }
    /// Slow push: grows by 1.2x as upstream.
    pub fn push_back_slow(&mut self, t: T) {
        if self.capacity() == self.size() {
            let n = if self.size() == 0 { 1 } else { ((self.size() + 1) as f64 * 1.2) as usize };
            self.reserve(n.max(self.size() + 1));
        }
        self.data.push(t);
    }
    pub fn push_back_reserved(&mut self, t: T) {
        debug_assert!(self.size() < self.capacity());
        self.push_back_slow(t);
    }
    pub fn append(&mut self, from: &Self) {
        let old = self.size();
        self.resize(old + from.size());
        self.data[old..].clone_from_slice(&from.data);
    }
    /// Take over another array's storage, leaving it empty.
    pub fn steal_data(&mut self, from: &mut Self) {
        self.clear();
        std::mem::swap(&mut self.data, &mut from.data);
        self.capacity_ = from.capacity_;
        from.capacity_ = 0;
    }
    pub fn set_data(&mut self, v: Vec<T>) {
        self.capacity_ = v.len();
        self.data = v;
    }
    pub fn steal_pointer(&mut self) -> Vec<T> {
        self.capacity_ = 0;
        std::mem::take(&mut self.data)
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> { self.data.iter() }
}
impl<T, const A: usize> std::ops::Index<usize> for CclArray<T, A> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
impl<T, const A: usize> std::ops::IndexMut<usize> for CclArray<T, A> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.data[i] }
}
impl<'a, T, const A: usize> IntoIterator for &'a CclArray<T, A> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter { self.data.iter() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ops() {
        let mut a: CclArray<i32> = CclArray::with_size(3);
        a[0] = 1; a.resize_with(5, 9);
        assert_eq!(a.data(), [1, 0, 0, 9, 9]);
        a.push_back_slow(7);
        let b = CclArray::from_slice(&[4, 5]);
        a.append(&b);
        assert_eq!(a.data(), [1, 0, 0, 9, 9, 7, 4, 5]);
        let mut c: CclArray<i32> = CclArray::new();
        c.steal_data(&mut a);
        assert!(a.empty() && c.size() == 8);
        assert_eq!(c.steal_pointer().len(), 8);
        assert!(c.empty());
    }
}
