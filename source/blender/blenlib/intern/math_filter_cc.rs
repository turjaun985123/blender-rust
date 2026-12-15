//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_filter.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_filter.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKernel { Box, Tent, Quad, Cubic, Catrom, Gauss, Mitch }
fn filt_quadratic(x: f32) -> f32 { let x = x.abs();
  if x < 0.5 { 0.75 - x * x } else if x < 1.5 { 0.5 * (x - 1.5) * (x - 1.5) } else { 0.0 } }
fn filt_cubic(x: f32) -> f32 { let x2 = x * x; let x = x.abs();
  if x < 1.0 { 0.5 * x * x2 - x2 + 2.0 / 3.0 }
  else if x < 2.0 { let d = 2.0 - x; d * d * d / 6.0 } else { 0.0 } }
fn filt_catrom(x: f32) -> f32 { let x2 = x * x; let x = x.abs();
  if x < 1.0 { 1.5 * x2 * x - 2.5 * x2 + 1.0 }
  else if x < 2.0 { -0.5 * x2 * x + 2.5 * x2 - 4.0 * x + 2.0 } else { 0.0 } }
fn filt_mitchell(x: f32) -> f32 {
  let (b, c) = (1.0f32 / 3.0, 1.0f32 / 3.0);
  let p0 = (6.0 - 2.0 * b) / 6.0; let p2 = (-18.0 + 12.0 * b + 6.0 * c) / 6.0;
  let p3 = (12.0 - 9.0 * b - 6.0 * c) / 6.0; let q0 = (8.0 * b + 24.0 * c) / 6.0;
  let q1 = (-12.0 * b - 48.0 * c) / 6.0; let q2 = (6.0 * b + 30.0 * c) / 6.0;
  let q3 = (-b - 6.0 * c) / 6.0;
  if x < -2.0 { 0.0 } else if x < -1.0 { q0 - x * (q1 - x * (q2 - x * q3)) }
  else if x < 0.0 { p0 + x * x * (p2 - x * p3) }
  else if x < 1.0 { p0 + x * x * (p2 + x * p3) }
  else if x < 2.0 { q0 + x * (q1 + x * (q2 + x * q3)) } else { 0.0 } }
pub fn filter_kernel_value(kernel: FilterKernel, x: f32) -> f32 {
  const SCALE: f32 = 1.6; let x = x.abs();
  match kernel {
    FilterKernel::Box => if x > 1.0 { 0.0 } else { 1.0 },
    FilterKernel::Tent => if x > 1.0 { 0.0 } else { 1.0 - x },
    FilterKernel::Quad => filt_quadratic(x * SCALE),
    FilterKernel::Cubic => filt_cubic(x * SCALE),
    FilterKernel::Catrom => filt_catrom(x * SCALE),
    FilterKernel::Gauss => { let two_scale2 = 2.0 * SCALE * SCALE; let x = x * 3.0 * SCALE;
      1.0 / (std::f32::consts::PI * two_scale2).sqrt() * (-x * x / two_scale2).exp() }
    FilterKernel::Mitch => filt_mitchell(x * SCALE),
  }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn kernels() { assert_eq!(filter_kernel_value(FilterKernel::Box,0.5),1.0);
   assert_eq!(filter_kernel_value(FilterKernel::Tent,2.0),0.0);
   assert!((filter_kernel_value(FilterKernel::Cubic,0.0)-2.0/3.0).abs()<1e-6); } }
