//! Rust mirror of `extern/curve_fit_nd/intern/curve_fit_inline.h`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 Campbell
//! Barton / DWANGO Co., Ltd. N-dimensional `f64` vector helpers; the C
//! `dims` argument becomes slice length (shorter slice bounds the op).
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_inline.h";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written";

#[inline] pub fn sq(d: f64) -> f64 { d * d }
#[inline] pub fn min(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
#[inline] pub fn max(a: f64, b: f64) -> f64 { if a < b { b } else { a } }
pub fn zero_vn(v: &mut [f64]) { v.iter_mut().for_each(|x| *x = 0.0); }
/// `out = v0 + (v0 - v1)` (reflection of v1 through v0).
pub fn flip_vn_vnvn(out: &mut [f64], v0: &[f64], v1: &[f64]) {
    for i in 0..out.len().min(v0.len()).min(v1.len()) { out[i] = v0[i] + (v0[i] - v1[i]); } }
pub fn copy_vnvn(dst: &mut [f64], src: &[f64]) {
    let n = dst.len().min(src.len()); dst[..n].copy_from_slice(&src[..n]); }
pub fn copy_vnfl_vndb(dst: &mut [f32], src: &[f64]) {
    for (d, s) in dst.iter_mut().zip(src) { *d = *s as f32; } }
pub fn copy_vndb_vnfl(dst: &mut [f64], src: &[f32]) {
    for (d, s) in dst.iter_mut().zip(src) { *d = *s as f64; } }
pub fn dot_vnvn(v0: &[f64], v1: &[f64]) -> f64 {
    v0.iter().zip(v1).map(|(a, b)| a * b).sum() }
pub fn add_vn_vnvn(out: &mut [f64], v0: &[f64], v1: &[f64]) {
    for i in 0..out.len().min(v0.len()).min(v1.len()) { out[i] = v0[i] + v1[i]; } }
pub fn sub_vn_vnvn(out: &mut [f64], v0: &[f64], v1: &[f64]) {
    for i in 0..out.len().min(v0.len()).min(v1.len()) { out[i] = v0[i] - v1[i]; } }
pub fn iadd_vnvn(v0: &mut [f64], v1: &[f64]) {
    for (a, b) in v0.iter_mut().zip(v1) { *a += b; } }
pub fn isub_vnvn(v0: &mut [f64], v1: &[f64]) {
    for (a, b) in v0.iter_mut().zip(v1) { *a -= b; } }
/// `out = v0 + v1 * f`
pub fn madd_vn_vnvn_fl(out: &mut [f64], v0: &[f64], v1: &[f64], f: f64) {
    for i in 0..out.len().min(v0.len()).min(v1.len()) { out[i] = v0[i] + v1[i] * f; } }
/// `out = v0 - v1 * f`
pub fn msub_vn_vnvn_fl(out: &mut [f64], v0: &[f64], v1: &[f64], f: f64) {
    for i in 0..out.len().min(v0.len()).min(v1.len()) { out[i] = v0[i] - v1[i] * f; } }
/// `out += v0 * f` (note: C signature takes out first, accumulates).
pub fn miadd_vn_vn_fl(out: &mut [f64], v0: &[f64], f: f64) {
    for (a, b) in out.iter_mut().zip(v0) { *a += b * f; } }
/// Disabled (`#if 0`) in C; provided for completeness.
pub fn misub_vn_vn_fl(out: &mut [f64], v0: &[f64], f: f64) {
    for (a, b) in out.iter_mut().zip(v0) { *a -= b * f; } }
pub fn mul_vnvn_fl(out: &mut [f64], v0: &[f64], f: f64) {
    for (a, b) in out.iter_mut().zip(v0) { *a = b * f; } }
pub fn imul_vn_fl(v0: &mut [f64], f: f64) { v0.iter_mut().for_each(|x| *x *= f); }
pub fn len_squared_vnvn(v0: &[f64], v1: &[f64]) -> f64 {
    v0.iter().zip(v1).map(|(a, b)| sq(a - b)).sum() }
pub fn len_squared_vn(v0: &[f64]) -> f64 { v0.iter().map(|a| sq(*a)).sum() }
pub fn len_vnvn(v0: &[f64], v1: &[f64]) -> f64 { len_squared_vnvn(v0, v1).sqrt() }
pub fn len_vn(v0: &[f64]) -> f64 { len_squared_vn(v0).sqrt() }
/// Squared length of `v0 + v1` without negating a copy first.
pub fn len_squared_negated_vnvn(v0: &[f64], v1: &[f64]) -> f64 {
    v0.iter().zip(v1).map(|(a, b)| sq(a + b)).sum() }
pub fn len_negated_vnvn(v0: &[f64], v1: &[f64]) -> f64 {
    len_squared_negated_vnvn(v0, v1).sqrt() }
/// Normalize in place; returns original length (0 leaves vector untouched).
pub fn normalize_vn(v0: &mut [f64]) -> f64 {
    let d = len_vn(v0);
    if d != 0.0 { imul_vn_fl(v0, 1.0 / d); }
    d
}
/// `out = (v0 - v1).normalized()`; returns the pre-normalized length.
pub fn normalize_vn_vnvn(out: &mut [f64], v0: &[f64], v1: &[f64]) -> f64 {
    sub_vn_vnvn(out, v0, v1);
    let n = out.len().min(v0.len()).min(v1.len());
    let d = len_vn(&out[..n]);
    if d != 0.0 { imul_vn_fl(&mut out[..n], 1.0 / d); }
    d
}
#[inline] pub fn is_almost_zero_ex(val: f64, eps: f64) -> bool { -eps < val && val < eps }
#[inline] pub fn is_almost_zero(val: f64) -> bool { is_almost_zero_ex(val, 1e-8) }
pub fn equals_vnvn(v0: &[f64], v1: &[f64]) -> bool {
    v0.len() == v1.len() && v0.iter().zip(v1).all(|(a, b)| a == b) }
/// Project `p` onto `v_proj` (not assumed normalized).
pub fn project_vn_vnvn(out: &mut [f64], p: &[f64], v_proj: &[f64]) {
    let mul = dot_vnvn(p, v_proj) / dot_vnvn(v_proj, v_proj);
    mul_vnvn_fl(out, v_proj, mul);
}
pub fn project_vn_vnvn_normalized(out: &mut [f64], p: &[f64], v_proj: &[f64]) {
    let mul = dot_vnvn(p, v_proj);
    mul_vnvn_fl(out, v_proj, mul);
}
/// Component of `v` perpendicular to normalized `v_plane`; `out != v`.
pub fn project_plane_vn_vnvn_normalized(out: &mut [f64], v: &[f64], v_plane: &[f64]) {
    project_vn_vnvn_normalized(out, v, v_plane);
    for i in 0..out.len().min(v.len()) { out[i] = v[i] - out[i]; }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn basics() {
        assert_eq!(dot_vnvn(&[1.0, 2.0], &[3.0, 4.0]), 11.0);
        let mut v = [3.0, 4.0]; assert_eq!(normalize_vn(&mut v), 5.0);
        assert!((len_vn(&v) - 1.0).abs() < 1e-12);
        let mut o = [0.0; 2]; flip_vn_vnvn(&mut o, &[1.0, 1.0], &[0.0, 2.0]);
        assert_eq!(o, [2.0, 0.0]);
        let mut p = [0.0; 2];
        project_plane_vn_vnvn_normalized(&mut p, &[1.0, 1.0], &[1.0, 0.0]);
        assert_eq!(p, [0.0, 1.0]);
        assert!(is_almost_zero(1e-9) && equals_vnvn(&[1.0], &[1.0])); } }
