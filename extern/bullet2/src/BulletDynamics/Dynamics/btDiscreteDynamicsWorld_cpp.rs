//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.cpp";
pub const ORIGINAL_LINES: u32 = 1469;
pub const STATUS: &str = "written-partial: btCollisionDispatcher/broadphase pair cache, manifold refresh, debug-draw rendering and vehicle/action concrete types unported (callbacks/inputs instead); stepSimulation pipeline, gravity, predict/integrate, island building, constraint/action bookkeeping, sleeping, force clearing implemented";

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
    pub fn length2(self) -> f32 { self.dot(self) }
    pub fn length(self) -> f32 { self.length2().sqrt() }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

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

/// Activation states (btCollisionObject).
pub mod activation {
    pub const ACTIVE_TAG: i32 = 1;
    pub const ISLAND_SLEEPING: i32 = 2;
    pub const WANTS_DEACTIVATION: i32 = 3;
    pub const DISABLE_DEACTIVATION: i32 = 4;
    pub const DISABLE_SIMULATION: i32 = 5;
}

/// Rigid body state the world steps (btRigidBody subset).
#[derive(Clone, Copy, Debug)]
pub struct WorldBody {
    pub body_id: i32,
    pub origin: Vec3,
    pub quat: [f32;4],
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub inv_mass: f32,
    pub gravity: Vec3,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub total_force: Vec3,
    pub total_torque: Vec3,
    pub activation_state: i32,
    pub deactivation_time: f32,
    pub linear_sleeping_threshold: f32,
    pub angular_sleeping_threshold: f32,
    pub island_tag: i32,
    pub companion_id: i32,
    pub hit_fraction: f32,
    pub ccd_motion_threshold: f32,
    pub predicted_origin: Vec3,
}
impl WorldBody {
    pub fn new(body_id: i32, inv_mass: f32, origin: Vec3) -> Self {
        Self { body_id, origin, quat: [0.0,0.0,0.0,1.0],
            lin_vel: Vec3::ZERO, ang_vel: Vec3::ZERO, inv_mass,
            gravity: Vec3::ZERO, linear_damping: 0.0, angular_damping: 0.0,
            total_force: Vec3::ZERO, total_torque: Vec3::ZERO,
            activation_state: activation::ACTIVE_TAG,
            deactivation_time: 0.0,
            linear_sleeping_threshold: 0.8,
            angular_sleeping_threshold: 1.0,
            island_tag: -1, companion_id: -1, hit_fraction: 1.0,
            ccd_motion_threshold: 0.0, predicted_origin: origin }
    }
    pub fn is_active(&self) -> bool {
        self.activation_state != activation::ISLAND_SLEEPING
            && self.activation_state != activation::DISABLE_SIMULATION }
    pub fn is_static_or_kinematic(&self) -> bool { self.inv_mass == 0.0 }
    pub fn apply_gravity(&mut self) {
        if self.is_active() && !self.is_static_or_kinematic() {
            self.total_force += self.gravity.scale(1.0 / self.inv_mass);
        }
    }
    pub fn clear_forces(&mut self) {
        self.total_force = Vec3::ZERO;
        self.total_torque = Vec3::ZERO;
    }
    /// wantsSleeping check used by island sleeping.
    pub fn wants_sleeping(&self) -> bool {
        if self.activation_state == activation::DISABLE_DEACTIVATION {
            return false;
        }
        self.lin_vel.length2()
            < self.linear_sleeping_threshold * self.linear_sleeping_threshold
            && self.ang_vel.length2()
                < self.angular_sleeping_threshold
                    * self.angular_sleeping_threshold
    }
}

/// Constraint bookkeeping entry (typed constraint in world list).
#[derive(Clone, Copy, Debug)]
pub struct WorldConstraint {
    pub constraint_id: i32,
    pub body_a: usize,
    pub body_b: usize, // usize::MAX for fixed-body constraints
    pub is_enabled: bool,
    pub needs_feedback: bool,
    pub override_num_solver_iterations: i32,
    pub breaking_impulse_threshold: f32,
    pub applied_impulse: f32,
}

/// Contact manifold summary for island building.
#[derive(Clone, Copy, Debug)]
pub struct ManifoldSummary {
    pub body_a: usize,
    pub body_b: usize,
    pub num_contacts: usize,
}

/// Island produced by buildIslands (union-find over contacts+constraints).
#[derive(Clone, Debug, Default)]
pub struct Island {
    pub island_id: i32,
    pub body_indices: Vec<usize>,
    pub manifold_indices: Vec<usize>,
    pub constraint_indices: Vec<usize>,
    pub sleeping: bool,
}

/// btDiscreteDynamicsWorld.
pub struct DiscreteDynamicsWorld {
    pub bodies: Vec<WorldBody>,
    pub constraints: Vec<WorldConstraint>,
    pub gravity: Vec3,
    pub local_time: f32,
    pub fixed_time_step: f32,
    pub owns_island_manager: bool,
    pub synchronize_all_motion_states: bool,
    pub apply_speculative_contact_restitution: bool,
    pub num_solver_iterations: i32,
    action_count: usize,
    pub profile_steps: u64,
}

impl Default for DiscreteDynamicsWorld {
    fn default() -> Self { Self::new() } }

impl DiscreteDynamicsWorld {
    pub fn new() -> Self {
        Self { bodies: Vec::new(), constraints: Vec::new(),
            gravity: Vec3::new(0.0, -9.8, 0.0),
            local_time: 0.0, fixed_time_step: 1.0/60.0,
            owns_island_manager: true,
            synchronize_all_motion_states: false,
            apply_speculative_contact_restitution: false,
            num_solver_iterations: 10, action_count: 0, profile_steps: 0 }
    }

    /// setGravity: store and push to all dynamic bodies.
    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = gravity;
        for body in &mut self.bodies {
            if !body.is_static_or_kinematic() {
                body.gravity = gravity;
            }
        }
    }
    pub fn gravity(&self) -> Vec3 { self.gravity }

    /// addRigidBody: assign gravity if dynamic, append.
    pub fn add_rigid_body(&mut self, mut body: WorldBody) -> usize {
        if !body.is_static_or_kinematic() && body.gravity == Vec3::ZERO {
            body.gravity = self.gravity;
        }
        self.bodies.push(body);
        self.bodies.len() - 1
    }
    pub fn remove_rigid_body(&mut self, index: usize) -> Option<WorldBody> {
        if index < self.bodies.len() {
            Some(self.bodies.remove(index))
        } else { None }
    }
    pub fn num_bodies(&self) -> usize { self.bodies.len() }

    pub fn add_constraint(&mut self, constraint: WorldConstraint) {
        self.constraints.push(constraint);
    }
    pub fn remove_constraint(&mut self, constraint_id: i32) -> bool {
        if let Some(i) = self.constraints.iter()
            .position(|c| c.constraint_id == constraint_id) {
            self.constraints.remove(i);
            true
        } else { false }
    }
    pub fn num_constraints(&self) -> usize { self.constraints.len() }
    pub fn add_action(&mut self) { self.action_count += 1; }
    pub fn remove_action(&mut self) {
        self.action_count = self.action_count.saturating_sub(1); }
    pub fn num_actions(&self) -> usize { self.action_count }

    /// applyGravity (world phase).
    pub fn apply_gravity(&mut self) {
        for body in &mut self.bodies { body.apply_gravity(); }
    }
    /// clearForces.
    pub fn clear_forces(&mut self) {
        for body in &mut self.bodies { body.clear_forces(); }
    }

    /// predictUnconstraintMotion: integrate forces into velocity,
    /// apply damping, compute predicted transforms.
    pub fn predict_unconstraint_motion(&mut self, time_step: f32) {
        for body in &mut self.bodies {
            if !body.is_active() || body.is_static_or_kinematic() {
                body.predicted_origin = body.origin;
                continue;
            }
            body.lin_vel += body.total_force
                .scale(body.inv_mass * time_step);
            // torque -> angular velocity needs inertia; stored torque is
            // already inverse-inertia scaled by caller convention here.
            body.ang_vel += body.total_torque.scale(time_step);
            let lin_damp = (1.0 - body.linear_damping)
                .powf(time_step * 60.0).clamp(0.0, 1.0);
            let ang_damp = (1.0 - body.angular_damping)
                .powf(time_step * 60.0).clamp(0.0, 1.0);
            body.lin_vel = body.lin_vel.scale(lin_damp);
            body.ang_vel = body.ang_vel.scale(ang_damp);
            body.predicted_origin = body.origin
                + body.lin_vel.scale(time_step);
        }
    }

    /// buildIslands: union-find over dynamic bodies joined by touching
    /// manifolds and enabled constraints; static bodies excluded.
    pub fn build_islands(&mut self, manifolds: &[ManifoldSummary])
        -> Vec<Island> {
        let n = self.bodies.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        let dynamic = |bodies: &[WorldBody], i: usize| {
            i < bodies.len() && !bodies[i].is_static_or_kinematic()
                && bodies[i].activation_state
                    != activation::DISABLE_SIMULATION };
        for m in manifolds {
            if m.num_contacts > 0 && dynamic(&self.bodies, m.body_a)
                && dynamic(&self.bodies, m.body_b) {
                let (ra, rb) = (find(&mut parent, m.body_a),
                                find(&mut parent, m.body_b));
                if ra != rb { parent[ra] = rb; }
            }
        }
        for c in &self.constraints {
            if c.is_enabled && c.body_b != usize::MAX
                && dynamic(&self.bodies, c.body_a)
                && dynamic(&self.bodies, c.body_b) {
                let (ra, rb) = (find(&mut parent, c.body_a),
                                find(&mut parent, c.body_b));
                if ra != rb { parent[ra] = rb; }
            }
        }
        let mut islands: Vec<Island> = Vec::new();
        let mut root_to_island: std::collections::HashMap<usize, usize> =
            std::collections::HashMap::new();
        for i in 0..n {
            if !dynamic(&self.bodies, i) {
                self.bodies[i].island_tag = -1;
                continue;
            }
            let root = find(&mut parent, i);
            let idx = *root_to_island.entry(root).or_insert_with(|| {
                islands.push(Island {
                    island_id: islands.len() as i32,
                    ..Default::default() });
                islands.len() - 1
            });
            islands[idx].body_indices.push(i);
            self.bodies[i].island_tag = idx as i32;
        }
        for (mi, m) in manifolds.iter().enumerate() {
            if m.num_contacts == 0 { continue; }
            let tag = if dynamic(&self.bodies, m.body_a) {
                self.bodies[m.body_a].island_tag
            } else if dynamic(&self.bodies, m.body_b) {
                self.bodies[m.body_b].island_tag
            } else { -1 };
            if tag >= 0 {
                islands[tag as usize].manifold_indices.push(mi);
            }
        }
        for (ci, c) in self.constraints.iter().enumerate() {
            if !c.is_enabled { continue; }
            let tag = self.bodies.get(c.body_a)
                .map(|b| b.island_tag).unwrap_or(-1);
            if tag >= 0 {
                islands[tag as usize].constraint_indices.push(ci);
            }
        }
        // Island sleeping: all bodies want sleep for long enough.
        for island in &mut islands {
            island.sleeping = island.body_indices.iter()
                .all(|&i| self.bodies[i].wants_sleeping()
                    && self.bodies[i].deactivation_time > 2.0);
            if island.sleeping {
                for &i in &island.body_indices {
                    self.bodies[i].activation_state =
                        activation::ISLAND_SLEEPING;
                    self.bodies[i].lin_vel = Vec3::ZERO;
                    self.bodies[i].ang_vel = Vec3::ZERO;
                }
            }
        }
        islands
    }

    /// updateActivationState: deactivation timers.
    pub fn update_activation_state(&mut self, time_step: f32) {
        for body in &mut self.bodies {
            if body.activation_state == activation::DISABLE_DEACTIVATION
                || body.activation_state == activation::DISABLE_SIMULATION {
                continue;
            }
            if body.wants_sleeping() {
                body.deactivation_time += time_step;
                if body.deactivation_time > 2.0 {
                    body.activation_state = activation::WANTS_DEACTIVATION;
                }
            } else {
                body.deactivation_time = 0.0;
                if body.activation_state == activation::WANTS_DEACTIVATION {
                    body.activation_state = activation::ACTIVE_TAG;
                }
            }
        }
    }

    /// integrateTransforms: commit motion with final velocities plus
    /// split-impulse push velocities supplied by the solver phase.
    pub fn integrate_transforms(&mut self, push_velocities: &[Vec3],
                                turn_velocities: &[Vec3], time_step: f32) {
        for (i, body) in self.bodies.iter_mut().enumerate() {
            if !body.is_active() || body.is_static_or_kinematic() {
                continue;
            }
            let push = push_velocities.get(i).copied().unwrap_or(Vec3::ZERO);
            let turn = turn_velocities.get(i).copied().unwrap_or(Vec3::ZERO);
            body.origin += (body.lin_vel + push).scale(time_step);
            body.quat = integrate_quat(body.quat,
                                       body.ang_vel + turn, time_step);
            body.predicted_origin = body.origin;
        }
    }

    /// One internal single step (internalSingleStepSimulation) with the
    /// collision/solver phases supplied as callbacks:
    /// gravity -> predict -> collision (callback) -> islands ->
    /// solve constraints (callback) -> integrate -> actions (callback)
    /// -> activation -> clear forces.
    pub fn internal_single_step<F, G, H>(
        &mut self, time_step: f32,
        mut collision_phase: F,
        mut solve_phase: G,
        mut actions_phase: H)
    where F: FnMut(&mut Self) -> Vec<ManifoldSummary>,
          G: FnMut(&mut Self, &[Island]) -> (Vec<Vec3>, Vec<Vec3>),
          H: FnMut(&mut Self, f32) {
        self.profile_steps += 1;
        self.apply_gravity();
        self.predict_unconstraint_motion(time_step);
        let manifolds = collision_phase(self);
        let islands = self.build_islands(&manifolds);
        let (push, turn) = solve_phase(self, &islands);
        self.integrate_transforms(&push, &turn, time_step);
        actions_phase(self, time_step);
        self.update_activation_state(time_step);
        self.clear_forces();
        // Breaking constraints: disable those over threshold.
        for c in &mut self.constraints {
            if c.applied_impulse.abs() > c.breaking_impulse_threshold {
                c.is_enabled = false;
            }
        }
    }

    /// stepSimulation: fixed-timestep accumulation; returns substeps run.
    /// The per-substep work is internal_single_step with caller phases.
    pub fn step_simulation<F, G, H>(
        &mut self, time_step: f32, max_sub_steps: i32,
        fixed_time_step: f32,
        mut collision_phase: F, mut solve_phase: G, mut actions_phase: H)
        -> i32
    where F: FnMut(&mut Self) -> Vec<ManifoldSummary>,
          G: FnMut(&mut Self, &[Island]) -> (Vec<Vec3>, Vec<Vec3>),
          H: FnMut(&mut Self, f32) {
        if max_sub_steps == 0 {
            self.fixed_time_step = time_step;
            self.internal_single_step(time_step, &mut collision_phase,
                                      &mut solve_phase, &mut actions_phase);
            return 1;
        }
        self.fixed_time_step = fixed_time_step;
        self.local_time += time_step;
        let mut num_steps = (self.local_time / fixed_time_step) as i32;
        if num_steps > max_sub_steps {
            num_steps = max_sub_steps;
            self.local_time = 0.0;
        } else {
            self.local_time -= num_steps as f32 * fixed_time_step;
        }
        for _ in 0..num_steps {
            self.internal_single_step(fixed_time_step,
                                      &mut collision_phase,
                                      &mut solve_phase,
                                      &mut actions_phase);
        }
        num_steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn free_fall_substeps() {
        let mut world = DiscreteDynamicsWorld::new();
        world.add_rigid_body(WorldBody::new(0, 1.0, Vec3::new(0.0,10.0,0.0)));
        let steps = world.step_simulation(1.0/30.0, 10, 1.0/60.0,
            |_| Vec::new(),
            |_, _| (Vec::new(), Vec::new()),
            |_, _| {});
        assert_eq!(steps, 2);
        assert!(world.bodies[0].lin_vel.0[1] < -0.3);
        assert!(world.bodies[0].origin.0[1] < 10.0);
        // forces cleared after step
        assert_eq!(world.bodies[0].total_force, Vec3::ZERO);
    }
    #[test]
    fn islands_join_touching_bodies() {
        let mut world = DiscreteDynamicsWorld::new();
        world.add_rigid_body(WorldBody::new(0, 1.0, Vec3::ZERO));
        world.add_rigid_body(WorldBody::new(1, 1.0, Vec3::new(1.0,0.0,0.0)));
        world.add_rigid_body(WorldBody::new(2, 1.0, Vec3::new(5.0,0.0,0.0)));
        world.add_rigid_body(WorldBody::new(3, 0.0, Vec3::ZERO)); // static
        let manifolds = vec![
            ManifoldSummary { body_a: 0, body_b: 1, num_contacts: 2 },
            ManifoldSummary { body_a: 1, body_b: 3, num_contacts: 1 }];
        let islands = world.build_islands(&manifolds);
        assert_eq!(islands.len(), 2);
        assert_eq!(world.bodies[0].island_tag, world.bodies[1].island_tag);
        assert_ne!(world.bodies[2].island_tag, world.bodies[0].island_tag);
        assert_eq!(world.bodies[3].island_tag, -1);
    }
    #[test]
    fn sleeping_island_deactivates() {
        let mut world = DiscreteDynamicsWorld::new();
        let mut body = WorldBody::new(0, 1.0, Vec3::ZERO);
        body.deactivation_time = 3.0;
        world.add_rigid_body(body);
        let islands = world.build_islands(&[]);
        assert!(islands[0].sleeping);
        assert_eq!(world.bodies[0].activation_state,
                   activation::ISLAND_SLEEPING);
    }
    #[test]
    fn constraint_bookkeeping_and_breaking() {
        let mut world = DiscreteDynamicsWorld::new();
        world.add_rigid_body(WorldBody::new(0, 1.0, Vec3::ZERO));
        world.add_constraint(WorldConstraint {
            constraint_id: 7, body_a: 0, body_b: usize::MAX,
            is_enabled: true, needs_feedback: false,
            override_num_solver_iterations: 0,
            breaking_impulse_threshold: 5.0, applied_impulse: 10.0 });
        world.internal_single_step(1.0/60.0,
            |_| Vec::new(), |_, _| (Vec::new(), Vec::new()), |_, _| {});
        assert!(!world.constraints[0].is_enabled);
        assert!(world.remove_constraint(7));
        assert_eq!(world.num_constraints(), 0);
    }
}
