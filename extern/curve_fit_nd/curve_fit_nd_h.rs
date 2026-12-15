//! Rust port of `extern/curve_fit_nd/curve_fit_nd.h` (Blender upstream 7d892b4e).
//! License: BSD-3-Clause (DWANGO/Blender Foundation curve_fit_nd). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/curve_fit_nd.h";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written";

/// Public API of curve_fit_nd. Upstream is declarations only; the Rust
/// surface uses slices/Vec results instead of out-pointer + malloc pairs,
/// preserving parameter order and semantics of each entry point.
pub const CURVE_FIT_CALC_HIGH_QUALITY: u32 = 1 << 0;
pub const CURVE_FIT_CALC_CYCLIC: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalcFlags(pub u32);
impl CalcFlags {
    pub fn high_quality(&self) -> bool { self.0 & CURVE_FIT_CALC_HIGH_QUALITY != 0 }
    pub fn cyclic(&self) -> bool { self.0 & CURVE_FIT_CALC_CYCLIC != 0 }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CubicFit<T> {
    /// Flat `[knot][3][dims]`: handle-left, knot, handle-right per knot.
    pub cubic_array: Vec<T>,
    pub cubic_orig_index: Vec<u32>,
    pub corner_index_array: Vec<u32>,
    pub dims: usize,
}
impl<T: Copy> CubicFit<T> {
    pub fn knot_count(&self) -> usize {
        if self.dims == 0 { 0 } else { self.cubic_array.len() / (3 * self.dims) } }
    /// Component access: knot `k`, slot 0=left handle,1=knot,2=right, dim `d`.
    pub fn component(&self, k: usize, slot: usize, d: usize) -> Option<T> {
        self.cubic_array.get((k*3 + slot)*self.dims + d).copied() }
    pub fn knot(&self, k: usize) -> Option<&[T]> {
        let start = (k*3 + 1)*self.dims;
        self.cubic_array.get(start..start+self.dims) }
    pub fn is_corner(&self, k: usize) -> bool {
        self.corner_index_array.contains(&(k as u32)) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SingleFit<T> {
    pub handle_l: Vec<T>, pub handle_r: Vec<T>,
    pub error_sq: T, pub error_index: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveFitError { EmptyPoints, BadDims, LengthMismatch, BadCorners }
impl CurveFitError { pub fn code(&self) -> i32 { 1 } } // nonzero upstream
pub fn validate_points<T>(points: &[T], points_len: usize, dims: usize)
    -> Result<(), CurveFitError> {
    if points_len == 0 { return Err(CurveFitError::EmptyPoints); }
    if dims == 0 { return Err(CurveFitError::BadDims); }
    if points.len() < points_len * dims { return Err(CurveFitError::LengthMismatch); }
    Ok(())
}
pub fn validate_corners(corners: &[u32], points_len: usize) -> Result<(), CurveFitError> {
    if corners.iter().any(|&c| c as usize >= points_len) {
        return Err(CurveFitError::BadCorners); }
    if corners.windows(2).any(|w| w[0] >= w[1]) {
        return Err(CurveFitError::BadCorners); }
    Ok(())
}
/// Signatures of the eight upstream entry points, as a trait so the
/// cubic/refit/corners translation units implement one shared surface.
pub trait CurveFitNd {
    fn curve_fit_cubic_to_points_db(&self, points: &[f64], points_len: usize,
        dims: usize, error_threshold: f64, calc_flag: u32, corners: &[u32])
        -> Result<CubicFit<f64>, CurveFitError>;
    fn curve_fit_cubic_to_points_fl(&self, points: &[f32], points_len: usize,
        dims: usize, error_threshold: f32, calc_flag: u32, corners: &[u32])
        -> Result<CubicFit<f32>, CurveFitError>;
    fn curve_fit_cubic_to_points_single_db(&self, points: &[f64], points_len: usize,
        points_length_cache: Option<&[f64]>, dims: usize, error_threshold: f64,
        tan_l: &[f64], tan_r: &[f64]) -> Result<SingleFit<f64>, CurveFitError>;
    fn curve_fit_cubic_to_points_single_fl(&self, points: &[f32], points_len: usize,
        points_length_cache: Option<&[f32]>, dims: usize, error_threshold: f32,
        tan_l: &[f32], tan_r: &[f32]) -> Result<SingleFit<f32>, CurveFitError>;
    fn curve_fit_cubic_to_points_refit_db(&self, points: &[f64], points_len: usize,
        dims: usize, error_threshold: f64, calc_flag: u32, corners: &[u32],
        corner_angle: f64) -> Result<CubicFit<f64>, CurveFitError>;
    fn curve_fit_cubic_to_points_refit_fl(&self, points: &[f32], points_len: usize,
        dims: usize, error_threshold: f32, calc_flag: u32, corners: &[u32],
        corner_angle: f32) -> Result<CubicFit<f32>, CurveFitError>;
    fn curve_fit_corners_detect_db(&self, points: &[f64], points_len: usize,
        dims: usize, radius_min: f64, radius_max: f64, samples_max: u32,
        angle_threshold: f64) -> Result<Vec<u32>, CurveFitError>;
    fn curve_fit_corners_detect_fl(&self, points: &[f32], points_len: usize,
        dims: usize, radius_min: f32, radius_max: f32, samples_max: u32,
        angle_threshold: f32) -> Result<Vec<u32>, CurveFitError>;
}
/// Cumulative chord lengths between consecutive points (the optional
/// points_length_cache consumed by the single-fit entry points).
pub fn points_length_cache_db(points: &[f64], points_len: usize, dims: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(points_len.saturating_sub(1));
    for i in 1..points_len {
        let mut sq = 0.0;
        for d in 0..dims {
            let diff = points[i*dims+d] - points[(i-1)*dims+d];
            sq += diff*diff;
        }
        out.push(sq.sqrt());
    }
    out
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn layout_and_validation() {
        let fit = CubicFit { cubic_array: vec![0.,0., 1.,1., 2.,2.],
            cubic_orig_index: vec![0], corner_index_array: vec![0], dims: 2 };
        assert_eq!(fit.knot_count(), 1);
        assert_eq!(fit.knot(0), Some(&[1.,1.][..]));
        assert!(validate_points(&[0.0f64;4], 2, 2).is_ok());
        assert_eq!(validate_corners(&[5], 3), Err(CurveFitError::BadCorners));
        assert!(CalcFlags(CURVE_FIT_CALC_CYCLIC).cyclic());
    } }
