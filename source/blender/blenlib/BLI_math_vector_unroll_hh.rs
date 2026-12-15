//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_vector_unroll.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector_unroll.hh";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";

// Element-wise vector operations (upstream unroll macros); const-generic
// arrays let the compiler unroll sizes 2/3/4 the same way.
pub fn vec_op_vec_vec<T: Copy, const N: usize>(a: [T; N], b: [T; N],
    op: impl Fn(T, T) -> T) -> [T; N] { std::array::from_fn(|i| op(a[i], b[i])) }
pub fn vec_func_vec_vec<T: Copy, const N: usize>(a: [T; N], b: [T; N],
    op: impl Fn(T, T) -> T) -> [T; N] { vec_op_vec_vec(a, b, op) }
pub fn vec_op_vec<T: Copy, const N: usize>(a: [T; N], op: impl Fn(T) -> T) -> [T; N] {
  std::array::from_fn(|i| op(a[i])) }
pub fn vec_op_scalar_vec<T: Copy, const N: usize>(a: T, b: [T; N],
    op: impl Fn(T, T) -> T) -> [T; N] { std::array::from_fn(|i| op(a, b[i])) }
pub fn vec_op_vec_scalar<T: Copy, const N: usize>(a: [T; N], b: T,
    op: impl Fn(T, T) -> T) -> [T; N] { std::array::from_fn(|i| op(a[i], b)) }
pub fn vec_op_assign_vec<T: Copy, const N: usize>(a: &mut [T; N], b: [T; N],
    op: impl Fn(T, T) -> T) { for i in 0..N { a[i] = op(a[i], b[i]); } }
pub fn vec_op_assign_scalar<T: Copy, const N: usize>(a: &mut [T; N], b: T,
    op: impl Fn(T, T) -> T) { for i in 0..N { a[i] = op(a[i], b); } }
pub fn vec_init_index<T: Copy, const N: usize>(src: &[T]) -> [T; N] {
  std::array::from_fn(|i| src[i]) }
pub fn vec_init_vector<T: Copy, U: Copy, const N: usize>(src: [U; N],
    convert: impl Fn(U) -> T) -> [T; N] { std::array::from_fn(|i| convert(src[i])) }
#[macro_export]
macro_rules! bli_unroll_math_vec_op_vec_vec {
  ($a:expr, $b:expr, $op:tt) => { std::array::from_fn(|i| $a[i] $op $b[i]) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn unroll() { assert_eq!(vec_op_vec_vec([1,2,3],[4,5,6],|a,b| a+b), [5,7,9]);
   assert_eq!(vec_op_scalar_vec(10, [1,2], |a,b| a-b), [9,8]); } }
