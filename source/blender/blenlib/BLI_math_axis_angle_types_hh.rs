//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_axis_angle_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_axis_angle_types.hh";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisAngleBase { pub axis: [f32; 3], pub angle: f32 }
pub type AxisAngle = AxisAngleBase;
pub type AxisAngleCartesian = AxisAngleBase; // angle stored as radians here
impl Default for AxisAngleBase { fn default() -> Self { Self::identity() } }
impl AxisAngleBase {
  pub const fn identity() -> Self { Self { axis: [0.0, 1.0, 0.0], angle: 0.0 } }
  pub fn new(axis: [f32; 3], angle: f32) -> Self {
    debug_assert!(((axis[0]*axis[0]+axis[1]*axis[1]+axis[2]*axis[2]).sqrt() - 1.0).abs() < 1e-4);
    Self { axis, angle } }
  pub fn from_signed_axis(axis: i32, angle: f32) -> Self {
    let mut v = [0.0f32; 3];
    v[(axis % 3) as usize] = if axis > 2 { -1.0 } else { 1.0 };
    Self { axis: v, angle } }
  pub fn from_to(from: [f32; 3], to: [f32; 3]) -> Self {
    let dot = from[0]*to[0] + from[1]*to[1] + from[2]*to[2];
    let cross = [from[1]*to[2]-from[2]*to[1], from[2]*to[0]-from[0]*to[2],
                 from[0]*to[1]-from[1]*to[0]];
    let sin = (cross[0]*cross[0]+cross[1]*cross[1]+cross[2]*cross[2]).sqrt();
    if sin <= f32::EPSILON {
      if dot > 0.0 { return Self::identity(); }
      // Opposite vectors: any orthogonal axis, angle pi.
      let ortho = if from[0].abs() < 0.9 { [0.0, -from[2], from[1]] }
                  else { [-from[2], 0.0, from[0]] };
      let l = (ortho[0]*ortho[0]+ortho[1]*ortho[1]+ortho[2]*ortho[2]).sqrt();
      return Self { axis: ortho.map(|v| v/l), angle: std::f32::consts::PI };
    }
    Self { axis: cross.map(|v| v/sin), angle: sin.atan2(dot) } }
  pub fn axis(&self) -> [f32; 3] { self.axis }
  pub fn angle(&self) -> f32 { self.angle }
}
impl fmt::Display for AxisAngleBase { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  write!(f, "AxisAngle(axis=({}, {}, {}), angle={})",
         self.axis[0], self.axis[1], self.axis[2], self.angle) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn aa() { let a = AxisAngle::from_to([1.,0.,0.],[0.,1.,0.]);
   assert!((a.angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
   assert_eq!(AxisAngle::identity().angle, 0.0); } }
