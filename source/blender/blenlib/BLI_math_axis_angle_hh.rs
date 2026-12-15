//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_axis_angle.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_axis_angle.hh";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

pub type Quat = [f32; 4]; // w, x, y, z
pub fn quat_mul(a: Quat, b: Quat) -> Quat { [
  a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
  a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
  a[0]*b[2]+a[2]*b[0]+a[3]*b[1]-a[1]*b[3],
  a[0]*b[3]+a[3]*b[0]+a[1]*b[2]-a[2]*b[1]] }
pub fn quat_conjugate(q: Quat) -> Quat { [q[0], -q[1], -q[2], -q[3]] }
pub fn quat_normalized(q: Quat) -> Quat {
  let l = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
  if l == 0.0 { [1.,0.,0.,0.] } else { q.map(|v| v/l) } }
pub fn axis_angle_to_quat(axis: [f32;3], angle: f32) -> Quat {
  let hs = (angle*0.5).sin();
  [(angle*0.5).cos(), axis[0]*hs, axis[1]*hs, axis[2]*hs] }
pub fn quat_to_axis_angle(q: Quat) -> ([f32;3], f32) {
  let q = quat_normalized(q);
  let s = (q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
  if s < 1e-8 { return ([0.,1.,0.], 0.0); }
  ([q[1]/s, q[2]/s, q[3]/s], 2.0 * s.atan2(q[0])) }
pub fn euler_xyz_to_quat(e: [f32;3]) -> Quat {
  let (ci,cj,ck) = ((e[0]/2.0).cos(), (e[1]/2.0).cos(), (e[2]/2.0).cos());
  let (si,sj,sk) = ((e[0]/2.0).sin(), (e[1]/2.0).sin(), (e[2]/2.0).sin());
  let (cc,cs,sc,ss) = (ci*ck, ci*sk, si*ck, si*sk);
  [cj*cc+sj*ss, cj*sc-sj*cs, cj*ss+sj*cc, cj*cs-sj*sc] }
pub fn order_indices(order: i32) -> (usize, usize, usize, bool) {
  // (i, j, k, parity) for XYZ=1..ZYX=6
  match order { 1 => (0,1,2,false), 2 => (0,2,1,true), 3 => (1,0,2,true),
    4 => (1,2,0,false), 5 => (2,0,1,false), _ => (2,1,0,true) } }
pub fn euler3_to_quat(e: [f32;3], order: i32) -> Quat {
  let (i,j,k,parity) = order_indices(order);
  let mut ijk = [e[i], e[j], e[k]]; if parity { ijk[1] = -ijk[1]; }
  let q = euler_xyz_to_quat(ijk);
  let mut xyz = [0.0f32;3];
  xyz[i] = q[1]; xyz[j] = if parity { -q[2] } else { q[2] }; xyz[k] = q[3];
  [q[0], xyz[0], xyz[1], xyz[2]] }
pub fn quat_to_mat3(q: Quat) -> [[f32;3];3] { let [w,x,y,z] = quat_normalized(q);
  [[1.-2.*(y*y+z*z), 2.*(x*y+w*z), 2.*(x*z-w*y)],
   [2.*(x*y-w*z), 1.-2.*(x*x+z*z), 2.*(y*z+w*x)],
   [2.*(x*z+w*y), 2.*(y*z-w*x), 1.-2.*(x*x+y*y)]] }
pub fn mat3_to_quat(m: [[f32;3];3]) -> Quat {
  let tr = m[0][0] + m[1][1] + m[2][2];
  if tr > 0.0 { let s = (tr+1.0).sqrt()*2.0;
    [s/4.0, (m[1][2]-m[2][1])/s, (m[2][0]-m[0][2])/s, (m[0][1]-m[1][0])/s] }
  else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
    let s = (1.0+m[0][0]-m[1][1]-m[2][2]).sqrt()*2.0;
    [(m[1][2]-m[2][1])/s, s/4.0, (m[1][0]+m[0][1])/s, (m[2][0]+m[0][2])/s] }
  else if m[1][1] > m[2][2] {
    let s = (1.0+m[1][1]-m[0][0]-m[2][2]).sqrt()*2.0;
    [(m[2][0]-m[0][2])/s, (m[1][0]+m[0][1])/s, s/4.0, (m[2][1]+m[1][2])/s] }
  else { let s = (1.0+m[2][2]-m[0][0]-m[1][1]).sqrt()*2.0;
    [(m[0][1]-m[1][0])/s, (m[2][0]+m[0][2])/s, (m[2][1]+m[1][2])/s, s/4.0] } }
pub fn quat_to_euler_xyz(q: Quat) -> [f32;3] {
  // Via matrix: XYZ order, R = Rz? Blender euler XYZ applies X then Y then Z
  // intrinsically; extract from column-major mat3.
  let m = quat_to_mat3(q);
  let y = (-m[0][2]).clamp(-1.0, 1.0).asin();
  if y.cos().abs() > 1e-6 { [m[1][2].atan2(m[2][2]), y, m[0][1].atan2(m[0][0])] }
  else { [m[2][1].atan2(m[1][1]), y, 0.0] } }
pub fn quat_to_euler3(q: Quat, order: i32) -> [f32;3] {
  // Generic extraction through axis-angle composition is ill-posed; use
  // matrix extraction per order via converting to XYZ-equivalent frame:
  // permute axes so order becomes XYZ, extract, permute back with parity.
  let (i,j,k,parity) = order_indices(order);
  let m = quat_to_mat3(q);
  let mut p = [[0.0f32;3];3];
  let idx = [i,j,k];
  for c in 0..3 { for r in 0..3 { p[c][r] = m[idx[c]][idx[r]]; } }
  if parity { // reflect middle axis
    for c in 0..3 { for r in 0..3 { if (c==1) != (r==1) { p[c][r] = -p[c][r]; } } } }
  let e = quat_to_euler_xyz(mat3_to_quat(p));
  let mut out = [0.0f32;3];
  out[i] = e[0]; out[j] = if parity { -e[1] } else { e[1] }; out[k] = e[2];
  out }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisAngle { pub axis: [f32; 3], pub angle: f32 }
impl AxisAngle {
  pub fn new(axis: [f32;3], angle: f32) -> Self { Self { axis, angle } }
  pub fn from_signed_axis(axis: i32, angle: f32) -> Self {
    let mut v = [0.0f32;3]; v[(axis%3) as usize] = if axis > 2 { -1.0 } else { 1.0 };
    Self { axis: v, angle } }
  pub fn from_to(from: [f32;3], to: [f32;3]) -> Self {
    let dot = from[0]*to[0]+from[1]*to[1]+from[2]*to[2];
    let cross = [from[1]*to[2]-from[2]*to[1], from[2]*to[0]-from[0]*to[2], from[0]*to[1]-from[1]*to[0]];
    let sin = (cross[0]*cross[0]+cross[1]*cross[1]+cross[2]*cross[2]).sqrt();
    if sin <= f32::EPSILON {
      if dot > 0.0 { return Self { axis: [0.,1.,0.], angle: 0.0 }; }
      let ortho = if from[0].abs() < 0.9 { [0.0,-from[2],from[1]] } else { [-from[2],0.0,from[0]] };
      let l = (ortho[0]*ortho[0]+ortho[1]*ortho[1]+ortho[2]*ortho[2]).sqrt();
      return Self { axis: ortho.map(|v| v/l), angle: std::f32::consts::PI }; }
    Self { axis: cross.map(|v| v/sin), angle: sin.atan2(dot) } }
}
pub fn to_quaternion(aa: &AxisAngle) -> Quat { axis_angle_to_quat(aa.axis, aa.angle) }
pub fn to_euler_xyz(aa: &AxisAngle) -> [f32;3] {
  if aa.axis == [1.,0.,0.] { return [aa.angle, 0., 0.]; }
  if aa.axis == [0.,1.,0.] { return [0., aa.angle, 0.]; }
  if aa.axis == [0.,0.,1.] { return [0., 0., aa.angle]; }
  quat_to_euler_xyz(to_quaternion(aa)) }
pub fn to_euler(aa: &AxisAngle, order: i32) -> [f32;3] { quat_to_euler3(to_quaternion(aa), order) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn conv() { let aa = AxisAngle::new([0.,0.,1.], std::f32::consts::FRAC_PI_2);
   assert_eq!(to_euler_xyz(&aa), [0.,0.,std::f32::consts::FRAC_PI_2]);
   let q = to_quaternion(&aa); assert!((q[0]-q[3]).abs() < 1e-6); } }
