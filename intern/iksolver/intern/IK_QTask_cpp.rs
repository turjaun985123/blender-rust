//! Task Jacobian computation (mirror of `intern/IK_QTask.cpp`).
//!
//! Position: beta is the (length-clamped) tip-to-goal vector; each
//! ancestor DoF derivative is `axis x (start - tip)` for rotation, the
//! axis itself for translation. Orientation: beta from the skew part of
//! the relative rotation; derivatives are the axes (zero for
//! translation). Center of mass is unfinished upstream (unit masses);
//! implemented as written there. Segments are snapshots in an arena.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QTask.cpp";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const IK_EPSILON: f64 = 1e-20;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale_v(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn transpose(m: &Mat3) -> Mat3 {
    [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]]
}
fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
    } }
    r
}

/// Segment snapshot the tasks read (stand-in for IK_QSegment).
#[derive(Clone, Debug)]
pub struct Segment {
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub num_dof: usize,
    pub dof_id: usize,
    pub translational: bool,
    pub max_extension: f64,
    pub global_start: Vec3,
    pub global_end: Vec3,
    pub global_linear: Mat3,
    /// World axis per DoF.
    pub axes: Vec<Vec3>,
}
impl Segment {
    pub fn axis(&self, dof: usize) -> Vec3 {
        self.axes.get(dof).copied().unwrap_or([0.0; 3])
    }
}

/// Jacobian sink: beta rows and derivative columns.
#[derive(Clone, Debug, Default)]
pub struct Jacobian {
    pub beta: Vec<f64>,
    pub derivatives: Vec<Vec<f64>>, // [row][dof]
    pub norm_weights: Vec<f64>,
}
impl Jacobian {
    pub fn new(task_size: usize, dof: usize) -> Self {
        Self {
            beta: vec![0.0; task_size],
            derivatives: vec![vec![0.0; dof]; task_size],
            norm_weights: vec![0.0; dof],
        }
    }
    pub fn set_betas(&mut self, id: usize, v: Vec3) {
        for k in 0..3 {
            if id + k < self.beta.len() { self.beta[id + k] = v[k]; }
        }
    }
    pub fn set_derivatives(&mut self, id: usize, dof_id: usize, v: Vec3, norm_weight: f64) {
        for k in 0..3 {
            if id + k < self.derivatives.len() && dof_id < self.derivatives[id + k].len() {
                self.derivatives[id + k][dof_id] = v[k];
            }
        }
        if dof_id < self.norm_weights.len() { self.norm_weights[dof_id] = norm_weight; }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TaskKind {
    Position { goal: Vec3, clamp_length: f64 },
    Orientation { goal: Mat3, distance: f64 },
    CenterOfMass { goal_center: Vec3, total_mass_inv: f64, distance: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IkQTask {
    pub id: usize,
    pub size: usize,
    pub primary: bool,
    pub active: bool,
    pub segment: usize,
    pub weight_sqrt: f64,
    pub kind: TaskKind,
}

impl IkQTask {
    fn base(primary: bool, segment: usize, kind: TaskKind) -> Self {
        Self { id: 0, size: 3, primary, active: true, segment, weight_sqrt: 1.0, kind }
    }
    /// Clamp length = mean max-extension of the ancestor chain, halved.
    pub fn position(primary: bool, segment: usize, goal: Vec3, arena: &[Segment]) -> Self {
        let (mut total, mut num) = (0.0, 0usize);
        let mut cur = Some(segment);
        while let Some(i) = cur {
            total += arena[i].max_extension;
            num += 1;
            cur = arena[i].parent;
        }
        let clamp_length = if num > 0 { total / (2.0 * num as f64) } else { 0.0 };
        Self::base(primary, segment, TaskKind::Position { goal, clamp_length })
    }
    pub fn orientation(primary: bool, segment: usize, goal: Mat3) -> Self {
        Self::base(primary, segment, TaskKind::Orientation { goal, distance: 0.0 })
    }
    pub fn center_of_mass(primary: bool, segment: usize, goal_center: Vec3,
                          arena: &[Segment]) -> Self {
        let mass = compute_total_mass(arena, segment);
        let total_mass_inv = if mass.abs() < IK_EPSILON { mass } else { 1.0 / mass };
        Self::base(primary, segment,
                   TaskKind::CenterOfMass { goal_center, total_mass_inv, distance: 0.0 })
    }
    pub fn weight(&self) -> f64 { self.weight_sqrt * self.weight_sqrt }
    pub fn set_weight(&mut self, weight: f64) { self.weight_sqrt = weight.sqrt(); }
    pub fn position_task(&self) -> bool { matches!(self.kind, TaskKind::Position { .. }) }
    pub fn scale(&mut self, scale: f64) {
        match &mut self.kind {
            TaskKind::Position { goal, clamp_length } => {
                *goal = scale_v(*goal, scale);
                *clamp_length *= scale;
            }
            TaskKind::Orientation { .. } => {}
            TaskKind::CenterOfMass { goal_center, distance, .. } => {
                *goal_center = scale_v(*goal_center, scale);
                *distance *= scale;
            }
        }
    }

    pub fn distance(&self, arena: &[Segment]) -> f64 {
        match self.kind {
            TaskKind::Position { goal, .. } =>
                norm(sub(goal, arena[self.segment].global_end)),
            TaskKind::Orientation { distance, .. } => distance,
            TaskKind::CenterOfMass { distance, .. } => distance,
        }
    }

    pub fn compute_jacobian(&mut self, arena: &[Segment], jacobian: &mut Jacobian) {
        match self.kind {
            TaskKind::Position { goal, clamp_length } =>
                self.position_jacobian(arena, jacobian, goal, clamp_length),
            TaskKind::Orientation { goal, .. } =>
                self.orientation_jacobian(arena, jacobian, goal),
            TaskKind::CenterOfMass { goal_center, total_mass_inv, .. } =>
                self.com_jacobian(arena, jacobian, goal_center, total_mass_inv),
        }
    }

    fn ancestors(&self, arena: &[Segment]) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut cur = Some(self.segment);
        while let Some(i) = cur {
            chain.push(i);
            cur = arena[i].parent;
        }
        chain
    }

    fn position_jacobian(&self, arena: &[Segment], jacobian: &mut Jacobian,
                         goal: Vec3, clamp_length: f64) {
        let pos = arena[self.segment].global_end;
        let mut d_pos = sub(goal, pos);
        let length = norm(d_pos);
        if length > clamp_length && length > 0.0 {
            d_pos = scale_v(d_pos, clamp_length / length);
        }
        jacobian.set_betas(self.id, scale_v(d_pos, self.weight_sqrt));
        for seg_id in self.ancestors(arena) {
            let seg = &arena[seg_id];
            let p = sub(seg.global_start, pos);
            for i in 0..seg.num_dof {
                let axis = scale_v(seg.axis(i), self.weight_sqrt);
                if seg.translational {
                    jacobian.set_derivatives(self.id, seg.dof_id + i, axis, 1e2);
                } else {
                    jacobian.set_derivatives(self.id, seg.dof_id + i, cross(p, axis), 1.0);
                }
            }
        }
    }

    fn orientation_jacobian(&mut self, arena: &[Segment], jacobian: &mut Jacobian,
                            goal: Mat3) {
        let rot = arena[self.segment].global_linear;
        // Relative rotation, transposed as upstream.
        let d_rotm = transpose(&mat_mul(&goal, &transpose(&rot)));
        let d_rot = scale_v(
            [d_rotm[2][1] - d_rotm[1][2],
             d_rotm[0][2] - d_rotm[2][0],
             d_rotm[1][0] - d_rotm[0][1]],
            -0.5,
        );
        if let TaskKind::Orientation { distance, .. } = &mut self.kind {
            *distance = norm(d_rot);
        }
        jacobian.set_betas(self.id, scale_v(d_rot, self.weight_sqrt));
        for seg_id in self.ancestors(arena) {
            let seg = &arena[seg_id];
            for i in 0..seg.num_dof {
                if seg.translational {
                    jacobian.set_derivatives(self.id, seg.dof_id + i, [0.0; 3], 1e2);
                } else {
                    let axis = scale_v(seg.axis(i), self.weight_sqrt);
                    jacobian.set_derivatives(self.id, seg.dof_id + i, axis, 1.0);
                }
            }
        }
    }

    fn com_jacobian(&mut self, arena: &[Segment], jacobian: &mut Jacobian,
                    goal_center: Vec3, total_mass_inv: f64) {
        let center = scale_v(compute_center(arena, self.segment), total_mass_inv);
        let d_pos = sub(goal_center, center);
        if let TaskKind::CenterOfMass { distance, .. } = &mut self.kind {
            *distance = norm(d_pos);
        }
        jacobian.set_betas(self.id, scale_v(d_pos, self.weight_sqrt));
        self.jacobian_segment(arena, jacobian, center, self.segment, total_mass_inv);
    }

    fn jacobian_segment(&self, arena: &[Segment], jacobian: &mut Jacobian,
                        center: Vec3, seg_id: usize, total_mass_inv: f64) {
        let seg = &arena[seg_id];
        let p = sub(center, seg.global_start);
        for i in 0..seg.num_dof {
            let axis = scale_v(seg.axis(i), self.weight_sqrt * total_mass_inv);
            if seg.translational {
                jacobian.set_derivatives(self.id, seg.dof_id + i, axis, 1e2);
            } else {
                jacobian.set_derivatives(self.id, seg.dof_id + i, cross(axis, p), 1.0);
            }
        }
        for &child in &seg.children {
            self.jacobian_segment(arena, jacobian, center, child, total_mass_inv);
        }
    }
}

/// Unit mass per segment (upstream mass query is stubbed out).
pub fn compute_total_mass(arena: &[Segment], segment: usize) -> f64 {
    1.0 + arena[segment].children.iter()
        .map(|&c| compute_total_mass(arena, c)).sum::<f64>()
}
pub fn compute_center(arena: &[Segment], segment: usize) -> Vec3 {
    arena[segment].children.iter()
        .fold(arena[segment].global_start, |acc, &c| add(acc, compute_center(arena, c)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seg(parent: Option<usize>, dof_id: usize, start: Vec3, end: Vec3) -> Segment {
        Segment {
            parent, children: vec![], num_dof: 1, dof_id, translational: false,
            max_extension: 1.0, global_start: start, global_end: end,
            global_linear: IDENTITY, axes: vec![[1.0, 0.0, 0.0]],
        }
    }
    #[test]
    fn position_task_derivative() {
        // Two-link chain along +Y, X-axis joints: rotating root about X
        // moves tip in -Z... p = start-tip = (0,-2,0), p x axis = (0,0,2)? 
        // cross((0,-2,0),(1,0,0)) = (0*0-0*0, 0*1-0*0, 0*0-(-2)*1) = (0,0,2).
        let arena = vec![
            seg(None, 0, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            seg(Some(0), 1, [0.0, 1.0, 0.0], [0.0, 2.0, 0.0]),
        ];
        let mut task = IkQTask::position(true, 1, [0.0, 2.0, 0.5], &arena);
        assert!((task.distance(&arena) - 0.5).abs() < 1e-12);
        let mut j = Jacobian::new(3, 2);
        task.compute_jacobian(&arena, &mut j);
        // clamp_length = (1+1)/(2*2) = 0.5, beta unclamped.
        assert_eq!(j.beta, vec![0.0, 0.0, 0.5]);
        assert_eq!(j.derivatives[2][0], 2.0);
        assert_eq!(j.derivatives[2][1], 1.0);
    }
    #[test]
    fn orientation_zero_at_goal() {
        let arena = vec![seg(None, 0, [0.0; 3], [0.0, 1.0, 0.0])];
        let mut task = IkQTask::orientation(true, 0, IDENTITY);
        let mut j = Jacobian::new(3, 1);
        task.compute_jacobian(&arena, &mut j);
        assert_eq!(j.beta, vec![0.0, 0.0, 0.0]);
        assert_eq!(task.distance(&arena), 0.0);
    }
}
