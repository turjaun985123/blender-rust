//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_statistics.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_statistics.cc";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial";


/// Covariance of `count` points of dimension `n` (row-major flat slices).
/// `center: None` means points are already centered. Result is `n*n`.
pub fn bli_covariance_m_vn_ex(n: usize, cos_vn: &[f32], count: usize,
    center: Option<&[f32]>, use_sample_correction: bool, r_covmat: &mut [f32]) {
  let denom = if use_sample_correction { count - 1 } else { count } as f32;
  let covfac = 1.0 / denom;
  for v in r_covmat[..n * n].iter_mut() { *v = 0.0; }
  for i in 0..n { for j in i..n {
    let mut sum = 0.0f32;
    for k in 0..count {
      let a = cos_vn[k * n + i] - center.map_or(0.0, |c| c[i]);
      let b = cos_vn[k * n + j] - center.map_or(0.0, |c| c[j]);
      sum += a * b;
    }
    r_covmat[i * n + j] = sum * covfac; r_covmat[j * n + i] = sum * covfac;
  } }
}
pub fn bli_covariance_m3_v3n(cos_v3: &[[f32; 3]], use_sample_correction: bool)
    -> ([[f32; 3]; 3], [f32; 3]) {
  let mean_fac = 1.0 / cos_v3.len() as f32; let mut center = [0.0f32; 3];
  for p in cos_v3 { for i in 0..3 { center[i] += p[i] * mean_fac; } }
  let flat: Vec<f32> = cos_v3.iter().flat_map(|p| *p).collect();
  let mut cov = [0.0f32; 9];
  bli_covariance_m_vn_ex(3, &flat, cos_v3.len(), Some(&center), use_sample_correction, &mut cov);
  ([[cov[0],cov[1],cov[2]],[cov[3],cov[4],cov[5]],[cov[6],cov[7],cov[8]]], center)
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn cov() { let (c,ctr)=bli_covariance_m3_v3n(&[[0.,0.,0.],[2.,0.,0.]],false);
   assert_eq!(ctr,[1.,0.,0.]); assert_eq!(c[0][0],1.0); } }

// Omission: TaskParallel threading for large inputs; result identical.
