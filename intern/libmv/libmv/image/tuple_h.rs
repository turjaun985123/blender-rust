//! Rust port of upstream Blender file `intern/libmv/libmv/image/tuple.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/tuple.h";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";
/// Fixed-size tuple of N elements, the Rust analogue of libmv `Tuple<T, N>`
/// (used for image pixel values). Upstream leaves the default constructor
/// uninitialised; here `Default` requires `T: Default` and zero-fills, which
/// is the only safe reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tuple<T, const N: usize> {
    data: [T; N],
}
impl<T: Copy, const N: usize> Tuple<T, N> {
    pub const SIZE: usize = N;
    /// Tuple filled with `initial_value` (upstream `Tuple(T)`).
    pub fn filled(initial_value: T) -> Self { Self { data: [initial_value; N] } }
    /// Tuple from a slice of at least N values, converting each (upstream
    /// templated pointer constructor / Reset(D*)).
    pub fn from_slice<D: Copy>(values: &[D]) -> Self
    where T: From<D> {
        let mut data = [values[0].into(); N];
        for i in 0..N { data[i] = values[i].into(); }
        Self { data }
    }
    /// Converting copy from another tuple type (upstream `Tuple(const Tuple<D,N>&)`).
    pub fn from_tuple<D: Copy>(b: &Tuple<D, N>) -> Self
    where T: From<D> {
        Self::from_slice(b.data())
    }
    pub fn reset_value(&mut self, value: T) { self.data = [value; N]; }
    pub fn reset_slice<D: Copy>(&mut self, values: &[D])
    where T: From<D> {
        for i in 0..N { self.data[i] = values[i].into(); }
    }
    pub fn reset_tuple<D: Copy>(&mut self, b: &Tuple<D, N>)
    where T: From<D> {
        self.reset_slice(b.data());
    }
    pub fn data(&self) -> &[T; N] { &self.data }
    pub fn data_mut(&mut self) -> &mut [T; N] { &mut self.data }
    /// Element access, upstream `operator()(i)`.
    pub fn get(&self, i: usize) -> T { self.data[i] }
    pub fn set(&mut self, i: usize, v: T) { self.data[i] = v; }
}
impl<T: Default + Copy, const N: usize> Default for Tuple<T, N> {
    fn default() -> Self { Self::filled(T::default()) }
}
impl<T: Copy, const N: usize> std::ops::Index<usize> for Tuple<T, N> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
impl<T: Copy, const N: usize> std::ops::IndexMut<usize> for Tuple<T, N> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.data[i] }
}
impl<T: Copy, const N: usize> From<[T; N]> for Tuple<T, N> {
    fn from(data: [T; N]) -> Self { Self { data } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filled_and_access() {
        let mut t = Tuple::<f32, 3>::filled(1.5);
        assert_eq!(Tuple::<f32, 3>::SIZE, 3);
        assert_eq!(t.get(2), 1.5);
        t.set(1, 2.5);
        assert_eq!(t[1], 2.5);
        t[0] = 0.5;
        assert_eq!(t.data(), &[0.5, 2.5, 1.5]);
    }
    #[test] fn converting_construction() {
        let ints = Tuple::<i32, 2>::from([3, 4]);
        let floats = Tuple::<f64, 2>::from_tuple(&ints);
        assert_eq!(floats, Tuple::from([3.0, 4.0]));
        assert_ne!(floats, Tuple::from([3.0, 5.0]));
    }
    #[test] fn reset() {
        let mut t = Tuple::<u8, 4>::default();
        t.reset_value(7);
        assert_eq!(t.data(), &[7, 7, 7, 7]);
        t.reset_slice(&[1u16, 2, 3, 4]);
        assert_eq!(t.data(), &[1, 2, 3, 4]);
    }
}
