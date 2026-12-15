//! Rust equivalent of upstream Blender `source/blender/blenlib/intern/math_vector.cc`
//! (commit 7d892b4e). Out-parameters become `&mut [f32; N]` / slices.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_vector.cc";
pub const ORIGINAL_LINES: u32 = 1034;
pub const STATUS: &str = "written";

fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn sub<const N: usize>(a: &[f32; N], b: &[f32; N]) -> [f32; N] {
    let mut out = [0.0; N];
    for i in 0..N { out[i] = a[i] - b[i]; }
    out
}
fn normalize<const N: usize>(v: &mut [f32; N]) -> f32 {
    let d = dot(v, v);
    if d > 1.0e-35 {
        let len = d.sqrt();
        for x in v.iter_mut() { *x /= len; }
        len
    } else { *v = [0.0; N]; 0.0 }
}
fn normalized<const N: usize>(a: &[f32; N]) -> [f32; N] { let mut v = *a; normalize(&mut v); v }
fn interp<const N: usize>(r: &mut [f32; N], a: &[f32; N], b: &[f32; N], t: f32) {
    let s = 1.0 - t;
    for i in 0..N { r[i] = s * a[i] + t * b[i]; }
}
fn weighted<const N: usize, const M: usize>(r: &mut [f32; N], vs: &[[f32; N]; M], w: &[f32; M]) {
    for i in 0..N { r[i] = (0..M).map(|k| vs[k][i] * w[k]).sum(); }
}
fn safe_asin(x: f32) -> f32 { x.clamp(-1.0, 1.0).asin() }
fn interp_dot_slerp(t: f32, cosom: f32) -> [f32; 2] {
    let eps = 1e-4f32;
    let abs_cosom = cosom.abs();
    let mut w = if abs_cosom < 1.0 - eps {
        let omega = abs_cosom.acos();
        let sinom = omega.sin();
        [((1.0 - t) * omega).sin() / sinom, (t * omega).sin() / sinom]
    } else { [1.0 - t, t] };
    if cosom < 0.0 { w[0] = -w[0]; }
    w
}

/// Original: `interp_v2_v2v2`.
pub fn interp_v2_v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2], t: f32) { interp(r, a, b, t) }
/// Original: `interp_v2_v2v2v2` (barycentric weights).
pub fn interp_v2_v2v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2], c: &[f32; 2], t: &[f32; 3]) {
    weighted(r, &[*a, *b, *c], t) }
/// Original: `interp_v3_v3v3`.
pub fn interp_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], t: f32) { interp(r, a, b, t) }
/// Original: `interp_v4_v4v4`.
pub fn interp_v4_v4v4(r: &mut [f32; 4], a: &[f32; 4], b: &[f32; 4], t: f32) { interp(r, a, b, t) }
/// Original: `interp_v3_v3v3_slerp` (unit inputs; false for direct opposites).
pub fn interp_v3_v3v3_slerp(target: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], t: f32) -> bool {
    let cosom = dot(a, b);
    if cosom < -1.0 + f32::EPSILON { return false; }
    let w = interp_dot_slerp(t, cosom);
    for i in 0..3 { target[i] = w[0] * a[i] + w[1] * b[i]; }
    true
}
/// Original: `interp_v3_v3v3_slerp_safe`.
pub fn interp_v3_v3v3_slerp_safe(target: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], t: f32) {
    if !interp_v3_v3v3_slerp(target, a, b, t) {
        let mut ortho = [0.0; 3];
        ortho_v3_v3(&mut ortho, a);
        normalize(&mut ortho);
        if t < 0.5 {
            if !interp_v3_v3v3_slerp(target, a, &ortho, t * 2.0) { *target = *a; }
        } else if !interp_v3_v3v3_slerp(target, &ortho, b, (t - 0.5) * 2.0) {
            *target = *b;
        }
    }
}
/// Original: `interp_v2_v2v2v2v2_cubic` (de Casteljau).
pub fn interp_v2_v2v2v2v2_cubic(p: &mut [f32; 2], v1: &[f32; 2], v2: &[f32; 2],
                                v3: &[f32; 2], v4: &[f32; 2], u: f32) {
    let (mut q0, mut q1, mut q2, mut r0, mut r1) = ([0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]);
    interp_v2_v2v2(&mut q0, v1, v2, u);
    interp_v2_v2v2(&mut q1, v2, v3, u);
    interp_v2_v2v2(&mut q2, v3, v4, u);
    interp_v2_v2v2(&mut r0, &q0, &q1, u);
    interp_v2_v2v2(&mut r1, &q1, &q2, u);
    interp_v2_v2v2(p, &r0, &r1, u);
}
/// Original: `interp_v3_v3v3v3`.
pub fn interp_v3_v3v3v3(p: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3], w: &[f32; 3]) {
    weighted(p, &[*v1, *v2, *v3], w) }
/// Original: `interp_v3_v3v3v3v3`.
pub fn interp_v3_v3v3v3v3(p: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3],
                          v4: &[f32; 3], w: &[f32; 4]) { weighted(p, &[*v1, *v2, *v3, *v4], w) }
/// Original: `interp_v4_v4v4v4`.
pub fn interp_v4_v4v4v4(p: &mut [f32; 4], v1: &[f32; 4], v2: &[f32; 4], v3: &[f32; 4], w: &[f32; 3]) {
    weighted(p, &[*v1, *v2, *v3], w) }
/// Original: `interp_v4_v4v4v4v4`.
pub fn interp_v4_v4v4v4v4(p: &mut [f32; 4], v1: &[f32; 4], v2: &[f32; 4], v3: &[f32; 4],
                          v4: &[f32; 4], w: &[f32; 4]) { weighted(p, &[*v1, *v2, *v3, *v4], w) }
/// Original: `interp_v3_v3v3v3_uv`.
pub fn interp_v3_v3v3v3_uv(p: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3], uv: &[f32; 2]) {
    for i in 0..3 { p[i] = v1[i] + (v2[i] - v1[i]) * uv[0] + (v3[i] - v1[i]) * uv[1]; } }
/// Original: `interp_v3_v3v3_uchar`.
pub fn interp_v3_v3v3_uchar(target: &mut [u8; 3], a: &[u8; 3], b: &[u8; 3], t: f32) {
    let s = 1.0 - t;
    for i in 0..3 { target[i] = (s * a[i] as f32 + t * b[i] as f32).floor() as u8; }
}
fn mid<const N: usize, const M: usize>(r: &mut [f32; N], vs: &[[f32; N]; M]) {
    for i in 0..N { r[i] = vs.iter().map(|v| v[i]).sum::<f32>() / M as f32; } }
/// Original: `mid_v3_v3v3`.
pub fn mid_v3_v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) { mid(r, &[*a, *b]) }
/// Original: `mid_v2_v2v2`.
pub fn mid_v2_v2v2(r: &mut [f32; 2], a: &[f32; 2], b: &[f32; 2]) { mid(r, &[*a, *b]) }
/// Original: `mid_v2_v2v2v2`.
pub fn mid_v2_v2v2v2(v: &mut [f32; 2], v1: &[f32; 2], v2: &[f32; 2], v3: &[f32; 2]) {
    mid(v, &[*v1, *v2, *v3]) }
/// Original: `mid_v3_v3v3v3`.
pub fn mid_v3_v3v3v3(v: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3]) {
    mid(v, &[*v1, *v2, *v3]) }
/// Original: `mid_v3_v3v3v3v3`.
pub fn mid_v3_v3v3v3v3(v: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3], v4: &[f32; 3]) {
    mid(v, &[*v1, *v2, *v3, *v4]) }
/// Original: `mid_v3_v3_array`.
pub fn mid_v3_v3_array(r: &mut [f32; 3], vec_arr: &[[f32; 3]]) {
    let factor = 1.0 / vec_arr.len() as f32;
    *r = [0.0; 3];
    for v in vec_arr { for i in 0..3 { r[i] += v[i] * factor; } }
}
/// Original: `mid_v3_v3v3_angle_weighted` (unit inputs).
pub fn mid_v3_v3v3_angle_weighted(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3]) {
    for i in 0..3 { r[i] = a[i] + b[i]; }
    let angle = (2.0 / std::f32::consts::PI * 2.0) * (normalize(r) / 2.0).acos();
    for x in r.iter_mut() { *x *= angle; }
}

/// Original: `angle_normalized_v3v3`.
pub fn angle_normalized_v3v3(v1: &[f32; 3], v2: &[f32; 3]) -> f32 {
    if dot(v1, v2) >= 0.0 {
        2.0 * safe_asin(dot(&sub(v1, v2), &sub(v1, v2)).sqrt() / 2.0)
    } else {
        let n = v2.map(|x| -x);
        std::f32::consts::PI - 2.0 * safe_asin(dot(&sub(v1, &n), &sub(v1, &n)).sqrt() / 2.0)
    }
}
/// Original: `angle_normalized_v2v2`.
pub fn angle_normalized_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 {
    if dot(a, b) >= 0.0 {
        2.0 * safe_asin(dot(&sub(a, b), &sub(a, b)).sqrt() / 2.0)
    } else {
        let n = b.map(|x| -x);
        std::f32::consts::PI - 2.0 * safe_asin(dot(&sub(a, &n), &sub(a, &n)).sqrt() / 2.0)
    }
}
/// Original: `angle_v3v3v3` (angle at b).
pub fn angle_v3v3v3(a: &[f32; 3], b: &[f32; 3], c: &[f32; 3]) -> f32 {
    angle_normalized_v3v3(&normalized(&sub(b, a)), &normalized(&sub(b, c))) }
/// Original: `cos_v3v3v3`.
pub fn cos_v3v3v3(p1: &[f32; 3], p2: &[f32; 3], p3: &[f32; 3]) -> f32 {
    dot(&normalized(&sub(p2, p1)), &normalized(&sub(p2, p3))) }
/// Original: `angle_v3v3`.
pub fn angle_v3v3(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    angle_normalized_v3v3(&normalized(a), &normalized(b)) }
/// Original: `angle_v2v2v2`.
pub fn angle_v2v2v2(a: &[f32; 2], b: &[f32; 2], c: &[f32; 2]) -> f32 {
    angle_normalized_v2v2(&normalized(&sub(b, a)), &normalized(&sub(b, c))) }
/// Original: `cos_v2v2v2`.
pub fn cos_v2v2v2(p1: &[f32; 2], p2: &[f32; 2], p3: &[f32; 2]) -> f32 {
    dot(&normalized(&sub(p2, p1)), &normalized(&sub(p2, p3))) }
/// Original: `angle_v2v2`.
pub fn angle_v2v2(a: &[f32; 2], b: &[f32; 2]) -> f32 {
    angle_normalized_v2v2(&normalized(a), &normalized(b)) }
/// Original: `angle_signed_v2v2`.
pub fn angle_signed_v2v2(v1: &[f32; 2], v2: &[f32; 2]) -> f32 {
    (v1[1] * v2[0] - v1[0] * v2[1]).atan2(dot(v1, v2)) }
/// Original: `angle_on_axis_v3v3_v3`.
pub fn angle_on_axis_v3v3_v3(v1: &[f32; 3], v2: &[f32; 3], axis: &[f32; 3]) -> f32 {
    let (mut p1, mut p2) = ([0.0; 3], [0.0; 3]);
    project_plane_normalized_v3_v3v3(&mut p1, v1, axis);
    project_plane_normalized_v3_v3v3(&mut p2, v2, axis);
    angle_v3v3(&p1, &p2)
}
/// Original: `angle_signed_on_axis_v3v3_v3`.
pub fn angle_signed_on_axis_v3v3_v3(v1: &[f32; 3], v2: &[f32; 3], axis: &[f32; 3]) -> f32 {
    let (mut p1, mut p2) = ([0.0; 3], [0.0; 3]);
    project_plane_normalized_v3_v3v3(&mut p1, v1, axis);
    project_plane_normalized_v3_v3v3(&mut p2, v2, axis);
    let mut angle = angle_v3v3(&p1, &p2);
    let tproj = cross(&p2, &p1);
    if dot(&tproj, axis) < 0.0 { angle = std::f32::consts::TAU - angle; }
    angle
}
/// Original: `angle_on_axis_v3v3v3_v3`.
pub fn angle_on_axis_v3v3v3_v3(v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3], axis: &[f32; 3]) -> f32 {
    angle_on_axis_v3v3_v3(&sub(v1, v2), &sub(v3, v2), axis) }
/// Original: `angle_signed_on_axis_v3v3v3_v3`.
pub fn angle_signed_on_axis_v3v3v3_v3(v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3],
                                      axis: &[f32; 3]) -> f32 {
    angle_signed_on_axis_v3v3_v3(&sub(v1, v2), &sub(v3, v2), axis) }
fn cross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
/// Original: `angle_tri_v3`.
pub fn angle_tri_v3(angles: &mut [f32; 3], v1: &[f32; 3], v2: &[f32; 3], v3: &[f32; 3]) {
    let ed1 = normalized(&sub(v3, v1));
    let ed2 = normalized(&sub(v1, v2));
    let ed3 = normalized(&sub(v2, v3));
    angles[0] = std::f32::consts::PI - angle_normalized_v3v3(&ed1, &ed2);
    angles[1] = std::f32::consts::PI - angle_normalized_v3v3(&ed2, &ed3);
    angles[2] = std::f32::consts::PI - (angles[0] + angles[1]);
}
/// Original: `angle_quad_v3`.
pub fn angle_quad_v3(angles: &mut [f32; 4], v1: &[f32; 3], v2: &[f32; 3],
                     v3: &[f32; 3], v4: &[f32; 3]) {
    let ed = [normalized(&sub(v4, v1)), normalized(&sub(v1, v2)),
              normalized(&sub(v2, v3)), normalized(&sub(v3, v4))];
    for i in 0..4 {
        angles[i] = std::f32::consts::PI - angle_normalized_v3v3(&ed[i], &ed[(i + 1) % 4]);
    }
}
/// Original: `angle_poly_v3`.
pub fn angle_poly_v3(angles: &mut [f32], verts: &[[f32; 3]]) {
    let len = verts.len();
    let mut vec = [[0.0; 3]; 3];
    vec[2] = normalized(&sub(&verts[len - 1], &verts[0]));
    for i in 0..len {
        vec[i % 3] = normalized(&sub(&verts[i % len], &verts[(i + 1) % len]));
        angles[i] = std::f32::consts::PI
            - angle_normalized_v3v3(&vec[(i + 2) % 3], &vec[i % 3]);
    }
}

/// Original: `project_v2_v2v2`.
pub fn project_v2_v2v2(out: &mut [f32; 2], p: &[f32; 2], v_proj: &[f32; 2]) {
    if v_proj.iter().all(|&x| x == 0.0) { *out = [0.0; 2]; return; }
    let mul = dot(p, v_proj) / dot(v_proj, v_proj);
    *out = v_proj.map(|x| x * mul);
}
/// Original: `project_v3_v3v3`.
pub fn project_v3_v3v3(out: &mut [f32; 3], p: &[f32; 3], v_proj: &[f32; 3]) {
    if v_proj.iter().all(|&x| x == 0.0) { *out = [0.0; 3]; return; }
    let mul = dot(p, v_proj) / dot(v_proj, v_proj);
    *out = v_proj.map(|x| x * mul);
}
/// Original: `project_v2_v2v2_normalized`.
pub fn project_v2_v2v2_normalized(out: &mut [f32; 2], p: &[f32; 2], v_proj: &[f32; 2]) {
    let mul = dot(p, v_proj);
    *out = v_proj.map(|x| x * mul);
}
/// Original: `project_v3_v3v3_normalized`.
pub fn project_v3_v3v3_normalized(out: &mut [f32; 3], p: &[f32; 3], v_proj: &[f32; 3]) {
    let mul = dot(p, v_proj);
    *out = v_proj.map(|x| x * mul);
}
/// Original: `project_plane_v3_v3v3`.
pub fn project_plane_v3_v3v3(out: &mut [f32; 3], p: &[f32; 3], v_plane: &[f32; 3]) {
    let mul = dot(p, v_plane) / dot(v_plane, v_plane);
    for i in 0..3 { out[i] = p[i] - v_plane[i] * mul; }
}
/// Original: `project_plane_normalized_v3_v3v3`.
pub fn project_plane_normalized_v3_v3v3(out: &mut [f32; 3], p: &[f32; 3], v_plane: &[f32; 3]) {
    let mul = dot(p, v_plane);
    for i in 0..3 { out[i] = p[i] - v_plane[i] * mul; }
}
/// Original: `project_v3_plane` (projects `out` in place onto the plane).
pub fn project_v3_plane(out: &mut [f32; 3], plane_no: &[f32; 3], plane_co: &[f32; 3]) {
    let vector = sub(out, plane_co);
    let mul = dot(&vector, plane_no) / dot(plane_no, plane_no);
    for i in 0..3 { out[i] -= plane_no[i] * mul; }
}
/// Original: `bisect_v3_v3v3v3`.
pub fn bisect_v3_v3v3v3(r: &mut [f32; 3], a: &[f32; 3], b: &[f32; 3], c: &[f32; 3]) {
    let d12 = normalized(&sub(b, a));
    let d23 = normalized(&sub(c, b));
    for i in 0..3 { r[i] = d12[i] + d23[i]; }
    normalize(r);
}
/// Original: `reflect_v3_v3v3` (unit normal).
pub fn reflect_v3_v3v3(out: &mut [f32; 3], v: &[f32; 3], normal: &[f32; 3]) {
    let dot2 = 2.0 * dot(v, normal);
    for i in 0..3 { out[i] = v[i] - normal[i] * dot2; }
}
/// Original: `ortho_basis_v3v3_v3`.
pub fn ortho_basis_v3v3_v3(r_n1: &mut [f32; 3], r_n2: &mut [f32; 3], n: &[f32; 3]) {
    let f = n[0] * n[0] + n[1] * n[1];
    if f > f32::EPSILON {
        let d = 1.0 / f.sqrt();
        *r_n1 = [n[1] * d, -n[0] * d, 0.0];
        *r_n2 = [-n[2] * r_n1[1], n[2] * r_n1[0], n[0] * r_n1[1] - n[1] * r_n1[0]];
    } else {
        *r_n1 = [if n[2] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0];
        *r_n2 = [0.0, 1.0, 0.0];
    }
}
fn dominant_axis(v: &[f32; 3]) -> usize {
    let b = v.map(|x| x.abs());
    if b[0] > b[1] { if b[0] > b[2] { 0 } else { 2 } }
    else if b[1] > b[2] { 1 } else { 2 }
}
/// Original: `ortho_v3_v3`.
pub fn ortho_v3_v3(out: &mut [f32; 3], v: &[f32; 3]) {
    *out = match dominant_axis(v) {
        0 => [-v[1] - v[2], v[0], v[0]],
        1 => [v[1], -v[0] - v[2], v[1]],
        _ => [v[2], v[2], -v[0] - v[1]],
    };
}
/// Original: `ortho_v2_v2`.
pub fn ortho_v2_v2(out: &mut [f32; 2], v: &[f32; 2]) { *out = [-v[1], v[0]]; }
/// Original: `rotate_v2_v2fl`.
pub fn rotate_v2_v2fl(r: &mut [f32; 2], p: &[f32; 2], angle: f32) {
    let (co, si) = (angle.cos(), angle.sin());
    *r = [co * p[0] - si * p[1], si * p[0] + co * p[1]];
}
/// Original: `rotate_normalized_v3_v3v3fl` (Rodrigues, unit axis).
pub fn rotate_normalized_v3_v3v3fl(out: &mut [f32; 3], p: &[f32; 3], axis: &[f32; 3], angle: f32) {
    let (c, s) = (angle.cos(), angle.sin());
    let t = 1.0 - c;
    out[0] = (c + t * axis[0] * axis[0]) * p[0]
        + (t * axis[0] * axis[1] - axis[2] * s) * p[1]
        + (t * axis[0] * axis[2] + axis[1] * s) * p[2];
    out[1] = (t * axis[0] * axis[1] + axis[2] * s) * p[0]
        + (c + t * axis[1] * axis[1]) * p[1]
        + (t * axis[1] * axis[2] - axis[0] * s) * p[2];
    out[2] = (t * axis[0] * axis[2] - axis[1] * s) * p[0]
        + (t * axis[1] * axis[2] + axis[0] * s) * p[1]
        + (c + t * axis[2] * axis[2]) * p[2];
}
/// Original: `rotate_v3_v3v3fl`.
pub fn rotate_v3_v3v3fl(r: &mut [f32; 3], p: &[f32; 3], axis: &[f32; 3], angle: f32) {
    let axis_n = normalized(axis);
    rotate_normalized_v3_v3v3fl(r, p, &axis_n, angle);
}
/// Original: `print_v2`.
pub fn print_v2(s: &str, v: &[f32; 2]) { println!("{s}: {:.8} {:.8}", v[0], v[1]); }
/// Original: `print_v3`.
pub fn print_v3(s: &str, v: &[f32; 3]) { println!("{s}: {:.8} {:.8} {:.8}", v[0], v[1], v[2]); }
/// Original: `print_v4`.
pub fn print_v4(s: &str, v: &[f32; 4]) {
    println!("{s}: {:.8} {:.8} {:.8} {:.8}", v[0], v[1], v[2], v[3]); }
/// Original: `print_vn`.
pub fn print_vn(s: &str, v: &[f32]) {
    print!("{s}[{}]:", v.len());
    for x in v { print!(" {x:.8}"); }
    println!();
}
fn minmax<const N: usize>(min: &mut [f32; N], max: &mut [f32; N], vec: &[f32; N]) {
    for i in 0..N { min[i] = min[i].min(vec[i]); max[i] = max[i].max(vec[i]); } }
/// Original: `minmax_v4v4_v4`.
pub fn minmax_v4v4_v4(min: &mut [f32; 4], max: &mut [f32; 4], vec: &[f32; 4]) { minmax(min, max, vec) }
/// Original: `minmax_v3v3_v3`.
pub fn minmax_v3v3_v3(min: &mut [f32; 3], max: &mut [f32; 3], vec: &[f32; 3]) { minmax(min, max, vec) }
/// Original: `minmax_v2v2_v2`.
pub fn minmax_v2v2_v2(min: &mut [f32; 2], max: &mut [f32; 2], vec: &[f32; 2]) { minmax(min, max, vec) }
/// Original: `dist_ensure_v3_v3fl`.
pub fn dist_ensure_v3_v3fl(v1: &mut [f32; 3], v2: &[f32; 3], dist: f32) {
    if v1 != v2 {
        let nor = normalized(&sub(v1, v2));
        for i in 0..3 { v1[i] = v2[i] + nor[i] * dist; }
    }
}
/// Original: `dist_ensure_v2_v2fl`.
pub fn dist_ensure_v2_v2fl(v1: &mut [f32; 2], v2: &[f32; 2], dist: f32) {
    if v1 != v2 {
        let nor = normalized(&sub(v1, v2));
        for i in 0..2 { v1[i] = v2[i] + nor[i] * dist; }
    }
}
/// Original: `axis_sort_v3` — axis indices sorted ascending by value
/// (upstream expects `r_axis_order` pre-initialized to 0,1,2).
pub fn axis_sort_v3(axis_values: &[f32; 3], r_axis_order: &mut [i32; 3]) {
    let mut v = *axis_values;
    let mut swap_axis = |v: &mut [f32; 3], order: &mut [i32; 3], a: usize, b: usize| {
        v.swap(a, b);
        order.swap(a, b);
    };
    if v[0] < v[1] {
        if v[2] < v[0] { swap_axis(&mut v, r_axis_order, 0, 2); }
    } else if v[1] < v[2] {
        swap_axis(&mut v, r_axis_order, 0, 1);
    } else {
        swap_axis(&mut v, r_axis_order, 0, 2);
    }
    if v[2] < v[1] { swap_axis(&mut v, r_axis_order, 1, 2); }
}

/// Original: `dot_vn_vn`.
pub fn dot_vn_vn(a: &[f32], b: &[f32]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (*x * *y) as f64).sum() }
/// Original: `len_squared_vn`.
pub fn len_squared_vn(array: &[f32]) -> f64 {
    array.iter().map(|x| (*x as f64) * (*x as f64)).sum() }
/// Original: `normalize_vn_vn`.
pub fn normalize_vn_vn(array_tar: &mut [f32], array_src: &[f32]) -> f32 {
    let d = len_squared_vn(array_src);
    if d > 1.0e-35 {
        let d_sqrt = d.sqrt() as f32;
        mul_vn_vn_fl(array_tar, array_src, 1.0 / d_sqrt);
        d_sqrt
    } else {
        array_tar.fill(0.0);
        0.0
    }
}
/// Original: `normalize_vn`.
pub fn normalize_vn(array_tar: &mut [f32]) -> f32 {
    let src = array_tar.to_vec();
    normalize_vn_vn(array_tar, &src)
}
/// Original: `range_vn_fl`.
pub fn range_vn_fl(array_tar: &mut [f32], start: f32, step: f32) {
    for (i, x) in array_tar.iter_mut().enumerate() { *x = start + step * i as f32; } }
/// Original: `negate_vn`.
pub fn negate_vn(array_tar: &mut [f32]) { for x in array_tar { *x = -*x; } }
/// Original: `negate_vn_vn`.
pub fn negate_vn_vn(array_tar: &mut [f32], array_src: &[f32]) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t = -*s; } }
/// Original: `mul_vn_vn`.
pub fn mul_vn_vn(array_tar: &mut [f32], array_src: &[f32]) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t *= *s; } }
/// Original: `mul_vn_vnvn`.
pub fn mul_vn_vnvn(array_tar: &mut [f32], a: &[f32], b: &[f32]) {
    for ((t, x), y) in array_tar.iter_mut().zip(a).zip(b) { *t = *x * *y; } }
/// Original: `mul_vn_fl`.
pub fn mul_vn_fl(array_tar: &mut [f32], f: f32) { for x in array_tar { *x *= f; } }
/// Original: `mul_vn_vn_fl`.
pub fn mul_vn_vn_fl(array_tar: &mut [f32], array_src: &[f32], f: f32) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t = *s * f; } }
/// Original: `add_vn_vn`.
pub fn add_vn_vn(array_tar: &mut [f32], array_src: &[f32]) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t += *s; } }
/// Original: `add_vn_vnvn`.
pub fn add_vn_vnvn(array_tar: &mut [f32], a: &[f32], b: &[f32]) {
    for ((t, x), y) in array_tar.iter_mut().zip(a).zip(b) { *t = *x + *y; } }
/// Original: `sub_vn_vn`.
pub fn sub_vn_vn(array_tar: &mut [f32], array_src: &[f32]) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t -= *s; } }
/// Original: `sub_vn_vnvn`.
pub fn sub_vn_vnvn(array_tar: &mut [f32], a: &[f32], b: &[f32]) {
    for ((t, x), y) in array_tar.iter_mut().zip(a).zip(b) { *t = *x - *y; } }
/// Original: `interp_vn_vn` (in-place lerp toward src).
pub fn interp_vn_vn(array_tar: &mut [f32], array_src: &[f32], t: f32) {
    let s = 1.0 - t;
    for (tar, src) in array_tar.iter_mut().zip(array_src) { *tar = s * *tar + t * *src; } }
/// Original: `add_vn_vn_d`.
pub fn add_vn_vn_d(array_tar: &mut [f64], array_src: &[f64]) {
    for (t, s) in array_tar.iter_mut().zip(array_src) { *t += *s; } }
/// Original: `add_vn_vnvn_d`.
pub fn add_vn_vnvn_d(array_tar: &mut [f64], a: &[f64], b: &[f64]) {
    for ((t, x), y) in array_tar.iter_mut().zip(a).zip(b) { *t = *x + *y; } }
/// Original: `mul_vn_db`.
pub fn mul_vn_db(array_tar: &mut [f64], f: f64) { for x in array_tar { *x *= f; } }
/// Original: `interp_v3_v3v3_db`.
pub fn interp_v3_v3v3_db(target: &mut [f64; 3], a: &[f64; 3], b: &[f64; 3], t: f64) {
    let s = 1.0 - t;
    for i in 0..3 { target[i] = s * a[i] + t * b[i]; }
}
/// Original: `interp_v2_v2v2_db`.
pub fn interp_v2_v2v2_db(target: &mut [f64; 2], a: &[f64; 2], b: &[f64; 2], t: f64) {
    let s = 1.0 - t;
    for i in 0..2 { target[i] = s * a[i] + t * b[i]; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn interp_and_angles() {
        let mut r = [0.0; 3];
        interp_v3_v3v3(&mut r, &[0.0, 0.0, 0.0], &[2.0, 4.0, 6.0], 0.5);
        assert_eq!(r, [1.0, 2.0, 3.0]);
        assert!((angle_v3v3(&[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0])
                 - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        let mut s = [0.0; 3];
        interp_v3_v3v3_slerp_safe(&mut s, &[1.0, 0.0, 0.0], &[-1.0, 0.0, 0.0], 0.5);
        assert!((dot(&s, &s) - 1.0).abs() < 1e-5);
        let mut angles = [0.0; 3];
        angle_tri_v3(&mut angles, &[0.0, 0.0, 0.0], &[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0]);
        assert!((angles.iter().sum::<f32>() - std::f32::consts::PI).abs() < 1e-5);
    }
    #[test] fn project_rotate_vn() {
        let mut out = [0.0; 3];
        project_v3_v3v3(&mut out, &[2.0, 3.0, 0.0], &[1.0, 0.0, 0.0]);
        assert_eq!(out, [2.0, 0.0, 0.0]);
        rotate_v3_v3v3fl(&mut out, &[1.0, 0.0, 0.0], &[0.0, 0.0, 5.0],
                          std::f32::consts::FRAC_PI_2);
        assert!(out[0].abs() < 1e-6 && (out[1] - 1.0).abs() < 1e-6);
        let mut v = vec![3.0, 4.0];
        assert_eq!(normalize_vn(&mut v), 5.0);
        assert_eq!(dot_vn_vn(&[1.0, 2.0], &[3.0, 4.0]), 11.0);
        let mut order = [0, 1, 2];
        axis_sort_v3(&[3.0, 1.0, 2.0], &mut order);
        assert_eq!(order, [1, 2, 0]);
    }
}
