//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.cpp";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: btTaskScheduler thread dispatch replaced by deterministic chunk execution (same chunking math); solver-pool island dispatch, parallel predict/integrate/predictive-contact phases implemented over body arrays";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self::new(
        self.0[1]*o.0[2]-self.0[2]*o.0[1], self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

/// Rigid body subset the Mt phases touch.
#[derive(Clone, Copy, Debug)]
pub struct MtBody {
    pub origin: Vec3,
    pub quat: [f32;4],
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub inv_mass: f32,
    pub gravity: Vec3,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub is_active: bool,
    pub predicted_origin: Vec3,
    pub predicted_quat: [f32;4],
}
impl Default for MtBody {
    fn default() -> Self {
        Self { origin: Vec3::ZERO, quat: [0.0,0.0,0.0,1.0],
            lin_vel: Vec3::ZERO, ang_vel: Vec3::ZERO, inv_mass: 0.0,
            gravity: Vec3::new(0.0,-9.8,0.0),
            linear_damping: 0.0, angular_damping: 0.0, is_active: true,
            predicted_origin: Vec3::ZERO, predicted_quat: [0.0,0.0,0.0,1.0] } }
}

pub fn integrate_quat(quat: [f32;4], ang_vel: Vec3, dt: f32) -> [f32;4] {
    let speed = ang_vel.length();
    let ang = speed * dt;
    if ang < 1e-12 { return quat; }
    let axis = ang_vel.scale(1.0 / speed);
    let (s, c) = ((ang*0.5).sin(), (ang*0.5).cos());
    let dq = [axis.0[0]*s, axis.0[1]*s, axis.0[2]*s, c];
    let [x,y,z,w] = quat;
    let mut q = [dq[3]*x + dq[0]*w + dq[1]*z - dq[2]*y,
                 dq[3]*y - dq[0]*z + dq[1]*w + dq[2]*x,
                 dq[3]*z + dq[0]*y - dq[1]*x + dq[2]*w,
                 dq[3]*w - dq[0]*x - dq[1]*y - dq[2]*z];
    let n = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
    if n > 0.0 { for v in &mut q { *v /= n; } }
    q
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

/// Island descriptor for solver-pool dispatch.
#[derive(Clone, Copy, Debug)]
pub struct Island {
    pub island_id: i32,
    pub num_bodies: usize,
    pub num_manifolds: usize,
    pub num_constraints: usize,
}

/// Assign islands to pool solvers, largest island first (load balance;
/// upstream dispatches islands as parallel tasks to pool solvers).
/// Returns (island_id, solver_index) pairs.
pub fn dispatch_islands_to_pool(islands: &[Island], num_solvers: usize)
    -> Vec<(i32, usize)> {
    let solvers = num_solvers.max(1);
    let mut order: Vec<usize> = (0..islands.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(islands[i].num_bodies));
    let mut load = vec![0usize; solvers];
    let mut out = Vec::with_capacity(islands.len());
    for i in order {
        let solver = (0..solvers)
            .min_by_key(|&s| load[s]).unwrap_or(0);
        load[solver] += islands[i].num_bodies;
        out.push((islands[i].island_id, solver));
    }
    out.sort_by_key(|&(id, _)| id);
    out
}

/// btDiscreteDynamicsWorldMt phases over body arrays.
pub struct DiscreteDynamicsWorldMt {
    pub num_threads: usize,
    pub grain_size: usize,
}
impl DiscreteDynamicsWorldMt {
    pub fn new(num_threads: usize) -> Self {
        Self { num_threads: num_threads.max(1), grain_size: 32 } }

    /// predictUnconstraintMotion (parallel): apply gravity+damping,
    /// compute predicted transforms.
    pub fn predict_unconstraint_motion(&self, bodies: &mut [MtBody],
                                       time_step: f32) {
        for (begin, end) in parallel_chunks(bodies.len(),
                                            self.num_threads,
                                            self.grain_size) {
            for body in &mut bodies[begin..end] {
                if !body.is_active || body.inv_mass == 0.0 {
                    body.predicted_origin = body.origin;
                    body.predicted_quat = body.quat;
                    continue;
                }
                body.lin_vel += body.gravity.scale(time_step);
                let lin_damp = (1.0 - body.linear_damping)
                    .powf(time_step * 60.0).clamp(0.0, 1.0);
                let ang_damp = (1.0 - body.angular_damping)
                    .powf(time_step * 60.0).clamp(0.0, 1.0);
                body.lin_vel = body.lin_vel.scale(lin_damp);
                body.ang_vel = body.ang_vel.scale(ang_damp);
                body.predicted_origin = body.origin
                    + body.lin_vel.scale(time_step);
                body.predicted_quat = integrate_quat(body.quat,
                                                     body.ang_vel, time_step);
            }
        }
    }

    /// createPredictiveContacts (parallel): bodies whose predicted
    /// motion exceeds their ccd threshold get flagged for speculative
    /// contact creation. Returns flagged body indices.
    pub fn create_predictive_contacts(&self, bodies: &[MtBody],
                                      ccd_thresholds: &[f32],
                                      time_step: f32) -> Vec<usize> {
        let mut flagged = Vec::new();
        for (begin, end) in parallel_chunks(bodies.len(),
                                            self.num_threads,
                                            self.grain_size) {
            for i in begin..end {
                let body = &bodies[i];
                if !body.is_active || body.inv_mass == 0.0 { continue; }
                let threshold = ccd_thresholds.get(i).copied().unwrap_or(0.0);
                if threshold > 0.0
                    && body.lin_vel.length() * time_step > threshold {
                    flagged.push(i);
                }
            }
        }
        flagged
    }

    /// integrateTransforms (parallel): commit predicted transforms
    /// (upstream integrates with final velocities + split-impulse push).
    pub fn integrate_transforms(&self, bodies: &mut [MtBody],
                                push_velocities: &[Vec3],
                                time_step: f32) {
        for (begin, end) in parallel_chunks(bodies.len(),
                                            self.num_threads,
                                            self.grain_size) {
            for i in begin..end {
                let body = &mut bodies[i];
                if !body.is_active || body.inv_mass == 0.0 { continue; }
                let push = push_velocities.get(i).copied()
                    .unwrap_or(Vec3::ZERO);
                body.origin += (body.lin_vel + push).scale(time_step);
                body.quat = integrate_quat(body.quat, body.ang_vel, time_step);
                body.predicted_origin = body.origin;
                body.predicted_quat = body.quat;
            }
        }
    }

    /// stepSimulation substep count logic shared with base world:
    /// fixed timestep accumulation.
    pub fn num_sub_steps(time_step: f32, max_sub_steps: i32,
                         fixed_time_step: f32,
                         accumulated: &mut f32) -> (i32, f32) {
        if max_sub_steps == 0 {
            return (1, time_step);
        }
        *accumulated += time_step;
        let mut num = (*accumulated / fixed_time_step) as i32;
        if num > max_sub_steps {
            num = max_sub_steps;
            *accumulated = 0.0;
        } else {
            *accumulated -= num as f32 * fixed_time_step;
        }
        (num, fixed_time_step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn predict_applies_gravity() {
        let world = DiscreteDynamicsWorldMt::new(4);
        let mut bodies = vec![MtBody { inv_mass: 1.0,
            origin: Vec3::new(0.0,10.0,0.0), ..Default::default() },
            MtBody::default()]; // static
        world.predict_unconstraint_motion(&mut bodies, 1.0/60.0);
        assert!(bodies[0].lin_vel.0[1] < 0.0);
        assert!(bodies[0].predicted_origin.0[1] < 10.0);
        assert_eq!(bodies[1].predicted_origin, Vec3::ZERO);
    }
    #[test]
    fn predictive_contacts_flag_fast_bodies() {
        let world = DiscreteDynamicsWorldMt::new(2);
        let bodies = vec![
            MtBody { inv_mass: 1.0, lin_vel: Vec3::new(100.0,0.0,0.0),
                     ..Default::default() },
            MtBody { inv_mass: 1.0, lin_vel: Vec3::new(1.0,0.0,0.0),
                     ..Default::default() }];
        let flagged = world.create_predictive_contacts(
            &bodies, &[0.1, 0.1], 1.0/60.0);
        assert_eq!(flagged, vec![0]);
    }
    #[test]
    fn island_dispatch_balances_load() {
        let islands = vec![
            Island { island_id: 0, num_bodies: 100,
                     num_manifolds: 0, num_constraints: 0 },
            Island { island_id: 1, num_bodies: 90,
                     num_manifolds: 0, num_constraints: 0 },
            Island { island_id: 2, num_bodies: 10,
                     num_manifolds: 0, num_constraints: 0 }];
        let dispatch = dispatch_islands_to_pool(&islands, 2);
        // largest two islands on different solvers
        assert_ne!(dispatch[0].1, dispatch[1].1);
        assert_eq!(dispatch.len(), 3);
    }
    #[test]
    fn sub_steps_accumulate() {
        let mut acc = 0.0;
        let (n, dt) = DiscreteDynamicsWorldMt::num_sub_steps(
            1.0/30.0, 10, 1.0/60.0, &mut acc);
        assert_eq!(n, 2);
        assert!((dt - 1.0/60.0).abs() < 1e-7);
        let (n, _) = DiscreteDynamicsWorldMt::num_sub_steps(
            1.0, 3, 1.0/60.0, &mut acc);
        assert_eq!(n, 3);
        assert_eq!(acc, 0.0);
    }
}
