// Rust port of upstream Blender file `source/blender/blenlib/BLI_math_color.hh` (commit 7d892b4e).
// Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_color.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

pub fn interpolate4f(a: [f32;4], b: [f32;4], t: f32) -> [f32;4] {
  [0,1,2,3].map(|i| a[i] * (1.0 - t) + b[i] * t) }
pub fn interpolate4b(a: [u8;4], b: [u8;4], t: f32) -> [u8;4] {
  [0,1,2,3].map(|i| (a[i] as f32 * (1.0 - t) + b[i] as f32 * t).round() as u8) }
// Planckian locus table (mired, CIE 1960 uv, isotherm slope), Wyszecki & Stiles.
const PLANCK_LOCUS: [(f32, [f32; 2], f32); 31] = [
  (0.0, [0.18006, 0.26352], -0.24341),
  (10.0, [0.18066, 0.26589], -0.25479),
  (20.0, [0.18133, 0.26846], -0.26876),
  (30.0, [0.18208, 0.27119], -0.28539),
  (40.0, [0.18293, 0.27407], -0.3047),
  (50.0, [0.18388, 0.27709], -0.32675),
  (60.0, [0.18494, 0.28021], -0.35156),
  (70.0, [0.18611, 0.28342], -0.37915),
  (80.0, [0.1874, 0.28668], -0.40955),
  (90.0, [0.1888, 0.28997], -0.44278),
  (100.0, [0.19032, 0.29326], -0.47888),
  (125.0, [0.19462, 0.30141], -0.58204),
  (150.0, [0.19962, 0.30921], -0.70471),
  (175.0, [0.20525, 0.31647], -0.84901),
  (200.0, [0.21142, 0.32312], -1.0182),
  (225.0, [0.21807, 0.32909], -1.2168),
  (250.0, [0.22511, 0.33439], -1.4512),
  (275.0, [0.23247, 0.33904], -1.7298),
  (300.0, [0.2401, 0.34308], -2.0637),
  (325.0, [0.24792, 0.34655], -2.4681),
  (350.0, [0.25591, 0.34951], -2.9641),
  (375.0, [0.264, 0.352], -3.5814),
  (400.0, [0.27218, 0.35407], -4.3633),
  (425.0, [0.28039, 0.35577], -5.3762),
  (450.0, [0.28863, 0.35714], -6.7262),
  (475.0, [0.29685, 0.35823], -8.5955),
  (500.0, [0.30505, 0.35907], -11.324),
  (525.0, [0.3132, 0.35968], -15.628),
  (550.0, [0.32129, 0.36011], -23.325),
  (575.0, [0.32931, 0.36038], -40.77),
  (600.0, [0.33724, 0.36051], -116.45)
];
fn locus_dist(entry: &(f32, [f32;2], f32), p: [f32;2]) -> f32 {
  (p[1] - entry.1[1]) - entry.2 * (p[0] - entry.1[0]) }
fn interp(a: f32, b: f32, t: f32) -> f32 { a * (1.0 - t) + b * t }
pub fn whitepoint_to_temp_tint(white: [f32;3]) -> Option<(f32, f32)> {
  let denom = white[0] + 15.0*white[1] + 3.0*white[2];
  let uv = [4.0*white[0]/denom, 6.0*white[1]/denom];
  // `locus_dist` decreases along the table (positive at low mired, negative
  // at high mired), so the bracketing entry is the first with dist < 0,
  // matching upstream's `upper_bound` search. (Searching for >= 0 matched
  // entry 0 for every in-range white point and returned None.)
  let i = PLANCK_LOCUS.iter().position(|e| locus_dist(e, uv) < 0.0)?;
  if i == 0 { return None; }
  let (low, high) = (&PLANCK_LOCUS[i-1], &PLANCK_LOCUS[i]);
  let d_low = locus_dist(low, uv) / (1.0 + low.2*low.2).sqrt();
  let d_high = locus_dist(high, uv) / (1.0 + high.2*high.2).sqrt();
  let f = d_low / (d_low - d_high);
  let uv_temp = [interp(low.1[0], high.1[0], f), interp(low.1[1], high.1[1], f)];
  let dist = ((uv[0]-uv_temp[0]).powi(2) + (uv[1]-uv_temp[1]).powi(2)).sqrt();
  let abs_tint = dist * 3000.0;
  if abs_tint > 150.0 { return None; }
  Some((1e6 / interp(low.0, high.0, f),
        abs_tint * if uv[0] < uv_temp[0] { 1.0 } else { -1.0 })) }
pub fn whitepoint_from_temp_tint(temperature: f32, tint: f32) -> [f32;3] {
  let mired = (1e6 / temperature).clamp(PLANCK_LOCUS[0].0, PLANCK_LOCUS[30].0);
  let i = PLANCK_LOCUS.iter().position(|e| e.0 >= mired).unwrap_or(30).max(1);
  let (low, high) = (&PLANCK_LOCUS[i-1], &PLANCK_LOCUS[i]);
  let f = (mired - low.0) / (high.0 - low.0);
  let mut uv = [interp(low.1[0], high.1[0], f), interp(low.1[1], high.1[1], f)];
  let norm = |v: [f32;2]| { let l = (v[0]*v[0]+v[1]*v[1]).sqrt(); [v[0]/l, v[1]/l] };
  let iso = norm([interp(norm([1.0, low.2])[0], norm([1.0, high.2])[0], f),
                  interp(norm([1.0, low.2])[1], norm([1.0, high.2])[1], f)]);
  uv[0] -= iso[0] * tint / 3000.0; uv[1] -= iso[1] * tint / 3000.0;
  let denom = 2.0*uv[0] - 8.0*uv[1] + 4.0;
  let (x, y) = (3.0*uv[0]/denom, 2.0*uv[1]/denom);
  [x / y, 1.0, (1.0 - x - y) / y] }
/// Bradford chromatic adaptation matrix (column-major), operating on XYZ.
pub fn chromatic_adaption_matrix(from_xyz: [f32;3], to_xyz: [f32;3]) -> [[f32;3];3] {
  // Bradford XYZ->LMS, column-major
  let b = [[0.8951, -0.7502, 0.0389], [0.2664, 1.7135, -0.0685], [-0.1614, 0.0367, 1.0296]];
  let mul = |m: [[f32;3];3], v: [f32;3]| [0,1,2].map(|row|
    m[0][row]*v[0] + m[1][row]*v[1] + m[2][row]*v[2]);
  let from_lms = mul(b, from_xyz).map(|v| v / from_xyz[1]);
  let to_lms = mul(b, to_xyz).map(|v| v / to_xyz[1]);
  let scale = [to_lms[0]/from_lms[0], to_lms[1]/from_lms[1], to_lms[2]/from_lms[2]];
  // invert(b) * diag(scale) * b. Rows of invert(b) are cross products of
  // *columns* of b (row i of the inverse dots column j of b to delta_ij);
  // crossing rows instead inverts b transposed and does not even yield the
  // identity for scale == 1.
  let cross = |a: [f32;3], c: [f32;3]| [a[1]*c[2]-a[2]*c[1], a[2]*c[0]-a[0]*c[2], a[0]*c[1]-a[1]*c[0]];
  let det = b[0][0]*cross(b[1], b[2])[0] + b[0][1]*cross(b[1], b[2])[1]
          + b[0][2]*cross(b[1], b[2])[2];
  let inv_rows = [cross(b[1], b[2]), cross(b[2], b[0]), cross(b[0], b[1])];
  let mut out = [[0.0f32;3];3];
  for col in 0..3 { for row in 0..3 {
    out[col][row] = (0..3).map(|k| inv_rows[row][k]/det * scale[k] * b[col][k]).sum(); } }
  out }
#[cfg(test)] mod tests { use super::*;
 #[test] fn whitepoint() { let w = whitepoint_from_temp_tint(6500.0, 0.0);
   assert_eq!(w[1], 1.0); let (t, tint) = whitepoint_to_temp_tint(w).unwrap();
   assert!((t - 6500.0).abs() < 200.0); assert!(tint.abs() < 20.0);
   assert_eq!(interpolate4f([0.,0.,0.,0.],[1.,1.,1.,1.],0.5),[0.5;4]); } }
