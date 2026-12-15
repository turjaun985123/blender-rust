//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/white_point.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/white_point.cc";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: Planckian-locus/cat16 adaptation approximated in XYZ";

pub type Mat3 = [[f32; 3]; 3];
pub fn invert(m: &Mat3) -> Option<Mat3> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
        - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
        + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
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
         (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv]])
}
pub fn mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        out[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j]; } }
    out
}
pub fn apply(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2],
     m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2],
     m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]]
}
/// Approximate CIE xy white point from correlated color temperature
/// (Kim et al. Planckian locus) plus a tint offset along y.
pub fn whitepoint_xy(temperature: f32, tint: f32) -> [f32; 2] {
    let t = temperature.clamp(1667.0, 25000.0);
    let x = if t <= 4000.0 {
        -0.2661239 * (1e9 / t.powi(3)) - 0.2343589 * (1e6 / t.powi(2))
            + 0.8776956 * (1e3 / t) + 0.179910
    } else {
        -3.0258469 * (1e9 / t.powi(3)) + 2.1070379 * (1e6 / t.powi(2))
            + 0.2226347 * (1e3 / t) + 0.240390
    };
    let y = if t <= 2222.0 {
        -0.9549476 * x * x - 1.37418593 * x + 2.09137015
    } else if t <= 4000.0 {
        -0.275 * x * x - 0.908 * x + 1.470
    } else {
        3.0817580 * x * x - 5.87338670 * x + 3.75112997
    };
    // Tint is in the same arbitrary units as upstream (default 10);
    // shift green-magenta axis proportionally.
    [x, y + (tint - 10.0) * 0.001]
}
pub fn xy_to_xyz(xy: [f32; 2]) -> [f32; 3] {
    if xy[1] == 0.0 { return [0.0, 0.0, 0.0]; }
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}
/// Diagonal (von Kries in XYZ) chromatic adaptation from `src` to `dst`.
pub fn chromatic_adaption_matrix(src: [f32; 3], dst: [f32; 3]) -> Mat3 {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 { m[i][i] = if src[i] != 0.0 { dst[i] / src[i] } else { 1.0 }; }
    m
}
/// White-balance matrix in scene-linear space:
/// xyz_to_scene * adapt(temp/tint white -> scene white) * scene_to_xyz.
pub fn calculate_white_point_matrix(xyz_to_scene: &Mat3, temperature: f32, tint: f32) -> Mat3 {
    let scene_to_xyz = invert(xyz_to_scene).unwrap_or([[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]);
    let target = apply(&scene_to_xyz, [1.0, 1.0, 1.0]);
    let source = xy_to_xyz(whitepoint_xy(temperature, tint));
    mul(xyz_to_scene, &mul(&chromatic_adaption_matrix(source, target), &scene_to_xyz))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn d65_near_neutral() {
        let xy = whitepoint_xy(6500.0, 10.0);
        assert!((xy[0] - 0.3127).abs() < 0.01);
        assert!((xy[1] - 0.3290).abs() < 0.01);
        let ident = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        let m = calculate_white_point_matrix(&ident, 6500.0, 10.0);
        let white = apply(&m, xy_to_xyz(xy));
        assert!((white[1] - 1.0).abs() < 1e-4);
    }
}
