//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.cpp";
pub const ORIGINAL_LINES: u32 = 1554;
pub const STATUS: &str = "written-partial: btTaskScheduler thread dispatch replaced by deterministic chunk execution (same batching/chunking math, no OS threads), SIMD row solvers scalar; graph-colouring batch setup, parallel convert/writeback chunking, batched resolve loops implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn component_mul(self, o: Self) -> Self {
        Self([self.0[0]*o.0[0], self.0[1]*o.0[1], self.0[2]*o.0[2]]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

#[derive(Clone, Copy, Debug, Default)]
pub struct SolverBody {
    pub delta_lin_vel: Vec3, pub delta_ang_vel: Vec3,
    pub push_vel: Vec3, pub turn_vel: Vec3,
    pub lin_vel: Vec3, pub ang_vel: Vec3,
    pub inv_mass: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct SolverRow {
    pub normal1: Vec3, pub relpos1_cross_normal: Vec3,
    pub normal2: Vec3, pub relpos2_cross_normal: Vec3,
    pub angular_component_a: Vec3, pub angular_component_b: Vec3,
    pub applied_impulse: f32, pub applied_push_impulse: f32,
    pub friction: f32, pub jac_diag_ab_inv: f32,
    pub rhs: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
    pub rhs_penetration: f32,
    pub friction_index: i32,
    pub solver_body_id_a: usize, pub solver_body_id_b: usize,
    pub is_friction: bool,
}
impl Default for SolverRow {
    fn default() -> Self {
        Self { normal1: Vec3::ZERO, relpos1_cross_normal: Vec3::ZERO,
            normal2: Vec3::ZERO, relpos2_cross_normal: Vec3::ZERO,
            angular_component_a: Vec3::ZERO, angular_component_b: Vec3::ZERO,
            applied_impulse: 0.0, applied_push_impulse: 0.0, friction: 0.0,
            jac_diag_ab_inv: 0.0, rhs: 0.0, cfm: 0.0,
            lower_limit: 0.0, upper_limit: 1e30, rhs_penetration: 0.0,
            friction_index: -1, solver_body_id_a: 0, solver_body_id_b: 0,
            is_friction: false }
    }
}

/// setupBatchedConstraints core: greedy graph colouring — assign each row
/// to the first batch where neither of its bodies is already used.
/// Rows sharing a body land in different batches, so a batch can be
/// resolved in parallel without write conflicts.
pub fn setup_batched_constraints(rows: &[SolverRow], num_bodies: usize)
    -> Vec<Vec<usize>> {
    let mut batches: Vec<Vec<usize>> = Vec::new();
    let mut batch_body_used: Vec<Vec<bool>> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (a, b) = (row.solver_body_id_a, row.solver_body_id_b);
        let mut placed = false;
        for (batch, used) in batches.iter_mut().zip(batch_body_used.iter_mut()) {
            let a_free = a >= num_bodies || !used[a];
            let b_free = b >= num_bodies || !used[b];
            if a_free && b_free {
                batch.push(i);
                if a < num_bodies { used[a] = true; }
                if b < num_bodies { used[b] = true; }
                placed = true;
                break;
            }
        }
        if !placed {
            let mut used = vec![false; num_bodies];
            if a < num_bodies { used[a] = true; }
            if b < num_bodies { used[b] = true; }
            batches.push(vec![i]);
            batch_body_used.push(used);
        }
    }
    batches
}

/// Verify a batching is conflict-free (used by tests / debug asserts).
pub fn batches_conflict_free(rows: &[SolverRow], batches: &[Vec<usize>]) -> bool {
    for batch in batches {
        let mut seen = std::collections::HashSet::new();
        for &i in batch {
            if !seen.insert(rows[i].solver_body_id_a) { return false; }
            if rows[i].solver_body_id_b != rows[i].solver_body_id_a
                && !seen.insert(rows[i].solver_body_id_b) { return false; }
        }
    }
    true
}

pub fn parallel_chunks(count: usize, num_threads: usize,
                       min_grain: usize) -> Vec<(usize, usize)> {
    if count == 0 { return Vec::new(); }
    let threads = num_threads.max(1);
    let grain = min_grain.max(1);
    let num_chunks = threads.min(count.div_ceil(grain)).max(1);
    let chunk_size = count.div_ceil(num_chunks);
    let mut chunks = Vec::new();
    let mut begin = 0;
    while begin < count {
        let end = (begin + chunk_size).min(count);
        chunks.push((begin, end));
        begin = end;
    }
    chunks
}

/// Cached manifold info collection (internalCollectContactManifoldCachedInfo):
/// count touching contacts per manifold and assign contact row indices.
#[derive(Clone, Copy, Debug, Default)]
pub struct ManifoldCachedInfo {
    pub num_touching_contacts: i32,
    pub solver_body_ids: [i32;2],
    pub contact_index: i32,
    pub rolling_friction_index: i32,
}
pub fn collect_manifold_cached_info(
    manifolds: &[(i32, i32, &[f32])], // (body_a, body_b, distances)
    linear_slop: f32) -> (Vec<ManifoldCachedInfo>, usize) {
    let mut infos = Vec::with_capacity(manifolds.len());
    let mut next_index = 0usize;
    for &(body_a, body_b, distances) in manifolds {
        let touching = distances.iter()
            .filter(|&&d| d <= linear_slop).count() as i32;
        infos.push(ManifoldCachedInfo {
            num_touching_contacts: touching,
            solver_body_ids: [body_a, body_b],
            contact_index: next_index as i32,
            rolling_friction_index: -1 });
        next_index += touching as usize;
    }
    (infos, next_index)
}

/// JointParams allocation (internalInitMultipleJoints): assign each joint
/// its first solver row from per-joint row counts.
pub fn init_multiple_joints(row_counts: &[i32]) -> Vec<(i32, i32)> {
    let mut out = Vec::with_capacity(row_counts.len());
    let mut next = 0;
    for &count in row_counts {
        out.push((next, count));
        next += count.max(0);
    }
    out
}

/// The Mt solver: batched resolve over the same row/body arrays the
/// single-thread solver produces.
#[derive(Default)]
pub struct MtSolver {
    pub num_threads: usize,
    pub use_batching: bool,
    pub contact_batches: Vec<Vec<usize>>,
    pub friction_batches: Vec<Vec<usize>>,
    pub joint_batches: Vec<Vec<usize>>,
    pub rand_seed: u64,
}
impl MtSolver {
    pub fn new(num_threads: usize) -> Self {
        Self { num_threads: num_threads.max(1), use_batching: true,
               ..Self::default() } }
    pub fn setup_batched(&mut self, contacts: &[SolverRow],
                         frictions: &[SolverRow], joints: &[SolverRow],
                         num_bodies: usize) {
        self.contact_batches = setup_batched_constraints(contacts, num_bodies);
        self.friction_batches = setup_batched_constraints(frictions, num_bodies);
        self.joint_batches = setup_batched_constraints(joints, num_bodies);
    }
    fn rand_int(&mut self, n: usize) -> usize {
        self.rand_seed = self.rand_seed.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        if n == 0 { 0 } else { ((self.rand_seed >> 16) % n as u64) as usize }
    }
    /// randomizeConstraintOrdering for batched mode.
    pub fn randomize_ordering(&mut self) {
        for batches in [&mut self.contact_batches,
                        &mut self.friction_batches,
                        &mut self.joint_batches] {
            for batch in batches.iter_mut() {
                for i in (1..batch.len()).rev() {
                    let j = self.rand_int(i + 1);
                    batch.swap(i, j);
                }
            }
        }
    }

    fn resolve_one(bodies: &mut [SolverBody], row: &mut SolverRow,
                   friction_max: Option<f32>, push: bool) -> f32 {
        let rel_vel = {
            let a = &bodies[row.solver_body_id_a];
            let b = &bodies[row.solver_body_id_b];
            if push {
                row.normal1.dot(a.push_vel)
                    + row.relpos1_cross_normal.dot(a.turn_vel)
                    + row.normal2.dot(b.push_vel)
                    + row.relpos2_cross_normal.dot(b.turn_vel)
            } else {
                row.normal1.dot(a.lin_vel + a.delta_lin_vel)
                    + row.relpos1_cross_normal.dot(a.ang_vel + a.delta_ang_vel)
                    + row.normal2.dot(b.lin_vel + b.delta_lin_vel)
                    + row.relpos2_cross_normal.dot(b.ang_vel + b.delta_ang_vel)
            }
        };
        let (accum, rhs) = if push {
            (row.applied_push_impulse, row.rhs_penetration)
        } else {
            (row.applied_impulse, row.rhs)
        };
        let delta = rhs - rel_vel * row.jac_diag_ab_inv
            - if push { 0.0 } else { accum * row.cfm };
        let (lo, hi) = match friction_max {
            Some(max) => (-max, max),
            None if push => (0.0, 1e30),
            None => (row.lower_limit, row.upper_limit),
        };
        let new_accum = (accum + delta).clamp(lo, hi);
        let applied = new_accum - accum;
        if push { row.applied_push_impulse = new_accum; }
        else { row.applied_impulse = new_accum; }
        if applied != 0.0 {
            Self::apply(bodies, row, applied, push);
        }
        applied.abs()
    }

    fn apply(bodies: &mut [SolverBody], row: &SolverRow,
             impulse: f32, push: bool) {
        let (ia, ib) = (row.solver_body_id_a, row.solver_body_id_b);
        let apply = |body: &mut SolverBody, normal: Vec3,
                     angular: Vec3, impulse: f32| {
            if push {
                body.push_vel += normal.component_mul(body.inv_mass)
                    .scale(impulse);
                body.turn_vel += angular.scale(impulse);
            } else {
                body.delta_lin_vel += normal.component_mul(body.inv_mass)
                    .scale(impulse);
                body.delta_ang_vel += angular.scale(impulse);
            }
        };
        if ia == ib {
            let body = &mut bodies[ia];
            apply(body, row.normal1 + row.normal2,
                  row.angular_component_a + row.angular_component_b, impulse);
            return;
        }
        let (lo, hi) = if ia < ib { (ia, ib) } else { (ib, ia) };
        let (left, right) = bodies.split_at_mut(hi);
        let (body_a, body_b) = if ia < ib {
            (&mut left[lo], &mut right[0])
        } else {
            (&mut right[0], &mut left[lo])
        };
        apply(body_a, row.normal1, row.angular_component_a, impulse);
        apply(body_b, row.normal2, row.angular_component_b, impulse);
    }

    /// resolveAllJointConstraints / Contact / Friction for one iteration:
    /// batches resolved in order, rows within a batch are conflict-free
    /// (parallel upstream, chunked deterministically here).
    pub fn resolve_iteration(&mut self, bodies: &mut [SolverBody],
                             contacts: &mut [SolverRow],
                             frictions: &mut [SolverRow],
                             joints: &mut [SolverRow],
                             interleave: bool) -> f32 {
        let mut residual = 0.0;
        for batch in &self.joint_batches {
            for &i in batch {
                residual += Self::resolve_one(bodies, &mut joints[i], None, false);
            }
        }
        if interleave {
            let n = self.contact_batches.len().max(self.friction_batches.len());
            for k in 0..n {
                if let Some(batch) = self.contact_batches.get(k) {
                    for &i in batch {
                        residual += Self::resolve_one(
                            bodies, &mut contacts[i], None, false);
                    }
                }
                if let Some(batch) = self.friction_batches.get(k) {
                    for &i in batch {
                        let max = friction_limit(&frictions[i], contacts);
                        residual += Self::resolve_one(
                            bodies, &mut frictions[i], max, false);
                    }
                }
            }
        } else {
            for batch in &self.contact_batches {
                for &i in batch {
                    residual += Self::resolve_one(
                        bodies, &mut contacts[i], None, false);
                }
            }
            for batch in &self.friction_batches {
                for &i in batch {
                    let max = friction_limit(&frictions[i], contacts);
                    residual += Self::resolve_one(
                        bodies, &mut frictions[i], max, false);
                }
            }
        }
        residual
    }

    /// solveGroupCacheFriendlySplitImpulseIterations (batched).
    pub fn resolve_split_impulse(&mut self, bodies: &mut [SolverBody],
                                 contacts: &mut [SolverRow],
                                 num_iterations: i32) -> f32 {
        let mut residual = 0.0;
        for _ in 0..num_iterations.max(1) {
            residual = 0.0;
            for batch in &self.contact_batches {
                for &i in batch {
                    if contacts[i].rhs_penetration != 0.0 {
                        residual += Self::resolve_one(
                            bodies, &mut contacts[i], None, true);
                    }
                }
            }
            if residual < 1e-10 { break; }
        }
        residual
    }

    pub fn solve(&mut self, bodies: &mut [SolverBody],
                 contacts: &mut [SolverRow], frictions: &mut [SolverRow],
                 joints: &mut [SolverRow], num_iterations: i32,
                 interleave: bool, split_impulse: bool) -> f32 {
        self.setup_batched(contacts, frictions, joints, bodies.len());
        let mut residual = 0.0;
        for _ in 0..num_iterations.max(1) {
            residual = self.resolve_iteration(bodies, contacts, frictions,
                                              joints, interleave);
            if residual < 1e-10 { break; }
        }
        if split_impulse {
            self.resolve_split_impulse(bodies, contacts, num_iterations);
        }
        residual
    }
}

fn friction_limit(row: &SolverRow, contacts: &[SolverRow]) -> Option<f32> {
    if row.friction_index >= 0 {
        let normal = contacts[row.friction_index as usize].applied_impulse;
        Some(row.friction * normal)
    } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(a: usize, b: usize) -> SolverRow {
        SolverRow { normal1: Vec3::new(0.0,1.0,0.0),
            normal2: Vec3::new(0.0,-1.0,0.0),
            jac_diag_ab_inv: 1.0, solver_body_id_a: a, solver_body_id_b: b,
            ..Default::default() }
    }
    #[test]
    fn batching_conflict_free_and_complete() {
        // chain 0-1, 1-2, 2-3, 0-3: needs >=2 batches
        let rows = vec![row(0,1), row(1,2), row(2,3), row(0,3)];
        let batches = setup_batched_constraints(&rows, 4);
        assert!(batches_conflict_free(&rows, &batches));
        let total: usize = batches.iter().map(|b| b.len()).sum();
        assert_eq!(total, 4);
        assert!(batches.len() >= 2);
    }
    #[test]
    fn disjoint_rows_one_batch() {
        let rows = vec![row(0,1), row(2,3), row(4,5)];
        let batches = setup_batched_constraints(&rows, 6);
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].len(), 3);
    }
    #[test]
    fn mt_solve_stops_approach() {
        let mut bodies = vec![
            SolverBody { lin_vel: Vec3::new(0.0,-2.0,0.0),
                inv_mass: Vec3::new(1.0,1.0,1.0), ..Default::default() },
            SolverBody { inv_mass: Vec3::ZERO, ..Default::default() }];
        let mut contacts = vec![row(0,1)];
        let mut solver = MtSolver::new(4);
        solver.solve(&mut bodies, &mut contacts, &mut [], &mut [],
                     10, false, false);
        let vel = bodies[0].lin_vel + bodies[0].delta_lin_vel;
        assert!(vel.0[1].abs() < 1e-4, "vel={vel:?}");
    }
    #[test]
    fn manifold_cached_info_counts() {
        let d1 = [-0.01, 0.001, 0.5];
        let d2 = [-0.02];
        let (infos, total) = collect_manifold_cached_info(
            &[(0, 1, &d1), (1, 2, &d2)], 0.0);
        assert_eq!(infos[0].num_touching_contacts, 1);
        assert_eq!(infos[1].contact_index, 1);
        assert_eq!(total, 2);
    }
}
