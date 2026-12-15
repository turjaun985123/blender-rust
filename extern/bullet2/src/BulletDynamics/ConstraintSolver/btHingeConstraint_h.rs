//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btHingeConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHingeConstraint.h";
pub const ORIGINAL_LINES: u32 = 480;
pub const STATUS: &str = "written-partial: btRigidBody& references replaced by body ids and frame snapshots; getInfo2 row generation in .cpp port";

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
    pub fn normalized(self) -> Self {
        let l = self.length(); if l > 0.0 { self.scale(1.0/l) } else { Self::ZERO } }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

/// Frame with basis columns; hinge axis is local Z (upstream convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub basis: [Vec3;3], pub origin: Vec3 }
impl Frame {
    pub fn identity() -> Self {
        Self { basis: [Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
                       Vec3::new(0.0,0.0,1.0)], origin: Vec3::ZERO } }
    /// Frame at pivot with z = axis (btHingeConstraint pivot/axis ctor).
    pub fn from_pivot_axis(pivot: Vec3, axis: Vec3) -> Self {
        let z = axis.normalized();
        let helper = if z.0[0].abs() < 0.9 { Vec3::new(1.0,0.0,0.0) }
                     else { Vec3::new(0.0,1.0,0.0) };
        let x = helper.cross(z).normalized();
        let y = z.cross(x);
        Self { basis: [x, y, z], origin: pivot }
    }
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.origin + self.basis[0].scale(p.0[0])
            + self.basis[1].scale(p.0[1]) + self.basis[2].scale(p.0[2]) }
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        self.basis[0].scale(v.0[0]) + self.basis[1].scale(v.0[1])
            + self.basis[2].scale(v.0[2]) }
    pub fn inverse_rotate(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.basis[0].dot(v), self.basis[1].dot(v), self.basis[2].dot(v)) }
    pub fn axis_z(&self) -> Vec3 { self.basis[2] }
}

/// btHingeFlags.
pub mod flags {
    pub const BT_HINGE_FLAGS_CFM_STOP: i32 = 1;
    pub const BT_HINGE_FLAGS_ERP_STOP: i32 = 2;
    pub const BT_HINGE_FLAGS_CFM_NORM: i32 = 4;
    pub const BT_HINGE_FLAGS_ERP_NORM: i32 = 8;
}
pub mod params {
    pub const BT_CONSTRAINT_ERP: i32 = 1;
    pub const BT_CONSTRAINT_STOP_ERP: i32 = 2;
    pub const BT_CONSTRAINT_CFM: i32 = 3;
    pub const BT_CONSTRAINT_STOP_CFM: i32 = 4;
}

/// btHingeConstraint state.
#[derive(Clone, Copy, Debug)]
pub struct BtHingeConstraint {
    pub body_a: i32,
    pub body_b: i32,
    pub rb_a_frame: Frame,
    pub rb_b_frame: Frame,
    pub motor_target_velocity: f32,
    pub max_motor_impulse: f32,
    pub lower_limit: f32,
    pub upper_limit: f32,
    pub limit_sign: f32,
    pub correction: f32,
    pub limit_softness: f32,
    pub bias_factor: f32,
    pub relaxation_factor: f32,
    pub solve_limit: bool,
    pub k_hinge: f32,
    pub acc_limit_impulse: f32,
    pub hinge_angle: f32,
    pub reference_sign: f32,
    pub angular_only: bool,
    pub enable_angular_motor: bool,
    pub use_solve_constraint_obsolete: bool,
    pub use_offset_for_constraint_frame: bool,
    pub use_reference_frame_a: bool,
    pub acc_motor_impulse: f32,
    pub flags: i32,
    pub normal_cfm: f32,
    pub normal_erp: f32,
    pub stop_cfm: f32,
    pub stop_erp: f32,
    pub is_enabled: bool,
    pub applied_impulse: f32,
    pub breaking_impulse_threshold: f32,
}

impl BtHingeConstraint {
    pub fn new(body_a: i32, body_b: i32, frame_a: Frame, frame_b: Frame,
               use_reference_frame_a: bool) -> Self {
        Self { body_a, body_b, rb_a_frame: frame_a, rb_b_frame: frame_b,
            motor_target_velocity: 0.0, max_motor_impulse: 0.0,
            lower_limit: 1.0, upper_limit: -1.0, // low > high: no limit
            limit_sign: 0.0, correction: 0.0,
            limit_softness: 0.9, bias_factor: 0.3, relaxation_factor: 1.0,
            solve_limit: false, k_hinge: 0.0, acc_limit_impulse: 0.0,
            hinge_angle: 0.0, reference_sign: 1.0,
            angular_only: false, enable_angular_motor: false,
            use_solve_constraint_obsolete: false,
            use_offset_for_constraint_frame: false,
            use_reference_frame_a,
            acc_motor_impulse: 0.0, flags: 0,
            normal_cfm: 0.0, normal_erp: 0.0, stop_cfm: 0.0, stop_erp: 0.0,
            is_enabled: true, applied_impulse: 0.0,
            breaking_impulse_threshold: f32::MAX }
    }
    /// Pivot/axis constructor form.
    pub fn from_pivots(body_a: i32, body_b: i32,
                       pivot_a: Vec3, pivot_b: Vec3,
                       axis_a: Vec3, axis_b: Vec3,
                       use_reference_frame_a: bool) -> Self {
        Self::new(body_a, body_b,
                  Frame::from_pivot_axis(pivot_a, axis_a),
                  Frame::from_pivot_axis(pivot_b, axis_b),
                  use_reference_frame_a)
    }
    pub fn set_frames(&mut self, frame_a: Frame, frame_b: Frame) {
        self.rb_a_frame = frame_a; self.rb_b_frame = frame_b; }
    pub fn frame_offset_a(&self) -> Frame { self.rb_a_frame }
    pub fn frame_offset_b(&self) -> Frame { self.rb_b_frame }
    pub fn set_angular_only(&mut self, angular_only: bool) {
        self.angular_only = angular_only; }
    pub fn enable_angular_motor(&mut self, enable: bool,
                                target_velocity: f32, max_motor_impulse: f32) {
        self.enable_angular_motor = enable;
        self.motor_target_velocity = target_velocity;
        self.max_motor_impulse = max_motor_impulse;
    }
    pub fn enable_motor(&mut self, enable: bool) {
        self.enable_angular_motor = enable; }
    pub fn set_max_motor_impulse(&mut self, v: f32) { self.max_motor_impulse = v; }
    pub fn set_motor_target_velocity(&mut self, v: f32) {
        self.motor_target_velocity = v; }
    /// setMotorTarget(targetAngle, dt): velocity to reach angle in dt.
    pub fn set_motor_target_angle(&mut self, target_angle: f32, dt: f32) {
        if dt > 0.0 {
            self.motor_target_velocity = (target_angle - self.hinge_angle) / dt;
        }
    }
    pub fn set_limit(&mut self, low: f32, high: f32,
                     softness: f32, bias_factor: f32, relaxation_factor: f32) {
        self.lower_limit = low; self.upper_limit = high;
        self.limit_softness = softness;
        self.bias_factor = bias_factor;
        self.relaxation_factor = relaxation_factor;
    }
    pub fn set_limit_default(&mut self, low: f32, high: f32) {
        self.set_limit(low, high, 0.9, 0.3, 1.0); }
    pub fn limit_softness(&self) -> f32 { self.limit_softness }
    pub fn limit_bias_factor(&self) -> f32 { self.bias_factor }
    pub fn limit_relaxation_factor(&self) -> f32 { self.relaxation_factor }
    pub fn has_limit(&self) -> bool { self.lower_limit <= self.upper_limit }
    pub fn lower_limit(&self) -> f32 { self.lower_limit }
    pub fn upper_limit(&self) -> f32 { self.upper_limit }
    pub fn hinge_angle(&self) -> f32 { self.hinge_angle }
    pub fn flags(&self) -> i32 { self.flags }

    pub fn set_param(&mut self, num: i32, value: f32, _axis: i32) {
        match num {
            params::BT_CONSTRAINT_ERP => {
                self.normal_erp = value; self.flags |= flags::BT_HINGE_FLAGS_ERP_NORM; }
            params::BT_CONSTRAINT_STOP_ERP => {
                self.stop_erp = value; self.flags |= flags::BT_HINGE_FLAGS_ERP_STOP; }
            params::BT_CONSTRAINT_CFM => {
                self.normal_cfm = value; self.flags |= flags::BT_HINGE_FLAGS_CFM_NORM; }
            params::BT_CONSTRAINT_STOP_CFM => {
                self.stop_cfm = value; self.flags |= flags::BT_HINGE_FLAGS_CFM_STOP; }
            _ => {}
        }
    }
    pub fn get_param(&self, num: i32, _axis: i32) -> f32 {
        match num {
            params::BT_CONSTRAINT_ERP => self.normal_erp,
            params::BT_CONSTRAINT_STOP_ERP => self.stop_erp,
            params::BT_CONSTRAINT_CFM => self.normal_cfm,
            params::BT_CONSTRAINT_STOP_CFM => self.stop_cfm,
            _ => 0.0,
        }
    }
    /// getInfo1 row count: 5 (+1 limit, +1 motor as unbounded) or
    /// angular-only 2 (+limit/motor).
    pub fn info1(&self) -> (i32, i32) {
        let mut rows = if self.angular_only { 2 } else { 5 };
        let mut nub = 0;
        if self.solve_limit { rows += 1; }
        if self.enable_angular_motor { rows += 1; nub += 1; }
        (rows, nub)
    }
    pub fn calculate_serialize_buffer_size(&self) -> usize {
        std::mem::size_of::<BtHingeConstraintFloatData>() }
    pub fn serialize(&self) -> BtHingeConstraintFloatData {
        BtHingeConstraintFloatData {
            constraint_type: 4, // HINGE_CONSTRAINT_TYPE
            frame_a_origin: self.rb_a_frame.origin.0,
            frame_b_origin: self.rb_b_frame.origin.0,
            lower_limit: self.lower_limit, upper_limit: self.upper_limit,
            limit_softness: self.limit_softness,
            bias_factor: self.bias_factor,
            relaxation_factor: self.relaxation_factor,
            use_reference_frame_a: self.use_reference_frame_a as i32,
            angular_only: self.angular_only as i32,
            enable_angular_motor: self.enable_angular_motor as i32,
            motor_target_velocity: self.motor_target_velocity,
            max_motor_impulse: self.max_motor_impulse }
    }
}

/// btHingeConstraintFloatData (flattened; frames stored as origin+basis in
/// full upstream struct — basis recoverable from axis, kept here as data).
#[derive(Clone, Copy, Debug, Default)]
pub struct BtHingeConstraintFloatData {
    pub constraint_type: i32,
    pub frame_a_origin: [f32;3],
    pub frame_b_origin: [f32;3],
    pub lower_limit: f32,
    pub upper_limit: f32,
    pub limit_softness: f32,
    pub bias_factor: f32,
    pub relaxation_factor: f32,
    pub use_reference_frame_a: i32,
    pub angular_only: i32,
    pub enable_angular_motor: i32,
    pub motor_target_velocity: f32,
    pub max_motor_impulse: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BtHingeConstraintDoubleData {
    pub constraint_type: i32,
    pub frame_a_origin: [f64;3],
    pub frame_b_origin: [f64;3],
    pub lower_limit: f64,
    pub upper_limit: f64,
    pub limit_softness: f64,
    pub bias_factor: f64,
    pub relaxation_factor: f64,
}
pub type BtHingeConstraintDoubleData2 = BtHingeConstraintDoubleData;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pivot_axis_frame_z_is_axis() {
        let f = Frame::from_pivot_axis(Vec3::new(1.0,0.0,0.0),
                                       Vec3::new(0.0,0.0,5.0));
        assert_eq!(f.axis_z(), Vec3::new(0.0,0.0,1.0));
        assert!(f.basis[0].dot(f.basis[1]).abs() < 1e-6);
    }
    #[test]
    fn info1_counts() {
        let mut h = BtHingeConstraint::new(0, 1, Frame::identity(),
                                           Frame::identity(), false);
        assert_eq!(h.info1(), (5, 0));
        h.enable_angular_motor(true, 1.0, 10.0);
        h.solve_limit = true;
        assert_eq!(h.info1(), (7, 1));
        h.set_angular_only(true);
        assert_eq!(h.info1(), (4, 1));
    }
    #[test]
    fn param_flags() {
        let mut h = BtHingeConstraint::new(0, 1, Frame::identity(),
                                           Frame::identity(), false);
        h.set_param(params::BT_CONSTRAINT_STOP_ERP, 0.5, -1);
        assert_eq!(h.flags(), flags::BT_HINGE_FLAGS_ERP_STOP);
        assert_eq!(h.get_param(params::BT_CONSTRAINT_STOP_ERP, -1), 0.5);
        assert!(!h.has_limit());
        h.set_limit_default(-1.0, 1.0);
        assert!(h.has_limit());
    }
}
