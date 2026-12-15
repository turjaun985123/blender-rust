//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_quaternion_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_quaternion_types.hh";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuaternionBase<T> { pub w: T, pub x: T, pub y: T, pub z: T }
pub type Quaternion = QuaternionBase<f32>;
impl QuaternionBase<f32> {
  pub const fn new(w: f32, x: f32, y: f32, z: f32) -> Self { Self { w, x, y, z } }
  pub const fn identity() -> Self { Self::new(1.0, 0.0, 0.0, 0.0) }
  pub const fn zero() -> Self { Self::new(0.0, 0.0, 0.0, 0.0) }
  pub fn from_vec4(v: [f32; 4]) -> Self { Self::new(v[0], v[1], v[2], v[3]) }
  pub fn from_real_imaginary(real: f32, imag: [f32; 3]) -> Self { Self::new(real, imag[0], imag[1], imag[2]) }
  pub fn to_vec4(self) -> [f32; 4] { [self.w, self.x, self.y, self.z] }
  pub fn imaginary_part(&self) -> [f32; 3] { [self.x, self.y, self.z] }
  pub fn length(self) -> f32 { (self.w*self.w+self.x*self.x+self.y*self.y+self.z*self.z).sqrt() }
  pub fn normalized(self) -> Self { let l = self.length();
    if l == 0.0 { Self::identity() } else { self * (1.0 / l) } }
  pub fn conjugate(self) -> Self { Self::new(self.w, -self.x, -self.y, -self.z) }
  /// Exponential map: axis * angle.
  pub fn expmap(self) -> [f32; 3] {
    let q = self.normalized();
    let s = (q.x*q.x + q.y*q.y + q.z*q.z).sqrt();
    if s < 1e-8 { return [2.0*q.x, 2.0*q.y, 2.0*q.z]; }
    let angle = 2.0 * s.atan2(q.w); let f = angle / s;
    [q.x*f, q.y*f, q.z*f] }
  pub fn from_expmap(expmap: [f32; 3]) -> Self {
    let angle = (expmap[0]*expmap[0]+expmap[1]*expmap[1]+expmap[2]*expmap[2]).sqrt();
    if angle < 1e-8 { return Self::new(1.0, expmap[0]*0.5, expmap[1]*0.5, expmap[2]*0.5).normalized(); }
    let s = (angle * 0.5).sin() / angle;
    Self::new((angle*0.5).cos(), expmap[0]*s, expmap[1]*s, expmap[2]*s) }
  fn axis_component(self, axis: usize) -> f32 { [self.x, self.y, self.z][axis] }
  pub fn twist(self, axis: usize) -> Self {
    let mut t = Self::new(self.w, 0.0, 0.0, 0.0);
    match axis { 0 => t.x = self.x, 1 => t.y = self.y, _ => t.z = self.z }
    if t.length() < 1e-8 { Self::identity() } else { t.normalized() } }
  pub fn swing(self, axis: usize) -> Self { self * self.twist(axis).conjugate() }
  pub fn twist_angle(self, axis: usize) -> f32 {
    2.0 * self.axis_component(axis).atan2(self.w) }
  pub fn wrapped_around(self, reference: Self) -> Self {
    let dot = self.w*reference.w + self.x*reference.x + self.y*reference.y + self.z*reference.z;
    if dot < 0.0 { -self } else { self } }
  pub fn hash(&self) -> u64 { let mut h = 0u64;
    for v in self.to_vec4() { h ^= v.to_bits() as u64; h = h.wrapping_mul(0x100000001b3); } h }
}
impl std::ops::Mul for QuaternionBase<f32> { type Output = Self;
  fn mul(self, b: Self) -> Self { Self::new(
    self.w*b.w - self.x*b.x - self.y*b.y - self.z*b.z,
    self.w*b.x + self.x*b.w + self.y*b.z - self.z*b.y,
    self.w*b.y + self.y*b.w + self.z*b.x - self.x*b.z,
    self.w*b.z + self.z*b.w + self.x*b.y - self.y*b.x) } }
impl std::ops::Mul<f32> for QuaternionBase<f32> { type Output = Self;
  fn mul(self, b: f32) -> Self { Self::new(self.w*b, self.x*b, self.y*b, self.z*b) } }
impl std::ops::MulAssign for QuaternionBase<f32> {
  fn mul_assign(&mut self, b: Self) { *self = *self * b; } }
impl std::ops::Neg for QuaternionBase<f32> { type Output = Self;
  fn neg(self) -> Self { Self::new(-self.w, -self.x, -self.y, -self.z) } }
impl fmt::Display for QuaternionBase<f32> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "Quaternion({}, {}, {}, {})", self.w, self.x, self.y, self.z) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualQuaternionBase<T> { pub quat: QuaternionBase<T>, pub trans: QuaternionBase<T>,
  pub scale: [[T; 4]; 4], pub scale_weight: T, pub quat_weight: T }
pub type DualQuaternion = DualQuaternionBase<f32>;
impl DualQuaternionBase<f32> {
  pub fn new(non_dual: Quaternion, dual: Quaternion) -> Self {
    Self { quat: non_dual, trans: dual,
      scale: [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]],
      scale_weight: 0.0, quat_weight: 1.0 } }
  pub fn with_scale(non_dual: Quaternion, dual: Quaternion, scale: [[f32;4];4]) -> Self {
    let mut dq = Self::new(non_dual, dual); dq.scale = scale; dq.scale_weight = 1.0; dq }
  pub fn identity() -> Self { Self::new(Quaternion::identity(), Quaternion::zero()) }
}
impl std::ops::MulAssign<f32> for DualQuaternionBase<f32> {
  fn mul_assign(&mut self, t: f32) { self.quat = self.quat * t; self.trans = self.trans * t;
    self.quat_weight *= t; self.scale_weight *= t; } }
impl std::ops::AddAssign for DualQuaternionBase<f32> {
  fn add_assign(&mut self, b: Self) {
    self.quat = Quaternion::new(self.quat.w+b.quat.w, self.quat.x+b.quat.x,
                                 self.quat.y+b.quat.y, self.quat.z+b.quat.z);
    self.trans = Quaternion::new(self.trans.w+b.trans.w, self.trans.x+b.trans.x,
                                  self.trans.y+b.trans.y, self.trans.z+b.trans.z);
    self.quat_weight += b.quat_weight;
    if b.scale_weight != 0.0 { for i in 0..4 { for j in 0..4 {
      self.scale[i][j] = self.scale[i][j]*self.scale_weight + b.scale[i][j]*b.scale_weight; } }
      self.scale_weight += b.scale_weight;
      if self.scale_weight != 0.0 { for i in 0..4 { for j in 0..4 {
        self.scale[i][j] /= self.scale_weight; } } } } } }
impl std::ops::Mul<f32> for DualQuaternionBase<f32> { type Output = Self;
  fn mul(mut self, t: f32) -> Self { self *= t; self } }
impl std::ops::Add for DualQuaternionBase<f32> { type Output = Self;
  fn add(mut self, b: Self) -> Self { self += b; self } }
impl fmt::Display for DualQuaternionBase<f32> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "DualQuaternion(\n  .quat  = {}\n  .trans = {}\n", self.quat, self.trans)?;
  if self.scale_weight != 0.0 {
    write!(f, "  .scale = {:?}\n  .scale_weight = {}\n", self.scale, self.scale_weight)?; }
  write!(f, "  .quat_weight = {}\n)\n", self.quat_weight) } }
pub fn is_normalized_dq(dq: &DualQuaternion) -> bool { dq.quat_weight == 1.0 }
pub const ASSERT_UNIT_EPSILON_QUAT: f32 = 0.0002 * 10.0;
pub const SOA_COMPONENT_NUM: usize = 4;
pub fn fetch_soa_component<const I: usize>(q: &Quaternion) -> f32 { q.to_vec4()[I] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn quat() { let q = Quaternion::identity();
   assert_eq!(q * q, q); assert_eq!(Quaternion::from_expmap([0.,0.,0.]), q);
   assert!(is_normalized_dq(&DualQuaternion::identity())); } }
