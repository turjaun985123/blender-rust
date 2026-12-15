//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_vector_swizzle.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector_swizzle.hh";
pub const ORIGINAL_LINES: u32 = 377;
pub const STATUS: &str = "written";

// Swizzle accessors (only the combinations active upstream are provided).
pub trait Swizzle2<T: Copy> { fn xy(&self) -> [T; 2]; }
pub trait Swizzle3<T: Copy>: Swizzle2<T> { fn xyz(&self) -> [T; 3]; fn yz(&self) -> [T; 2]; }
pub trait Swizzle4<T: Copy>: Swizzle3<T> {
  fn zw(&self) -> [T; 2]; fn yzw(&self) -> [T; 3]; fn xyzw(&self) -> [T; 4]; }
impl<T: Copy> Swizzle2<T> for [T; 2] { fn xy(&self) -> [T; 2] { *self } }
impl<T: Copy> Swizzle2<T> for [T; 3] { fn xy(&self) -> [T; 2] { [self[0], self[1]] } }
impl<T: Copy> Swizzle2<T> for [T; 4] { fn xy(&self) -> [T; 2] { [self[0], self[1]] } }
impl<T: Copy> Swizzle3<T> for [T; 3] {
  fn xyz(&self) -> [T; 3] { *self } fn yz(&self) -> [T; 2] { [self[1], self[2]] } }
impl<T: Copy> Swizzle3<T> for [T; 4] {
  fn xyz(&self) -> [T; 3] { [self[0], self[1], self[2]] }
  fn yz(&self) -> [T; 2] { [self[1], self[2]] } }
impl<T: Copy> Swizzle4<T> for [T; 4] {
  fn zw(&self) -> [T; 2] { [self[2], self[3]] }
  fn yzw(&self) -> [T; 3] { [self[1], self[2], self[3]] }
  fn xyzw(&self) -> [T; 4] { *self } }
/// Read-only swizzle view over stored components (upstream VecSwizzleReadOnly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VecSwizzleReadOnly<T: Copy, const SIZE: usize, const X: usize,
    const Y: usize, const Z: usize, const W: usize> { pub values: [T; 4] }
impl<T: Copy, const SIZE: usize, const X: usize, const Y: usize,
     const Z: usize, const W: usize> VecSwizzleReadOnly<T, SIZE, X, Y, Z, W> {
  pub fn get(&self) -> [T; SIZE] {
    let idx = [X, Y, Z, W]; let mut out = [self.values[0]; SIZE];
    for i in 0..SIZE { out[i] = self.values[idx[i]]; } out } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VecSwizzleReadWrite<T: Copy, const SIZE: usize> { pub values: [T; SIZE] }
impl<T: Copy, const SIZE: usize> VecSwizzleReadWrite<T, SIZE> {
  pub fn get(&self) -> &[T; SIZE] { &self.values }
  pub fn get_mut(&mut self) -> &mut [T; SIZE] { &mut self.values } }
// Named swizzles active upstream:
pub fn xx<T: Copy>(v: [T;4]) -> [T;2] { [v[0], v[0]] }
pub fn xxx<T: Copy>(v: [T;4]) -> [T;3] { [v[0]; 3] }
pub fn xxxx<T: Copy>(v: [T;4]) -> [T;4] { [v[0]; 4] }
pub fn yy<T: Copy>(v: [T;4]) -> [T;2] { [v[1]; 2] }
pub fn yyy<T: Copy>(v: [T;4]) -> [T;3] { [v[1]; 3] }
pub fn yyyy<T: Copy>(v: [T;4]) -> [T;4] { [v[1]; 4] }
pub fn zz<T: Copy>(v: [T;4]) -> [T;2] { [v[2]; 2] }
pub fn zzz<T: Copy>(v: [T;4]) -> [T;3] { [v[2]; 3] }
pub fn zzzz<T: Copy>(v: [T;4]) -> [T;4] { [v[2]; 4] }
pub fn ww<T: Copy>(v: [T;4]) -> [T;2] { [v[3]; 2] }
pub fn www<T: Copy>(v: [T;4]) -> [T;3] { [v[3]; 3] }
pub fn wwww<T: Copy>(v: [T;4]) -> [T;4] { [v[3]; 4] }
pub fn yx<T: Copy>(v: [T;4]) -> [T;2] { [v[1], v[0]] }
pub fn xyxy<T: Copy>(v: [T;4]) -> [T;4] { [v[0], v[1], v[0], v[1]] }
pub fn zy<T: Copy>(v: [T;4]) -> [T;2] { [v[2], v[1]] }
pub fn xzy<T: Copy>(v: [T;4]) -> [T;3] { [v[0], v[2], v[1]] }
pub fn yzx<T: Copy>(v: [T;4]) -> [T;3] { [v[1], v[2], v[0]] }
pub fn zyx<T: Copy>(v: [T;4]) -> [T;3] { [v[2], v[1], v[0]] }
pub fn xyzz<T: Copy>(v: [T;4]) -> [T;4] { [v[0], v[1], v[2], v[2]] }
pub fn wxyz<T: Copy>(v: [T;4]) -> [T;4] { [v[3], v[0], v[1], v[2]] }
pub fn wzyx<T: Copy>(v: [T;4]) -> [T;4] { [v[3], v[2], v[1], v[0]] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn swz() { let v = [1,2,3,4]; assert_eq!(v.yz(), [2,3]);
   assert_eq!(wzyx(v), [4,3,2,1]); assert_eq!(xyxy(v), [1,2,1,2]); } }
