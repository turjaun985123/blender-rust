//! Jacobian solver driver (mirror of `intern/IK_QJacobianSolver.cpp`).
//!
//! Setup flattens the segment tree, assigns DoF/task ids and rescales
//! task weights to sum to 1 per priority. Solve normalizes scale,
//! applies the pole-vector constraint, then iterates: build Jacobian,
//! invert, and run an inner clamping loop that locks the most-violating
//! limited DoF (immediately locking zero-delta violations) until no
//! limit is violated, then applies updates. Converged when the update
//! norm is < 1e-3 after at least 10 iterations (tolerance is ignored
//! upstream). Segments/tasks/Jacobian are self-contained stand-ins;
//! inversion is damped least squares with pi/4 step capping rather
//! than the exact SDLS singular-value damping, and spherical/swing
//! ellipse limits are reduced to per-DoF clamps here (full forms are
//! in the IK_QSegment.cpp / IK_QJacobian.cpp mirrors).
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QJacobianSolver.cpp";
pub const ORIGINAL_LINES: u32 = 371;
pub const STATUS: &str =
    "written-partial: exact SDLS damping and spherical/swing ellipse clamp (see module docs)";

use std::f64::consts::FRAC_PI_4;

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const IK_EPSILON: f64 = 1e-20;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale_v(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = norm(a);
    if l.abs() < IK_EPSILON { [0.0; 3] } else { scale_v(a, 1.0 / l) }
}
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
fn rotation(angle: f64, axis: usize) -> Mat3 {
    let (s, c) = (angle.sin(), angle.cos());
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}
fn rodrigues(dq: Vec3) -> Mat3 {
    let theta = norm(dq);
    if theta.abs() < IK_EPSILON { return IDENTITY; }
    let w = scale_v(dq, 1.0 / theta);
    let (s, c) = (theta.sin(), theta.cos());
    let ci = 1.0 - c;
    [[c + w[0] * w[0] * ci, -w[2] * s + w[0] * w[1] * ci, w[1] * s + w[0] * w[2] * ci],
     [w[2] * s + w[0] * w[1] * ci, c + w[1] * w[1] * ci, -w[0] * s + w[1] * w[2] * ci],
     [-w[1] * s + w[0] * w[2] * ci, w[0] * s + w[1] * w[2] * ci, c + w[2] * w[2] * ci]]
}
fn safe_acos(f: f64) -> f64 {
    if f <= -1.0 { std::f64::consts::PI } else if f >= 1.0 { 0.0 } else { f.acos() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3 { pub linear: Mat3, pub translation: Vec3 }
impl Affine3 {
    pub const IDENTITY: Self = Self { linear: IDENTITY, translation: [0.0; 3] };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    Spherical, Null, Revolute { axis: usize }, Swing,
    Elbow { axis: usize }, Translate,
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub kind: SegmentKind,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub start: Vec3,
    pub rest_basis: Mat3,
    pub basis: Mat3,
    pub translation: Vec3,
    pub max_extension: f64,
    pub global_start: Vec3,
    pub global_linear: Mat3,
    pub global_end: Vec3,
    pub num_dof: usize,
    pub dof_id: usize,
    pub locked: [bool; 3],
    pub weight: [f64; 3],
    pub axis: [usize; 3],
    pub axis_enabled: [bool; 3],
    /// Per-DoF scalar limits (angle or translation), if set.
    pub limits: [Option<(f64, f64)>; 3],
    // candidate state
    pub new_basis: Mat3,
    pub angle: f64, pub new_angle: f64,
    pub twist: f64, pub new_twist: f64,
    pub new_translation: Vec3,
    pub length: f64,
}

impl Segment {
    pub fn new(kind: SegmentKind, length: f64) -> Self {
        let num_dof = match kind {
            SegmentKind::Spherical => 3,
            SegmentKind::Null => 0,
            SegmentKind::Revolute { .. } => 1,
            SegmentKind::Swing | SegmentKind::Elbow { .. } => 2,
            SegmentKind::Translate => 0,
        };
        Self {
            kind, parent: None, children: Vec::new(),
            start: [0.0; 3], rest_basis: IDENTITY, basis: IDENTITY,
            translation: [0.0, length, 0.0], max_extension: length,
            global_start: [0.0; 3], global_linear: IDENTITY, global_end: [0.0; 3],
            num_dof, dof_id: 0, locked: [false; 3], weight: [1.0; 3],
            axis: [0, 1, 2], axis_enabled: [false; 3],
            limits: [None; 3], new_basis: IDENTITY,
            angle: 0.0, new_angle: 0.0, twist: 0.0, new_twist: 0.0,
            new_translation: [0.0, length, 0.0], length,
        }
    }
    pub fn translate(axes: &[usize], length: f64) -> Self {
        let mut seg = Self::new(SegmentKind::Translate, length);
        for (i, &a) in axes.iter().enumerate().take(3) {
            seg.axis[i] = a;
            seg.axis_enabled[a] = true;
        }
        seg.num_dof = axes.len().min(3);
        seg
    }
    pub fn translational(&self) -> bool { matches!(self.kind, SegmentKind::Translate) }
    pub fn axis(&self, dof: usize) -> Vec3 {
        match self.kind {
            SegmentKind::Null => [0.0; 3],
            SegmentKind::Spherical => column(&self.global_linear, dof),
            SegmentKind::Revolute { axis } => column(&self.global_linear, axis),
            SegmentKind::Swing => column(&self.global_linear, if dof == 0 { 0 } else { 2 }),
            SegmentKind::Elbow { axis } => {
                if dof == 0 {
                    let v = if axis == 0 {
                        [self.twist.cos(), 0.0, self.twist.sin()]
                    } else {
                        [-self.twist.sin(), 0.0, self.twist.cos()]
                    };
                    mat_vec(&self.global_linear, v)
                } else {
                    column(&self.global_linear, 1)
                }
            }
            SegmentKind::Translate => column(&self.global_linear, self.axis[dof]),
        }
    }
    fn scale(&mut self, s: f64) {
        self.start = scale_v(self.start, s);
        self.translation = scale_v(self.translation, s);
        self.new_translation = scale_v(self.new_translation, s);
        self.global_start = scale_v(self.global_start, s);
        self.global_end = scale_v(self.global_end, s);
        self.max_extension *= s;
        self.length *= s;
        if self.translational() {
            for lim in &mut self.limits {
                if let Some((lo, hi)) = lim { *lo *= s; *hi *= s; }
            }
        }
    }
    /// Candidate update from Jacobian; (clamped, delta, clamp flags).
    fn update_angle(&mut self, jac: &Jacobian) -> (bool, Vec3, [bool; 3]) {
        let mut delta = [0.0; 3];
        let mut flags = [false; 3];
        let dof_id = self.dof_id;
        let upd = |i: usize| jac.angle_update(dof_id + i);
        match self.kind {
            SegmentKind::Null => (false, delta, flags),
            SegmentKind::Spherical | SegmentKind::Swing => {
                if self.locked.iter().take(self.num_dof).all(|l| *l) {
                    return (false, delta, flags);
                }
                let dq = if matches!(self.kind, SegmentKind::Spherical) {
                    [upd(0), upd(1), upd(2)]
                } else {
                    [upd(0), 0.0, upd(1)]
                };
                self.new_basis = mat_mul(&self.basis, &rodrigues(dq));
                (false, delta, flags) // ellipse clamp: see module docs
            }
            SegmentKind::Revolute { .. } => {
                if self.locked[0] { return (false, delta, flags); }
                self.new_angle = self.angle + upd(0);
                if let Some((lo, hi)) = self.limits[0] {
                    if self.new_angle > hi {
                        delta[0] = hi - self.angle;
                        self.new_angle = hi;
                        flags[0] = true;
                    } else if self.new_angle < lo {
                        delta[0] = lo - self.angle;
                        self.new_angle = lo;
                        flags[0] = true;
                    }
                }
                (flags[0], delta, flags)
            }
            SegmentKind::Elbow { .. } => {
                if !self.locked[0] {
                    self.new_angle = self.angle + upd(0);
                    if let Some((lo, hi)) = self.limits[0] {
                        if self.new_angle > hi {
                            delta[0] = hi - self.angle; self.new_angle = hi; flags[0] = true;
                        } else if self.new_angle < lo {
                            delta[0] = lo - self.angle; self.new_angle = lo; flags[0] = true;
                        }
                    }
                }
                if !self.locked[1] {
                    self.new_twist = self.twist + upd(1);
                    if let Some((lo, hi)) = self.limits[1] {
                        if self.new_twist > hi {
                            delta[1] = hi - self.twist; self.new_twist = hi; flags[1] = true;
                        } else if self.new_twist < lo {
                            delta[1] = lo - self.twist; self.new_twist = lo; flags[1] = true;
                        }
                    }
                }
                (flags[0] || flags[1], delta, flags)
            }
            SegmentKind::Translate => {
                let mut dof = 0;
                let mut clamped = false;
                for i in 0..3 {
                    if !self.axis_enabled[i] {
                        self.new_translation[i] = self.translation[i];
                        continue;
                    }
                    if !self.locked[dof] {
                        self.new_translation[i] = self.translation[i] + upd(dof);
                        if let Some((lo, hi)) = self.limits[dof] {
                            if self.new_translation[i] > hi {
                                delta[dof] = hi - self.translation[i];
                                self.new_translation[i] = hi;
                                clamped = true; flags[dof] = true;
                            } else if self.new_translation[i] < lo {
                                delta[dof] = lo - self.translation[i];
                                self.new_translation[i] = lo;
                                clamped = true; flags[dof] = true;
                            }
                        }
                    }
                    dof += 1;
                }
                (clamped, delta, flags)
            }
        }
    }
    fn lock(&mut self, dof: usize, jac: &mut Jacobian, delta: Vec3) {
        match self.kind {
            SegmentKind::Spherical if dof != 1 => {
                self.locked[0] = true; self.locked[2] = true;
                jac.lock(self.dof_id, delta[0]);
                jac.lock(self.dof_id + 2, delta[2]);
            }
            SegmentKind::Swing => {
                self.locked[0] = true; self.locked[1] = true;
                jac.lock(self.dof_id, delta[0]);
                jac.lock(self.dof_id + 1, delta[1]);
            }
            _ => {
                self.locked[dof] = true;
                jac.lock(self.dof_id + dof, delta[dof]);
            }
        }
    }
    fn update_angle_apply(&mut self) {
        match self.kind {
            SegmentKind::Spherical | SegmentKind::Swing => self.basis = self.new_basis,
            SegmentKind::Revolute { axis } => {
                self.angle = self.new_angle;
                self.basis = rotation(self.angle, axis);
            }
            SegmentKind::Elbow { axis } => {
                self.angle = self.new_angle;
                self.twist = self.new_twist;
                self.basis = mat_mul(&rotation(self.angle, axis), &rotation(self.twist, 1));
            }
            SegmentKind::Translate => self.translation = self.new_translation,
            SegmentKind::Null => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TaskKind {
    Position { goal: Vec3, clamp_length: f64 },
    Orientation { goal: Mat3 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Task {
    pub id: usize,
    pub primary: bool,
    pub segment: usize,
    pub weight_sqrt: f64,
    pub kind: TaskKind,
}
impl Task {
    pub fn position(primary: bool, segment: usize, goal: Vec3, arena: &[Segment]) -> Self {
        let (mut total, mut num, mut cur) = (0.0, 0usize, Some(segment));
        while let Some(i) = cur {
            total += arena[i].max_extension;
            num += 1;
            cur = arena[i].parent;
        }
        let clamp_length = if num > 0 { total / (2.0 * num as f64) } else { 0.0 };
        Self { id: 0, primary, segment, weight_sqrt: 1.0,
               kind: TaskKind::Position { goal, clamp_length } }
    }
    pub fn orientation(primary: bool, segment: usize, goal: Mat3) -> Self {
        Self { id: 0, primary, segment, weight_sqrt: 1.0,
               kind: TaskKind::Orientation { goal } }
    }
    pub fn weight(&self) -> f64 { self.weight_sqrt * self.weight_sqrt }
    pub fn set_weight(&mut self, w: f64) { self.weight_sqrt = w.sqrt(); }
    fn scale(&mut self, s: f64) {
        if let TaskKind::Position { goal, clamp_length } = &mut self.kind {
            *goal = scale_v(*goal, s);
            *clamp_length *= s;
        }
    }
    fn compute_jacobian(&self, arena: &[Segment], jac: &mut Jacobian) {
        let mut chain = Vec::new();
        let mut cur = Some(self.segment);
        while let Some(i) = cur {
            chain.push(i);
            cur = arena[i].parent;
        }
        match self.kind {
            TaskKind::Position { goal, clamp_length } => {
                let pos = arena[self.segment].global_end;
                let mut d = sub(goal, pos);
                let len = norm(d);
                if len > clamp_length && len > 0.0 {
                    d = scale_v(d, clamp_length / len);
                }
                jac.set_betas(self.id, scale_v(d, self.weight_sqrt));
                for &si in &chain {
                    let seg = &arena[si];
                    let p = sub(seg.global_start, pos);
                    for i in 0..seg.num_dof {
                        let axis = scale_v(seg.axis(i), self.weight_sqrt);
                        if seg.translational() {
                            jac.set_derivatives(self.id, seg.dof_id + i, axis, 1e2);
                        } else {
                            jac.set_derivatives(self.id, seg.dof_id + i, cross(p, axis), 1.0);
                        }
                    }
                }
            }
            TaskKind::Orientation { goal } => {
                let rot = arena[self.segment].global_linear;
                let d_rotm = transpose(&mat_mul(&goal, &transpose(&rot)));
                let d_rot = scale_v(
                    [d_rotm[2][1] - d_rotm[1][2],
                     d_rotm[0][2] - d_rotm[2][0],
                     d_rotm[1][0] - d_rotm[0][1]], -0.5);
                jac.set_betas(self.id, scale_v(d_rot, self.weight_sqrt));
                for &si in &chain {
                    let seg = &arena[si];
                    for i in 0..seg.num_dof {
                        if seg.translational() {
                            jac.set_derivatives(self.id, seg.dof_id + i, [0.0; 3], 1e2);
                        } else {
                            let axis = scale_v(seg.axis(i), self.weight_sqrt);
                            jac.set_derivatives(self.id, seg.dof_id + i, axis, 1.0);
                        }
                    }
                }
            }
        }
    }
}

/// Damped least-squares Jacobian stand-in.
#[derive(Clone, Debug, Default)]
pub struct Jacobian {
    pub dof: usize,
    pub task_size: usize,
    pub matrix: Vec<Vec<f64>>,
    pub beta: Vec<f64>,
    pub d_theta: Vec<f64>,
    pub d_norm_weight: Vec<f64>,
    pub weight: Vec<f64>,
    pub weight_sqrt: Vec<f64>,
}
impl Jacobian {
    pub fn arm_matrices(&mut self, dof: usize, task_size: usize) {
        self.dof = dof;
        self.task_size = task_size;
        self.matrix = vec![vec![0.0; dof]; task_size];
        self.beta = vec![0.0; task_size];
        self.d_theta = vec![0.0; dof];
        self.d_norm_weight = vec![0.0; dof];
        self.weight = vec![1.0; dof];
        self.weight_sqrt = vec![1.0; dof];
    }
    pub fn set_betas(&mut self, id: usize, v: Vec3) {
        for k in 0..3 {
            if id + k < self.beta.len() { self.beta[id + k] = v[k]; }
        }
    }
    pub fn set_derivatives(&mut self, id: usize, dof_id: usize, v: Vec3, norm_weight: f64) {
        let ws = self.weight_sqrt.get(dof_id).copied().unwrap_or(1.0);
        for k in 0..3 {
            if id + k < self.matrix.len() && dof_id < self.dof {
                self.matrix[id + k][dof_id] = v[k] * ws;
            }
        }
        if dof_id < self.d_norm_weight.len() { self.d_norm_weight[dof_id] = norm_weight; }
    }
    pub fn set_dof_weight(&mut self, dof: usize, weight: f64) {
        if dof < self.dof {
            self.weight[dof] = weight;
            self.weight_sqrt[dof] = weight.sqrt();
        }
    }
    pub fn angle_update(&self, dof_id: usize) -> f64 {
        self.d_theta.get(dof_id).copied().unwrap_or(0.0)
    }
    pub fn angle_update_norm(&self) -> f64 {
        self.d_theta.iter().zip(&self.d_norm_weight)
            .map(|(d, w)| (d * w).abs()).fold(0.0, f64::max)
    }
    pub fn lock(&mut self, dof_id: usize, delta: f64) {
        for i in 0..self.task_size {
            if dof_id < self.dof {
                self.beta[i] -= self.matrix[i][dof_id] * delta;
                self.matrix[i][dof_id] = 0.0;
            }
        }
        if dof_id < self.dof { self.d_theta[dof_id] = 0.0; }
    }
    /// d_theta = 0.8 * W J^T (J J^T + lambda I)^-1 beta, step-capped.
    pub fn invert(&mut self) {
        let n = self.task_size;
        if n == 0 || self.dof == 0 {
            self.d_theta = vec![0.0; self.dof];
            return;
        }
        // Normal matrix A = J J^T + lambda I.
        let lambda = 1e-8;
        let mut a = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                a[i][j] = self.matrix[i].iter().zip(&self.matrix[j])
                    .map(|(x, y)| x * y).sum();
            }
            a[i][i] += lambda;
        }
        let y = solve_linear(&mut a, &self.beta.clone());
        self.d_theta = (0..self.dof).map(|d| {
            let v: f64 = (0..n).map(|i| self.matrix[i][d] * y[i]).sum();
            0.8 * self.weight[d] * v
        }).collect();
        let max_angle = self.d_theta.iter().map(|d| d.abs()).fold(0.0, f64::max);
        if max_angle > FRAC_PI_4 {
            let damp = FRAC_PI_4 / (FRAC_PI_4 + max_angle);
            for d in &mut self.d_theta { *d *= damp; }
        }
    }
    /// Project this (secondary) Jacobian into the primary's null space
    /// approximately: J2 <- J2 (I - J1^+ J1), beta adjusted, then the
    /// caller inverts. Here `primary` supplies J1 and its d_theta.
    pub fn restrict_to_nullspace(&mut self, primary: &Jacobian) {
        // beta -= J * d_theta_primary
        for i in 0..self.task_size {
            let moved: f64 = self.matrix[i].iter().zip(&primary.d_theta)
                .map(|(x, d)| x * d).sum();
            self.beta[i] -= moved;
        }
        // Null projector via pseudo-inverse of primary (damped).
        let (n, dof) = (primary.task_size, primary.dof);
        if n == 0 || dof == 0 { return; }
        let mut a = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                a[i][j] = primary.matrix[i].iter().zip(&primary.matrix[j])
                    .map(|(x, y)| x * y).sum();
            }
            a[i][i] += 1e-8;
        }
        // pinv = J^T A^-1 : solve A X = J (columns), pinv^T = X.
        let mut pinv_t = vec![vec![0.0; dof]; n]; // A^-1 J
        for d in 0..dof {
            let col: Vec<f64> = (0..n).map(|i| primary.matrix[i][d]).collect();
            let mut a2 = a.clone();
            let x = solve_linear(&mut a2, &col);
            for i in 0..n { pinv_t[i][d] = x[i]; }
        }
        // P = I - J^T pinv_t ; J2' = J2 P
        let mut proj = vec![vec![0.0; dof]; dof];
        for i in 0..dof {
            for j in 0..dof {
                let s: f64 = (0..n).map(|k| primary.matrix[k][i] * pinv_t[k][j]).sum();
                proj[i][j] = if i == j { 1.0 - s } else { -s };
            }
        }
        let old = self.matrix.clone();
        for i in 0..self.task_size {
            for j in 0..dof {
                self.matrix[i][j] = (0..dof).map(|k| old[i][k] * proj[k][j]).sum();
            }
        }
    }
}

/// Gaussian elimination with partial pivoting; solves A x = b.
pub fn solve_linear(a: &mut [Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut x = b.to_vec();
    for col in 0..n {
        let pivot = (col..n).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        }).unwrap_or(col);
        if pivot != col {
            a.swap(pivot, col);
            x.swap(pivot, col);
        }
        let diag = a[col][col];
        if diag.abs() < 1e-15 { continue; }
        for row in (col + 1)..n {
            let factor = a[row][col] / diag;
            if factor == 0.0 { continue; }
            for k in col..n {
                let v = factor * a[col][k];
                a[row][k] -= v;
            }
            x[row] -= factor * x[col];
        }
    }
    let mut result = vec![0.0; n];
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|k| a[i][k] * result[k]).sum();
        result[i] = if a[i][i].abs() < 1e-15 { 0.0 } else { (x[i] - s) / a[i][i] };
    }
    result
}

pub fn update_transform(arena: &mut [Segment], seg: usize, global: Affine3) {
    let gs = add(global.translation, mat_vec(&global.linear, arena[seg].start));
    arena[seg].global_start = gs;
    let linear = mat_mul(&mat_mul(&global.linear, &arena[seg].rest_basis),
                         &arena[seg].basis);
    arena[seg].global_linear = linear;
    arena[seg].global_end = add(gs, mat_vec(&linear, arena[seg].translation));
    let child_global = Affine3 { linear, translation: arena[seg].global_end };
    for child in arena[seg].children.clone() {
        update_transform(arena, child, child_global);
    }
}

#[derive(Clone, Debug, Default)]
pub struct IkQJacobianSolver {
    pub jacobian: Jacobian,
    pub jacobian_sub: Jacobian,
    pub secondary_enabled: bool,
    pub segments: Vec<usize>,
    pub root_matrix: Affine3,
    pub pole_constraint: bool,
    pub get_pole_angle: bool,
    pub goal: Vec3,
    pub pole_goal: Vec3,
    pub pole_angle: f32,
    pub pole_tip: Option<usize>,
}

impl IkQJacobianSolver {
    pub fn new() -> Self {
        Self { root_matrix: Affine3::IDENTITY, ..Default::default() }
    }
    pub fn set_pole_vector_constraint(&mut self, tip: usize, goal: Vec3,
                                      pole_goal: Vec3, pole_angle: f32, get_angle: bool) {
        self.pole_constraint = true;
        self.pole_tip = Some(tip);
        self.goal = goal;
        self.pole_goal = pole_goal;
        self.pole_angle = if get_angle { 0.0 } else { pole_angle };
        self.get_pole_angle = get_angle;
    }
    pub fn pole_angle(&self) -> f32 { self.pole_angle }

    fn add_segment_list(&mut self, arena: &[Segment], seg: usize) {
        self.segments.push(seg);
        for &child in &arena[seg].children {
            self.add_segment_list(arena, child);
        }
    }
    fn compute_scale(&self, arena: &[Segment]) -> f64 {
        let length: f64 = self.segments.iter().map(|&s| arena[s].max_extension).sum();
        if length == 0.0 { 1.0 } else { 1.0 / length }
    }
    fn scale(&mut self, arena: &mut [Segment], tasks: &mut [Task], scale: f64) {
        for task in tasks.iter_mut() { task.scale(scale); }
        for &seg in &self.segments.clone() { arena[seg].scale(scale); }
        self.root_matrix.translation = scale_v(self.root_matrix.translation, scale);
        self.goal = scale_v(self.goal, scale);
        self.pole_goal = scale_v(self.pole_goal, scale);
    }

    /// Assign ids/weights; false if nothing to solve.
    pub fn setup(&mut self, arena: &mut [Segment], root: usize, tasks: &mut [Task]) -> bool {
        self.segments.clear();
        self.add_segment_list(arena, root);
        let mut num_dof = 0;
        for &seg in &self.segments.clone() {
            arena[seg].dof_id = num_dof;
            num_dof += arena[seg].num_dof;
        }
        if num_dof == 0 { return false; }
        let (mut primary_size, mut secondary_size, mut secondary) = (0, 0, 0);
        let (mut primary_weight, mut secondary_weight) = (0.0, 0.0);
        for task in tasks.iter_mut() {
            if task.primary {
                task.id = primary_size;
                primary_size += 3;
                primary_weight += task.weight();
            } else {
                task.id = secondary_size;
                secondary_size += 3;
                secondary_weight += task.weight();
                secondary += 1;
            }
        }
        if primary_size == 0 || primary_weight.abs() < IK_EPSILON { return false; }
        self.secondary_enabled = secondary > 0;
        let primary_rescale = 1.0 / primary_weight;
        let secondary_rescale = if secondary_weight.abs() < IK_EPSILON {
            0.0
        } else {
            1.0 / secondary_weight
        };
        for task in tasks.iter_mut() {
            let w = task.weight();
            task.set_weight(w * if task.primary { primary_rescale } else { secondary_rescale });
        }
        self.jacobian.arm_matrices(num_dof, primary_size);
        if secondary > 0 {
            self.jacobian_sub.arm_matrices(num_dof, secondary_size);
        }
        for &seg in &self.segments.clone() {
            for i in 0..arena[seg].num_dof {
                let (id, w) = (arena[seg].dof_id + i, arena[seg].weight[i]);
                self.jacobian.set_dof_weight(id, w);
            }
        }
        true
    }

    fn constrain_pole_vector(&mut self, arena: &mut [Segment], root: usize, tasks: &[Task]) {
        if !self.pole_constraint { return; }
        let position_tasks = tasks.iter()
            .filter(|t| matches!(t.kind, TaskKind::Position { .. })).count();
        if position_tasks >= 2 {
            self.pole_constraint = false;
            return;
        }
        let Some(tip) = self.pole_tip else { return };
        update_transform(arena, root, self.root_matrix);
        let root_pos = arena[root].global_start;
        let end_pos = arena[tip].global_end;
        let root_basis = arena[root].global_linear;
        let dir = normalize(sub(end_pos, root_pos));
        let up = add(scale_v(column(&root_basis, 0), (self.pole_angle as f64).cos()),
                     scale_v(column(&root_basis, 2), (self.pole_angle as f64).sin()));
        let pole_dir = if self.get_pole_angle {
            dir
        } else {
            normalize(sub(self.goal, root_pos))
        };
        let pole_up = normalize(sub(self.pole_goal, root_pos));
        let lookat = |d: Vec3, u: Vec3| -> Mat3 {
            let row0 = normalize(cross(d, u));
            let row1 = cross(row0, d);
            [row0, row1, scale_v(d, -1.0)]
        };
        let mat = lookat(dir, up);
        let pole_mat = lookat(pole_dir, pole_up);
        if self.get_pole_angle {
            self.pole_angle = safe_acos(dot(mat[1], pole_mat[1])) as f32;
            let dt = dot(column(&root_basis, 2),
                         add(scale_v(mat[1], (self.pole_angle as f64).cos()),
                             scale_v(mat[0], (self.pole_angle as f64).sin())));
            if dt > 0.0 { self.pole_angle = -self.pole_angle; }
            self.get_pole_angle = false;
            self.constrain_pole_vector(arena, root, tasks);
        } else {
            let trans = Affine3 {
                linear: mat_mul(&transpose(&pole_mat), &mat),
                translation: [0.0; 3],
            };
            self.root_matrix = Affine3 {
                linear: mat_mul(&trans.linear, &self.root_matrix.linear),
                translation: add(mat_vec(&trans.linear, self.root_matrix.translation),
                                 trans.translation),
            };
        }
    }

    /// Inner clamping loop step; true if another inversion is needed.
    fn update_angles(&mut self, arena: &mut [Segment], norm: &mut f64) -> bool {
        let mut min_seg: Option<usize> = None;
        let (mut min_abs_delta, mut min_delta, mut min_dof) = (1e10, [0.0; 3], 0usize);
        let mut locked = false;
        for &seg_id in &self.segments.clone() {
            let (clamped, delta, flags) = arena[seg_id].update_angle(&self.jacobian);
            if clamped {
                for i in 0..arena[seg_id].num_dof {
                    if flags[i] && !arena[seg_id].locked[i] {
                        let abs_delta = delta[i].abs();
                        if abs_delta < IK_EPSILON {
                            arena[seg_id].lock(i, &mut self.jacobian, delta);
                            locked = true;
                        } else if abs_delta < min_abs_delta {
                            min_abs_delta = abs_delta;
                            min_delta = delta;
                            min_seg = Some(seg_id);
                            min_dof = i;
                        }
                    }
                }
            }
        }
        if let Some(seg_id) = min_seg {
            arena[seg_id].lock(min_dof, &mut self.jacobian, min_delta);
            locked = true;
            *norm = norm.max(min_abs_delta);
        }
        if !locked {
            for &seg_id in &self.segments.clone() {
                arena[seg_id].locked = [false; 3];
                arena[seg_id].update_angle_apply();
            }
        }
        locked
    }

    /// Iterate to convergence; tolerance ignored as upstream.
    pub fn solve(&mut self, arena: &mut [Segment], root: usize,
                 tasks: &mut [Task], _tolerance: f64, max_iterations: i32) -> bool {
        let scale = self.compute_scale(arena) as f32;
        let mut solved = false;
        self.scale(arena, tasks, scale as f64);
        self.constrain_pole_vector(arena, root, tasks);
        update_transform(arena, root, self.root_matrix);
        for iterations in 0..max_iterations {
            update_transform(arena, root, self.root_matrix);
            // Zero derivative matrices before refilling (columns for
            // non-ancestor DoF must not retain stale values).
            for row in &mut self.jacobian.matrix { row.iter_mut().for_each(|x| *x = 0.0); }
            for row in &mut self.jacobian_sub.matrix { row.iter_mut().for_each(|x| *x = 0.0); }
            for task in tasks.iter() {
                if task.primary {
                    task.compute_jacobian(arena, &mut self.jacobian);
                } else {
                    task.compute_jacobian(arena, &mut self.jacobian_sub);
                }
            }
            let mut norm = 0.0;
            loop {
                self.jacobian.invert();
                if self.secondary_enabled {
                    let primary = self.jacobian.clone();
                    self.jacobian_sub.restrict_to_nullspace(&primary);
                    self.jacobian_sub.invert();
                    for i in 0..self.jacobian.d_theta.len() {
                        self.jacobian.d_theta[i] += self.jacobian_sub.angle_update(i);
                    }
                }
                if !self.update_angles(arena, &mut norm) { break; }
            }
            for &seg in &self.segments.clone() {
                arena[seg].locked = [false; 3];
            }
            norm = norm.max(self.jacobian.angle_update_norm());
            if norm < 1e-3 && iterations > 10 {
                solved = true;
                break;
            }
        }
        if self.pole_constraint {
            // Prepend root rotation into root basis (pole correction).
            let mat = self.root_matrix.linear;
            let rest = arena[root].rest_basis;
            // rest^-1 * mat * rest * basis, rest is a rotation.
            arena[root].basis = mat_mul(
                &mat_mul(&mat_mul(&transpose(&rest), &mat), &rest),
                &arena[root].basis);
        }
        self.scale(arena, tasks, 1.0 / scale as f64);
        solved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain() -> Vec<Segment> {
        let mut arena = vec![
            Segment::new(SegmentKind::Revolute { axis: 0 }, 1.0),
            Segment::new(SegmentKind::Revolute { axis: 0 }, 1.0),
        ];
        arena[0].children = vec![1];
        arena[1].parent = Some(0);
        arena
    }
    #[test]
    fn two_link_reaches_goal() {
        let mut arena = chain();
        update_transform(&mut arena, 0, Affine3::IDENTITY);
        let mut tasks = vec![Task::position(true, 1, [0.0, 1.0, 1.0], &arena)];
        let mut solver = IkQJacobianSolver::new();
        assert!(solver.setup(&mut arena, 0, &mut tasks));
        solver.solve(&mut arena, 0, &mut tasks, 0.0, 100);
        update_transform(&mut arena, 0, Affine3::IDENTITY);
        let end = arena[1].global_end;
        assert!(norm(sub(end, [0.0, 1.0, 1.0])) < 0.05, "end={end:?}");
    }
    #[test]
    fn setup_rejects_no_dof() {
        let mut arena = vec![Segment::new(SegmentKind::Null, 1.0)];
        let mut tasks = vec![Task::position(true, 0, [0.0; 3], &arena)];
        let mut solver = IkQJacobianSolver::new();
        assert!(!solver.setup(&mut arena, 0, &mut tasks));
    }
}
