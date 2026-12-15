//! Rust port of upstream Blender file `intern/libmv/libmv/image/tuple_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/tuple_test.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";
// Port of the upstream Tuple tests. Self-contained copy of the Tuple type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuple<T, const N: usize> { data: [T; N] }
impl<T: Copy, const N: usize> Tuple<T, N> {
    pub const SIZE: usize = N;
    pub fn filled(v: T) -> Self { Self { data: [v; N] } }
    pub fn from_slice<D: Copy>(values: &[D]) -> Self where T: From<D> {
        let mut data = [values[0].into(); N];
        for i in 0..N { data[i] = values[i].into(); }
        Self { data }
    }
    pub fn from_tuple<D: Copy>(b: &Tuple<D, N>) -> Self where T: From<D> {
        Self::from_slice(b.data())
    }
    pub fn reset_value(&mut self, v: T) { self.data = [v; N]; }
    pub fn data(&self) -> &[T; N] { &self.data }
    pub fn get(&self, i: usize) -> T { self.data[i] }
    pub fn set(&mut self, i: usize, v: T) { self.data[i] = v; }
}
impl<T: Copy, const N: usize> From<[T; N]> for Tuple<T, N> {
    fn from(data: [T; N]) -> Self { Self { data } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn construct_from_value() {
        let t = Tuple::<f32, 3>::filled(2.0);
        assert_eq!(t.get(0), 2.0);
        assert_eq!(t.get(1), 2.0);
        assert_eq!(t.get(2), 2.0);
    }
    #[test] fn construct_from_array() {
        let t = Tuple::<f32, 3>::from_slice(&[1.0f32, 2.0, 3.0]);
        assert_eq!(t.data(), &[1.0, 2.0, 3.0]);
    }
    #[test] fn construct_from_other_type() {
        let a = Tuple::<i32, 3>::from([1, 2, 3]);
        let b = Tuple::<f64, 3>::from_tuple(&a);
        assert_eq!(b.data(), &[1.0, 2.0, 3.0]);
    }
    #[test] fn assign_and_compare() {
        let mut a = Tuple::<f32, 2>::filled(0.0);
        let b = Tuple::<f32, 2>::from([4.0, 5.0]);
        assert_ne!(a, b);
        a.set(0, 4.0); a.set(1, 5.0);
        assert_eq!(a, b);
        a.reset_value(9.0);
        assert_eq!(a.data(), &[9.0, 9.0]);
    }
    #[test] fn size_constant() {
        assert_eq!(Tuple::<u8, 4>::SIZE, 4);
    }
}
