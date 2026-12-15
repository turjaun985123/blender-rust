//! IK math helpers (mirror of `intern/IK_Math.h`, Eigen types replaced by
//! plain arrays). Matrices are row-major `m[row][col]`; vectors `[x,y,z]`.
//! Twist is rotation about +Y (the bone axis); swing is the remaining
//! X/Z part, parameterized by half-angle sine components `(ax, az)`.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_Math.h";
pub const ORIGINAL_LINES: u32 = 256;
pub const STATUS: &str = "written";

use std::f64::consts::PI;

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const IK_EPSILON: f64 = 1e-20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3 {
    pub linear: Mat3,
    pub translation: Vec3,
}
impl Affine3 {
    pub const IDENTITY: Self = Self { linear: IDENTITY, translation: [0.0; 3] };
    pub fn apply(&self, v: Vec3) -> Vec3 { vec_add(mat_vec(&self.linear, v), self.translation) }
    /// `self * other` (apply `other` first).
    pub fn compose(&self, other: &Self) -> Self {
        Self {
            linear: mat_mul(&self.linear, &other.linear),
            translation: self.apply(other.translation),
        }
    }
    /// Post-translate in local space (Eigen `Affine::translate`).
    pub fn translated(&self, t: Vec3) -> Self {
        Self { linear: self.linear, translation: self.apply(t) }
    }
}

pub fn fuzzy_zero(x: f64) -> bool { x.abs() < IK_EPSILON }
pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    if x < min { min } else if x > max { max } else { x }
}

/// Build a matrix from row-major entries.
#[allow(clippy::too_many_arguments)]
pub fn create_matrix(xx: f64, xy: f64, xz: f64, yx: f64, yy: f64, yz: f64,
                     zx: f64, zy: f64, zz: f64) -> Mat3 {
    [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]]
}

pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
    } }
    r
}
pub fn mat_vec(a: &Mat3, v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| a[i][0] * v[0] + a[i][1] * v[1] + a[i][2] * v[2])
}
pub fn transpose(a: &Mat3) -> Mat3 {
    [[a[0][0], a[1][0], a[2][0]],
     [a[0][1], a[1][1], a[2][1]],
     [a[0][2], a[1][2], a[2][2]]]
}
/// Column `c` of a matrix (image of basis axis c).
pub fn column(a: &Mat3, c: usize) -> Vec3 { [a[0][c], a[1][c], a[2][c]] }
pub fn vec_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn vec_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vec_scale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: Vec3) -> f64 { dot(a, a).sqrt() }

/// Rotation about axis 0/1/2 (any other value behaves as 2, as upstream)
/// from precomputed sine/cosine.
pub fn rotation_matrix_sc(sine: f64, cosine: f64, axis: i32) -> Mat3 {
    match axis {
        0 => create_matrix(1.0, 0.0, 0.0, 0.0, cosine, -sine, 0.0, sine, cosine),
        1 => create_matrix(cosine, 0.0, sine, 0.0, 1.0, 0.0, -sine, 0.0, cosine),
        _ => create_matrix(cosine, -sine, 0.0, sine, cosine, 0.0, 0.0, 0.0, 1.0),
    }
}
pub fn rotation_matrix(angle: f64, axis: i32) -> Mat3 {
    rotation_matrix_sc(angle.sin(), angle.cos(), axis)
}

/// Extract one Euler component (sign conventions as upstream; used to
/// recover a single-axis angle from a basis).
pub fn euler_angle_from_matrix(r: &Mat3, axis: i32) -> f64 {
    let t = (r[0][0] * r[0][0] + r[0][1] * r[0][1]).sqrt();
    if t > 16.0 * IK_EPSILON {
        match axis {
            0 => -r[1][2].atan2(r[2][2]),
            1 => (-r[0][2]).atan2(t),
            _ => -r[0][1].atan2(r[0][0]),
        }
    } else {
        match axis {
            0 => -(-r[2][1]).atan2(r[1][1]),
            1 => (-r[0][2]).atan2(t),
            _ => 0.0,
        }
    }
}

/// acos that never returns NaN from rounding outside [-1, 1].
pub fn safe_acos(f: f64) -> f64 {
    if f <= -1.0 { PI } else if f >= 1.0 { 0.0 } else { f.acos() }
}

/// Normalize, mapping a zero vector to zero (not to +X).
pub fn normalize(v: Vec3) -> Vec3 {
    let len = norm(v);
    if fuzzy_zero(len) { [0.0; 3] } else { vec_scale(v, 1.0 / len) }
}
/// Angle between (assumed unit) vectors.
pub fn angle(v1: Vec3, v2: Vec3) -> f64 { safe_acos(dot(v1, v2)) }

/// Twist angle about Y encoded in rotation `r`, from the quaternion
/// y/w components implied by the matrix entries.
pub fn compute_twist(r: &Mat3) -> f64 {
    let qy = r[0][2] - r[2][0];
    let qw = r[0][0] + r[1][1] + r[2][2] + 1.0;
    2.0 * qy.atan2(qw)
}
pub fn compute_twist_matrix(tau: f64) -> Mat3 { rotation_matrix(tau, 1) }
/// Remove the Y-twist component in place: `r = r * T^T`.
pub fn remove_twist(r: &mut Mat3) {
    let tau = compute_twist(r);
    *r = mat_mul(r, &transpose(&compute_twist_matrix(tau)));
}

/// Decompose into swing half-angle sines and twist: returns `[ax, tau, az]`.
/// At the pi singularity returns `[0, tau, 1]` (upstream fallback).
pub fn spherical_range_parameters(r: &Mat3) -> Vec3 {
    let tau = compute_twist(r);
    let num = 2.0 * (1.0 + r[1][1]);
    if num.abs() < IK_EPSILON {
        return [0.0, tau, 1.0];
    }
    let inv = 1.0 / num.sqrt();
    [-r[2][1] * inv, tau, r[0][1] * inv]
}

/// Swing rotation from half-angle sines; `|(ax,az)| = sin(theta/2)`.
/// Quaternion is `(-cos(theta/2), ax, 0, az)` (sign as upstream).
pub fn compute_swing_matrix(ax: f64, az: f64) -> Mat3 {
    let sine2 = ax * ax + az * az;
    let cosine2 = if sine2 >= 1.0 { 0.0 } else { (1.0 - sine2).sqrt() };
    quat_to_mat(-cosine2, ax, 0.0, az)
}
pub fn quat_to_mat(w: f64, x: f64, y: f64, z: f64) -> Mat3 {
    create_matrix(
        1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w),
        2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w),
        2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y),
    )
}

/// Rotation vector (axis * angle) of `r`.
pub fn matrix_to_axis_angle(r: &Mat3) -> Vec3 {
    let mut delta = [r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]];
    let c = safe_acos((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0);
    let l = norm(delta);
    if !fuzzy_zero(l) {
        delta = vec_scale(delta, c / l);
    }
    delta
}

/// Rodrigues rotation matrix for rotation vector `dq` (identity if ~zero).
pub fn rodrigues(dq: Vec3) -> Mat3 {
    let theta = norm(dq);
    if fuzzy_zero(theta) { return IDENTITY; }
    let w = vec_scale(dq, 1.0 / theta);
    let (s, c) = (theta.sin(), theta.cos());
    let ci = 1.0 - c;
    create_matrix(
        c + w[0] * w[0] * ci, -w[2] * s + w[0] * w[1] * ci, w[1] * s + w[0] * w[2] * ci,
        w[2] * s + w[0] * w[1] * ci, c + w[1] * w[1] * ci, -w[0] * s + w[1] * w[2] * ci,
        -w[1] * s + w[0] * w[2] * ci, w[0] * s + w[1] * w[2] * ci, c + w[2] * w[2] * ci,
    )
}

/// Clamp `(ax, az)` into the ellipse quadrant defined by `amin`/`amax`
/// (per-axis signed limits). Returns true if clamping changed the point.
pub fn ellipse_clamp(ax: &mut f64, az: &mut f64, amin: [f64; 2], amax: [f64; 2]) -> bool {
    let (mut x, xlim) = if *ax < 0.0 { (-*ax, -amin[0]) } else { (*ax, amax[0]) };
    let (mut z, zlim) = if *az < 0.0 { (-*az, -amin[1]) } else { (*az, amax[1]) };
    if fuzzy_zero(xlim) || fuzzy_zero(zlim) {
        if x <= xlim && z <= zlim { return false; }
        x = x.min(xlim);
        z = z.min(zlim);
    } else {
        let invx = 1.0 / (xlim * xlim);
        let invz = 1.0 / (zlim * zlim);
        if x * x * invx + z * z * invz <= 1.0 { return false; }
        if fuzzy_zero(x) {
            x = 0.0;
            z = zlim;
        } else {
            let rico = z / x;
            x = (1.0 / (invx + invz * rico * rico)).sqrt();
            z = rico * x;
        }
    }
    *ax = if *ax < 0.0 { -x } else { x };
    *az = if *az < 0.0 { -z } else { z };
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }
    #[test]
    fn rotations_and_twist() {
        let r = rotation_matrix(0.7, 1);
        assert!(close(compute_twist(&r), 0.7));
        // Y axis is invariant under twist.
        assert!(close(column(&r, 1)[1], 1.0));
        let mut m = mat_mul(&rotation_matrix(0.3, 0), &rotation_matrix(-0.5, 1));
        remove_twist(&mut m);
        assert!(compute_twist(&m).abs() < 1e-9);
    }
    #[test]
    fn swing_roundtrip() {
        let s = compute_swing_matrix(0.2, -0.1);
        let p = spherical_range_parameters(&s);
        // Sign conventions: parameters recover up to the documented signs.
        assert!(close(p[0].abs(), 0.2) && close(p[2].abs(), 0.1));
        let aa = matrix_to_axis_angle(&rotation_matrix(0.4, 2));
        assert!(close(aa[2], 0.4) && close(norm(aa), 0.4));
    }
    #[test]
    fn ellipse_and_misc() {
        let (mut ax, mut az) = (0.9, 0.9);
        assert!(ellipse_clamp(&mut ax, &mut az, [-0.5, -0.5], [0.5, 0.5]));
        assert!(close(ax * ax / 0.25 + az * az / 0.25, 1.0));
        let (mut bx, mut bz) = (0.1, 0.1);
        assert!(!ellipse_clamp(&mut bx, &mut bz, [-0.5, -0.5], [0.5, 0.5]));
        assert_eq!(normalize([0.0; 3]), [0.0; 3]);
        assert!(close(safe_acos(2.0), 0.0) && close(safe_acos(-2.0), PI));
        assert!(close(euler_angle_from_matrix(&rotation_matrix(0.6, 0), 0), 0.6));
    }
}
