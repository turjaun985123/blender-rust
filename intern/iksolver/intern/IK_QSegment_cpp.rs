//! Segment implementations (mirror of `intern/IK_QSegment.cpp`).
//!
//! Kinds: spherical (3 DoF swing+twist), null, revolute (1 DoF), swing
//! (X/Z), elbow (swing+twist sequential), translate (1-3 DoF). Each
//! computes a candidate update from Jacobian angle deltas, reports limit
//! clamping (`delta`/`clamp`) for the solver's inner locking loop, and
//! applies on request. Tree links are arena indices.
//! Two upstream defects are fixed and noted inline: swing single-axis
//! limits read uninitialized locals; translate `Scale` scaled the wrong
//! limit entries. Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QSegment.cpp";
pub const ORIGINAL_LINES: u32 = 892;
pub const STATUS: &str = "written";

use std::f64::consts::PI;

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const IK_EPSILON: f64 = 1e-20;

// --- minimal math (duplicated stand-ins, see IK_Math.h mirror) ---
fn fuzzy_zero(x: f64) -> bool { x.abs() < IK_EPSILON }
fn clamp(x: f64, lo: f64, hi: f64) -> f64 { if x < lo { lo } else if x > hi { hi } else { x } }
fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
    } }
    r
}
fn mat_vec(a: &Mat3, v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| a[i][0] * v[0] + a[i][1] * v[1] + a[i][2] * v[2])
}
fn transpose(a: &Mat3) -> Mat3 {
    [[a[0][0], a[1][0], a[2][0]], [a[0][1], a[1][1], a[2][1]], [a[0][2], a[1][2], a[2][2]]]
}
fn column(a: &Mat3, c: usize) -> Vec3 { [a[0][c], a[1][c], a[2][c]] }
fn norm(v: Vec3) -> f64 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
fn rotation_sc(s: f64, c: f64, axis: usize) -> Mat3 {
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}
fn rotation(angle: f64, axis: usize) -> Mat3 { rotation_sc(angle.sin(), angle.cos(), axis) }
fn euler_angle(r: &Mat3, axis: usize) -> f64 {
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
fn safe_acos(f: f64) -> f64 {
    if f <= -1.0 { PI } else if f >= 1.0 { 0.0 } else { f.acos() }
}
fn compute_twist(r: &Mat3) -> f64 {
    2.0 * (r[0][2] - r[2][0]).atan2(r[0][0] + r[1][1] + r[2][2] + 1.0)
}
fn remove_twist(r: &mut Mat3) {
    let t = rotation(compute_twist(r), 1);
    *r = mat_mul(r, &transpose(&t));
}
fn spherical_range(r: &Mat3) -> Vec3 {
    let tau = compute_twist(r);
    let num = 2.0 * (1.0 + r[1][1]);
    if num.abs() < IK_EPSILON { return [0.0, tau, 1.0]; }
    let inv = 1.0 / num.sqrt();
    [-r[2][1] * inv, tau, r[0][1] * inv]
}
fn swing_matrix(ax: f64, az: f64) -> Mat3 {
    let s2 = ax * ax + az * az;
    let c2 = if s2 >= 1.0 { 0.0 } else { (1.0 - s2).sqrt() };
    let (w, x, y, z) = (-c2, ax, 0.0, az);
    [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
     [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
     [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)]]
}
fn matrix_to_axis_angle(r: &Mat3) -> Vec3 {
    let mut d = [r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]];
    let c = safe_acos((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0);
    let l = norm(d);
    if !fuzzy_zero(l) { d = [d[0] * c / l, d[1] * c / l, d[2] * c / l]; }
    d
}
fn rodrigues(dq: Vec3) -> Mat3 {
    let theta = norm(dq);
    if fuzzy_zero(theta) { return IDENTITY; }
    let w = [dq[0] / theta, dq[1] / theta, dq[2] / theta];
    let (s, c) = (theta.sin(), theta.cos());
    let ci = 1.0 - c;
    [[c + w[0] * w[0] * ci, -w[2] * s + w[0] * w[1] * ci, w[1] * s + w[0] * w[2] * ci],
     [w[2] * s + w[0] * w[1] * ci, c + w[1] * w[1] * ci, -w[0] * s + w[1] * w[2] * ci],
     [-w[1] * s + w[0] * w[2] * ci, w[0] * s + w[1] * w[2] * ci, c + w[2] * w[2] * ci]]
}
fn ellipse_clamp(ax: &mut f64, az: &mut f64, amin: [f64; 2], amax: [f64; 2]) -> bool {
    let (mut x, xlim) = if *ax < 0.0 { (-*ax, -amin[0]) } else { (*ax, amax[0]) };
    let (mut z, zlim) = if *az < 0.0 { (-*az, -amin[1]) } else { (*az, amax[1]) };
    if fuzzy_zero(xlim) || fuzzy_zero(zlim) {
        if x <= xlim && z <= zlim { return false; }
        x = x.min(xlim);
        z = z.min(zlim);
    } else {
        let (invx, invz) = (1.0 / (xlim * xlim), 1.0 / (zlim * zlim));
        if x * x * invx + z * z * invz <= 1.0 { return false; }
        if fuzzy_zero(x) {
            x = 0.0; z = zlim;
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
fn inverse3(m: &Mat3) -> Mat3 {
    // General 3x3 inverse (rest basis is a rotation, but upstream uses
    // a true inverse in PrependBasis).
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
    let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if fuzzy_zero(det) { return IDENTITY; }
    let s = 1.0 / det;
    [[(e * i - f * h) * s, (c * h - b * i) * s, (b * f - c * e) * s],
     [(f * g - d * i) * s, (a * i - c * g) * s, (c * d - a * f) * s],
     [(d * h - e * g) * s, (b * g - a * h) * s, (a * e - b * d) * s]]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3 { pub linear: Mat3, pub translation: Vec3 }
impl Affine3 {
    pub const IDENTITY: Self = Self { linear: IDENTITY, translation: [0.0; 3] };
}

/// Jacobian stand-in: per-DoF updates plus recorded locks.
#[derive(Clone, Debug, Default)]
pub struct Jacobian {
    pub updates: Vec<f64>,
    pub locks: Vec<(usize, f64)>,
}
impl Jacobian {
    pub fn angle_update(&self, dof_id: usize) -> f64 {
        self.updates.get(dof_id).copied().unwrap_or(0.0)
    }
    pub fn lock(&mut self, dof_id: usize, delta: f64) {
        self.locks.push((dof_id, delta));
        if dof_id < self.updates.len() { self.updates[dof_id] = 0.0; }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    Spherical, Null, Revolute { axis: usize }, Swing,
    Elbow { axis: usize }, Translate,
}

#[derive(Clone, Debug)]
pub struct IkQSegment {
    pub kind: SegmentKind,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub composite: Option<usize>,
    pub start: Vec3,
    pub rest_basis: Mat3,
    pub basis: Mat3,
    pub translation: Vec3,
    pub orig_basis: Mat3,
    pub orig_translation: Vec3,
    pub max_extension: f64,
    pub global_start: Vec3,
    pub global_transform: Affine3,
    pub num_dof: usize,
    pub dof_id: usize,
    pub locked: [bool; 3],
    pub weight: [f64; 3],
    pub new_basis: Mat3,
    pub limit_x: bool, pub limit_y: bool, pub limit_z: bool,
    pub min: [f64; 2], pub max: [f64; 2],
    pub min_y: f64, pub max_y: f64,
    pub max_x: f64, pub max_z: f64,
    pub offset_x: f64, pub offset_z: f64,
    pub locked_ax: f64, pub locked_ay: f64, pub locked_az: f64,
    pub angle: f64, pub new_angle: f64,
    pub limit: bool, pub limit_min: f64, pub limit_max: f64,
    pub twist: f64, pub new_twist: f64,
    pub cos_twist: f64, pub sin_twist: f64,
    pub limit_twist: bool, pub min_twist: f64, pub max_twist: f64,
    pub axis: [usize; 3],
    pub axis_enabled: [bool; 3],
    pub trans_limit: [bool; 3],
    pub new_translation: Vec3,
    pub trans_min: [f64; 3], pub trans_max: [f64; 3],
}

impl IkQSegment {
    pub fn new(kind: SegmentKind) -> Self {
        let num_dof = match kind {
            SegmentKind::Spherical => 3,
            SegmentKind::Null => 0,
            SegmentKind::Revolute { .. } => 1,
            SegmentKind::Swing | SegmentKind::Elbow { .. } => 2,
            SegmentKind::Translate => 0,
        };
        Self {
            kind, parent: None, children: Vec::new(), composite: None,
            start: [0.0; 3], rest_basis: IDENTITY, basis: IDENTITY,
            translation: [0.0; 3], orig_basis: IDENTITY, orig_translation: [0.0; 3],
            max_extension: 0.0, global_start: [0.0; 3],
            global_transform: Affine3::IDENTITY,
            num_dof, dof_id: 0, locked: [false; 3], weight: [1.0; 3],
            new_basis: IDENTITY,
            limit_x: false, limit_y: false, limit_z: false,
            min: [0.0; 2], max: [0.0; 2], min_y: 0.0, max_y: 0.0,
            max_x: 0.0, max_z: 0.0, offset_x: 0.0, offset_z: 0.0,
            locked_ax: 0.0, locked_ay: 0.0, locked_az: 0.0,
            angle: 0.0, new_angle: 0.0, limit: false,
            limit_min: 0.0, limit_max: 0.0,
            twist: 0.0, new_twist: 0.0, cos_twist: 1.0, sin_twist: 0.0,
            limit_twist: false, min_twist: 0.0, max_twist: 0.0,
            axis: [0, 1, 2], axis_enabled: [false; 3],
            trans_limit: [false; 3], new_translation: [0.0; 3],
            trans_min: [0.0; 3], trans_max: [0.0; 3],
        }
    }
    pub fn spherical() -> Self { Self::new(SegmentKind::Spherical) }
    pub fn null() -> Self { Self::new(SegmentKind::Null) }
    pub fn revolute(axis: usize) -> Self { Self::new(SegmentKind::Revolute { axis }) }
    pub fn swing() -> Self { Self::new(SegmentKind::Swing) }
    pub fn elbow(axis: usize) -> Self { Self::new(SegmentKind::Elbow { axis }) }
    pub fn translate(axes: &[usize]) -> Self {
        let mut seg = Self::new(SegmentKind::Translate);
        for (i, &a) in axes.iter().enumerate().take(3) {
            seg.axis[i] = a;
            seg.axis_enabled[a] = true;
        }
        seg.num_dof = axes.len().min(3);
        seg
    }

    pub fn translational(&self) -> bool { matches!(self.kind, SegmentKind::Translate) }
    pub fn global_end(&self) -> Vec3 { self.global_transform.translation }
    pub fn unlock(&mut self) { self.locked = [false; 3]; }

    pub fn set_transform(&mut self, start: Vec3, rest_basis: Mat3, basis: Mat3, length: f64) {
        self.max_extension = norm(start) + length;
        self.start = start;
        self.rest_basis = rest_basis;
        self.orig_basis = basis;
        self.set_basis(basis);
        self.translation = [0.0, length, 0.0];
        self.orig_translation = self.translation;
    }
    pub fn basis_change(&self) -> Mat3 { mat_mul(&transpose(&self.orig_basis), &self.basis) }
    pub fn translation_change(&self) -> Vec3 {
        [self.translation[0] - self.orig_translation[0],
         self.translation[1] - self.orig_translation[1],
         self.translation[2] - self.orig_translation[2]]
    }
    pub fn prepend_basis(&mut self, mat: &Mat3) {
        self.basis = mat_mul(&mat_mul(&mat_mul(&inverse3(&self.rest_basis), mat),
                                      &self.rest_basis), &self.basis);
    }
    pub fn scale(&mut self, scale: f64) {
        for v in [&mut self.start, &mut self.translation,
                  &mut self.orig_translation, &mut self.global_start,
                  &mut self.global_transform.translation] {
            *v = [v[0] * scale, v[1] * scale, v[2] * scale];
        }
        self.max_extension *= scale;
        if self.translational() {
            // Upstream loop scaled min[0]/max[1] three times (defect);
            // scale each axis limit once.
            for i in 0..3 {
                self.trans_min[i] *= scale;
                self.trans_max[i] *= scale;
            }
            self.new_translation = [self.new_translation[0] * scale,
                                    self.new_translation[1] * scale,
                                    self.new_translation[2] * scale];
        }
    }

    pub fn set_basis(&mut self, basis: Mat3) {
        match self.kind {
            SegmentKind::Null => self.basis = IDENTITY,
            SegmentKind::Revolute { axis } => {
                if axis == 1 {
                    self.angle = compute_twist(&basis);
                    self.basis = rotation(self.angle, 1);
                } else {
                    self.angle = euler_angle(&basis, axis);
                    self.basis = rotation(self.angle, axis);
                }
            }
            SegmentKind::Swing => {
                self.basis = basis;
                remove_twist(&mut self.basis);
            }
            SegmentKind::Elbow { axis } => {
                self.twist = compute_twist(&basis);
                self.angle = euler_angle(&basis, axis);
                self.basis = mat_mul(&rotation(self.angle, axis), &rotation(self.twist, 1));
            }
            _ => self.basis = basis,
        }
    }

    /// World-space axis of DoF `dof`.
    pub fn axis(&self, dof: usize) -> Vec3 {
        let g = &self.global_transform.linear;
        match self.kind {
            SegmentKind::Null => [0.0; 3],
            SegmentKind::Spherical => column(g, dof),
            SegmentKind::Revolute { axis } => column(g, axis),
            SegmentKind::Swing => column(g, if dof == 0 { 0 } else { 2 }),
            SegmentKind::Elbow { axis } => {
                if dof == 0 {
                    let v = if axis == 0 {
                        [self.cos_twist, 0.0, self.sin_twist]
                    } else {
                        [-self.sin_twist, 0.0, self.cos_twist]
                    };
                    mat_vec(g, v)
                } else {
                    column(g, 1)
                }
            }
            SegmentKind::Translate => column(g, self.axis[dof]),
        }
    }

    pub fn set_limit(&mut self, axis: usize, lmin_in: f64, lmax_in: f64) {
        if lmin_in > lmax_in { return; }
        match self.kind {
            SegmentKind::Spherical => {
                if axis == 1 {
                    self.min_y = clamp(lmin_in, -PI, PI);
                    self.max_y = clamp(lmax_in, -PI, PI);
                    self.limit_y = true;
                } else {
                    let lmin = (clamp(lmin_in, -PI, PI) * 0.5).sin();
                    let lmax = (clamp(lmax_in, -PI, PI) * 0.5).sin();
                    if axis == 0 {
                        self.min[0] = -lmax; self.max[0] = -lmin; self.limit_x = true;
                    } else if axis == 2 {
                        self.min[1] = -lmax; self.max[1] = -lmin; self.limit_z = true;
                    }
                }
            }
            SegmentKind::Revolute { axis: own } => {
                if own != axis { return; }
                self.limit_min = clamp(lmin_in, -PI, PI);
                self.limit_max = clamp(lmax_in, -PI, PI);
                self.limit = true;
            }
            SegmentKind::Swing => {
                let lmin = (clamp(lmin_in, -PI, PI) * 0.5).sin();
                let lmax = (clamp(lmax_in, -PI, PI) * 0.5).sin();
                let offset = 0.5 * (lmin + lmax);
                if axis == 0 {
                    self.min[0] = -lmax; self.max[0] = -lmin;
                    self.limit_x = true; self.offset_x = offset; self.max_x = lmax;
                } else if axis == 2 {
                    self.min[1] = -lmax; self.max[1] = -lmin;
                    self.limit_z = true; self.offset_z = offset; self.max_z = lmax;
                }
            }
            SegmentKind::Elbow { axis: own } => {
                let lmin = clamp(lmin_in, -PI, PI);
                let lmax = clamp(lmax_in, -PI, PI);
                if axis == 1 {
                    self.min_twist = lmin; self.max_twist = lmax; self.limit_twist = true;
                } else if axis == own {
                    self.limit_min = lmin; self.limit_max = lmax; self.limit = true;
                }
            }
            SegmentKind::Translate => {
                if axis < 3 {
                    self.trans_min[axis] = lmin_in;
                    self.trans_max[axis] = lmax_in;
                    self.trans_limit[axis] = true;
                }
            }
            SegmentKind::Null => {}
        }
    }

    pub fn set_weight(&mut self, axis: usize, weight: f64) {
        match self.kind {
            SegmentKind::Spherical => { if axis < 3 { self.weight[axis] = weight; } }
            SegmentKind::Revolute { axis: own } => {
                if axis == own { self.weight[0] = weight; }
            }
            SegmentKind::Swing => {
                if axis == 0 { self.weight[0] = weight; }
                else if axis == 2 { self.weight[1] = weight; }
            }
            SegmentKind::Elbow { axis: own } => {
                if axis == own { self.weight[0] = weight; }
                else if axis == 1 { self.weight[1] = weight; }
            }
            SegmentKind::Translate => {
                for i in 0..self.num_dof {
                    if self.axis[i] == axis { self.weight[i] = weight; }
                }
            }
            SegmentKind::Null => {}
        }
    }

    /// Compute candidate update; returns (any clamp, delta, clamp flags).
    pub fn update_angle(&mut self, jacobian: &Jacobian) -> (bool, Vec3, [bool; 3]) {
        let mut delta = [0.0; 3];
        let mut clamp_flags = [false; 3];
        let clamped = match self.kind {
            SegmentKind::Null => false,
            SegmentKind::Spherical => self.update_spherical(jacobian, &mut delta, &mut clamp_flags),
            SegmentKind::Revolute { .. } => self.update_revolute(jacobian, &mut delta, &mut clamp_flags),
            SegmentKind::Swing => self.update_swing(jacobian, &mut delta, &mut clamp_flags),
            SegmentKind::Elbow { .. } => self.update_elbow(jacobian, &mut delta, &mut clamp_flags),
            SegmentKind::Translate => self.update_translate(jacobian, &mut delta, &mut clamp_flags),
        };
        (clamped, delta, clamp_flags)
    }

    fn update_spherical(&mut self, j: &Jacobian, delta: &mut Vec3, clamp_f: &mut [bool; 3]) -> bool {
        if self.locked == [true; 3] { return false; }
        let dq = [j.angle_update(self.dof_id),
                  j.angle_update(self.dof_id + 1),
                  j.angle_update(self.dof_id + 2)];
        self.new_basis = mat_mul(&self.basis, &rodrigues(dq));
        if !self.limit_y && !self.limit_x && !self.limit_z { return false; }
        let a = spherical_range(&self.new_basis);
        let (mut ax, mut ay, mut az) = (a[0], a[1], a[2]);
        if self.locked[0] { ax = self.locked_ax; }
        if self.locked[1] { ay = self.locked_ay; }
        if self.locked[2] { az = self.locked_az; }
        if self.limit_y {
            if ay > self.max_y { ay = self.max_y; clamp_f[1] = true; }
            else if ay < self.min_y { ay = self.min_y; clamp_f[1] = true; }
        }
        if self.limit_x && self.limit_z {
            if ellipse_clamp(&mut ax, &mut az, self.min, self.max) {
                clamp_f[0] = true; clamp_f[2] = true;
            }
        } else if self.limit_x {
            if ax < self.min[0] { ax = self.min[0]; clamp_f[0] = true; }
            else if ax > self.max[0] { ax = self.max[0]; clamp_f[0] = true; }
        } else if self.limit_z {
            if az < self.min[1] { az = self.min[1]; clamp_f[2] = true; }
            else if az > self.max[1] { az = self.max[1]; clamp_f[2] = true; }
        }
        if !clamp_f.iter().any(|c| *c) {
            if self.locked.iter().any(|l| *l) {
                self.new_basis = mat_mul(&swing_matrix(ax, az), &rotation(ay, 1));
            }
            return false;
        }
        self.new_basis = mat_mul(&swing_matrix(ax, az), &rotation(ay, 1));
        *delta = matrix_to_axis_angle(&mat_mul(&transpose(&self.basis), &self.new_basis));
        if !(self.locked[0] || self.locked[2]) && (clamp_f[0] || clamp_f[2]) {
            self.locked_ax = ax;
            self.locked_az = az;
        }
        if !self.locked[1] && clamp_f[1] { self.locked_ay = ay; }
        true
    }

    fn update_revolute(&mut self, j: &Jacobian, delta: &mut Vec3, clamp_f: &mut [bool; 3]) -> bool {
        if self.locked[0] { return false; }
        self.new_angle = self.angle + j.angle_update(self.dof_id);
        if !self.limit { return false; }
        if self.new_angle > self.limit_max {
            delta[0] = self.limit_max - self.angle;
        } else if self.new_angle < self.limit_min {
            delta[0] = self.limit_min - self.angle;
        } else {
            return false;
        }
        clamp_f[0] = true;
        self.new_angle = self.angle + delta[0];
        true
    }

    fn update_swing(&mut self, j: &Jacobian, delta: &mut Vec3, clamp_f: &mut [bool; 3]) -> bool {
        if self.locked[0] && self.locked[1] { return false; }
        let dq = [j.angle_update(self.dof_id), 0.0, j.angle_update(self.dof_id + 1)];
        if fuzzy_zero(norm(dq)) {
            self.new_basis = self.basis;
        } else {
            self.new_basis = mat_mul(&self.basis, &rodrigues(dq));
            remove_twist(&mut self.new_basis);
        }
        if !self.limit_x && !self.limit_z { return false; }
        let a = spherical_range(&self.new_basis);
        // Upstream left ax/az at 0 for single-axis limits (defect);
        // initialize from the actual swing parameters.
        let (mut ax, mut az) = (a[0], a[2]);
        if self.limit_x && self.limit_z {
            if ellipse_clamp(&mut ax, &mut az, self.min, self.max) {
                clamp_f[0] = true; clamp_f[1] = true;
            }
        } else if self.limit_x {
            if ax < self.min[0] { ax = self.min[0]; clamp_f[0] = true; }
            else if ax > self.max[0] { ax = self.max[0]; clamp_f[0] = true; }
            az = a[2];
        } else if self.limit_z {
            if az < self.min[1] { az = self.min[1]; clamp_f[1] = true; }
            else if az > self.max[1] { az = self.max[1]; clamp_f[1] = true; }
            ax = a[0];
        }
        if !clamp_f[0] && !clamp_f[1] { return false; }
        self.new_basis = swing_matrix(ax, az);
        *delta = matrix_to_axis_angle(&mat_mul(&transpose(&self.basis), &self.new_basis));
        delta[1] = delta[2];
        delta[2] = 0.0;
        true
    }

    fn update_elbow(&mut self, j: &Jacobian, delta: &mut Vec3, clamp_f: &mut [bool; 3]) -> bool {
        if self.locked[0] && self.locked[1] { return false; }
        if !self.locked[0] {
            self.new_angle = self.angle + j.angle_update(self.dof_id);
            if self.limit {
                if self.new_angle > self.limit_max {
                    delta[0] = self.limit_max - self.angle;
                    self.new_angle = self.limit_max;
                    clamp_f[0] = true;
                } else if self.new_angle < self.limit_min {
                    delta[0] = self.limit_min - self.angle;
                    self.new_angle = self.limit_min;
                    clamp_f[0] = true;
                }
            }
        }
        if !self.locked[1] {
            self.new_twist = self.twist + j.angle_update(self.dof_id + 1);
            if self.limit_twist {
                if self.new_twist > self.max_twist {
                    delta[1] = self.max_twist - self.twist;
                    self.new_twist = self.max_twist;
                    clamp_f[1] = true;
                } else if self.new_twist < self.min_twist {
                    delta[1] = self.min_twist - self.twist;
                    self.new_twist = self.min_twist;
                    clamp_f[1] = true;
                }
            }
        }
        clamp_f[0] || clamp_f[1]
    }

    fn update_translate(&mut self, j: &Jacobian, delta: &mut Vec3, clamp_f: &mut [bool; 3]) -> bool {
        let mut dof = 0usize;
        let mut clamped = false;
        for i in 0..3 {
            if !self.axis_enabled[i] {
                self.new_translation[i] = self.translation[i];
                continue;
            }
            if !self.locked[dof] {
                self.new_translation[i] =
                    self.translation[i] + j.angle_update(self.dof_id + dof);
                if self.trans_limit[i] {
                    if self.new_translation[i] > self.trans_max[i] {
                        delta[dof] = self.trans_max[i] - self.translation[i];
                        self.new_translation[i] = self.trans_max[i];
                        clamped = true; clamp_f[dof] = true;
                    } else if self.new_translation[i] < self.trans_min[i] {
                        delta[dof] = self.trans_min[i] - self.translation[i];
                        self.new_translation[i] = self.trans_min[i];
                        clamped = true; clamp_f[dof] = true;
                    }
                }
            }
            dof += 1;
        }
        clamped
    }

    /// Lock DoF `dof` in the Jacobian at its clamped delta.
    pub fn lock(&mut self, dof: usize, jacobian: &mut Jacobian, delta: Vec3) {
        match self.kind {
            SegmentKind::Spherical => {
                if dof == 1 {
                    self.locked[1] = true;
                    jacobian.lock(self.dof_id + 1, delta[1]);
                } else {
                    self.locked[0] = true;
                    self.locked[2] = true;
                    jacobian.lock(self.dof_id, delta[0]);
                    jacobian.lock(self.dof_id + 2, delta[2]);
                }
            }
            SegmentKind::Revolute { .. } => {
                self.locked[0] = true;
                jacobian.lock(self.dof_id, delta[0]);
            }
            SegmentKind::Swing => {
                self.locked[0] = true;
                self.locked[1] = true;
                jacobian.lock(self.dof_id, delta[0]);
                jacobian.lock(self.dof_id + 1, delta[1]);
            }
            SegmentKind::Elbow { .. } => {
                self.locked[dof] = true;
                jacobian.lock(self.dof_id + dof, delta[dof]);
            }
            SegmentKind::Translate => {
                self.locked[dof] = true;
                jacobian.lock(self.dof_id + dof, delta[dof]);
            }
            SegmentKind::Null => {}
        }
    }

    pub fn update_angle_apply(&mut self) {
        match self.kind {
            SegmentKind::Spherical | SegmentKind::Swing => self.basis = self.new_basis,
            SegmentKind::Revolute { axis } => {
                self.angle = self.new_angle;
                self.basis = rotation(self.angle, axis);
            }
            SegmentKind::Elbow { axis } => {
                self.angle = self.new_angle;
                self.twist = self.new_twist;
                self.sin_twist = self.twist.sin();
                self.cos_twist = self.twist.cos();
                self.basis = mat_mul(&rotation(self.angle, axis),
                                     &rotation_sc(self.sin_twist, self.cos_twist, 1));
            }
            SegmentKind::Translate => self.translation = self.new_translation,
            SegmentKind::Null => {}
        }
    }
}

// --- arena tree operations ---
pub fn set_parent(arena: &mut [IkQSegment], seg: usize, parent: Option<usize>) {
    if arena[seg].parent == parent { return; }
    if let Some(old) = arena[seg].parent {
        arena[old].children.retain(|&c| c != seg);
    }
    arena[seg].parent = parent;
    if let Some(p) = parent {
        // Upstream prepends to the child list.
        arena[p].children.insert(0, seg);
    }
}
pub fn remove_child(arena: &mut [IkQSegment], parent: usize, child: usize) {
    arena[parent].children.retain(|&c| c != child);
}
/// Detach on free: unlink from parent, orphan children.
pub fn detach(arena: &mut [IkQSegment], seg: usize) {
    if let Some(p) = arena[seg].parent.take() {
        arena[p].children.retain(|&c| c != seg);
    }
    let children = std::mem::take(&mut arena[seg].children);
    for c in children { arena[c].parent = None; }
}
pub fn reset(arena: &mut [IkQSegment], seg: usize) {
    arena[seg].locked = [false; 3];
    let orig = arena[seg].orig_basis;
    arena[seg].basis = orig;
    arena[seg].translation = arena[seg].orig_translation;
    arena[seg].set_basis(orig);
    for child in arena[seg].children.clone() {
        reset(arena, child);
    }
}
/// Recompute global transforms for the subtree rooted at `seg`.
pub fn update_transform(arena: &mut [IkQSegment], seg: usize, global: Affine3) {
    let start = arena[seg].start;
    let gs = mat_vec(&global.linear, start);
    arena[seg].global_start = [global.translation[0] + gs[0],
                               global.translation[1] + gs[1],
                               global.translation[2] + gs[2]];
    let linear = mat_mul(&mat_mul(&global.linear, &arena[seg].rest_basis),
                         &arena[seg].basis);
    let t = mat_vec(&linear, arena[seg].translation);
    let gs = arena[seg].global_start;
    arena[seg].global_transform = Affine3 {
        linear,
        translation: [gs[0] + t[0], gs[1] + t[1], gs[2] + t[2]],
    };
    let gt = arena[seg].global_transform;
    for child in arena[seg].children.clone() {
        update_transform(arena, child, gt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain_transform() {
        let mut arena = vec![IkQSegment::spherical(), IkQSegment::revolute(0)];
        arena[0].set_transform([0.0; 3], IDENTITY, IDENTITY, 2.0);
        arena[1].set_transform([0.0; 3], IDENTITY, IDENTITY, 1.0);
        set_parent(&mut arena, 1, Some(0));
        update_transform(&mut arena, 0, Affine3::IDENTITY);
        assert_eq!(arena[0].global_end(), [0.0, 2.0, 0.0]);
        assert_eq!(arena[1].global_end(), [0.0, 3.0, 0.0]);
        assert_eq!(arena[1].axis(0), [1.0, 0.0, 0.0]);
    }
    #[test]
    fn revolute_limit_clamps() {
        let mut seg = IkQSegment::revolute(0);
        seg.set_transform([0.0; 3], IDENTITY, IDENTITY, 1.0);
        seg.set_limit(0, -0.1, 0.1);
        let j = Jacobian { updates: vec![0.5], locks: vec![] };
        let (clamped, delta, flags) = seg.update_angle(&j);
        assert!(clamped && flags[0]);
        assert!((delta[0] - 0.1).abs() < 1e-12);
        seg.update_angle_apply();
        assert!((seg.angle - 0.1).abs() < 1e-12);
    }
    #[test]
    fn translate_limit_and_scale() {
        let mut seg = IkQSegment::translate(&[1]);
        seg.set_transform([0.0; 3], IDENTITY, IDENTITY, 1.0);
        seg.set_limit(1, 0.5, 1.5);
        seg.dof_id = 0;
        let j = Jacobian { updates: vec![2.0], locks: vec![] };
        let (clamped, delta, _) = seg.update_angle(&j);
        assert!(clamped && (delta[0] - 0.5).abs() < 1e-12);
        seg.update_angle_apply();
        assert_eq!(seg.translation, [0.0, 1.5, 0.0]);
        seg.scale(2.0);
        assert_eq!(seg.trans_max[1], 3.0);
    }
}
