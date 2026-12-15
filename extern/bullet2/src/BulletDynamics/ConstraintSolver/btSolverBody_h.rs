//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolverBody.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolverBody.h";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: btRigidBody* original-body pointer replaced by body id plus explicit writeback snapshot; SIMD btSimdScalar lanes modelled as scalar";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub const ONE: Self = Self([1.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self::new(
        self.0[1]*o.0[2]-self.0[2]*o.0[1], self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn component_mul(self, o: Self) -> Self {
        Self([self.0[0]*o.0[0], self.0[1]*o.0[1], self.0[2]*o.0[2]]) }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub quat: [f32; 4], pub origin: Vec3 }
impl Default for Transform {
    fn default() -> Self { Self { quat: [0.0,0.0,0.0,1.0], origin: Vec3::ZERO } } }
impl Transform {
    pub fn identity() -> Self { Self::default() }
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        let q = Vec3::new(self.quat[0], self.quat[1], self.quat[2]);
        let w = self.quat[3];
        v + q.cross(v).scale(2.0*w) + q.cross(q.cross(v)).scale(2.0)
    }
    pub fn integrated(&self, lin_vel: Vec3, ang_vel: Vec3, dt: f32) -> Self {
        let origin = self.origin + lin_vel.scale(dt);
        let speed = ang_vel.length();
        let ang = speed * dt;
        if ang < 1.0e-12 { return Self { quat: self.quat, origin }; }
        let axis = ang_vel.scale(1.0 / speed);
        let (s, c) = ((ang*0.5).sin(), (ang*0.5).cos());
        let dq = [axis.0[0]*s, axis.0[1]*s, axis.0[2]*s, c];
        let [x,y,z,w] = self.quat;
        let mut q = [
            dq[3]*x + dq[0]*w + dq[1]*z - dq[2]*y,
            dq[3]*y - dq[0]*z + dq[1]*w + dq[2]*x,
            dq[3]*z + dq[0]*y - dq[1]*x + dq[2]*w,
            dq[3]*w - dq[0]*x - dq[1]*y - dq[2]*z,
        ];
        let n = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
        if n > 0.0 { for v in &mut q { *v /= n; } }
        Self { quat: q, origin }
    }
}

/// btSimdScalar: 4 lanes upstream; scalar build uses lane 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtSimdScalar { pub floats: [f32; 4] }
impl BtSimdScalar {
    pub fn splat(v: f32) -> Self { Self { floats: [v; 4] } }
    pub fn get(&self) -> f32 { self.floats[0] }
    pub fn set(&mut self, v: f32) { self.floats = [v; 4]; }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SolverBodyWriteback {
    pub body_id: i32,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub world_transform: Option<Transform>,
}

/// Cache-friendly solver-side copy of a rigid body (btSolverBody).
#[derive(Clone, Copy, Debug)]
pub struct BtSolverBody {
    pub world_transform: Transform,
    pub delta_linear_velocity: Vec3,
    pub delta_angular_velocity: Vec3,
    pub angular_factor: Vec3,
    pub linear_factor: Vec3,
    pub inv_mass: Vec3,
    pub push_velocity: Vec3,
    pub turn_velocity: Vec3,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub external_force_impulse: Vec3,
    pub external_torque_impulse: Vec3,
    pub original_body_id: i32,
}
impl Default for BtSolverBody {
    fn default() -> Self {
        Self { world_transform: Transform::identity(),
            delta_linear_velocity: Vec3::ZERO, delta_angular_velocity: Vec3::ZERO,
            angular_factor: Vec3::ONE, linear_factor: Vec3::ONE,
            inv_mass: Vec3::ZERO, push_velocity: Vec3::ZERO,
            turn_velocity: Vec3::ZERO, linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO, external_force_impulse: Vec3::ZERO,
            external_torque_impulse: Vec3::ZERO, original_body_id: -1 }
    }
}
impl BtSolverBody {
    pub fn set_world_transform(&mut self, t: Transform) { self.world_transform = t; }
    pub fn internal_set_inv_mass(&mut self, inv_mass: Vec3) { self.inv_mass = inv_mass; }
    pub fn inv_mass_scalar(&self) -> f32 { self.inv_mass.0[0] }
    pub fn is_static_or_kinematic(&self) -> bool { self.inv_mass_scalar() == 0.0 }
    #[allow(clippy::too_many_arguments)]
    pub fn init(&mut self, body_id: i32, transform: Transform,
                lin_vel: Vec3, ang_vel: Vec3, inv_mass: f32,
                linear_factor: Vec3, angular_factor: Vec3,
                external_force_impulse: Vec3, external_torque_impulse: Vec3) {
        self.original_body_id = body_id;
        self.world_transform = transform;
        self.linear_velocity = lin_vel;
        self.angular_velocity = ang_vel;
        self.inv_mass = Vec3::new(inv_mass, inv_mass, inv_mass);
        self.linear_factor = linear_factor;
        self.angular_factor = angular_factor;
        self.external_force_impulse = external_force_impulse;
        self.external_torque_impulse = external_torque_impulse;
        self.delta_linear_velocity = Vec3::ZERO;
        self.delta_angular_velocity = Vec3::ZERO;
        self.push_velocity = Vec3::ZERO;
        self.turn_velocity = Vec3::ZERO;
    }
    pub fn apply_impulse(&mut self, normal: Vec3, angular_component: Vec3, impulse: f32) {
        self.delta_linear_velocity += normal.component_mul(self.inv_mass).scale(impulse);
        self.delta_angular_velocity += angular_component.scale(impulse);
    }
    pub fn apply_push_impulse(&mut self, normal: Vec3, angular_component: Vec3, impulse: f32) {
        self.push_velocity += normal.component_mul(self.inv_mass).scale(impulse);
        self.turn_velocity += angular_component.scale(impulse);
    }
    pub fn total_linear_velocity(&self) -> Vec3 {
        self.linear_velocity + self.delta_linear_velocity }
    pub fn total_angular_velocity(&self) -> Vec3 {
        self.angular_velocity + self.delta_angular_velocity }
    pub fn writeback_velocity(&self) -> SolverBodyWriteback {
        SolverBodyWriteback {
            body_id: self.original_body_id,
            linear_velocity: (self.linear_velocity + self.delta_linear_velocity
                + self.external_force_impulse).component_mul(self.linear_factor),
            angular_velocity: (self.angular_velocity + self.delta_angular_velocity
                + self.external_torque_impulse).component_mul(self.angular_factor),
            world_transform: None,
        }
    }
    pub fn writeback_velocity_and_transform(&self, time_step: f32,
                                            split_impulse_turn_erp: f32)
        -> SolverBodyWriteback {
        let mut wb = self.writeback_velocity();
        wb.world_transform = Some(self.world_transform.integrated(
            self.push_velocity,
            self.turn_velocity.scale(split_impulse_turn_erp), time_step));
        wb
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writeback_applies_factors_and_external() {
        let mut b = BtSolverBody::default();
        b.init(3, Transform::identity(), Vec3::new(1.0,2.0,3.0), Vec3::ZERO,
               0.5, Vec3::new(1.0,0.0,1.0), Vec3::ONE,
               Vec3::new(0.0,-0.1,0.0), Vec3::ZERO);
        b.apply_impulse(Vec3::new(0.0,1.0,0.0), Vec3::ZERO, 4.0);
        let wb = b.writeback_velocity();
        assert_eq!(wb.body_id, 3);
        assert_eq!(wb.linear_velocity.0[1], 0.0);
        assert!((wb.linear_velocity.0[2]-3.0).abs() < 1e-6);
    }
    #[test]
    fn push_integrates_transform() {
        let mut b = BtSolverBody::default();
        b.init(0, Transform::identity(), Vec3::ZERO, Vec3::ZERO, 1.0,
               Vec3::ONE, Vec3::ONE, Vec3::ZERO, Vec3::ZERO);
        b.apply_push_impulse(Vec3::new(0.0,1.0,0.0), Vec3::ZERO, 2.0);
        let t = b.writeback_velocity_and_transform(0.5, 1.0).world_transform.unwrap();
        assert!((t.origin.0[1]-1.0).abs() < 1e-6);
    }
    #[test]
    fn turn_rotates_quaternion() {
        let t = Transform::identity().integrated(Vec3::ZERO,
            Vec3::new(0.0,0.0,std::f32::consts::PI), 0.5);
        let v = t.rotate(Vec3::new(1.0,0.0,0.0));
        assert!(v.0[0].abs() < 1e-5 && (v.0[1]-1.0).abs() < 1e-5);
    }
}
