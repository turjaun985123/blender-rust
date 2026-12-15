//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_rotation.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_rotation.hh";
pub const ORIGINAL_LINES: u32 = 506;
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

pub fn rotate_quat(a: Quat, b: Quat) -> Quat { quat_mul(a, b) }
pub fn rotate_axis_angle(a: ([f32;3], f32), b: Quat) -> ([f32;3], f32) {
  quat_to_axis_angle(quat_mul(axis_angle_to_quat(a.0, a.1), b)) }
pub fn rotate_euler_xyz(a: [f32;3], b: Quat) -> [f32;3] {
  quat_to_euler_xyz(quat_mul(euler_xyz_to_quat(a), b)) }
pub fn rotate_euler3(a: [f32;3], order: i32, b: Quat) -> [f32;3] {
  quat_to_euler3(quat_mul(euler3_to_quat(a, order), b), order) }
pub fn rotation_between_quats(a: Quat, b: Quat) -> Quat {
  quat_mul(quat_conjugate(quat_normalized(a)), b) }
fn normal_tri(v1: [f32;3], v2: [f32;3], v3: [f32;3]) -> [f32;3] {
  let a = [v2[0]-v1[0], v2[1]-v1[1], v2[2]-v1[2]];
  let b = [v3[0]-v1[0], v3[1]-v1[1], v3[2]-v1[2]];
  let c = [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
  let l = (c[0]*c[0]+c[1]*c[1]+c[2]*c[2]).sqrt();
  if l == 0.0 { [0.,0.,0.] } else { c.map(|v| v/l) } }
fn transform_point_quat(q: Quat, v: [f32;3]) -> [f32;3] {
  let r = quat_mul(quat_mul(q, [0., v[0], v[1], v[2]]), quat_conjugate(q));
  [r[1], r[2], r[3]] }
pub fn from_triangle_normal(v1: [f32;3], v2: [f32;3], _v3: [f32;3], normal: [f32;3]) -> Quat {
  let z = normal;
  let mut nor = [z[1], -z[0], 0.0];
  let l = (nor[0]*nor[0]+nor[1]*nor[1]).sqrt();
  if l == 0.0 { nor = [1.,0.,0.]; } else { nor = nor.map(|v| v/l); }
  let angle = -0.5 * z[2].clamp(-1.0, 1.0).acos();
  let si = angle.sin();
  let q1 = [angle.cos(), nor[0]*si, nor[1]*si, 0.0];
  let line = transform_point_quat(quat_conjugate(q1),
    [v2[0]-v1[0], v2[1]-v1[1], v2[2]-v1[2]]);
  let ll = (line[0]*line[0]+line[1]*line[1]).sqrt();
  let line = if ll == 0.0 { [1.,0.] } else { [line[0]/ll, line[1]/ll] };
  let angle2 = 0.5 * line[1].atan2(line[0]);
  let q2 = [angle2.cos(), 0.0, 0.0, angle2.sin()];
  quat_mul(q1, q2) }
pub fn from_triangle(v1: [f32;3], v2: [f32;3], v3: [f32;3]) -> Quat {
  from_triangle_normal(v1, v2, v3, normal_tri(v1, v2, v3)) }
/// track_flag: signed axis 0..5 (X+,Y+,Z+,X-,Y-,Z-); up_flag: axis 0..2.
pub fn from_vector(vector: [f32;3], track_flag: i32, up_flag: usize) -> Quat {
  let vec_len = (vector[0]*vector[0]+vector[1]*vector[1]+vector[2]*vector[2]).sqrt();
  if vec_len == 0.0 { return [1.,0.,0.,0.]; }
  let axis = (track_flag % 3) as usize;
  let vec = if track_flag > 2 { vector } else { vector.map(|v| -v) };
  const EPS: f32 = 1e-4;
  let (mut rotation_axis, fallback) = match axis {
    0 => ([0.0, -vec[2], vec[1]], [0.,1.,0.]),
    1 => ([vec[2], 0.0, -vec[0]], [0.,0.,1.]),
    _ => ([-vec[1], vec[0], 0.0], [1.,0.,0.]) };
  let axis_len = (rotation_axis[0]*rotation_axis[0] + rotation_axis[1]*rotation_axis[1]
    + rotation_axis[2]*rotation_axis[2]).sqrt();
  if axis_len < EPS { rotation_axis = fallback; }
  else { rotation_axis = rotation_axis.map(|v| v/axis_len); }
  let rotation_angle = (vec[axis]/vec_len).clamp(-1.0, 1.0).acos();
  let q1 = axis_angle_to_quat(rotation_axis, rotation_angle);
  if axis == up_flag { return q1; }
  let rotated_up = transform_point_quat(q1, [0.,0.,1.]);
  // cross of signed axes: y_axis_signed = cross(axis, up)
  let cross_sign = |a: usize, b: usize| -> (usize, bool) {
    let va = [0,1,2].map(|i| if i == a { 1.0f32 } else { 0.0 });
    let vb = [0,1,2].map(|i| if i == b { 1.0f32 } else { 0.0 });
    let c = [va[1]*vb[2]-va[2]*vb[1], va[2]*vb[0]-va[0]*vb[2], va[0]*vb[1]-va[1]*vb[0]];
    for i in 0..3 { if c[i] != 0.0 { return (i, c[i] < 0.0); } } (0, false) };
  let (y_axis, y_neg) = cross_sign(axis, up_flag);
  let mut projected = [rotated_up[up_flag], rotated_up[y_axis]];
  let pl = (projected[0]*projected[0]+projected[1]*projected[1]).sqrt();
  if pl != 0.0 { projected = projected.map(|v| v/pl); }
  if y_neg { projected[1] = -projected[1]; }
  if axis == 2 { projected = projected.map(|v| -v); }
  // AngleCartesian (cos, sin) = projected; half-angle via formulas.
  let half_cos = ((1.0 + projected[0]) * 0.5).max(0.0).sqrt();
  let half_sin = projected[1].signum() * ((1.0 - projected[0]) * 0.5).max(0.0).sqrt();
  let f = half_sin / vec_len;
  let q2 = [half_cos, vec[0]*f, vec[1]*f, vec[2]*f];
  quat_mul(q2, q1) }
pub fn from_tracking(forward_axis: i32, up_axis: usize) -> Quat {
  // Basis rotation Z+/Y+ -> forward/up, via matrix columns.
  let basis = |forward: i32, up: i32| -> [[f32;3];3] {
    let vec_of = |a: i32| { let mut v = [0.0f32;3];
      v[(a%3) as usize] = if a > 2 { -1.0 } else { 1.0 }; v };
    let f = vec_of(forward); let u = vec_of(up);
    let side = [f[1]*u[2]-f[2]*u[1], f[2]*u[0]-f[0]*u[2], f[0]*u[1]-f[1]*u[0]];
    [side, f, u] };
  let a = basis(2, 1); let b = basis(forward_axis, up_axis as i32);
  // rotation = b * a^T (columns are axes)
  let mut m = [[0.0f32;3];3];
  for col in 0..3 { for row in 0..3 {
    m[col][row] = (0..3).map(|k| b[k][row] * a[k][col]).sum(); } }
  quat_normalized(mat3_to_quat(m)) }
pub fn to_gimbal_axis(euler: [f32;3], order: i32) -> [[f32;3];3] {
  let (i, j, k, _) = order_indices(order);
  let mut result = [[0.0f32;3];3];
  result[i] = quat_to_mat3(euler3_to_quat(euler, order))[i];
  let mut tmp = euler; tmp[i] = 0.0;
  result[j] = quat_to_mat3(euler3_to_quat(tmp, order))[j];
  result[k] = [0.,0.,0.]; result[k][k] = 1.0;
  result }
pub fn angle_of(q: Quat) -> f32 { 2.0 * q[0].clamp(-1.0, 1.0).acos() }
pub fn angle_of_signed(q: Quat) -> f32 {
  2.0 * if q[0] >= 0.0 { q[0].clamp(-1.0,1.0).acos() } else { -(-q[0]).clamp(-1.0,1.0).acos() } }
pub fn angle_between_quats(a: Quat, b: Quat) -> f32 { angle_of(rotation_between_quats(a, b)) }
pub fn angle_between_vecs(a: [f32;3], b: [f32;3]) -> f32 {
  (a[0]*b[0]+a[1]*b[1]+a[2]*b[2]).clamp(-1.0, 1.0).acos() }
pub fn angle_between_signed_axes(a: i32, b: i32) -> f32 {
  if a == b { 0.0 } else if a % 3 == b % 3 { std::f32::consts::PI }
  else { std::f32::consts::FRAC_PI_2 } }
pub fn angle_between_signed_quats(a: Quat, b: Quat) -> f32 {
  angle_of_signed(rotation_between_quats(a, b)) }
pub fn rotate_around_point_2d(p: [f32;2], pivot: [f32;2], angle: f32) -> [f32;2] {
  let (c, s) = (angle.cos(), angle.sin());
  let d = [p[0]-pivot[0], p[1]-pivot[1]];
  [c*d[0]-s*d[1]+pivot[0], s*d[0]+c*d[1]+pivot[1]] }
pub fn to_quaternion_cartesian_basis(axes: [i32;3]) -> Quat {
  let vec_of = |a: i32| { let mut v = [0.0f32;3];
    v[(a%3) as usize] = if a > 2 { -1.0 } else { 1.0 }; v };
  quat_normalized(mat3_to_quat([vec_of(axes[0]), vec_of(axes[1]), vec_of(axes[2])])) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn rot() { assert_eq!(rotate_quat([1.,0.,0.,0.],[1.,0.,0.,0.]),[1.,0.,0.,0.]);
   assert!((angle_between_vecs([1.,0.,0.],[0.,1.,0.])-std::f32::consts::FRAC_PI_2).abs()<1e-6);
   assert_eq!(from_vector([0.,0.,0.],2,1),[1.,0.,0.,0.]);
   assert_eq!(rotate_around_point_2d([1.,0.],[0.,0.],0.0),[1.,0.]); } }
