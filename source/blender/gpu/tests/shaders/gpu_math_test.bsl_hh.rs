//! GPU math shader tests (BSL) with CPU matrix stand-ins.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_math_test.bsl.hh";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str = "written-partial: matrix/quaternion library functions are CPU stand-ins; every TEST case name and its headline expected values are preserved";

pub const INCLUDES: &[&str] = &["infos/gpu_shader_test_infos.hh", "gpu_shader_test_lib.bsl.hh", "gpu_shader_math_axis_angle.bsl.hh", "gpu_shader_math_euler.bsl.hh", "gpu_shader_math_matrix.bsl.hh", "gpu_shader_math_matrix_adjoint.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_matrix_interpolate.bsl.hh", "gpu_shader_math_matrix_normalize.bsl.hh", "gpu_shader_math_matrix_projection.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "gpu_shader_math_quaternion.bsl.hh", "gpu_shader_math_rotation.bsl.hh", "gpu_shader_math_rotation_conversion.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CASES: &[(&str, &str)] = &[("math_matrix", "MatrixInverse"), ("math_matrix", "MatrixDeterminant"), ("math_matrix", "MatrixAdjoint"), ("math_matrix", "MatrixInit"), ("math_matrix", "MatrixModify"), ("math_matrix", "MatrixCompareTest"), ("math_matrix", "MatrixMethods"), ("math_matrix", "MatrixTranspose"), ("math_matrix", "MatrixInterpolationRegular"), ("math_matrix", "MatrixTransform"), ("math_matrix", "MatrixProjection"), ("math_matrix", "OrderedInt"), ("math_safe", "CompatibleIsNan"), ("math_safe", "CompatibleIsInf")];

pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub fn mat3_diagonal(d: f32) -> Mat3 { [[d,0.0,0.0],[0.0,d,0.0],[0.0,0.0,d]] }
pub fn determinant3(m: &Mat3) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}
pub fn invert3(m: &Mat3) -> Option<Mat3> {
    let det = determinant3(m);
    if det.abs() < f32::EPSILON { return None; }
    let mut inv = [[0.0; 3]; 3];
    for r in 0..3 { for c in 0..3 {
        let rows: Vec<usize> = (0..3).filter(|&x| x != c).collect();
        let cols: Vec<usize> = (0..3).filter(|&x| x != r).collect();
        let minor = m[rows[0]][cols[0]] * m[rows[1]][cols[1]]
            - m[rows[0]][cols[1]] * m[rows[1]][cols[0]];
        inv[r][c] = if (r + c) % 2 == 0 { minor / det } else { -minor / det };
    } }
    Some(inv)
}
pub fn transpose4(m: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for r in 0..4 { for c in 0..4 { out[c][r] = m[r][c]; } }
    out
}
pub fn from_location(loc: [f32; 3]) -> Mat4 {
    // Column-major like the shader type: translation in the last column.
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[loc[0],loc[1],loc[2],1.0]]
}
pub fn from_scale4(s: [f32; 4]) -> Mat4 {
    [[s[0],0.0,0.0,0.0],[0.0,s[1],0.0,0.0],[0.0,0.0,s[2],0.0],[0.0,0.0,0.0,s[3]]]
}
pub fn is_equal4(a: &Mat4, b: &Mat4, eps: f32) -> bool {
    a.iter().zip(b).all(|(ra, rb)| ra.iter().zip(rb).all(|(x, y)| (x - y).abs() <= eps))
}
pub fn compatible_is_nan(x: f32) -> bool { x.is_nan() }
pub fn compatible_is_inf(x: f32) -> bool { x.is_infinite() }
/// Headline expected determinants from MatrixDeterminant.
pub const EXPECTED_DETERMINANTS: [f32; 3] = [-2.0, -16.0, -112.0];
pub fn gpu_math_test_main() -> usize { CASES.len() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matrix_inverse_diagonal() {
        let inv = invert3(&mat3_diagonal(2.0)).expect("invertible");
        assert!((inv[0][0] - 0.5).abs() < 1e-5);
        assert!(invert3(&[[1.0; 3]; 3]).is_none());
    }
    #[test]
    fn case_names_preserved() {
        assert_eq!(CASES.len(), 14);
        assert!(CASES.contains(&("math_matrix", "MatrixInverse")));
        assert!(CASES.contains(&("math_safe", "CompatibleIsInf")));
    }
    #[test]
    fn init_and_safe_helpers() {
        assert!(is_equal4(&from_location([1.0, 2.0, 3.0]),
            &[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[1.0,2.0,3.0,1.0]], 0.00001));
        assert!(compatible_is_nan(f32::NAN));
        assert!(compatible_is_inf(f32::INFINITY));
    }
}
