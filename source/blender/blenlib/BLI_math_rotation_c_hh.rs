//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_rotation_c.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_rotation_c.hh";
pub const ORIGINAL_LINES: u32 = 449;
pub const STATUS: &str = "written-partial";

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

pub const EULER_ORDER_DEFAULT: i16 = 1;
pub const EULER_ORDER_XYZ: i16 = 1; pub const EULER_ORDER_XZY: i16 = 2;
pub const EULER_ORDER_YXZ: i16 = 3; pub const EULER_ORDER_YZX: i16 = 4;
pub const EULER_ORDER_ZXY: i16 = 5; pub const EULER_ORDER_ZYX: i16 = 6;
pub fn unit_axis_angle() -> ([f32;3], f32) { ([0.,1.,0.], 0.0) }
pub fn unit_qt() -> Quat { [1.,0.,0.,0.] }
pub fn copy_qt_qt(a: Quat) -> Quat { a }
pub fn mul_qt_qtqt(a: Quat, b: Quat) -> Quat { quat_mul(a, b) }
pub fn mul_qt_v3(q: Quat, r: &mut [f32;3]) {
  let v = quat_mul(quat_mul(q, [0.,r[0],r[1],r[2]]), quat_conjugate(q));
  *r = [v[1], v[2], v[3]]; }
pub fn mul_qt_fl(q: &mut Quat, f: f32) { *q = q.map(|v| v*f); }
pub fn pow_qt_fl_normalized(q: &mut Quat, fac: f32) {
  let (axis, angle) = quat_to_axis_angle(*q);
  *q = axis_angle_to_quat(axis, angle * fac); }
pub fn sub_qt_qtqt(a: Quat, b: Quat) -> Quat {
  quat_mul(quat_conjugate(quat_normalized(b)), a) }
pub fn invert_qt(q: &mut Quat) { *q = invert_qt_qt(*q); }
pub fn invert_qt_qt(q: Quat) -> Quat {
  let d = q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3];
  if d == 0.0 { [1.,0.,0.,0.] } else { quat_conjugate(q).map(|v| v/d) } }
pub fn invert_qt_normalized(q: &mut Quat) { *q = quat_conjugate(*q); }
pub fn invert_qt_qt_normalized(q: Quat) -> Quat { quat_conjugate(q) }
pub fn conjugate_qt(q: &mut Quat) { *q = quat_conjugate(*q); }
pub fn conjugate_qt_qt(q: Quat) -> Quat { quat_conjugate(q) }
pub fn dot_qtqt(a: Quat, b: Quat) -> f32 {
  a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3] }
pub fn normalize_qt(q: &mut Quat) -> f32 {
  let l = dot_qtqt(*q, *q).sqrt();
  if l != 0.0 { *q = q.map(|v| v/l); } l }
pub fn normalize_qt_qt(q: Quat) -> (Quat, f32) {
  let mut r = q; let l = normalize_qt(&mut r); (r, l) }
pub fn is_zero_qt(q: Quat) -> bool { q == [0.;4] }
pub fn interp_dot_slerp(t: f32, cosom: f32) -> [f32;2] {
  if cosom > 0.9999 { return [1.0-t, t]; }
  let omega = cosom.clamp(-1.0, 1.0).acos(); let sinom = omega.sin();
  if sinom == 0.0 { return [1.0-t, t]; }
  [((1.0-t)*omega).sin()/sinom, (t*omega).sin()/sinom] }
pub fn interp_qt_qtqt(a: Quat, b: Quat, t: f32) -> Quat {
  let mut cosom = dot_qtqt(a, b);
  let mut b = b;
  if cosom < 0.0 { cosom = -cosom; b = b.map(|v| -v); }
  let w = interp_dot_slerp(t, cosom);
  [0,1,2,3].map(|i| a[i]*w[0] + b[i]*w[1]) }
pub fn add_qt_qtqt(q: &mut Quat, a: Quat, t: f32) {
  // Weighted add for blending: q += a * t (sign-aligned).
  let sign = if dot_qtqt(*q, a) < 0.0 { -1.0 } else { 1.0 };
  for i in 0..4 { q[i] += sign * a[i] * t; } }
pub fn quat_to_mat3_c(q: Quat) -> [[f32;3];3] { quat_to_mat3(q) }
pub fn quat_to_mat4(q: Quat) -> [[f32;4];4] {
  let m = quat_to_mat3(q); let mut out = [[0.0f32;4];4];
  for c in 0..3 { for r in 0..3 { out[c][r] = m[c][r]; } }
  out[3][3] = 1.0; out }
pub fn quat_to_compatible_quat(a: Quat, old: Quat) -> Quat {
  if dot_qtqt(a, old) < 0.0 { a.map(|v| -v) } else { a } }
pub fn mat3_normalized_to_quat_fast(mat: [[f32;3];3]) -> Quat { mat3_to_quat(mat) }
pub fn mat3_normalized_to_quat(mat: [[f32;3];3]) -> Quat {
  quat_normalized(mat3_to_quat(mat)) }
pub fn mat4_normalized_to_quat(mat: [[f32;4];4]) -> Quat {
  mat3_normalized_to_quat(std::array::from_fn(|c| [mat[c][0],mat[c][1],mat[c][2]])) }
fn normalize_mat3_cols(mut m: [[f32;3];3]) -> [[f32;3];3] {
  for c in 0..3 { let l = (m[c][0]*m[c][0]+m[c][1]*m[c][1]+m[c][2]*m[c][2]).sqrt();
    if l != 0.0 { for r in 0..3 { m[c][r] /= l; } } } m }
pub fn mat3_to_quat_c(mat: [[f32;3];3]) -> Quat {
  mat3_normalized_to_quat(normalize_mat3_cols(mat)) }
pub fn mat4_to_quat(mat: [[f32;4];4]) -> Quat {
  mat3_to_quat_c(std::array::from_fn(|c| [mat[c][0],mat[c][1],mat[c][2]])) }
pub fn tri_to_quat_ex(a: [f32;3], b: [f32;3], _c: [f32;3], normal: [f32;3]) -> Quat {
  // Rotation taking +Z to normal, then aligning X with a->b projection.
  let z = normal;
  let mut nor = [z[1], -z[0], 0.0];
  let l = (nor[0]*nor[0]+nor[1]*nor[1]).sqrt();
  if l == 0.0 { nor = [1.,0.,0.]; } else { nor = nor.map(|v| v/l); }
  let angle = -0.5 * z[2].clamp(-1.0, 1.0).acos();
  let q1 = [angle.cos(), nor[0]*angle.sin(), nor[1]*angle.sin(), 0.0];
  let line = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
  let r = quat_mul(quat_mul(quat_conjugate(q1), [0.,line[0],line[1],line[2]]), q1);
  let ll = (r[1]*r[1]+r[2]*r[2]).sqrt();
  let line2 = if ll == 0.0 { [1.,0.] } else { [r[1]/ll, r[2]/ll] };
  let angle2 = 0.5 * line2[1].atan2(line2[0]);
  quat_mul(q1, [angle2.cos(), 0., 0., angle2.sin()]) }
pub fn tri_to_quat(a: [f32;3], b: [f32;3], c: [f32;3]) -> (Quat, f32) {
  let u = [b[0]-a[0],b[1]-a[1],b[2]-a[2]];
  let v = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
  let n = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
  let area2 = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
  let normal = if area2 == 0.0 { [0.,0.,1.] } else { n.map(|x| x/area2) };
  (tri_to_quat_ex(a, b, c, normal), area2 * 0.5) }
pub fn vec_to_quat(vec: [f32;3], axis: i16, upflag: i16) -> Quat {
  // axis: signed track axis 0..5, upflag: up axis 0..2 (see from_vector).
  let len = (vec[0]*vec[0]+vec[1]*vec[1]+vec[2]*vec[2]).sqrt();
  if len == 0.0 { return [1.,0.,0.,0.]; }
  let track = axis as i32;
  let v = if track > 2 { vec } else { vec.map(|x| -x) };
  let ax = (track % 3) as usize;
  let (mut rot_axis, fallback) = match ax {
    0 => ([0.0,-v[2],v[1]], [0.,1.,0.]),
    1 => ([v[2],0.0,-v[0]], [0.,0.,1.]),
    _ => ([-v[1],v[0],0.0], [1.,0.,0.]) };
  let al = (rot_axis[0]*rot_axis[0]+rot_axis[1]*rot_axis[1]+rot_axis[2]*rot_axis[2]).sqrt();
  if al < 1e-4 { rot_axis = fallback; } else { rot_axis = rot_axis.map(|x| x/al); }
  let q1 = axis_angle_to_quat(rot_axis, (v[ax]/len).clamp(-1.0,1.0).acos());
  if ax == upflag as usize { return q1; }
  // Twist around vec to bring up axis into place (approximated by
  // projecting rotated Z, as upstream from_vector).
  let r = quat_mul(quat_mul(q1, [0.,0.,0.,1.]), quat_conjugate(q1));
  let up = upflag as usize;
  let y_axis = 3 - ax - up;
  let mut proj = [r[1+up], r[1+y_axis]];
  let pl = (proj[0]*proj[0]+proj[1]*proj[1]).sqrt();
  if pl != 0.0 { proj = proj.map(|x| x/pl); }
  if ax == 2 { proj = proj.map(|x| -x); }
  let half_cos = ((1.0+proj[0])*0.5).max(0.0).sqrt();
  let half_sin = proj[1].signum() * ((1.0-proj[0])*0.5).max(0.0).sqrt();
  let f = half_sin / len;
  quat_mul([half_cos, v[0]*f, v[1]*f, v[2]*f], q1) }
pub fn rotation_between_vecs_to_quat(v1: [f32;3], v2: [f32;3]) -> Quat {
  let n = |v: [f32;3]| { let l = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    if l == 0.0 { v } else { v.map(|x| x/l) } };
  let (a, b) = (n(v1), n(v2));
  let dot = a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
  let cross = [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
  let sin = (cross[0]*cross[0]+cross[1]*cross[1]+cross[2]*cross[2]).sqrt();
  if sin <= f32::EPSILON {
    if dot > 0.0 { return [1.,0.,0.,0.]; }
    let ortho = if a[0].abs() < 0.9 { [0.0,-a[2],a[1]] } else { [-a[2],0.0,a[0]] };
    let l = (ortho[0]*ortho[0]+ortho[1]*ortho[1]+ortho[2]*ortho[2]).sqrt();
    return axis_angle_to_quat(ortho.map(|x| x/l), std::f32::consts::PI); }
  axis_angle_to_quat(cross.map(|x| x/sin), sin.atan2(dot)) }
pub fn rotation_between_vecs_to_mat3(v1: [f32;3], v2: [f32;3]) -> [[f32;3];3] {
  quat_to_mat3(rotation_between_vecs_to_quat(v1, v2)) }
pub fn rotation_between_quats_to_quat(q1: Quat, q2: Quat) -> Quat {
  quat_mul(quat_conjugate(quat_normalized(q1)), q2) }
pub fn quat_split_swing_and_twist(q_in: Quat, axis: usize) -> (Quat, Quat, f32) {
  let mut twist = [q_in[0], 0., 0., 0.];
  twist[1+axis] = q_in[1+axis];
  let l = dot_qtqt(twist, twist).sqrt();
  let twist = if l < 1e-8 { [1.,0.,0.,0.] } else { twist.map(|v| v/l) };
  let swing = quat_mul(q_in, quat_conjugate(twist));
  let angle = 2.0 * twist[1+axis].atan2(twist[0]);
  (swing, twist, angle) }
pub fn angle_normalized_qt(q: Quat) -> f32 { 2.0 * q[0].clamp(-1.0,1.0).acos() }
pub fn angle_normalized_qtqt(q1: Quat, q2: Quat) -> f32 {
  angle_normalized_qt(rotation_between_quats_to_quat(q1, q2)) }
pub fn angle_qt(q: Quat) -> f32 { angle_normalized_qt(quat_normalized(q)) }
pub fn angle_qtqt(q1: Quat, q2: Quat) -> f32 {
  angle_normalized_qtqt(quat_normalized(q1), quat_normalized(q2)) }
pub fn angle_signed_normalized_qt(q: Quat) -> f32 {
  2.0 * if q[0] >= 0.0 { q[0].clamp(-1.0,1.0).acos() }
        else { -(-q[0]).clamp(-1.0,1.0).acos() } }
pub fn angle_signed_normalized_qtqt(q1: Quat, q2: Quat) -> f32 {
  angle_signed_normalized_qt(rotation_between_quats_to_quat(q1, q2)) }
pub fn angle_signed_qt(q: Quat) -> f32 { angle_signed_normalized_qt(quat_normalized(q)) }
pub fn angle_signed_qtqt(q1: Quat, q2: Quat) -> f32 {
  angle_signed_normalized_qtqt(quat_normalized(q1), quat_normalized(q2)) }
pub fn mat3_to_quat_legacy(wmat: [[f32;3];3]) -> Quat { mat3_to_quat_c(wmat) }
pub fn sin_cos_from_fraction(numerator: i32, denominator: i32) -> (f32, f32) {
  let angle = 2.0 * std::f32::consts::PI * numerator as f32 / denominator as f32;
  (angle.sin(), angle.cos()) }
pub fn print_qt(s: &str, q: Quat) { println!("{}: {:?}", s, q); }
pub fn axis_angle_normalized_to_quat(axis: [f32;3], angle: f32) -> Quat {
  axis_angle_to_quat(axis, angle) }
pub fn axis_angle_to_quat_c(axis: [f32;3], angle: f32) -> Quat {
  let l = (axis[0]*axis[0]+axis[1]*axis[1]+axis[2]*axis[2]).sqrt();
  if l == 0.0 { [1.,0.,0.,0.] } else { axis_angle_to_quat(axis.map(|v| v/l), angle) } }
pub fn axis_angle_to_mat3(axis: [f32;3], angle: f32) -> [[f32;3];3] {
  quat_to_mat3(axis_angle_to_quat_c(axis, angle)) }
pub fn axis_angle_normalized_to_mat3_ex(axis: [f32;3], angle: f32,
    _axis_is_normalized: bool) -> [[f32;3];3] {
  quat_to_mat3(axis_angle_to_quat(axis, angle)) }
pub fn axis_angle_normalized_to_mat3(axis: [f32;3], angle: f32) -> [[f32;3];3] {
  quat_to_mat3(axis_angle_to_quat(axis, angle)) }
pub fn axis_angle_to_mat4(axis: [f32;3], angle: f32) -> [[f32;4];4] {
  quat_to_mat4(axis_angle_to_quat_c(axis, angle)) }
pub fn mat3_normalized_to_axis_angle(mat: [[f32;3];3]) -> ([f32;3], f32) {
  quat_to_axis_angle(mat3_normalized_to_quat(mat)) }
pub fn mat4_normalized_to_axis_angle(mat: [[f32;4];4]) -> ([f32;3], f32) {
  quat_to_axis_angle(mat4_normalized_to_quat(mat)) }
pub fn mat3_to_axis_angle(mat: [[f32;3];3]) -> ([f32;3], f32) {
  quat_to_axis_angle(mat3_to_quat_c(mat)) }
pub fn mat4_to_axis_angle(mat: [[f32;4];4]) -> ([f32;3], f32) {
  quat_to_axis_angle(mat4_to_quat(mat)) }
pub fn quat_to_axis_angle_c(q: Quat) -> ([f32;3], f32) { quat_to_axis_angle(q) }
pub fn angle_to_mat2(angle: f32) -> [[f32;2];2] {
  let (c, s) = (angle.cos(), angle.sin()); [[c, s], [-s, c]] }
pub fn axis_angle_to_mat3_single(axis: char, angle: f32) -> [[f32;3];3] {
  let v = match axis { 'X' => [1.,0.,0.], 'Y' => [0.,1.,0.], _ => [0.,0.,1.] };
  axis_angle_normalized_to_mat3(v, angle) }
pub fn axis_angle_to_mat4_single(axis: char, angle: f32) -> [[f32;4];4] {
  quat_to_mat4(axis_angle_to_quat_c(
    match axis { 'X' => [1.,0.,0.], 'Y' => [0.,1.,0.], _ => [0.,0.,1.] }, angle)) }
pub fn axis_angle_to_quat_single(axis: char, angle: f32) -> Quat {
  axis_angle_to_quat_c(
    match axis { 'X' => [1.,0.,0.], 'Y' => [0.,1.,0.], _ => [0.,0.,1.] }, angle) }
pub fn quat_to_expmap(q: Quat) -> [f32;3] { quat_normalized_to_expmap(quat_normalized(q)) }
pub fn quat_normalized_to_expmap(q: Quat) -> [f32;3] {
  let s = (q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
  if s < 1e-8 { return [2.0*q[1], 2.0*q[2], 2.0*q[3]]; }
  let f = 2.0 * s.atan2(q[0]) / s;
  [q[1]*f, q[2]*f, q[3]*f] }
pub fn expmap_to_quat(expmap: [f32;3]) -> Quat {
  let angle = (expmap[0]*expmap[0]+expmap[1]*expmap[1]+expmap[2]*expmap[2]).sqrt();
  if angle < 1e-8 {
    return quat_normalized([1.0, expmap[0]*0.5, expmap[1]*0.5, expmap[2]*0.5]); }
  let s = (angle*0.5).sin() / angle;
  [(angle*0.5).cos(), expmap[0]*s, expmap[1]*s, expmap[2]*s] }
pub fn eul_to_quat(eul: [f32;3]) -> Quat { euler_xyz_to_quat(eul) }
pub fn eul_to_mat3(eul: [f32;3]) -> [[f32;3];3] { quat_to_mat3(euler_xyz_to_quat(eul)) }
pub fn eul_to_mat4(eul: [f32;3]) -> [[f32;4];4] { quat_to_mat4(euler_xyz_to_quat(eul)) }
pub fn mat3_normalized_to_eul(mat: [[f32;3];3]) -> [f32;3] {
  quat_to_euler_xyz(mat3_normalized_to_quat(mat)) }
pub fn mat4_normalized_to_eul(m: [[f32;4];4]) -> [f32;3] {
  quat_to_euler_xyz(mat4_normalized_to_quat(m)) }
pub fn mat3_to_eul(mat: [[f32;3];3]) -> [f32;3] {
  quat_to_euler_xyz(mat3_to_quat_c(mat)) }
pub fn mat4_to_eul(mat: [[f32;4];4]) -> [f32;3] {
  quat_to_euler_xyz(mat4_to_quat(mat)) }
pub fn quat_to_eul(quat: Quat) -> [f32;3] { quat_to_euler_xyz(quat) }
fn compatible_euler(eul: [f32;3], oldrot: [f32;3]) -> [f32;3] {
  // Choose among equivalent representations the closest to oldrot.
  let pi = std::f32::consts::PI;
  let alt = [eul[0] + pi, pi - eul[1], eul[2] + pi];
  let wrap = |a: f32, reference: f32| {
    let mut r = a;
    while r - reference > pi { r -= 2.0*pi; }
    while r - reference < -pi { r += 2.0*pi; } r };
  let cand = [eul, alt].map(|e| [0,1,2].map(|i| wrap(e[i], oldrot[i])));
  let dist = |e: [f32;3]| (0..3).map(|i| (e[i]-oldrot[i]).powi(2)).sum::<f32>();
  if dist(cand[0]) <= dist(cand[1]) { cand[0] } else { cand[1] } }
pub fn mat3_normalized_to_compatible_eul(oldrot: [f32;3], mat: [[f32;3];3]) -> [f32;3] {
  compatible_euler(mat3_normalized_to_eul(mat), oldrot) }
pub fn mat3_to_compatible_eul(oldrot: [f32;3], mat: [[f32;3];3]) -> [f32;3] {
  compatible_euler(mat3_to_eul(mat), oldrot) }
pub fn quat_to_compatible_eul(oldrot: [f32;3], quat: Quat) -> [f32;3] {
  compatible_euler(quat_to_eul(quat), oldrot) }
pub fn rotate_eul(beul: &mut [f32;3], axis: char, angle: f32) {
  let q = quat_mul(euler_xyz_to_quat(*beul), axis_angle_to_quat_single(axis, angle));
  *beul = compatible_euler(quat_to_euler_xyz(q), *beul); }
pub fn compatible_eul(eul: &mut [f32;3], oldrot: [f32;3]) {
  *eul = compatible_euler(*eul, oldrot); }
pub fn add_eul_euleul(a: [f32;3], b: [f32;3], order: i16) -> [f32;3] {
  let q = quat_mul(euler3_to_quat(a, order as i32), euler3_to_quat(b, order as i32));
  compatible_euler(quat_to_euler3(q, order as i32), a) }
pub fn sub_eul_euleul(a: [f32;3], b: [f32;3], order: i16) -> [f32;3] {
  let q = quat_mul(quat_conjugate(euler3_to_quat(b, order as i32)),
                   euler3_to_quat(a, order as i32));
  quat_to_euler3(q, order as i32) }
pub fn eulo_to_quat(e: [f32;3], order: i16) -> Quat { euler3_to_quat(e, order as i32) }
pub fn eulo_to_mat3(e: [f32;3], order: i16) -> [[f32;3];3] {
  quat_to_mat3(euler3_to_quat(e, order as i32)) }
pub fn eulo_to_mat4(e: [f32;3], order: i16) -> [[f32;4];4] {
  quat_to_mat4(euler3_to_quat(e, order as i32)) }
pub fn eulo_to_axis_angle(eul: [f32;3], order: i16) -> ([f32;3], f32) {
  quat_to_axis_angle(euler3_to_quat(eul, order as i32)) }
pub fn eulo_to_gimbal_axis(eul: [f32;3], order: i16) -> [[f32;3];3] {
  let (i, j, k, _) = order_indices(order as i32);
  let mut result = [[0.0f32;3];3];
  result[i] = eulo_to_mat3(eul, order)[i];
  let mut tmp = eul; tmp[i] = 0.0;
  result[j] = eulo_to_mat3(tmp, order)[j];
  result[k] = [0.,0.,0.]; result[k][k] = 1.0;
  result }
pub fn mat3_normalized_to_eulo(order: i16, m: [[f32;3];3]) -> [f32;3] {
  quat_to_euler3(mat3_normalized_to_quat(m), order as i32) }
pub fn mat4_normalized_to_eulo(order: i16, m: [[f32;4];4]) -> [f32;3] {
  quat_to_euler3(mat4_normalized_to_quat(m), order as i32) }
pub fn mat3_to_eulo(order: i16, m: [[f32;3];3]) -> [f32;3] {
  quat_to_euler3(mat3_to_quat_c(m), order as i32) }
pub fn mat4_to_eulo(order: i16, m: [[f32;4];4]) -> [f32;3] {
  quat_to_euler3(mat4_to_quat(m), order as i32) }
pub fn quat_to_eulo(order: i16, q: Quat) -> [f32;3] {
  quat_to_euler3(q, order as i32) }
pub fn axis_angle_to_eulo(order: i16, axis: [f32;3], angle: f32) -> [f32;3] {
  quat_to_euler3(axis_angle_to_quat_c(axis, angle), order as i32) }
pub fn mat3_normalized_to_compatible_eulo(oldrot: [f32;3], order: i16,
    mat: [[f32;3];3]) -> [f32;3] {
  compatible_euler(mat3_normalized_to_eulo(order, mat), oldrot) }
pub fn mat4_normalized_to_compatible_eulo(oldrot: [f32;3], order: i16,
    mat: [[f32;4];4]) -> [f32;3] {
  compatible_euler(mat4_normalized_to_eulo(order, mat), oldrot) }
pub fn mat3_to_compatible_eulo(oldrot: [f32;3], order: i16, mat: [[f32;3];3]) -> [f32;3] {
  compatible_euler(mat3_to_eulo(order, mat), oldrot) }
pub fn mat4_to_compatible_eulo(oldrot: [f32;3], order: i16, mat: [[f32;4];4]) -> [f32;3] {
  compatible_euler(mat4_to_eulo(order, mat), oldrot) }
pub fn quat_to_compatible_eulo(oldrot: [f32;3], order: i16, quat: Quat) -> [f32;3] {
  compatible_euler(quat_to_eulo(order, quat), oldrot) }
pub fn rotate_eulo(beul: &mut [f32;3], order: i16, axis: char, angle: f32) {
  let q = quat_mul(euler3_to_quat(*beul, order as i32),
                   axis_angle_to_quat_single(axis, angle));
  *beul = compatible_euler(quat_to_euler3(q, order as i32), *beul); }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualQuat { pub quat: Quat, pub trans: Quat,
  pub scale: [[f32;4];4], pub scale_weight: f32 }
impl DualQuat {
  pub fn identity() -> Self { Self { quat: [1.,0.,0.,0.], trans: [0.;4],
    scale: [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]],
    scale_weight: 0.0 } } }
pub fn copy_dq_dq(dq: &DualQuat) -> DualQuat { *dq }
pub fn normalize_dq(dq: &mut DualQuat, totweight: f32) {
  if totweight != 0.0 {
    dq.quat = dq.quat.map(|v| v/totweight);
    dq.trans = dq.trans.map(|v| v/totweight); }
  let l = dot_qtqt(dq.quat, dq.quat).sqrt();
  if l != 0.0 {
    dq.quat = dq.quat.map(|v| v/l);
    dq.trans = dq.trans.map(|v| v/l); }
  // Orthogonalize dual part.
  let d = dot_qtqt(dq.quat, dq.trans);
  for i in 0..4 { dq.trans[i] -= d * dq.quat[i]; } }
pub fn add_weighted_dq_dq(dq_sum: &mut DualQuat, dq: &DualQuat, weight: f32) {
  let sign = if dot_qtqt(dq_sum.quat, dq.quat) < 0.0 { -1.0 } else { 1.0 };
  for i in 0..4 {
    dq_sum.quat[i] += sign * dq.quat[i] * weight;
    dq_sum.trans[i] += sign * dq.trans[i] * weight; }
  if dq.scale_weight != 0.0 {
    for c in 0..4 { for r in 0..4 {
      dq_sum.scale[c][r] += dq.scale[c][r] * weight; } }
    dq_sum.scale_weight += weight; } }
pub fn add_weighted_dq_dq_pivot(dq_sum: &mut DualQuat, dq: &DualQuat,
    weight: f32, pivot: [f32;3]) {
  // Translate dual part so rotation is about pivot, then add.
  let mut adjusted = *dq;
  let t = quat_mul([0., pivot[0], pivot[1], pivot[2]], dq.quat);
  for i in 0..4 { adjusted.trans[i] += 0.5 * t[i]; }
  add_weighted_dq_dq(dq_sum, &adjusted, weight); }
pub fn mul_v3m3_dq(dq: &DualQuat) -> ([f32;3], [[f32;3];3]) {
  let rot = quat_to_mat3(dq.quat);
  let t = quat_mul(dq.trans, quat_conjugate(dq.quat));
  ([2.0*t[1], 2.0*t[2], 2.0*t[3]], rot) }
pub fn mat4_to_dquat(basemat: [[f32;4];4], mat: [[f32;4];4]) -> DualQuat {
  // dq = mat relative to basemat: inv(basemat) * mat decomposed.
  let inv_base = {
    let m3 = std::array::from_fn(|c| [basemat[c][0],basemat[c][1],basemat[c][2]]);
    let q = mat3_to_quat_c(m3);
    let rot_inv = quat_to_mat3(quat_conjugate(q));
    let loc = [basemat[3][0], basemat[3][1], basemat[3][2]];
    let inv_loc = [0,1,2].map(|r| -(0..3).map(|c| rot_inv[c][r]*loc[c]).sum::<f32>());
    let mut out = [[0.0f32;4];4];
    for c in 0..3 { for r in 0..3 { out[c][r] = rot_inv[c][r]; } }
    out[3] = [inv_loc[0], inv_loc[1], inv_loc[2], 1.0]; out };
  let mut rel = [[0.0f32;4];4];
  for c in 0..4 { for r in 0..4 {
    rel[c][r] = (0..4).map(|k| inv_base[k][r]*mat[c][k]).sum(); } }
  let quat = mat4_to_quat(rel);
  let trans_vec = [rel[3][0], rel[3][1], rel[3][2]];
  let trans = quat_mul([0., trans_vec[0], trans_vec[1], trans_vec[2]], quat)
    .map(|v| v * 0.5);
  DualQuat { quat, trans, scale: [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]],
             scale_weight: 0.0 } }
pub fn dquat_to_mat4(dq: &DualQuat) -> [[f32;4];4] {
  let (loc, rot) = mul_v3m3_dq(dq);
  let mut out = [[0.0f32;4];4];
  for c in 0..3 { for r in 0..3 { out[c][r] = rot[c][r]; } }
  out[3] = [loc[0], loc[1], loc[2], 1.0]; out }
pub fn quat_apply_track(quat: &mut Quat, axis: i16, upflag: i16) {
  // Reorient so track axis points along -Z (camera convention) with up.
  let track = vec_to_quat([0.,0.,-1.], axis, upflag);
  *quat = quat_mul(track, *quat); }
pub fn vec_apply_track(vec: &mut [f32;3], axis: i16) {
  let a = axis as usize % 3;
  let v = *vec;
  *vec = [0.,0.,0.];
  vec[a] = if axis > 2 { -v[2] } else { v[2] };
  let others: Vec<usize> = (0..3).filter(|&i| i != a).collect();
  vec[others[0]] = v[0]; vec[others[1]] = v[1]; }
pub fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
  2.0 * (sensor / (2.0 * focal_length)).atan() }
pub fn fov_to_focallength(hfov: f32, sensor: f32) -> f32 {
  sensor / (2.0 * (hfov / 2.0).tan()) }
pub fn angle_wrap_rad(angle: f32) -> f32 {
  let pi = std::f32::consts::PI;
  let mut r = (angle + pi) % (2.0*pi);
  if r < 0.0 { r += 2.0*pi; } r - pi }
pub fn angle_wrap_deg(angle: f32) -> f32 {
  let mut r = (angle + 180.0) % 360.0;
  if r < 0.0 { r += 360.0; } r - 180.0 }
pub fn angle_compat_rad(angle: f32, angle_compat: f32) -> f32 {
  angle_compat + angle_wrap_rad(angle - angle_compat) }
pub fn mat3_from_axis_conversion(src: [i32;3], dst: [i32;3]) -> Option<[[f32;3];3]> {
  // Rotation mapping src signed axes to dst signed axes.
  let vec_of = |a: i32| { let mut v = [0.0f32;3];
    v[(a%3) as usize] = if a > 2 { -1.0 } else { 1.0 }; v };
  let mut m = [[0.0f32;3];3];
  for i in 0..3 {
    if src[i] % 3 == dst[i] % 3 && src[i] != dst[i] { /* sign flip handled below */ }
    m[src[i] as usize % 3] = vec_of(dst[i]); }
  // Validate orthonormal with det +1.
  let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
          - m[1][0]*(m[0][1]*m[2][2]-m[0][2]*m[2][1])
          + m[2][0]*(m[0][1]*m[1][2]-m[0][2]*m[1][1]);
  if (det - 1.0).abs() > 1e-4 { None } else { Some(m) } }
pub fn mat3_from_axis_conversion_single(src_axis: i32, dst_axis: i32)
    -> Option<[[f32;3];3]> {
  if src_axis == dst_axis { return Some([[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]]); }
  let q = rotation_between_vecs_to_quat(
    { let mut v=[0.0f32;3]; v[(src_axis%3) as usize]=if src_axis>2{-1.0}else{1.0}; v },
    { let mut v=[0.0f32;3]; v[(dst_axis%3) as usize]=if dst_axis>2{-1.0}else{1.0}; v });
  Some(quat_to_mat3(q)) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn rot_c() { assert_eq!(unit_qt(),[1.,0.,0.,0.]);
   let q = eul_to_quat([0.,0.,std::f32::consts::FRAC_PI_2]);
   let mut v = [1.,0.,0.]; mul_qt_v3(q, &mut v);
   assert!(v[0].abs()<1e-6 && (v[1]-1.0).abs()<1e-6);
   assert!((fov_to_focallength(focallength_to_fov(50.0,36.0),36.0)-50.0).abs()<1e-3);
   assert_eq!(angle_wrap_deg(270.0),-90.0); } }

// Omission: track/up twist and compatible-euler choices may differ from
// upstream in degenerate configurations.
