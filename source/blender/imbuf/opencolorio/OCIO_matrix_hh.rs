//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_matrix.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_matrix.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

/// 3x3 matrices stored row-major as mathematical rows.
/// (Upstream float3x3 literals list columns; values here are transposed
/// accordingly so `apply` computes the same transform.)
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4d = [[f64; 4]; 4];
pub const XYZ_TO_REC709: Mat3 = [
    [3.2409699, -1.5373832, -0.4986108],
    [-0.9692436, 1.8759675, 0.0415551],
    [0.0556301, -0.2039770, 1.0569715],
];
pub const XYZ_TO_REC2020: Mat3 = [
    [1.7166512, -0.3556708, -0.2533663],
    [-0.6666844, 1.6164812, 0.0157685],
    [0.0176399, -0.0427706, 0.9421031],
];
pub const ACES_TO_XYZ: Mat3 = [
    [0.938280, -0.004451, 0.016628],
    [0.337369, 0.729522, -0.066890],
    [0.001174, -0.003711, 1.091595],
];
pub const ACESCG_TO_XYZ: Mat3 = [
    [0.652238, 0.128237, 0.169983],
    [0.267672, 0.674340, 0.057988],
    [-0.005382, 0.001369, 1.093071],
];
pub const OCIO_XYZ_TO_REC709: Mat4d = [
    [3.2409699419045217, -1.5373831775700935, -0.49861076029300355, 0.0],
    [-0.96924363628087973, 1.8759675015077204, 0.041555057407175626, 0.0],
    [0.055630079696993649, -0.20397695888897652, 1.0569715142428788, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub const OCIO_XYZ_TO_P3: Mat4d = [
    [2.690225911625598, -1.0940019373661367, -0.4250823476747525, 0.0],
    [-0.82008218427349111, 1.7504809082920574, 0.026601954212205722, 0.0],
    [0.03624575465400464, -0.07858083680558868, 0.95874699366098559, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub const OCIO_XYZ_TO_REC2020: Mat4d = [
    [1.716651187971268, -0.35567078377639244, -0.25336628137365991, 0.0],
    [-0.66668435183248875, 1.6164812366349386, 0.015768545813911128, 0.0],
    [0.01763985744531079, -0.04277061325780853, 0.94210312123547435, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub fn apply(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 { out[i] = m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2]; }
    out
}
pub fn mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]; } }
    out
}
pub fn invert(m: &Mat3) -> Option<Mat3> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det == 0.0 { return None; }
    let inv = 1.0 / det;
    Some([
        [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*inv,
         (m[0][2]*m[2][1]-m[0][1]*m[2][2])*inv,
         (m[0][1]*m[1][2]-m[0][2]*m[1][1])*inv],
        [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*inv,
         (m[0][0]*m[2][2]-m[0][2]*m[2][0])*inv,
         (m[0][2]*m[1][0]-m[0][0]*m[1][2])*inv],
        [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*inv,
         (m[0][1]*m[2][0]-m[0][0]*m[2][1])*inv,
         (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv],
    ])
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn inverse_round_trip() {
        let inv = invert(&XYZ_TO_REC709).unwrap();
        let v = [0.2, 0.3, 0.4];
        let back = apply(&inv, apply(&XYZ_TO_REC709, v));
        for i in 0..3 { assert!((back[i] - v[i]).abs() < 1e-5); }
    }
}
