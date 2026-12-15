//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_geom_inline.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_geom_inline.cc";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";

pub const SMALL_NUMBER: f32 = 1e-8;
pub fn cross_tri_v2(v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> f32 {
  (v1[0]-v2[0])*(v2[1]-v3[1]) + (v1[1]-v2[1])*(v3[0]-v2[0]) }
pub fn area_tri_signed_v2(v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> f32 { 0.5 * cross_tri_v2(v1,v2,v3) }
pub fn area_tri_v2(v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> f32 { area_tri_signed_v2(v1,v2,v3).abs() }
pub fn area_squared_tri_v2(v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> f32 {
  let a = area_tri_signed_v2(v1,v2,v3); a * a }
pub fn axis_dominant_v3(axis: [f32;3]) -> (i32, i32) {
  let (xn,yn,zn) = (axis[0].abs(),axis[1].abs(),axis[2].abs());
  if zn >= xn && zn >= yn { (0,1) } else if yn >= xn && yn >= zn { (0,2) } else { (1,2) } }
pub fn axis_dominant_v3_max(axis: [f32;3]) -> (i32, i32, f32) {
  let (a,b) = axis_dominant_v3(axis); let m = axis[0].abs().max(axis[1].abs()).max(axis[2].abs());
  (a,b,m) }
pub fn axis_dominant_v3_single(vec: [f32;3]) -> i32 {
  let (x,y,z) = (vec[0].abs(),vec[1].abs(),vec[2].abs());
  if x > y { if x > z { 0 } else { 2 } } else if y > z { 1 } else { 2 } }
pub fn axis_dominant_v3_ortho_single(vec: [f32;3]) -> i32 {
  let (x,y,z) = (vec[0].abs(),vec[1].abs(),vec[2].abs());
  if x < y { if x < z { 0 } else { 2 } } else if y < z { 1 } else { 2 } }
pub fn max_axis_v3(vec: [f32;3]) -> i32 {
  if vec[0] > vec[1] { if vec[0] > vec[2] { 0 } else { 2 } }
  else if vec[1] > vec[2] { 1 } else { 2 } }
pub fn min_axis_v3(vec: [f32;3]) -> i32 {
  if vec[0] < vec[1] { if vec[0] < vec[2] { 0 } else { 2 } }
  else if vec[1] < vec[2] { 1 } else { 2 } }
pub fn poly_to_tri_count(poly_count: i32, corner_count: i32) -> i32 {
  debug_assert!(poly_count == 0 || corner_count > poly_count * 2);
  corner_count - poly_count * 2 }
pub fn plane_point_side_v3(plane: [f32;4], co: [f32;3]) -> f32 {
  co[0]*plane[0] + co[1]*plane[1] + co[2]*plane[2] + plane[3] }
pub fn shell_angle_to_dist(angle: f32) -> f32 {
  if angle < SMALL_NUMBER { 1.0 } else { (1.0 / angle.cos()).abs() } }
fn dot3(a:[f32;3],b:[f32;3])->f32{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn shell_v3v3_normalized_to_dist(a: [f32;3], b: [f32;3]) -> f32 {
  let c = dot3(a,b).abs(); if c < SMALL_NUMBER { 1.0 } else { 1.0 / c } }
pub fn shell_v2v2_normalized_to_dist(a: [f32;2], b: [f32;2]) -> f32 {
  let c = (a[0]*b[0]+a[1]*b[1]).abs(); if c < SMALL_NUMBER { 1.0 } else { 1.0 / c } }
pub fn shell_v3v3_mid_normalized_to_dist(a: [f32;3], b: [f32;3]) -> f32 {
  let ab = [a[0]+b[0],a[1]+b[1],a[2]+b[2]]; let l = dot3(ab,ab).sqrt();
  let c = if l != 0.0 { (dot3(a,ab)/l).abs() } else { 0.0 };
  if c < SMALL_NUMBER { 1.0 } else { 1.0 / c } }
pub fn shell_v2v2_mid_normalized_to_dist(a: [f32;2], b: [f32;2]) -> f32 {
  let ab = [a[0]+b[0],a[1]+b[1]]; let l = (ab[0]*ab[0]+ab[1]*ab[1]).sqrt();
  let c = if l != 0.0 { ((a[0]*ab[0]+a[1]*ab[1])/l).abs() } else { 0.0 };
  if c < SMALL_NUMBER { 1.0 } else { 1.0 / c } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn geom() { assert_eq!(area_tri_v2([0.,0.],[1.,0.],[0.,1.]),0.5);
   assert_eq!(axis_dominant_v3_single([0.,5.,1.]),1); assert_eq!(poly_to_tri_count(1,4),2); } }
