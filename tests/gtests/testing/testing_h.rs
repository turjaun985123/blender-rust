//! GoogleTest assertion helpers for vectors, spans, arrays and matrices.
//! Rust conversion of upstream Blender `tests/gtests/testing/testing.h` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/gtests/testing/testing.h";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written";


use std::fmt::Debug;

/// CLI-provided test directories (set by the test main / ctest).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestFlags { pub test_asset_dir: String, pub test_release_dir: String }
impl TestFlags {
    pub fn flags_test_asset_dir(&self) -> Result<&str, String> {
        if self.test_asset_dir.is_empty() { Err("Pass the flag --test-assets-dir and point to the tests/files directory.".into()) } else { Ok(&self.test_asset_dir) }
    }
    pub fn flags_test_release_dir(&self) -> Result<&str, String> {
        if self.test_release_dir.is_empty() { Err("Pass the flag --test-release-dir and point to the bin/{blender version} directory.".into()) } else { Ok(&self.test_release_dir) }
    }
}
/// `BLENDER_TEST_IGNORE_BLOCKLIST` / vendor variant, as pure inputs.
pub fn should_ignore_blocklist(is_all_gpu_vendors: bool, has_env: bool, has_env_vendor: bool) -> bool {
    has_env || (!is_all_gpu_vendors && has_env_vendor)
}
pub fn expect_v2_near(a: [f64;2], b: [f64;2], eps: f64) { for i in 0..2 { assert!((a[i]-b[i]).abs()<=eps, "component {i}"); } }
pub fn expect_v3_near(a: [f64;3], b: [f64;3], eps: f64) { for i in 0..3 { assert!((a[i]-b[i]).abs()<=eps, "component {i}"); } }
pub fn expect_v4_near(a: [f64;4], b: [f64;4], eps: f64) { for i in 0..4 { assert!((a[i]-b[i]).abs()<=eps, "component {i}"); } }
pub fn expect_m2_near(a: [[f64;2];2], b: [[f64;2];2], eps: f64) { for i in 0..2 { expect_v2_near(a[i],b[i],eps); } }
pub fn expect_m3_near(a: [[f64;3];3], b: [[f64;3];3], eps: f64) { for i in 0..3 { expect_v3_near(a[i],b[i],eps); } }
pub fn expect_m4_near(a: [[f64;4];4], b: [[f64;4];4], eps: f64) { for i in 0..4 { expect_v4_near(a[i],b[i],eps); } }

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix { pub rows: usize, pub cols: usize, pub data: Vec<f64> }
impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self { assert_eq!(rows*cols, data.len()); Self{rows,cols,data} }
    pub fn get(&self, r: usize, c: usize) -> f64 { self.data[r*self.cols+c] }
    pub fn frobenius_norm(&self) -> f64 { self.data.iter().map(|v| v*v).sum::<f64>().sqrt() }
}
fn dims_match(a: &Matrix, b: &Matrix) { assert_eq!(a.rows,b.rows,"Matrix rows don't match."); assert_eq!(a.cols,b.cols,"Matrix cols don't match."); }
pub fn expect_matrix_near(a: &Matrix, b: &Matrix, tol: f64) {
    dims_match(a,b);
    for r in 0..a.rows { for c in 0..a.cols { assert!((a.get(r,c)-b.get(r,c)).abs()<=tol, "r={r}, c={c}."); } }
}
pub fn expect_matrix_near_zero(a: &Matrix, tol: f64) {
    for r in 0..a.rows { for c in 0..a.cols { assert!(a.get(r,c).abs()<=tol, "r={r}, c={c}."); } }
}
pub fn expect_matrix_eq(a: &Matrix, b: &Matrix) {
    dims_match(a,b);
    for r in 0..a.rows { for c in 0..a.cols { assert_eq!(a.get(r,c), b.get(r,c), "r={r}, c={c}."); } }
}
/// Cosine of the angle between two matrices (Frobenius inner product).
#[allow(non_snake_case)]
pub fn CosinusBetweenMatrices(a: &Matrix, b: &Matrix) -> f64 {
    dims_match(a,b);
    let dot: f64 = a.data.iter().zip(&b.data).map(|(x,y)| x*y).sum();
    dot / a.frobenius_norm() / b.frobenius_norm()
}
/// Proportional matrices: sin(angle(a,b)) below tolerance.
pub fn expect_matrix_prop(a: &Matrix, b: &Matrix, tol: f64) {
    dims_match(a,b);
    let c = CosinusBetweenMatrices(a,b);
    if c*c < 1.0 { assert!((1.0-c*c).sqrt() <= tol); }
}
#[allow(non_snake_case)]
pub fn EXPECT_EQ_VECTOR<T: PartialEq+Debug>(expected: &[T], actual: &[T]) {
    assert_eq!(expected.len(), actual.len());
    for (i,(e,a)) in expected.iter().zip(actual).enumerate() { assert_eq!(e,a,"Element mismatch at index {i}"); }
}
#[allow(non_snake_case)]
pub fn EXPECT_EQ_SPAN<T: PartialEq+Debug>(expected: &[T], actual: &[T]) { EXPECT_EQ_VECTOR(expected, actual) }
#[allow(non_snake_case)]
pub fn EXPECT_NEAR_SPAN(expected: &[f64], actual: &[f64], tol: f64) {
    assert_eq!(expected.len(), actual.len());
    for (i,(e,a)) in expected.iter().zip(actual).enumerate() { assert!((e-a).abs()<=tol,"Element mismatch at index {i}"); }
}
#[allow(non_snake_case)]
pub fn EXPECT_EQ_ARRAY<T: PartialEq+Debug>(expected: &[T], actual: &[T], n: usize) {
    for i in 0..n { assert_eq!(expected[i], actual[i], "Element mismatch at index {i}"); }
}
#[allow(non_snake_case)]
pub fn EXPECT_EQ_ARRAY_ND<T: PartialEq+Debug>(expected: &[Vec<T>], actual: &[Vec<T>], n: usize, d: usize) {
    for i in 0..n { for j in 0..d { assert_eq!(expected[i][j], actual[i][j], "Element mismatch at index {i}, component index {j}"); } }
}
#[allow(non_snake_case)]
pub fn EXPECT_NEAR_ARRAY_ND(expected: &[Vec<f64>], actual: &[Vec<f64>], n: usize, d: usize, tol: f64) {
    for i in 0..n { for j in 0..d { assert!((expected[i][j]-actual[i][j]).abs()<=tol, "Element mismatch at index {i}, component index {j}"); } }
}
#[allow(non_snake_case)]
pub fn EXPECT_NEAR_ARRAY_ND_WITH_FAILURE_RATE(expected: &[Vec<f64>], actual: &[Vec<f64>], n: usize, d: usize, tol: f64, failure_percentage: f64) {
    let max_allowed = (failure_percentage * n as f64 * d as f64 * 0.01) as usize;
    let mut failures = 0usize; let mut log = String::new();
    for i in 0..n { for j in 0..d {
        let diff = (expected[i][j]-actual[i][j]).abs();
        if !(diff <= tol) { // negated: NaN counts as failure
            failures += 1;
            log.push_str(&format!("\nexpected[{i}][{j}]={} actual[{i}][{j}]={} diff={diff} tol={tol}", expected[i][j], actual[i][j]));
        }
    }}
    assert!(failures <= max_allowed, "{failures} elements exceeded tolerance, (max allowed: {max_allowed}).{log}");
}
/// Abort predicate kind for death tests (platform dependent upstream).
pub const ABORT_PREDICATE: &str = if cfg!(windows) { "ExitedWithCode(3)" } else { "KilledBySignal(SIGABRT)" };
/// Whether EXPECT_BLI_ASSERT is active (debug + WITH_ASSERT_ABORT upstream).
pub const EXPECT_BLI_ASSERT_ACTIVE: bool = cfg!(debug_assertions);

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn vectors_and_spans() { EXPECT_EQ_VECTOR(&[1,2],&[1,2]); EXPECT_NEAR_SPAN(&[1.0],&[1.05],0.1); }
    #[test] fn matrix_prop() { let a=Matrix::new(1,2,vec![1.0,0.0]); let b=Matrix::new(1,2,vec![2.0,0.0]); expect_matrix_prop(&a,&b,1e-9); }
    #[test] fn failure_rate_allows_some() {
        EXPECT_NEAR_ARRAY_ND_WITH_FAILURE_RATE(&[vec![0.0,0.0],vec![0.0,9.0]],&[vec![0.0,0.0],vec![0.0,0.0]],2,2,0.1,25.0);
    }
    #[test] fn blocklist_env() { assert!(should_ignore_blocklist(false,false,true)); assert!(!should_ignore_blocklist(true,false,true)); }
}
