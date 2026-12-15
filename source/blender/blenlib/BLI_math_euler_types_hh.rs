//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_euler_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_euler_types.hh";
pub const ORIGINAL_LINES: u32 = 437;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EulerOrder { Xyz = 1, Xzy = 2, Yxz = 3, Yzx = 4, Zxy = 5, Zyx = 6 }
impl EulerOrder {
  pub fn from_int(v: i32) -> Option<Self> { match v {
    1 => Some(Self::Xyz), 2 => Some(Self::Xzy), 3 => Some(Self::Yxz),
    4 => Some(Self::Yzx), 5 => Some(Self::Zxy), 6 => Some(Self::Zyx), _ => None } }
  pub fn parity(self) -> bool { matches!(self, Self::Xzy | Self::Yxz | Self::Zyx) }
  pub fn i_index(self) -> usize { match self {
    Self::Xyz | Self::Xzy => 0, Self::Yxz | Self::Yzx => 1, Self::Zxy | Self::Zyx => 2 } }
  pub fn j_index(self) -> usize { match self {
    Self::Yxz | Self::Zxy => 0, Self::Xyz | Self::Zyx => 1, Self::Xzy | Self::Yzx => 2 } }
  pub fn k_index(self) -> usize { match self {
    Self::Yzx | Self::Zyx => 0, Self::Xzy | Self::Zxy => 1, Self::Xyz | Self::Yxz => 2 } }
}
impl fmt::Display for EulerOrder { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { Self::Xyz=>"XYZ", Self::Xzy=>"XZY", Self::Yxz=>"YXZ",
    Self::Yzx=>"YZX", Self::Zxy=>"ZXY", Self::Zyx=>"ZYX" }) } }
pub fn wrap_angle(a: f32) -> f32 {
  let pi = std::f32::consts::PI;
  let mut r = (a + pi) % (2.0 * pi); if r < 0.0 { r += 2.0 * pi; } r - pi }
pub fn wrap_angle_around(a: f32, reference: f32) -> f32 {
  reference + wrap_angle(a - reference) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EulerXyzBase<T> { pub xyz: [T; 3] }
pub type EulerXyz = EulerXyzBase<f32>;
impl EulerXyzBase<f32> {
  pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { xyz: [x, y, z] } }
  pub const fn identity() -> Self { Self::new(0.0, 0.0, 0.0) }
  pub fn from_vec(v: [f32; 3]) -> Self { Self { xyz: v } }
  pub fn from_axis(axis: usize, angle: f32) -> Self {
    let mut e = Self::identity(); e.xyz[axis] = angle; e }
  pub fn x(&self) -> f32 { self.xyz[0] } pub fn y(&self) -> f32 { self.xyz[1] }
  pub fn z(&self) -> f32 { self.xyz[2] }
  pub fn wrapped(self) -> Self { Self { xyz: self.xyz.map(wrap_angle) } }
  pub fn wrapped_around(self, reference: Self) -> Self {
    Self { xyz: [0,1,2].map(|i| wrap_angle_around(self.xyz[i], reference.xyz[i])) } }
}
impl std::ops::Neg for EulerXyzBase<f32> { type Output = Self;
  fn neg(self) -> Self { Self { xyz: self.xyz.map(|v| -v) } } }
impl fmt::Display for EulerXyzBase<f32> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "EulerXYZ({}, {}, {})", self.x(), self.y(), self.z()) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Euler3Base<T> { pub xyz: [T; 3], pub order: EulerOrder }
pub type Euler3 = Euler3Base<f32>;
impl Euler3Base<f32> {
  pub fn new(x: f32, y: f32, z: f32, order: EulerOrder) -> Self { Self { xyz: [x,y,z], order } }
  pub fn from_vec(v: [f32; 3], order: EulerOrder) -> Self { Self { xyz: v, order } }
  pub fn from_axis(axis: usize, angle: f32, order: EulerOrder) -> Self {
    let mut e = Self::new(0.0, 0.0, 0.0, order); e.xyz[axis] = angle; e }
  pub fn identity(order: EulerOrder) -> Self { Self::new(0.0, 0.0, 0.0, order) }
  pub fn x(&self) -> f32 { self.xyz[0] } pub fn y(&self) -> f32 { self.xyz[1] }
  pub fn z(&self) -> f32 { self.xyz[2] }
  pub fn i(&self) -> f32 { self.xyz[self.order.i_index()] }
  pub fn j(&self) -> f32 { self.xyz[self.order.j_index()] }
  pub fn k(&self) -> f32 { self.xyz[self.order.k_index()] }
  pub fn ijk(&self) -> [f32; 3] { [self.i(), self.j(), self.k()] }
  pub fn set_ijk(&mut self, angles: [f32; 3]) {
    self.xyz[self.order.i_index()] = angles[0];
    self.xyz[self.order.j_index()] = angles[1];
    self.xyz[self.order.k_index()] = angles[2]; }
  pub fn parity(&self) -> bool { self.order.parity() }
  pub fn i_index(&self) -> usize { self.order.i_index() }
  pub fn j_index(&self) -> usize { self.order.j_index() }
  pub fn k_index(&self) -> usize { self.order.k_index() }
  pub fn wrapped_around(self, reference: Self) -> Self {
    let w = EulerXyz::from_vec(self.xyz).wrapped_around(EulerXyz::from_vec(reference.xyz));
    Self { xyz: w.xyz, order: self.order } }
}
impl std::ops::Neg for Euler3Base<f32> { type Output = Self;
  fn neg(self) -> Self { Self { xyz: self.xyz.map(|v| -v), order: self.order } } }
impl fmt::Display for Euler3Base<f32> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "Euler3_{}({}, {}, {})", self.order, self.x(), self.y(), self.z()) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn euler() { let e = Euler3::new(0.1,0.2,0.3,EulerOrder::Zyx);
   assert_eq!(e.ijk(),[0.3,0.2,0.1]); assert!(e.parity());
   assert_eq!(EulerXyz::new(0.,0.,0.).wrapped(), EulerXyz::identity()); } }
