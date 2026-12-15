//! Public IK API implementation (mirror of `intern/IK_Solver.cpp`).
//!
//! Segment creation maps DoF flags to joint kinds; a segment with both
//! rotation and translation DoF becomes a composite pair (rotation
//! parent, translation child) presented as one. Limits/stiffness route
//! to the rotational or translational part by axis. Solving runs the
//! Jacobian iteration (damped least squares, step-capped, inner limit
//! locking) over the tree. Exact SDLS damping, spherical/swing ellipse
//! clamps, and the recursive pole-angle pass are simplified here; full
//! forms live in the IK_QJacobian.cpp / IK_QSegment.cpp /
//! IK_QJacobianSolver.cpp mirrors. Center-of-mass goal is disabled
//! upstream (`#if 0`) and kept as a no-op. Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_Solver.cpp";
pub const ORIGINAL_LINES: u32 = 446;
pub const STATUS: &str =
    "written-partial: exact SDLS damping, ellipse clamp, pole recursion (see module docs)";

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// Column-major basis at the public boundary: `m[col][row]`.
pub type Basis3 = [[f32; 3]; 3];

pub const IK_XDOF: i32 = 1;
pub const IK_YDOF: i32 = 2;
pub const IK_ZDOF: i32 = 4;
pub const IK_TRANS_XDOF: i32 = 8;
pub const IK_TRANS_YDOF: i32 = 16;
pub const IK_TRANS_ZDOF: i32 = 32;
pub const IK_STRETCH_STIFF_EPS: f32 = 0.01;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale_v(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = norm(a);
    if l.abs() < 1e-20 { [0.0; 3] } else { scale_v(a, 1.0 / l) }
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
    if theta.abs() < 1e-20 { return IDENTITY; }
    let w = scale_v(dq, 1.0 / theta);
    let (s, c) = (theta.sin(), theta.cos());
    let ci = 1.0 - c;
    [[c + w[0] * w[0] * ci, -w[2] * s + w[0] * w[1] * ci, w[1] * s + w[0] * w[2] * ci],
     [w[2] * s + w[0] * w[1] * ci, c + w[1] * w[1] * ci, -w[0] * s + w[1] * w[2] * ci],
     [-w[1] * s + w[0] * w[2] * ci, w[0] * s + w[1] * w[2] * ci, c + w[2] * w[2] * ci]]
}
fn compute_twist(r: &Mat3) -> f64 {
    2.0 * (r[0][2] - r[2][0]).atan2(r[0][0] + r[1][1] + r[2][2] + 1.0)
}
fn euler_angle(r: &Mat3, axis: usize) -> f64 {
    let t = (r[0][0] * r[0][0] + r[0][1] * r[0][1]).sqrt();
    if t > 16e-20 {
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
/// Column-major public basis -> internal row-major matrix.
fn from_column_major(b: &Basis3) -> Mat3 {
    [[b[0][0] as f64, b[1][0] as f64, b[2][0] as f64],
     [b[0][1] as f64, b[1][1] as f64, b[2][1] as f64],
     [b[0][2] as f64, b[1][2] as f64, b[2][2] as f64]]
}
fn to_column_major(m: &Mat3) -> Basis3 {
    [[m[0][0] as f32, m[1][0] as f32, m[2][0] as f32],
     [m[0][1] as f32, m[1][1] as f32, m[2][1] as f32],
     [m[0][2] as f32, m[1][2] as f32, m[2][2] as f32]]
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
    pub composite: Option<usize>,
    pub freed: bool,
    pub start: Vec3,
    pub rest_basis: Mat3,
    pub basis: Mat3,
    pub translation: Vec3,
    pub orig_basis: Mat3,
    pub orig_translation: Vec3,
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
    pub limits: [Option<(f64, f64)>; 3],
    pub new_basis: Mat3,
    pub angle: f64, pub new_angle: f64,
    pub twist: f64, pub new_twist: f64,
    pub new_translation: Vec3,
}

impl Segment {
    fn new(kind: SegmentKind) -> Self {
        let num_dof = match kind {
            SegmentKind::Spherical => 3,
            SegmentKind::Null => 0,
            SegmentKind::Revolute { .. } => 1,
            SegmentKind::Swing | SegmentKind::Elbow { .. } => 2,
            SegmentKind::Translate => 0,
        };
        Self {
            kind, parent: None, children: Vec::new(), composite: None, freed: false,
            start: [0.0; 3], rest_basis: IDENTITY, basis: IDENTITY,
            translation: [0.0; 3], orig_basis: IDENTITY, orig_translation: [0.0; 3],
            max_extension: 0.0, global_start: [0.0; 3], global_linear: IDENTITY,
            global_end: [0.0; 3], num_dof, dof_id: 0, locked: [false; 3],
            weight: [1.0; 3], axis: [0, 1, 2], axis_enabled: [false; 3],
            limits: [None; 3], new_basis: IDENTITY,
            angle: 0.0, new_angle: 0.0, twist: 0.0, new_twist: 0.0,
            new_translation: [0.0; 3],
        }
    }
    fn translate(axes: &[usize]) -> Self {
        let mut seg = Self::new(SegmentKind::Translate);
        for (i, &a) in axes.iter().enumerate().take(3) {
            seg.axis[i] = a;
            seg.axis_enabled[a] = true;
        }
        seg.num_dof = axes.len().min(3);
        seg
    }
    pub fn translational(&self) -> bool { matches!(self.kind, SegmentKind::Translate) }
    fn set_basis(&mut self, basis: Mat3) {
        match self.kind {
            SegmentKind::Null => self.basis = IDENTITY,
            SegmentKind::Revolute { axis } => {
                self.angle = if axis == 1 {
                    compute_twist(&basis)
                } else {
                    euler_angle(&basis, axis)
                };
                self.basis = rotation(self.angle, axis);
            }
            SegmentKind::Swing => {
                self.basis = basis;
                let t = rotation(compute_twist(&self.basis), 1);
                self.basis = mat_mul(&self.basis, &transpose(&t));
            }
            SegmentKind::Elbow { axis } => {
                self.twist = compute_twist(&basis);
                self.angle = euler_angle(&basis, axis);
                self.basis = mat_mul(&rotation(self.angle, axis), &rotation(self.twist, 1));
            }
            _ => self.basis = basis,
        }
    }
    fn set_transform(&mut self, start: Vec3, rest: Mat3, basis: Mat3, length: f64) {
        self.max_extension = norm(start) + length;
        self.start = start;
        self.rest_basis = rest;
        self.orig_basis = basis;
        self.set_basis(basis);
        self.translation = [0.0, length, 0.0];
        self.orig_translation = self.translation;
        self.new_translation = self.translation;
    }
    fn basis_change(&self) -> Mat3 { mat_mul(&transpose(&self.orig_basis), &self.basis) }
    fn translation_change(&self) -> Vec3 { sub(self.translation, self.orig_translation) }
    fn axis(&self, dof: usize) -> Vec3 {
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
    fn set_limit(&mut self, axis: usize, lmin: f64, lmax: f64) {
        if lmin > lmax { return; }
        // Map public axis to DoF index for this kind.
        let dof = match self.kind {
            SegmentKind::Spherical => Some(axis),
            SegmentKind::Revolute { axis: own } => (axis == own).then_some(0),
            SegmentKind::Swing => match axis { 0 => Some(0), 2 => Some(1), _ => None },
            SegmentKind::Elbow { axis: own } => {
                if axis == own { Some(0) } else if axis == 1 { Some(1) } else { None }
            }
            SegmentKind::Translate => (0..self.num_dof).find(|&i| self.axis[i] == axis),
            SegmentKind::Null => None,
        };
        if let Some(d) = dof {
            let (lo, hi) = if self.translational() {
                (lmin, lmax)
            } else {
                (lmin.clamp(-std::f64::consts::PI, std::f64::consts::PI),
                 lmax.clamp(-std::f64::consts::PI, std::f64::consts::PI))
            };
            self.limits[d] = Some((lo, hi));
        }
    }
    fn set_weight(&mut self, axis: usize, weight: f64) {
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
}

/// Map 3 DoF flag bits to a joint kind; None if no DoF.
fn create_segment_kind(flag: i32, translate: bool) -> Option<Segment> {
    let axes: Vec<usize> = (0..3).filter(|&a| flag & (1 << a) != 0).collect();
    match axes.len() {
        0 => None,
        1 => Some(if translate {
            Segment::translate(&axes)
        } else {
            Segment::new(SegmentKind::Revolute { axis: axes[0] })
        }),
        2 => Some(if translate {
            Segment::translate(&axes)
        } else if axes[0] + axes[1] == 2 {
            Segment::new(SegmentKind::Swing)
        } else {
            Segment::new(SegmentKind::Elbow { axis: if axes[0] == 0 { 0 } else { 2 } })
        }),
        _ => Some(if translate {
            Segment::translate(&axes)
        } else {
            Segment::new(SegmentKind::Spherical)
        }),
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
    pub segment: usize,
    pub weight_sqrt: f64,
    pub kind: TaskKind,
}

#[derive(Clone, Debug, Default)]
pub struct Solver {
    pub root: Option<usize>,
    pub tasks: Vec<Task>,
    pub freed: bool,
    pub pole_constraint: bool,
    pub get_pole_angle: bool,
    pub pole_tip: Option<usize>,
    pub pole_goal: Vec3,
    pub pole_pole_goal: Vec3,
    pub pole_angle: f32,
    pub root_linear: Mat3,
}

/// World owning segment/solver arenas (the C API's implicit heap).
#[derive(Clone, Debug, Default)]
pub struct IkWorld {
    pub segments: Vec<Segment>,
    pub solvers: Vec<Solver>,
}

impl IkWorld {
    pub fn new() -> Self { Self::default() }

    pub fn create_segment(&mut self, flag: i32) -> usize {
        let rot = create_segment_kind(flag, false);
        let trans = create_segment_kind(flag >> 3, true);
        match (rot, trans) {
            (None, None) => {
                self.segments.push(Segment::new(SegmentKind::Null));
                self.segments.len() - 1
            }
            (None, Some(t)) => {
                self.segments.push(t);
                self.segments.len() - 1
            }
            (Some(r), None) => {
                self.segments.push(r);
                self.segments.len() - 1
            }
            (Some(r), Some(t)) => {
                self.segments.push(r);
                let rot_id = self.segments.len() - 1;
                self.segments.push(t);
                let trans_id = self.segments.len() - 1;
                self.segments[rot_id].composite = Some(trans_id);
                self.segments[trans_id].parent = Some(rot_id);
                self.segments[rot_id].children.insert(0, trans_id);
                rot_id
            }
        }
    }
    pub fn free_segment(&mut self, seg: usize) {
        if let Some(comp) = self.segments[seg].composite {
            self.segments[comp].freed = true;
        }
        if let Some(parent) = self.segments[seg].parent.take() {
            self.segments[parent].children.retain(|&c| c != seg);
        }
        let children = std::mem::take(&mut self.segments[seg].children);
        for c in children { self.segments[c].parent = None; }
        self.segments[seg].freed = true;
    }
    pub fn set_parent(&mut self, seg: usize, parent: Option<usize>) {
        // Children attach under the parent's composite if present.
        let effective = parent.map(|p| self.segments[p].composite.unwrap_or(p));
        if self.segments[seg].parent == effective { return; }
        if let Some(old) = self.segments[seg].parent.take() {
            self.segments[old].children.retain(|&c| c != seg);
        }
        self.segments[seg].parent = effective;
        if let Some(p) = effective {
            self.segments[p].children.insert(0, seg);
        }
    }
    pub fn set_transform(&mut self, seg: usize, start: [f32; 3],
                         rest: &Basis3, basis: &Basis3, length: f32) {
        let mstart = [start[0] as f64, start[1] as f64, start[2] as f64];
        let mrest = from_column_major(rest);
        let mbasis = from_column_major(basis);
        if let Some(comp) = self.segments[seg].composite {
            self.segments[seg].set_transform(mstart, mrest, mbasis, 0.0);
            self.segments[comp].set_transform([0.0; 3], IDENTITY, IDENTITY, length as f64);
        } else {
            self.segments[seg].set_transform(mstart, mrest, mbasis, length as f64);
        }
    }
    /// Route a limit to rotation/translation part; axis 0..5.
    fn route(&self, seg: usize, axis: i32) -> Option<(usize, usize)> {
        if axis >= 3 {
            let target = if self.segments[seg].translational() {
                seg
            } else if let Some(comp) = self.segments[seg].composite {
                if self.segments[comp].translational() { comp } else { return None; }
            } else {
                return None;
            };
            Some((target, (axis - 3) as usize))
        } else if axis >= 0 {
            Some((seg, axis as usize))
        } else {
            None
        }
    }
    pub fn set_limit(&mut self, seg: usize, axis: i32, lmin: f32, lmax: f32) {
        if let Some((target, local)) = self.route(seg, axis) {
            self.segments[target].set_limit(local, lmin as f64, lmax as f64);
        }
    }
    pub fn set_stiffness(&mut self, seg: usize, axis: i32, stiffness: f32) {
        if stiffness < 0.0 { return; }
        let stiffness = stiffness.min(1.0 - IK_STRETCH_STIFF_EPS);
        let weight = 1.0 - stiffness as f64;
        if let Some((target, local)) = self.route(seg, axis) {
            self.segments[target].set_weight(local, weight);
        }
    }
    pub fn basis_change(&self, seg: usize) -> Basis3 {
        let mut target = seg;
        if self.segments[seg].translational() {
            if let Some(comp) = self.segments[seg].composite { target = comp; }
        }
        to_column_major(&self.segments[target].basis_change())
    }
    pub fn translation_change(&self, seg: usize) -> [f32; 3] {
        let mut target = seg;
        if !self.segments[seg].translational() {
            if let Some(comp) = self.segments[seg].composite { target = comp; }
        }
        let c = self.segments[target].translation_change();
        [c[0] as f32, c[1] as f32, c[2] as f32]
    }

    pub fn create_solver(&mut self, root: usize) -> usize {
        self.solvers.push(Solver {
            root: Some(root), root_linear: IDENTITY, ..Default::default()
        });
        self.solvers.len() - 1
    }
    pub fn free_solver(&mut self, solver: usize) {
        self.solvers[solver].tasks.clear();
        self.solvers[solver].freed = true;
    }
    fn tip(&self, seg: usize) -> usize {
        self.segments[seg].composite.unwrap_or(seg)
    }
    pub fn solver_add_goal(&mut self, solver: usize, tip: usize,
                           goal: [f32; 3], weight: f32) {
        let tip = self.tip(tip);
        let goal = [goal[0] as f64, goal[1] as f64, goal[2] as f64];
        let (mut total, mut num, mut cur) = (0.0, 0usize, Some(tip));
        while let Some(i) = cur {
            total += self.segments[i].max_extension;
            num += 1;
            cur = self.segments[i].parent;
        }
        let clamp_length = if num > 0 { total / (2.0 * num as f64) } else { 0.0 };
        self.solvers[solver].tasks.push(Task {
            id: 0, segment: tip, weight_sqrt: (weight as f64).sqrt(),
            kind: TaskKind::Position { goal, clamp_length },
        });
    }
    pub fn solver_add_goal_orientation(&mut self, solver: usize, tip: usize,
                                       goal: &Basis3, weight: f32) {
        let tip = self.tip(tip);
        self.solvers[solver].tasks.push(Task {
            id: 0, segment: tip, weight_sqrt: (weight as f64).sqrt(),
            kind: TaskKind::Orientation { goal: from_column_major(goal) },
        });
    }
    pub fn solver_set_pole_vector_constraint(&mut self, solver: usize, tip: usize,
                                             goal: [f32; 3], pole_goal: [f32; 3],
                                             pole_angle: f32, get_angle: bool) {
        let tip = self.tip(tip);
        let s = &mut self.solvers[solver];
        s.pole_constraint = true;
        s.pole_tip = Some(tip);
        s.pole_goal = [goal[0] as f64, goal[1] as f64, goal[2] as f64];
        s.pole_pole_goal = [pole_goal[0] as f64, pole_goal[1] as f64, pole_goal[2] as f64];
        s.pole_angle = if get_angle { 0.0 } else { pole_angle };
        s.get_pole_angle = get_angle;
    }
    pub fn solver_get_pole_angle(&self, solver: usize) -> f32 {
        self.solvers[solver].pole_angle
    }
    /// Disabled upstream; kept as a documented no-op.
    pub fn solver_add_center_of_mass(&mut self, _solver: usize, _root: usize,
                                     _goal: [f32; 3], _weight: f32) {}

    fn update_transform(&mut self, seg: usize, global_linear: Mat3, global_trans: Vec3) {
        let gs = add(global_trans, mat_vec(&global_linear, self.segments[seg].start));
        self.segments[seg].global_start = gs;
        let linear = mat_mul(&mat_mul(&global_linear, &self.segments[seg].rest_basis),
                             &self.segments[seg].basis);
        self.segments[seg].global_linear = linear;
        self.segments[seg].global_end =
            add(gs, mat_vec(&linear, self.segments[seg].translation));
        let end = self.segments[seg].global_end;
        for child in self.segments[seg].children.clone() {
            self.update_transform(child, linear, end);
        }
    }
    fn collect(&self, seg: usize, out: &mut Vec<usize>) {
        out.push(seg);
        for &child in &self.segments[seg].children {
            self.collect(child, out);
        }
    }

    /// Solve; returns 1 if converged, 0 otherwise (C API convention).
    pub fn solve(&mut self, solver: usize, _tolerance: f32, max_iterations: i32) -> i32 {
        let Some(root) = self.solvers[solver].root else { return 0 };
        let mut seg_list = Vec::new();
        self.collect(root, &mut seg_list);
        let mut num_dof = 0;
        for &seg in &seg_list {
            self.segments[seg].dof_id = num_dof;
            num_dof += self.segments[seg].num_dof;
        }
        if num_dof == 0 || self.solvers[solver].tasks.is_empty() { return 0; }
        // Task ids + weight rescale to sum 1.
        let total_weight: f64 = self.solvers[solver].tasks.iter()
            .map(|t| t.weight_sqrt * t.weight_sqrt).sum();
        if total_weight.abs() < 1e-20 { return 0; }
        for (i, task) in self.solvers[solver].tasks.iter_mut().enumerate() {
            task.id = i * 3;
            let w = task.weight_sqrt * task.weight_sqrt / total_weight;
            task.weight_sqrt = w.sqrt();
        }
        let task_size = self.solvers[solver].tasks.len() * 3;
        let mut solved = false;
        for iterations in 0..max_iterations {
            let root_linear = self.solvers[solver].root_linear;
            self.update_transform(root, root_linear, [0.0; 3]);
            let mut matrix = vec![vec![0.0; num_dof]; task_size];
            let mut beta = vec![0.0; task_size];
            let mut norm_weights = vec![0.0; num_dof];
            for task in self.solvers[solver].tasks.clone() {
                self.fill_task(&task, &mut matrix, &mut beta, &mut norm_weights);
            }
            // Inner clamping loop.
            let mut norm = 0.0f64;
            loop {
                let d_theta = damped_solve(&matrix, &beta, &self.dof_weights(&seg_list));
                let (locked, lock_norm) =
                    self.update_angles(&seg_list, &d_theta, &mut matrix, &mut beta);
                norm = norm.max(lock_norm);
                if !locked {
                    let max_norm = d_theta.iter().zip(&norm_weights)
                        .map(|(d, w)| (d * w).abs()).fold(0.0, f64::max);
                    norm = norm.max(max_norm);
                    break;
                }
            }
            for &seg in &seg_list { self.segments[seg].locked = [false; 3]; }
            if norm < 1e-3 && iterations > 10 {
                solved = true;
                break;
            }
        }
        if solved { 1 } else { 0 }
    }

    fn dof_weights(&self, seg_list: &[usize]) -> Vec<f64> {
        let mut weights = Vec::new();
        for &seg in seg_list {
            for i in 0..self.segments[seg].num_dof {
                weights.push(self.segments[seg].weight[i]);
            }
        }
        weights
    }

    fn fill_task(&self, task: &Task, matrix: &mut [Vec<f64>], beta: &mut [f64],
                 norm_weights: &mut [f64]) {
        let mut chain = Vec::new();
        let mut cur = Some(task.segment);
        while let Some(i) = cur {
            chain.push(i);
            cur = self.segments[i].parent;
        }
        let w = task.weight_sqrt;
        match task.kind {
            TaskKind::Position { goal, clamp_length } => {
                let pos = self.segments[task.segment].global_end;
                let mut d = sub(goal, pos);
                let len = norm(d);
                if len > clamp_length && len > 0.0 {
                    d = scale_v(d, clamp_length / len);
                }
                for k in 0..3 { beta[task.id + k] = d[k] * w; }
                for &si in &chain {
                    let seg = &self.segments[si];
                    let p = sub(seg.global_start, pos);
                    for i in 0..seg.num_dof {
                        let axis = scale_v(seg.axis(i), w);
                        let deriv = if seg.translational() {
                            axis
                        } else {
                            cross(p, axis)
                        };
                        for k in 0..3 {
                            matrix[task.id + k][seg.dof_id + i] =
                                deriv[k] * seg.weight[i].sqrt();
                        }
                        norm_weights[seg.dof_id + i] =
                            if seg.translational() { 1e2 } else { 1.0 };
                    }
                }
            }
            TaskKind::Orientation { goal } => {
                let rot = self.segments[task.segment].global_linear;
                let d_rotm = transpose(&mat_mul(&goal, &transpose(&rot)));
                let d_rot = scale_v(
                    [d_rotm[2][1] - d_rotm[1][2],
                     d_rotm[0][2] - d_rotm[2][0],
                     d_rotm[1][0] - d_rotm[0][1]], -0.5);
                for k in 0..3 { beta[task.id + k] = d_rot[k] * w; }
                for &si in &chain {
                    let seg = &self.segments[si];
                    for i in 0..seg.num_dof {
                        let deriv = if seg.translational() {
                            [0.0; 3]
                        } else {
                            scale_v(seg.axis(i), w)
                        };
                        for k in 0..3 {
                            matrix[task.id + k][seg.dof_id + i] =
                                deriv[k] * seg.weight[i].sqrt();
                        }
                        norm_weights[seg.dof_id + i] =
                            if seg.translational() { 1e2 } else { 1.0 };
                    }
                }
            }
        }
    }

    /// Apply candidate updates or lock the most-violating limited DoF.
    /// Returns (locked_any, lock_norm).
    fn update_angles(&mut self, seg_list: &[usize], d_theta: &[f64],
                     matrix: &mut [Vec<f64>], beta: &mut [f64]) -> (bool, f64) {
        let mut min_seg: Option<usize> = None;
        let (mut min_abs, mut min_delta, mut min_dof) = (1e10, [0.0; 3], 0usize);
        let mut locked = false;
        for &seg_id in seg_list {
            let (clamped, delta, flags) = self.candidate(seg_id, d_theta);
            if clamped {
                for i in 0..self.segments[seg_id].num_dof {
                    if flags[i] && !self.segments[seg_id].locked[i] {
                        if delta[i].abs() < 1e-20 {
                            self.lock_dof(seg_id, i, delta, matrix, beta);
                            locked = true;
                        } else if delta[i].abs() < min_abs {
                            min_abs = delta[i].abs();
                            min_delta = delta;
                            min_seg = Some(seg_id);
                            min_dof = i;
                        }
                    }
                }
            }
        }
        let mut lock_norm = 0.0;
        if let Some(seg_id) = min_seg {
            self.lock_dof(seg_id, min_dof, min_delta, matrix, beta);
            locked = true;
            lock_norm = min_abs;
        }
        if !locked {
            for &seg_id in seg_list {
                self.segments[seg_id].locked = [false; 3];
                self.apply(seg_id);
            }
        }
        (locked, lock_norm)
    }

    fn lock_dof(&mut self, seg_id: usize, dof: usize, delta: Vec3,
                matrix: &mut [Vec<f64>], beta: &mut [f64]) {
        let dofs: Vec<usize> = match self.segments[seg_id].kind {
            SegmentKind::Spherical if dof != 1 => vec![0, 2],
            SegmentKind::Swing => vec![0, 1],
            _ => vec![dof],
        };
        for d in dofs {
            self.segments[seg_id].locked[d] = true;
            let col = self.segments[seg_id].dof_id + d;
            for i in 0..beta.len() {
                beta[i] -= matrix[i][col] * delta[d];
                matrix[i][col] = 0.0;
            }
        }
    }

    fn candidate(&mut self, seg_id: usize, d_theta: &[f64]) -> (bool, Vec3, [bool; 3]) {
        let seg = &mut self.segments[seg_id];
        let dof_id = seg.dof_id;
        let upd = |i: usize| d_theta.get(dof_id + i).copied().unwrap_or(0.0);
        let mut delta = [0.0; 3];
        let mut flags = [false; 3];
        match seg.kind {
            SegmentKind::Null => (false, delta, flags),
            SegmentKind::Spherical | SegmentKind::Swing => {
                let dq = if matches!(seg.kind, SegmentKind::Spherical) {
                    [upd(0), upd(1), upd(2)]
                } else {
                    [upd(0), 0.0, upd(1)]
                };
                seg.new_basis = mat_mul(&seg.basis, &rodrigues(dq));
                (false, delta, flags)
            }
            SegmentKind::Revolute { .. } => {
                if seg.locked[0] { return (false, delta, flags); }
                seg.new_angle = seg.angle + upd(0);
                if let Some((lo, hi)) = seg.limits[0] {
                    if seg.new_angle > hi {
                        delta[0] = hi - seg.angle; seg.new_angle = hi; flags[0] = true;
                    } else if seg.new_angle < lo {
                        delta[0] = lo - seg.angle; seg.new_angle = lo; flags[0] = true;
                    }
                }
                (flags[0], delta, flags)
            }
            SegmentKind::Elbow { .. } => {
                if !seg.locked[0] {
                    seg.new_angle = seg.angle + upd(0);
                    if let Some((lo, hi)) = seg.limits[0] {
                        if seg.new_angle > hi {
                            delta[0] = hi - seg.angle; seg.new_angle = hi; flags[0] = true;
                        } else if seg.new_angle < lo {
                            delta[0] = lo - seg.angle; seg.new_angle = lo; flags[0] = true;
                        }
                    }
                }
                if !seg.locked[1] {
                    seg.new_twist = seg.twist + upd(1);
                    if let Some((lo, hi)) = seg.limits[1] {
                        if seg.new_twist > hi {
                            delta[1] = hi - seg.twist; seg.new_twist = hi; flags[1] = true;
                        } else if seg.new_twist < lo {
                            delta[1] = lo - seg.twist; seg.new_twist = lo; flags[1] = true;
                        }
                    }
                }
                (flags[0] || flags[1], delta, flags)
            }
            SegmentKind::Translate => {
                let mut dof = 0;
                let mut clamped = false;
                for i in 0..3 {
                    if !seg.axis_enabled[i] {
                        seg.new_translation[i] = seg.translation[i];
                        continue;
                    }
                    if !seg.locked[dof] {
                        seg.new_translation[i] = seg.translation[i] + upd(dof);
                        if let Some((lo, hi)) = seg.limits[dof] {
                            if seg.new_translation[i] > hi {
                                delta[dof] = hi - seg.translation[i];
                                seg.new_translation[i] = hi;
                                clamped = true; flags[dof] = true;
                            } else if seg.new_translation[i] < lo {
                                delta[dof] = lo - seg.translation[i];
                                seg.new_translation[i] = lo;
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

    fn apply(&mut self, seg_id: usize) {
        let seg = &mut self.segments[seg_id];
        match seg.kind {
            SegmentKind::Spherical | SegmentKind::Swing => seg.basis = seg.new_basis,
            SegmentKind::Revolute { axis } => {
                seg.angle = seg.new_angle;
                seg.basis = rotation(seg.angle, axis);
            }
            SegmentKind::Elbow { axis } => {
                seg.angle = seg.new_angle;
                seg.twist = seg.new_twist;
                seg.basis = mat_mul(&rotation(seg.angle, axis), &rotation(seg.twist, 1));
            }
            SegmentKind::Translate => seg.translation = seg.new_translation,
            SegmentKind::Null => {}
        }
    }

    /// Pole-vector pre-rotation of the root (lookat construction).
    pub fn apply_pole_constraint(&mut self, solver: usize) {
        if !self.solvers[solver].pole_constraint { return; }
        let position_tasks = self.solvers[solver].tasks.iter()
            .filter(|t| matches!(t.kind, TaskKind::Position { .. })).count();
        if position_tasks >= 2 {
            self.solvers[solver].pole_constraint = false;
            return;
        }
        let (Some(root), Some(tip)) =
            (self.solvers[solver].root, self.solvers[solver].pole_tip) else { return };
        self.update_transform(root, self.solvers[solver].root_linear, [0.0; 3]);
        let root_pos = self.segments[root].global_start;
        let end_pos = self.segments[tip].global_end;
        let root_basis = self.segments[root].global_linear;
        let angle = self.solvers[solver].pole_angle as f64;
        let dir = normalize(sub(end_pos, root_pos));
        let up = add(scale_v(column(&root_basis, 0), angle.cos()),
                     scale_v(column(&root_basis, 2), angle.sin()));
        let pole_dir = if self.solvers[solver].get_pole_angle {
            dir
        } else {
            normalize(sub(self.solvers[solver].pole_goal, root_pos))
        };
        let pole_up = normalize(sub(self.solvers[solver].pole_pole_goal, root_pos));
        let lookat = |d: Vec3, u: Vec3| -> Mat3 {
            let row0 = normalize(cross(d, u));
            [row0, cross(row0, d), scale_v(d, -1.0)]
        };
        let mat = lookat(dir, up);
        let pole_mat = lookat(pole_dir, pole_up);
        if self.solvers[solver].get_pole_angle {
            let dot = mat[1][0] * pole_mat[1][0]
                + mat[1][1] * pole_mat[1][1] + mat[1][2] * pole_mat[1][2];
            let mut a = dot.clamp(-1.0, 1.0).acos();
            let dt_vec = add(scale_v(mat[1], a.cos()), scale_v(mat[0], a.sin()));
            let root_z = column(&root_basis, 2);
            if root_z[0] * dt_vec[0] + root_z[1] * dt_vec[1] + root_z[2] * dt_vec[2] > 0.0 {
                a = -a;
            }
            self.solvers[solver].pole_angle = a as f32;
            self.solvers[solver].get_pole_angle = false;
            self.apply_pole_constraint(solver);
        } else {
            let trans = mat_mul(&transpose(&pole_mat), &mat);
            self.solvers[solver].root_linear =
                mat_mul(&trans, &self.solvers[solver].root_linear);
        }
    }
}

/// d = 0.8 * W J^T (J J^T + lambda I)^-1 beta, pi/4 step cap.
fn damped_solve(matrix: &[Vec<f64>], beta: &[f64], weights: &[f64]) -> Vec<f64> {
    let n = beta.len();
    let dof = weights.len();
    if n == 0 || dof == 0 { return vec![0.0; dof]; }
    let mut a = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            a[i][j] = matrix[i].iter().zip(&matrix[j]).map(|(x, y)| x * y).sum();
        }
        a[i][i] += 1e-8;
    }
    let y = solve_linear(&mut a, beta);
    let mut d: Vec<f64> = (0..dof).map(|col| {
        0.8 * weights[col] * (0..n).map(|i| matrix[i][col] * y[i]).sum::<f64>()
    }).collect();
    let max_angle = d.iter().map(|x| x.abs()).fold(0.0, f64::max);
    let cap = std::f64::consts::FRAC_PI_4;
    if max_angle > cap {
        let damp = cap / (cap + max_angle);
        for x in &mut d { *x *= damp; }
    }
    d
}

fn solve_linear(a: &mut [Vec<f64>], b: &[f64]) -> Vec<f64> {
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

#[cfg(test)]
mod tests {
    use super::*;
    const I: Basis3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    #[test]
    fn composite_creation_and_routing() {
        let mut world = IkWorld::new();
        let seg = world.create_segment(IK_XDOF | IK_YDOF | IK_ZDOF | IK_TRANS_YDOF);
        assert!(world.segments[seg].composite.is_some());
        assert_eq!(world.segments[seg].kind, SegmentKind::Spherical);
        world.set_transform(seg, [0.0; 3], &I, &I, 2.0);
        let comp = world.segments[seg].composite.unwrap();
        assert_eq!(world.segments[comp].translation, [0.0, 2.0, 0.0]);
        world.set_limit(seg, 4, 1.0, 3.0); // IK_TRANS_Y
        assert_eq!(world.segments[comp].limits[0], Some((1.0, 3.0)));
        let null = world.create_segment(0);
        assert_eq!(world.segments[null].kind, SegmentKind::Null);
        let swing = world.create_segment(IK_XDOF | IK_ZDOF);
        assert_eq!(world.segments[swing].kind, SegmentKind::Swing);
        let elbow = world.create_segment(IK_YDOF | IK_ZDOF);
        assert_eq!(world.segments[elbow].kind, SegmentKind::Elbow { axis: 2 });
    }
    #[test]
    fn two_link_solve_reaches_goal() {
        let mut world = IkWorld::new();
        let root = world.create_segment(IK_XDOF);
        let tip = world.create_segment(IK_XDOF);
        world.set_transform(root, [0.0; 3], &I, &I, 1.0);
        world.set_transform(tip, [0.0; 3], &I, &I, 1.0);
        world.set_parent(tip, Some(root));
        let solver = world.create_solver(root);
        world.solver_add_goal(solver, tip, [0.0, 1.0, 1.0], 1.0);
        world.solve(solver, 0.0, 100);
        world.update_transform(root, IDENTITY, [0.0; 3]);
        let end = world.segments[tip].global_end;
        assert!(norm(sub(end, [0.0, 1.0, 1.0])) < 0.05, "end={end:?}");
        // Basis change is a rotation (columns unit length).
        let change = world.basis_change(root);
        let col_len = (change[0][0].powi(2) + change[0][1].powi(2)
            + change[0][2].powi(2)).sqrt();
        assert!((col_len - 1.0).abs() < 1e-5);
    }
}
