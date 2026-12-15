// Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/white_point.hh` (write-only conversion).
// Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/white_point.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written-partial: upstream Planckian-locus table + Bradford adaptation ported; Config stand-in";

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
/// Tabulated Planckian locus from upstream `BLI_math_color`
/// (`math_color.cc`, after Wyszecki & Stiles via Bruce Lindbloom):
/// (mired, CIE 1960 uv, isotherm slope).
const PLANCK_LOCUS: [(f32, [f32; 2], f32); 31] = [
    (0.0, [0.18006, 0.26352], -0.24341),   (10.0, [0.18066, 0.26589], -0.25479),
    (20.0, [0.18133, 0.26846], -0.26876),  (30.0, [0.18208, 0.27119], -0.28539),
    (40.0, [0.18293, 0.27407], -0.30470),  (50.0, [0.18388, 0.27709], -0.32675),
    (60.0, [0.18494, 0.28021], -0.35156),  (70.0, [0.18611, 0.28342], -0.37915),
    (80.0, [0.18740, 0.28668], -0.40955),  (90.0, [0.18880, 0.28997], -0.44278),
    (100.0, [0.19032, 0.29326], -0.47888), (125.0, [0.19462, 0.30141], -0.58204),
    (150.0, [0.19962, 0.30921], -0.70471), (175.0, [0.20525, 0.31647], -0.84901),
    (200.0, [0.21142, 0.32312], -1.0182),  (225.0, [0.21807, 0.32909], -1.2168),
    (250.0, [0.22511, 0.33439], -1.4512),  (275.0, [0.23247, 0.33904], -1.7298),
    (300.0, [0.24010, 0.34308], -2.0637),  (325.0, [0.24792, 0.34655], -2.4681),
    (350.0, [0.25591, 0.34951], -2.9641),  (375.0, [0.26400, 0.35200], -3.5814),
    (400.0, [0.27218, 0.35407], -4.3633),  (425.0, [0.28039, 0.35577], -5.3762),
    (450.0, [0.28863, 0.35714], -6.7262),  (475.0, [0.29685, 0.35823], -8.5955),
    (500.0, [0.30505, 0.35907], -11.324),  (525.0, [0.31320, 0.35968], -15.628),
    (550.0, [0.32129, 0.36011], -23.325),  (575.0, [0.32931, 0.36038], -40.770),
    (600.0, [0.33724, 0.36051], -116.45),
];
/// Upstream `math::whitepoint_from_temp_tint`: XYZ (Y = 1) of the white
/// point at `temperature` kelvin, offset from the Planckian locus by
/// `tint` (+-3000 tint = +-1 delta UV along the isotherm).
pub fn whitepoint_xyz(temperature: f32, tint: f32) -> [f32; 3] {
    let mired = 1e6 / temperature;
    let mired = if mired.is_nan() { 600.0 } else { mired.clamp(0.0, 600.0) };
    // First entry at or past `mired`; clamp keeps the pair in range at
    // the table ends (upstream indexes i - 1 unchecked there).
    let i = PLANCK_LOCUS.partition_point(|e| e.0 < mired).clamp(1, 30);
    let (low, high) = (PLANCK_LOCUS[i - 1], PLANCK_LOCUS[i]);
    let f = ((mired - low.0) / (high.0 - low.0)).clamp(0.0, 1.0);
    let lerp2 = |a: [f32; 2], b: [f32; 2]| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
    let normalize = |v: [f32; 2]| { let l = (v[0] * v[0] + v[1] * v[1]).sqrt(); [v[0] / l, v[1] / l] };
    let mut uv = lerp2(low.1, high.1);
    let isotherm = normalize(lerp2(normalize([1.0, low.2]), normalize([1.0, high.2])));
    uv[0] -= isotherm[0] * tint / 3000.0;
    uv[1] -= isotherm[1] * tint / 3000.0;
    // CIE 1960 uv -> xyY -> XYZ (Y = 1).
    let denom = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    let (x, y) = (3.0 * uv[0] / denom, 2.0 * uv[1] / denom);
    [x / y, 1.0, (1.0 - x - y) / y]
}
/// CIE xy chromaticity of `whitepoint_xyz`.
pub fn whitepoint_xy(temperature: f32, tint: f32) -> [f32; 2] {
    let xyz = whitepoint_xyz(temperature, tint);
    let sum = xyz[0] + xyz[1] + xyz[2];
    if sum == 0.0 { return [0.0, 0.0]; }
    [xyz[0] / sum, xyz[1] / sum]
}
pub fn xy_to_xyz(xy: [f32; 2]) -> [f32; 3] {
    if xy[1] == 0.0 { return [0.0, 0.0, 0.0]; }
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}
/// Upstream `math::chromatic_adaption_matrix`: Bradford XYZ->LMS,
/// diagonal LMS scaling between the white points, back to XYZ.
/// (Upstream lists the matrix by columns; rows are used here.)
pub fn chromatic_adaption_matrix(src: [f32; 3], dst: [f32; 3]) -> Mat3 {
    const BRADFORD: Mat3 = [
        [0.8951, 0.2664, -0.1614],
        [-0.7502, 1.7135, 0.0367],
        [0.0389, -0.0685, 1.0296],
    ];
    let from_lms = apply(&BRADFORD, src);
    let to_lms = apply(&BRADFORD, dst);
    let mut scale = [[0.0; 3]; 3];
    for i in 0..3 {
        scale[i][i] = (to_lms[i] / dst[1]) / (from_lms[i] / src[1]);
    }
    let inv = invert(&BRADFORD).unwrap_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    mul(&inv, &mul(&scale, &BRADFORD))
}
/// White-balance matrix in scene-linear space:
/// xyz_to_scene * adapt(temp/tint white -> scene white) * scene_to_xyz.
pub fn calculate_white_point_matrix(xyz_to_scene: &Mat3, temperature: f32, tint: f32) -> Mat3 {
    let scene_to_xyz = invert(xyz_to_scene).unwrap_or([[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]);
    let target = apply(&scene_to_xyz, [1.0, 1.0, 1.0]);
    let source = whitepoint_xyz(temperature, tint);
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
