//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_basis_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_basis_types.hh";
pub const ORIGINAL_LINES: u32 = 481;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i8)]
pub enum Axis { X = 0, Y = 1, Z = 2 }
impl Axis {
  pub fn from_char(c: char) -> Self { Self::from_int(c as i32 - 'X' as i32) }
  pub fn from_int(v: i32) -> Self { match v { 0 => Axis::X, 1 => Axis::Y, 2 => Axis::Z,
    _ => panic!("axis out of range") } }
  pub fn as_int(self) -> i32 { self as i32 }
}
impl fmt::Display for Axis { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { Axis::X => "X", Axis::Y => "Y", Axis::Z => "Z" }) } }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i8)]
pub enum AxisSigned { XPos = 0, YPos = 1, ZPos = 2, XNeg = 3, YNeg = 4, ZNeg = 5 }
impl AxisSigned {
  pub fn from_int(v: i32) -> Self { match v {
    0 => Self::XPos, 1 => Self::YPos, 2 => Self::ZPos,
    3 => Self::XNeg, 4 => Self::YNeg, 5 => Self::ZNeg, _ => panic!("axis out of range") } }
  pub fn axis(self) -> Axis { Axis::from_int(self.as_int() % 3) }
  pub fn as_int(self) -> i32 { self as i32 }
  pub fn neg(self) -> Self { Self::from_int((self.as_int() + 3) % 6) }
  pub fn next_after(self) -> Self { Self::from_int((self.as_int() + 1) % 6) }
  pub fn is_negative(self) -> bool { self.as_int() > 2 }
  pub fn sign(self) -> i32 { if self.is_negative() { -1 } else { 1 } }
}
impl From<Axis> for AxisSigned { fn from(a: Axis) -> Self { Self::from_int(a.as_int()) } }
impl std::ops::Neg for AxisSigned { type Output = Self; fn neg(self) -> Self { self.neg() } }
impl fmt::Display for AxisSigned { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "{}{}", if self.is_negative() { "-" } else { "+" }, self.axis()) } }
pub fn abs_axis_signed(axis: AxisSigned) -> AxisSigned { axis.axis().into() }
pub fn sign_axis_signed(axis: AxisSigned) -> i32 { axis.sign() }
pub fn cross_axis_signed(a: AxisSigned, b: AxisSigned) -> AxisSigned {
  assert!(abs_axis_signed(a) != abs_axis_signed(b), "Axes must not be colinear.");
  // Vector cross product of the two unit axis vectors.
  let va = to_vector3(a); let vb = to_vector3(b);
  let c = [va[1]*vb[2]-va[2]*vb[1], va[2]*vb[0]-va[0]*vb[2], va[0]*vb[1]-va[1]*vb[0]];
  for i in 0..3 { if c[i] != 0.0 {
    return AxisSigned::from_int(i as i32 + if c[i] < 0.0 { 3 } else { 0 }); } }
  a.next_after() }
pub fn to_vector<const N: usize>(axis: Axis) -> [f32; N] {
  assert!((axis.as_int() as usize) < N); let mut v = [0.0f32; N]; v[axis.as_int() as usize] = 1.0; v }
pub fn to_vector_signed<const N: usize>(axis: AxisSigned) -> [f32; N] {
  let mut v = [0.0f32; N];
  v[axis.axis().as_int() as usize] = if axis.is_negative() { -1.0 } else { 1.0 }; v }
pub fn to_vector3(axis: AxisSigned) -> [f32; 3] { to_vector_signed(axis) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CartesianBasis { pub axes: [AxisSigned; 3] }
impl Default for CartesianBasis { fn default() -> Self {
  Self { axes: [AxisSigned::XPos, AxisSigned::YPos, AxisSigned::ZPos] } } }
impl CartesianBasis {
  pub fn new(x: AxisSigned, y: AxisSigned, z: AxisSigned) -> Self {
    assert!(abs_axis_signed(x) != abs_axis_signed(y));
    assert!(abs_axis_signed(y) != abs_axis_signed(z));
    assert!(abs_axis_signed(z) != abs_axis_signed(x));
    Self { axes: [x, y, z] } }
  pub fn x(&self) -> AxisSigned { self.axes[0] }
  pub fn y(&self) -> AxisSigned { self.axes[1] }
  pub fn z(&self) -> AxisSigned { self.axes[2] }
}
impl fmt::Display for CartesianBasis { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "CartesianBasis({}, {}, {})", self.x(), self.y(), self.z()) } }
pub fn from_orthonormal_axes(forward: AxisSigned, up: AxisSigned) -> CartesianBasis {
  assert!(abs_axis_signed(forward) != abs_axis_signed(up));
  CartesianBasis::new(cross_axis_signed(forward, up), forward, up) }
pub fn rotation_between_bases(a: &CartesianBasis, b: &CartesianBasis) -> CartesianBasis {
  let mut basis = CartesianBasis::default();
  for (ba, aa) in [(b.x(), a.x()), (b.y(), a.y()), (b.z(), a.z())] {
    basis.axes[abs_axis_signed(ba).as_int() as usize] =
      if ba.sign() != aa.sign() { -abs_axis_signed(aa) } else { abs_axis_signed(aa) }; }
  basis }
pub fn rotation_between_forwards(a_forward: AxisSigned, b_forward: AxisSigned) -> CartesianBasis {
  let a_up = abs_axis_signed(a_forward.next_after());
  let mut b_up = abs_axis_signed(b_forward.next_after());
  if a_forward.sign() != b_forward.sign() { b_up = -b_up; }
  rotation_between_bases(&from_orthonormal_axes(a_forward, a_up),
                         &from_orthonormal_axes(b_forward, b_up)) }
pub fn transform_point_basis(basis: &CartesianBasis, v: [f32; 3]) -> [f32; 3] {
  let mut result = [0.0f32; 3];
  for i in 0..3 { let ax = basis.axes[i];
    result[ax.axis().as_int() as usize] = if ax.is_negative() { -v[i] } else { v[i] }; }
  result }
pub fn invert_basis(basis: &CartesianBasis) -> CartesianBasis {
  let search = |axis: Axis| -> AxisSigned {
    for (i, signed) in [(0, AxisSigned::XPos), (1, AxisSigned::YPos), (2, AxisSigned::ZPos)] {
      if basis.axes[i].axis() == axis {
        return if basis.axes[i].is_negative() { -signed } else { signed }; } }
    AxisSigned::ZPos };
  CartesianBasis { axes: [search(Axis::X), search(Axis::Y), search(Axis::Z)] } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn basis() { assert_eq!(cross_axis_signed(AxisSigned::XPos, AxisSigned::YPos), AxisSigned::ZPos);
   assert_eq!(Axis::from_char('Y'), Axis::Y);
   assert_eq!(transform_point_basis(&CartesianBasis::default(), [1.,2.,3.]), [1.,2.,3.]); } }
