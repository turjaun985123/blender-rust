// Rust equivalent of upstream Blender
// `source/blender/blenlib/intern/math_vector_inline.cc` (commit 7d892b4e).
// C out-parameters become `&mut [T; N]`; aliasing restrictions upstream
// (e.g. cross product output distinct from inputs) are enforced by borrowing.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_vector_inline.cc";
pub const ORIGINAL_LINES: u32 = 1103;
pub const STATUS: &str = "written";

fn zero<T: Copy, const N: usize>(r: &mut [T; N], v: T) { *r = [v; N]; }
fn copy<T: Copy, const N: usize>(r: &mut [T; N], a: &[T; N]) { *r = *a; }
fn add_assign<T: Copy + std::ops::Add<Output = T>, const N: usize>(r: &mut [T; N], a: &[T; N]) {
    for i in 0..N { r[i] = r[i] + a[i]; } }
fn sub_assign<T: Copy + std::ops::Sub<Output = T>, const N: usize>(r: &mut [T; N], a: &[T; N]) {
    for i in 0..N { r[i] = r[i] - a[i]; } }
fn mul_assign<T: Copy + std::ops::Mul<Output = T>, const N: usize>(r: &mut [T; N], a: &[T; N]) {
    for i in 0..N { r[i] = r[i] * a[i]; } }
fn bin<T: Copy, const N: usize>(r: &mut [T; N], a: &[T; N], b: &[T; N],
                                f: impl Fn(T, T) -> T) {
    // Read inputs first so r may alias a/b in the C sense is unnecessary here,
    // but component-wise evaluation is alias-safe regardless.
    for i in 0..N { r[i] = f(a[i], b[i]); } }
fn dot<T: Copy + std::ops::Mul<Output = T> + std::ops::Add<Output = T>, const N: usize>(
    a: &[T; N], b: &[T; N]) -> T {
    let mut s = a[0] * b[0];
    for i in 1..N { s = s + a[i] * b[i]; }
    s
}

/// Original: `zero_v2`.
pub fn zero_v2(r: &mut [f32; 2]) { zero(r, 0.0) }
/// Original: `copy_v2_v2`.
pub fn copy_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) { copy(r, a) }
/// Original: `copy_v2_fl`.
pub fn copy_v2_fl(r: &mut [f32; 2], f: f32) { zero(r, f) }
/// Original: `swap_v2_v2`.
pub fn swap_v2_v2(a: &mut [f32; 2], b: &mut [f32; 2]) { std::mem::swap(a, b) }
/// Original: `zero_v3`.
pub fn zero_v3(r: &mut [f32; 3]) { zero(r, 0.0) }
/// Original: `copy_v3_v3`.
pub fn copy_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) { copy(r, a) }
/// Original: `copy_v3_fl`.
pub fn copy_v3_fl(r: &mut [f32; 3], f: f32) { zero(r, f) }
/// Original: `swap_v3_v3`.
pub fn swap_v3_v3(a: &mut [f32; 3], b: &mut [f32; 3]) { std::mem::swap(a, b) }
/// Original: `zero_v4`.
pub fn zero_v4(r: &mut [f32; 4]) { zero(r, 0.0) }
/// Original: `copy_v4_v4`.
pub fn copy_v4_v4(r: &mut [f32; 4], a: &[f32; 4]) { copy(r, a) }
/// Original: `copy_v4_fl`.
pub fn copy_v4_fl(r: &mut [f32; 4], f: f32) { zero(r, f) }
/// Original: `swap_v4_v4`.
pub fn swap_v4_v4(a: &mut [f32; 4], b: &mut [f32; 4]) { std::mem::swap(a, b) }
/// Original: `copy_v3_v3_uchar`.
pub fn copy_v3_v3_uchar(r: &mut [u8; 3], a: &[u8; 3]) { copy(r, a) }
/// Original: `copy_v4_v4_uchar`.
pub fn copy_v4_v4_uchar(r: &mut [u8; 4], a: &[u8; 4]) { copy(r, a) }
/// Original: `copy_v2_v2_short`.
pub fn copy_v2_v2_short(r: &mut [i16; 2], a: &[i16; 2]) { copy(r, a) }
/// Original: `zero_v2_int`.
pub fn zero_v2_int(r: &mut [i32; 2]) { zero(r, 0) }
/// Original: `copy_v3_v3_short`.
pub fn copy_v3_v3_short(r: &mut [i16; 3], a: &[i16; 3]) { copy(r, a) }
/// Original: `zero_v3_int`.
pub fn zero_v3_int(r: &mut [i32; 3]) { zero(r, 0) }
/// Original: `copy_v2_v2_int`.
pub fn copy_v2_v2_int(r: &mut [i32; 2], a: &[i32; 2]) { copy(r, a) }
/// Original: `copy_v2_v2_db`.
pub fn copy_v2_v2_db(r: &mut [f64; 2], a: &[f64; 2]) { copy(r, a) }
/// Original: `copy_v3_v3_int`.
pub fn copy_v3_v3_int(r: &mut [i32; 3], a: &[i32; 3]) { copy(r, a) }
/// Original: `copy_v3_v3_db`.
pub fn copy_v3_v3_db(r: &mut [f64; 3], a: &[f64; 3]) { copy(r, a) }
/// Original: `copy_v4_v4_int`.
pub fn copy_v4_v4_int(r: &mut [i32; 4], a: &[i32; 4]) { copy(r, a) }
/// Original: `copy_v4_v4_db`.
pub fn copy_v4_v4_db(r: &mut [f64; 4], a: &[f64; 4]) { copy(r, a) }
/// Original: `copy_v2fl_v2i`.
pub fn copy_v2fl_v2i(r: &mut [f32; 2], a: &[i32; 2]) { *r = [a[0] as f32, a[1] as f32] }
/// Original: `copy_v3fl_v3db`.
pub fn copy_v3fl_v3db(r: &mut [f32; 3], a: &[f64; 3]) { *r = a.map(|v| v as f32) }
/// Original: `copy_v4fl_v4db`.
pub fn copy_v4fl_v4db(r: &mut [f32; 4], a: &[f64; 4]) { *r = a.map(|v| v as f32) }
/// Original: `copy_v2db_v2fl`.
pub fn copy_v2db_v2fl(r: &mut [f64; 2], a: &[f32; 2]) { *r = a.map(|v| v as f64) }
/// Original: `copy_v3db_v3fl`.
pub fn copy_v3db_v3fl(r: &mut [f64; 3], a: &[f32; 3]) { *r = a.map(|v| v as f64) }
/// Original: `copy_v2_fl2`.
pub fn copy_v2_fl2(v: &mut [f32; 2], x: f32, y: f32) { *v = [x, y] }
/// Original: `copy_v3_fl3`.
pub fn copy_v3_fl3(v: &mut [f32; 3], x: f32, y: f32, z: f32) { *v = [x, y, z] }
/// Original: `copy_v4_fl4`.
pub fn copy_v4_fl4(v: &mut [f32; 4], x: f32, y: f32, z: f32, w: f32) { *v = [x, y, z, w] }
/// Original: `add_v2_fl`.
pub fn add_v2_fl(r: &mut [f32; 2], f: f32) { for v in r.iter_mut() { *v += f; } }
/// Original: `add_v2_v2`.
pub fn add_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) { add_assign(r, a) }
/// Original: `add_v2_v2v2`.
pub fn add_v2_v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2]) { bin(r, a, b, |x, y| x + y) }
/// Original: `sub_v2_v2`.
pub fn sub_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) { sub_assign(r, a) }
/// Original: `sub_v2_v2v2`.
pub fn sub_v2_v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2]) { bin(r, a, b, |x, y| x - y) }
/// Original: `add_v3_fl`.
pub fn add_v3_fl(r: &mut [f32; 3], f: f32) { for v in r.iter_mut() { *v += f; } }
/// Original: `add_v3_v3`.
pub fn add_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) { add_assign(r, a) }
/// Original: `add_v3_v3v3`.
pub fn add_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) { bin(r, a, b, |x, y| x + y) }
/// Original: `sub_v3_v3`.
pub fn sub_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) { sub_assign(r, a) }
/// Original: `sub_v3_v3v3`.
pub fn sub_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) { bin(r, a, b, |x, y| x - y) }
/// Original: `add_v3_v3_db`.
pub fn add_v3_v3_db(r: &mut [f64; 3], a: &[f64; 3]) { add_assign(r, a) }
/// Original: `add_v3fl_v3fl_v3i`.
pub fn add_v3fl_v3fl_v3i(r: &mut [f32; 3], a: &[f32; 3], b: &[i32; 3]) { *r = [a[0] + b[0] as f32, a[1] + b[1] as f32, a[2] + b[2] as f32] }
/// Original: `add_v4_v4`.
pub fn add_v4_v4(r: &mut [f32; 4], a: &[f32; 4]) { add_assign(r, a) }
/// Original: `add_v3_uchar_clamped`.
pub fn add_v3_uchar_clamped(r: &mut [u8; 3], i: i32) { for v in r.iter_mut() { *v = (*v as i32 + i).clamp(0, 255) as u8; } }
/// Original: `sub_v2_v2v2_db`.
pub fn sub_v2_v2v2_db(r: &mut [f64; 2], a: &[f64; 2], b: &[f64; 2]) { bin(r, a, b, |x, y| x - y) }
/// Original: `sub_v2_v2v2_int`.
pub fn sub_v2_v2v2_int(r: &mut [i32; 2], a: &[i32; 2], b: &[i32; 2]) { bin(r, a, b, |x, y| x - y) }
/// Original: `sub_v3_v3v3_int`.
pub fn sub_v3_v3v3_int(r: &mut [i32; 3], a: &[i32; 3], b: &[i32; 3]) { bin(r, a, b, |x, y| x - y) }
/// Original: `sub_v3_v3v3_db`.
pub fn sub_v3_v3v3_db(r: &mut [f64; 3], a: &[f64; 3], b: &[f64; 3]) { bin(r, a, b, |x, y| x - y) }
/// Original: `sub_v2db_v2fl_v2fl`.
pub fn sub_v2db_v2fl_v2fl(r: &mut [f64; 2], a: &[f32; 2], b: &[f32; 2]) { *r = [a[0] as f64 - b[0] as f64, a[1] as f64 - b[1] as f64] }
/// Original: `sub_v3db_v3fl_v3fl`.
pub fn sub_v3db_v3fl_v3fl(r: &mut [f64; 3], a: &[f32; 3], b: &[f32; 3]) { *r = [a[0] as f64 - b[0] as f64, a[1] as f64 - b[1] as f64, a[2] as f64 - b[2] as f64] }
/// Original: `sub_v4_v4v4`.
pub fn sub_v4_v4v4(r: &mut [f32; 4], a: &[f32; 4], b: &[f32; 4]) { bin(r, a, b, |x, y| x - y) }
/// Original: `mul_v2_fl`.
pub fn mul_v2_fl(r: &mut [f32; 2], f: f32) { for v in r.iter_mut() { *v *= f; } }
/// Original: `mul_v2_v2fl`.
pub fn mul_v2_v2fl(r: &mut [f32; 2], a: &[f32; 2], f: f32) { *r = a.map(|v| v * f) }
/// Original: `mul_v3_fl`.
pub fn mul_v3_fl(r: &mut [f32; 3], f: f32) { for v in r.iter_mut() { *v *= f; } }
/// Original: `mul_v3_v3fl`.
pub fn mul_v3_v3fl(r: &mut [f32; 3], a: &[f32; 3], f: f32) { *r = a.map(|v| v * f) }
/// Original: `mul_v4_fl`.
pub fn mul_v4_fl(r: &mut [f32; 4], f: f32) { for v in r.iter_mut() { *v *= f; } }
/// Original: `mul_v4_v4fl`.
pub fn mul_v4_v4fl(r: &mut [f32; 4], a: &[f32; 4], f: f32) { *r = a.map(|v| v * f) }
/// Original: `mul_v2_v2`.
pub fn mul_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) { mul_assign(r, a) }
/// Original: `mul_v2_v2v2`.
pub fn mul_v2_v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2]) { bin(r, a, b, |x, y| x * y) }
/// Original: `madd_v2_v2fl`.
pub fn madd_v2_v2fl(r: &mut [f32; 2], a: &[f32; 2], f: f32) { for i in 0..2 { r[i] += a[i] * f; } }
/// Original: `madd_v2_v2v2fl`.
pub fn madd_v2_v2v2fl(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2], f: f32) { for i in 0..2 { r[i] = a[i] + b[i] * f; } }
/// Original: `mul_v3_v3`.
pub fn mul_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) { mul_assign(r, a) }
/// Original: `mul_v3_v3v3`.
pub fn mul_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) { bin(r, a, b, |x, y| x * y) }
/// Original: `madd_v3_v3fl`.
pub fn madd_v3_v3fl(r: &mut [f32; 3], a: &[f32; 3], f: f32) { for i in 0..3 { r[i] += a[i] * f; } }
/// Original: `madd_v3_v3v3fl`.
pub fn madd_v3_v3v3fl(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], f: f32) { for i in 0..3 { r[i] = a[i] + b[i] * f; } }
/// Original: `mul_v3db_db`.
pub fn mul_v3db_db(r: &mut [f64; 3], f: f64) { for v in r.iter_mut() { *v *= f; } }
/// Original: `mul_project_m4_v3_zfac`.
pub fn mul_project_m4_v3_zfac(mat: &[[f32; 4]; 4], co: &[f32; 3]) -> f32 { mat[0][3] * co[0] + mat[1][3] * co[1] + mat[2][3] * co[2] + mat[3][3] }
/// Original: `dot_m3_v3_row_x`.
pub fn dot_m3_v3_row_x(m: &[[f32; 3]; 3], a: &[f32; 3]) -> f32 { m[0][0] * a[0] + m[1][0] * a[1] + m[2][0] * a[2] }
/// Original: `dot_m4_v3_row_x`.
pub fn dot_m4_v3_row_x(m: &[[f32; 4]; 4], a: &[f32; 3]) -> f32 { m[0][0] * a[0] + m[1][0] * a[1] + m[2][0] * a[2] + m[3][0] }
/// Original: `dot_m3_v3_row_y`.
pub fn dot_m3_v3_row_y(m: &[[f32; 3]; 3], a: &[f32; 3]) -> f32 { m[0][1] * a[0] + m[1][1] * a[1] + m[2][1] * a[2] }
/// Original: `dot_m4_v3_row_y`.
pub fn dot_m4_v3_row_y(m: &[[f32; 4]; 4], a: &[f32; 3]) -> f32 { m[0][1] * a[0] + m[1][1] * a[1] + m[2][1] * a[2] + m[3][1] }
/// Original: `dot_m3_v3_row_z`.
pub fn dot_m3_v3_row_z(m: &[[f32; 3]; 3], a: &[f32; 3]) -> f32 { m[0][2] * a[0] + m[1][2] * a[1] + m[2][2] * a[2] }
/// Original: `dot_m4_v3_row_z`.
pub fn dot_m4_v3_row_z(m: &[[f32; 4]; 4], a: &[f32; 3]) -> f32 { m[0][2] * a[0] + m[1][2] * a[1] + m[2][2] * a[2] + m[3][2] }
/// Original: `madd_v3_v3v3v3`.
pub fn madd_v3_v3v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], c: &[f32; 3]) { for i in 0..3 { r[i] = a[i] + b[i] * c[i]; } }
/// Original: `madd_v3fl_v3fl_v3fl_v3i`.
pub fn madd_v3fl_v3fl_v3fl_v3i(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], c: &[i32; 3]) { for i in 0..3 { r[i] = a[i] + b[i] * c[i] as f32; } }
/// Original: `madd_v4_v4fl`.
pub fn madd_v4_v4fl(r: &mut [f32; 4], a: &[f32; 4], f: f32) { for i in 0..4 { r[i] += a[i] * f; } }
/// Original: `negate_v2`.
pub fn negate_v2(r: &mut [f32; 2]) { for v in r.iter_mut() { *v = -*v; } }
/// Original: `negate_v2_v2`.
pub fn negate_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) { *r = a.map(|v| -v) }
/// Original: `negate_v3`.
pub fn negate_v3(r: &mut [f32; 3]) { for v in r.iter_mut() { *v = -*v; } }
/// Original: `negate_v3_v3`.
pub fn negate_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) { *r = a.map(|v| -v) }
/// Original: `negate_v4`.
pub fn negate_v4(r: &mut [f32; 4]) { for v in r.iter_mut() { *v = -*v; } }
/// Original: `negate_v4_v4`.
pub fn negate_v4_v4(r: &mut [f32; 4], a: &[f32; 4]) { *r = a.map(|v| -v) }
/// Original: `negate_v3_db`.
pub fn negate_v3_db(r: &mut [f64; 3]) { for v in r.iter_mut() { *v = -*v; } }
/// Original: `invert_v2`.
pub fn invert_v2(r: &mut [f32; 2]) { debug_assert!(r.iter().all(|&v| v != 0.0)); for v in r.iter_mut() { *v = 1.0 / *v; } }
/// Original: `invert_v3`.
pub fn invert_v3(r: &mut [f32; 3]) { debug_assert!(r.iter().all(|&v| v != 0.0)); for v in r.iter_mut() { *v = 1.0 / *v; } }
/// Original: `invert_v3_safe`.
pub fn invert_v3_safe(r: &mut [f32; 3]) { for v in r.iter_mut() { if *v != 0.0 { *v = 1.0 / *v; } } }
/// Original: `dot_v2v2`.
pub fn dot_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 { dot(a, b) }
/// Original: `dot_v2v2_db`.
pub fn dot_v2v2_db(a: &[f64; 2], b: &[f64; 2]) -> f64 { dot(a, b) }
/// Original: `dot_v3v3`.
pub fn dot_v3v3(a: &[f32; 3], b: &[f32; 3]) -> f32 { dot(a, b) }
/// Original: `dot_v3v3v3`.
pub fn dot_v3v3v3(p: &[f32; 3], a: &[f32; 3], b: &[f32; 3]) -> f32 { let v1 = [a[0]-p[0], a[1]-p[1], a[2]-p[2]]; let v2 = [b[0]-p[0], b[1]-p[1], b[2]-p[2]]; if is_zero_v3(&v1) || is_zero_v3(&v2) { 0.0 } else { dot(&v1, &v2) } }
/// Original: `dot_v4v4`.
pub fn dot_v4v4(a: &[f32; 4], b: &[f32; 4]) -> f32 { dot(a, b) }
/// Original: `dot_v3db_v3fl`.
pub fn dot_v3db_v3fl(a: &[f64; 3], b: &[f32; 3]) -> f64 { a[0] * b[0] as f64 + a[1] * b[1] as f64 + a[2] * b[2] as f64 }
/// Original: `dot_v3v3_db`.
pub fn dot_v3v3_db(a: &[f64; 3], b: &[f64; 3]) -> f64 { dot(a, b) }
/// Original: `cross_v2v2`.
pub fn cross_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 { a[0] * b[1] - a[1] * b[0] }
/// Original: `cross_v2v2_db`.
pub fn cross_v2v2_db(a: &[f64; 2], b: &[f64; 2]) -> f64 { a[0] * b[1] - a[1] * b[0] }
/// Original: `cross_v3_v3v3`.
pub fn cross_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) { *r = [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
/// Original: `cross_v3_v3v3_db`.
pub fn cross_v3_v3v3_db(r: &mut [f64; 3], a: &[f64; 3], b: &[f64; 3]) { *r = [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
/// Original: `add_newell_cross_v3_v3v3`.
pub fn add_newell_cross_v3_v3v3(n: &mut [f32; 3], v_prev: &[f32; 3], v_curr: &[f32; 3]) { n[0] += (v_prev[1]-v_curr[1]) * (v_prev[2]+v_curr[2]); n[1] += (v_prev[2]-v_curr[2]) * (v_prev[0]+v_curr[0]); n[2] += (v_prev[0]-v_curr[0]) * (v_prev[1]+v_curr[1]); }
/// Original: `len_squared_v2`.
pub fn len_squared_v2(v: &[f32; 2]) -> f32 { dot(v, v) }
/// Original: `len_squared_v3`.
pub fn len_squared_v3(v: &[f32; 3]) -> f32 { dot(v, v) }
/// Original: `len_manhattan_v2`.
pub fn len_manhattan_v2(v: &[f32; 2]) -> f32 { v[0].abs() + v[1].abs() }
/// Original: `len_manhattan_v2_int`.
pub fn len_manhattan_v2_int(v: &[i32; 2]) -> i32 { v[0].abs() + v[1].abs() }
/// Original: `len_manhattan_v3`.
pub fn len_manhattan_v3(v: &[f32; 3]) -> f32 { v[0].abs() + v[1].abs() + v[2].abs() }
/// Original: `len_v2`.
pub fn len_v2(v: &[f32; 2]) -> f32 { dot(v, v).sqrt() }
/// Original: `len_v2_db`.
pub fn len_v2_db(v: &[f64; 2]) -> f64 { dot(v, v).sqrt() }
/// Original: `len_v2v2`.
pub fn len_v2v2(v1: &[f32; 2], v2: &[f32; 2]) -> f32 { let d = [v1[0]-v2[0], v1[1]-v2[1]]; dot(&d, &d).sqrt() }
/// Original: `len_v2v2_db`.
pub fn len_v2v2_db(v1: &[f64; 2], v2: &[f64; 2]) -> f64 { let d = [v1[0]-v2[0], v1[1]-v2[1]]; dot(&d, &d).sqrt() }
/// Original: `len_v2v2_int`.
pub fn len_v2v2_int(v1: &[i32; 2], v2: &[i32; 2]) -> f32 { let x = (v1[0]-v2[0]) as f32; let y = (v1[1]-v2[1]) as f32; (x*x+y*y).sqrt() }
/// Original: `len_v3`.
pub fn len_v3(a: &[f32; 3]) -> f32 { dot(a, a).sqrt() }
/// Original: `len_squared_v2v2`.
pub fn len_squared_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 { let mut d = [0.0; 2]; sub_v2_v2v2(&mut d, b, a); dot(&d, &d) }
/// Original: `len_squared_v3v3`.
pub fn len_squared_v3v3(a: &[f32; 3], b: &[f32; 3]) -> f32 { let mut d = [0.0; 3]; sub_v3_v3v3(&mut d, b, a); dot(&d, &d) }
/// Original: `len_squared_v4v4`.
pub fn len_squared_v4v4(a: &[f32; 4], b: &[f32; 4]) -> f32 { let d = [b[0]-a[0], b[1]-a[1], b[2]-a[2], b[3]-a[3]]; dot(&d, &d) }
/// Original: `len_manhattan_v2v2`.
pub fn len_manhattan_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 { let d = [b[0]-a[0], b[1]-a[1]]; len_manhattan_v2(&d) }
/// Original: `len_manhattan_v2v2_int`.
pub fn len_manhattan_v2v2_int(a: &[i32; 2], b: &[i32; 2]) -> i32 { let d = [b[0]-a[0], b[1]-a[1]]; len_manhattan_v2_int(&d) }
/// Original: `len_v3v3`.
pub fn len_v3v3(a: &[f32; 3], b: &[f32; 3]) -> f32 { let d = [b[0]-a[0], b[1]-a[1], b[2]-a[2]]; len_v3(&d) }
/// Original: `len_v4`.
pub fn len_v4(a: &[f32; 4]) -> f32 { dot(a, a).sqrt() }
/// Original: `len_v4v4`.
pub fn len_v4v4(a: &[f32; 4], b: &[f32; 4]) -> f32 { let d = [b[0]-a[0], b[1]-a[1], b[2]-a[2], b[3]-a[3]]; len_v4(&d) }
/// Original: `normalize_v2_v2_length`.
pub fn normalize_v2_v2_length(r: &mut [f32; 2], a: &[f32; 2], unit_length: f32) -> f32 { let d = dot(a, a); if d > 1.0e-35 { let len = d.sqrt(); *r = a.map(|v| v * unit_length / len); len } else { *r = [0.0; 2]; 0.0 } }
/// Original: `normalize_v2_v2`.
pub fn normalize_v2_v2(r: &mut [f32; 2], a: &[f32; 2]) -> f32 { normalize_v2_v2_length(r, a, 1.0) }
/// Original: `normalize_v2`.
pub fn normalize_v2(n: &mut [f32; 2]) -> f32 { let a = *n; normalize_v2_v2(n, &a) }
/// Original: `normalize_v2_length`.
pub fn normalize_v2_length(n: &mut [f32; 2], unit_length: f32) -> f32 { let a = *n; normalize_v2_v2_length(n, &a, unit_length) }
/// Original: `normalize_v3_v3_length`.
pub fn normalize_v3_v3_length(r: &mut [f32; 3], a: &[f32; 3], unit_length: f32) -> f32 { let d = dot(a, a); if d > 1.0e-35 { let len = d.sqrt(); *r = a.map(|v| v * unit_length / len); len } else { *r = [0.0; 3]; 0.0 } }
/// Original: `normalize_v3_v3`.
pub fn normalize_v3_v3(r: &mut [f32; 3], a: &[f32; 3]) -> f32 { normalize_v3_v3_length(r, a, 1.0) }
/// Original: `normalize_v3_length_db`.
pub fn normalize_v3_length_db(n: &mut [f64; 3], unit_length: f64) -> f64 { let d = dot(n, n); if d > 1.0e-35 { let len = d.sqrt(); for v in n.iter_mut() { *v = *v * unit_length / len; } len } else { *n = [0.0; 3]; 0.0 } }
/// Original: `normalize_v3_db`.
pub fn normalize_v3_db(n: &mut [f64; 3]) -> f64 { normalize_v3_length_db(n, 1.0) }
/// Original: `normalize_v3_length`.
pub fn normalize_v3_length(n: &mut [f32; 3], unit_length: f32) -> f32 { let a = *n; normalize_v3_v3_length(n, &a, unit_length) }
/// Original: `normalize_v3`.
pub fn normalize_v3(n: &mut [f32; 3]) -> f32 { let a = *n; normalize_v3_v3(n, &a) }
/// Original: `normal_short_to_float_v3`.
pub fn normal_short_to_float_v3(out: &mut [f32; 3], inp: &[i16; 3]) { *out = inp.map(|v| v as f32 / 32767.0) }
/// Original: `normal_float_to_short_v3`.
pub fn normal_float_to_short_v3(out: &mut [i16; 3], inp: &[f32; 3]) { *out = inp.map(|v| (v * 32767.0) as i16) }
/// Original: `is_zero_v2`.
pub fn is_zero_v2(v: &[f32; 2]) -> bool { v.iter().all(|&x| x == 0.0) }
/// Original: `is_finite_v2`.
pub fn is_finite_v2(v: &[f32; 2]) -> bool { v.iter().all(|x| x.is_finite()) }
/// Original: `equals_v2v2`.
pub fn equals_v2v2(v1: &[f32; 2], v2: &[f32; 2]) -> bool { v1 == v2 }
/// Original: `compare_v2v2`.
pub fn compare_v2v2(v1: &[f32; 2], v2: &[f32; 2], limit: f32) -> bool { (0..2).all(|i| (v1[i] - v2[i]).abs() <= limit) }
/// Original: `clamp_v2`.
pub fn clamp_v2(vec: &mut [f32; 2], min: f32, max: f32) { for v in vec.iter_mut() { *v = v.clamp(min, max); } }
/// Original: `is_zero_v3`.
pub fn is_zero_v3(v: &[f32; 3]) -> bool { v.iter().all(|&x| x == 0.0) }
/// Original: `is_finite_v3`.
pub fn is_finite_v3(v: &[f32; 3]) -> bool { v.iter().all(|x| x.is_finite()) }
/// Original: `equals_v3v3`.
pub fn equals_v3v3(v1: &[f32; 3], v2: &[f32; 3]) -> bool { v1 == v2 }
/// Original: `compare_v3v3`.
pub fn compare_v3v3(v1: &[f32; 3], v2: &[f32; 3], limit: f32) -> bool { (0..3).all(|i| (v1[i] - v2[i]).abs() <= limit) }
/// Original: `clamp_v3`.
pub fn clamp_v3(vec: &mut [f32; 3], min: f32, max: f32) { for v in vec.iter_mut() { *v = v.clamp(min, max); } }
/// Original: `is_zero_v4`.
pub fn is_zero_v4(v: &[f32; 4]) -> bool { v.iter().all(|&x| x == 0.0) }
/// Original: `is_finite_v4`.
pub fn is_finite_v4(v: &[f32; 4]) -> bool { v.iter().all(|x| x.is_finite()) }
/// Original: `equals_v4v4`.
pub fn equals_v4v4(v1: &[f32; 4], v2: &[f32; 4]) -> bool { v1 == v2 }
/// Original: `compare_v4v4`.
pub fn compare_v4v4(v1: &[f32; 4], v2: &[f32; 4], limit: f32) -> bool { (0..4).all(|i| (v1[i] - v2[i]).abs() <= limit) }
/// Original: `clamp_v4`.
pub fn clamp_v4(vec: &mut [f32; 4], min: f32, max: f32) { for v in vec.iter_mut() { *v = v.clamp(min, max); } }
/// Original: `is_one_v3`.
pub fn is_one_v3(v: &[f32; 3]) -> bool { v.iter().all(|&x| x == 1.0) }
/// Original: `equals_v4v4_int`.
pub fn equals_v4v4_int(v1: &[i32; 4], v2: &[i32; 4]) -> bool { v1 == v2 }
/// Original: `compare_len_v3v3`.
pub fn compare_len_v3v3(v1: &[f32; 3], v2: &[f32; 3], limit: f32) -> bool { let d = [v1[0]-v2[0], v1[1]-v2[1], v1[2]-v2[2]]; dot(&d, &d) <= limit * limit }
/// Original: `compare_size_v3v3`.
pub fn compare_size_v3v3(v1: &[f32; 3], v2: &[f32; 3], limit: f32) -> bool { (0..3).all(|i| if v2[i] == 0.0 { v1[i] == v2[i] } else { (v1[i] / v2[i] - 1.0).abs() <= limit }) }
/// Original: `line_point_side_v2`.
pub fn line_point_side_v2(l1: &[f32; 2], l2: &[f32; 2], pt: &[f32; 2]) -> f32 { (l1[0]-pt[0]) * (l2[1]-pt[1]) - (l2[0]-pt[0]) * (l1[1]-pt[1]) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basics() {
        let mut a = [1.0, 2.0, 3.0];
        let b = [4.0, 5.0, 6.0];
        assert_eq!(dot_v3v3(&a, &b), 32.0);
        let mut c = [0.0; 3];
        cross_v3_v3v3(&mut c, &[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0]);
        assert_eq!(c, [0.0, 0.0, 1.0]);
        assert_eq!(normalize_v3(&mut a), 14.0f32.sqrt());
        assert!((len_v3(&a) - 1.0).abs() < 1e-6);
        let mut z = [0.0, 0.0];
        assert_eq!(normalize_v2(&mut z), 0.0);
        assert!(compare_v3v3(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.1], 0.2));
        // Upstream formula: (l1-pt) x (l2-pt) style determinant
        // (l1[0]-pt[0])*(l2[1]-pt[1]) - (l2[0]-pt[0])*(l1[1]-pt[1])
        // = (-0.5)(-1) - (0.5)(-1) = 1.0 for a point above the +x segment.
        // (Implementation already matched upstream; -1.0 was wrong.)
        assert_eq!(line_point_side_v2(&[0.0, 0.0], &[1.0, 0.0], &[0.5, 1.0]), 1.0);
    }
}

