//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_vec.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_vec.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsectKind { LineLineNone, LineLineCross, LineLineExact, LineLineColinear }
#[derive(Clone, Copy, Debug)]
pub struct IsectResult<T> { pub lambda: T, pub kind: IsectKind }
macro_rules! isect_seg_seg_impl { ($name:ident, $t:ty) => {
  pub fn $name(v1: [$t;2], v2: [$t;2], v3: [$t;2], v4: [$t;2]) -> IsectResult<$t> {
    let div = (v2[0]-v1[0])*(v4[1]-v3[1]) - (v2[1]-v1[1])*(v4[0]-v3[0]);
    if div == 0.0 { return IsectResult { lambda: 0.0, kind: IsectKind::LineLineColinear }; }
    let lambda = ((v1[1]-v3[1])*(v4[0]-v3[0]) - (v1[0]-v3[0])*(v4[1]-v3[1])) / div;
    let mu = ((v1[1]-v3[1])*(v2[0]-v1[0]) - (v1[0]-v3[0])*(v2[1]-v1[1])) / div;
    let kind = if (0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu) {
      if lambda == 0.0 || lambda == 1.0 || mu == 0.0 || mu == 1.0 {
        IsectKind::LineLineExact } else { IsectKind::LineLineCross }
    } else { IsectKind::LineLineNone };
    IsectResult { lambda, kind }
  } } }
isect_seg_seg_impl!(isect_seg_seg_f32, f32);
isect_seg_seg_impl!(isect_seg_seg_f64, f64);
/// Hash of the double value of a rational, as upstream `hash_mpq_class`.
pub fn hash_mpq_class(num: i128, den: i128) -> u64 {
  let mut h = (num as f64 / den as f64).to_bits();
  h ^= h >> 33; h = h.wrapping_mul(0xff51_afd7_ed55_8ccd); h ^= h >> 33; h }
pub fn translate_points(points: &mut [[f32; 3]], translation: [f32; 3], _use_threading: bool) {
  if translation == [0.0, 0.0, 0.0] { return; }
  for p in points.iter_mut() { p[0] += translation[0]; p[1] += translation[1]; p[2] += translation[2]; } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn isect() { let r = isect_seg_seg_f32([0.,0.],[2.,2.],[0.,2.],[2.,0.]);
   assert_eq!(r.kind, IsectKind::LineLineCross); assert!((r.lambda-0.5).abs()<1e-6);
   let mut pts=[[1.,2.,3.]]; translate_points(&mut pts,[1.,0.,0.],false);
   assert_eq!(pts[0],[2.,2.,3.]); } }
// Omissions: GMP mpq isect_seg_seg specialization; parallel_for threading
// (serial translation, identical result).
