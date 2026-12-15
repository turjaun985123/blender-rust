//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btTypedConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btTypedConstraint.h";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: btRigidBody& references replaced by body ids, btConstraintInfo2 raw row pointers replaced by owned row vectors, userConstraintPtr replaced by id, btSerializer chunk writing in .cpp port";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }

/// btTypedConstraintType (values as upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BtTypedConstraintType {
    Point2Point = 3, Hinge = 4, ConeTwist = 5, D6 = 6, Slider = 7,
    Contact = 8, D6Spring = 9, Gear = 10, Fixed = 11, D6Spring2 = 12,
    Max = 13,
}
impl BtTypedConstraintType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 3=>Self::Point2Point, 4=>Self::Hinge, 5=>Self::ConeTwist,
            6=>Self::D6, 7=>Self::Slider, 8=>Self::Contact, 9=>Self::D6Spring,
            10=>Self::Gear, 11=>Self::Fixed, 12=>Self::D6Spring2, _=>return None })
    }
}

/// btConstraintParams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BtConstraintParams { Erp = 1, StopErp = 2, Cfm = 3, StopCfm = 4 }

/// btJointFeedback: applied force/torque per body, filled when requested.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtJointFeedback {
    pub applied_force_body_a: Vec3,
    pub applied_torque_body_a: Vec3,
    pub applied_force_body_b: Vec3,
    pub applied_torque_body_b: Vec3,
}
impl BtJointFeedback {
    pub fn reset(&mut self) { *self = Self::default(); }
    /// Accumulate one solver row's impulse as force over the step.
    pub fn accumulate(&mut self, impulse: f32, dt: f32,
                      lin_axis_a: Vec3, ang_axis_a: Vec3,
                      lin_axis_b: Vec3, ang_axis_b: Vec3) {
        if dt <= 0.0 { return; }
        let f = impulse / dt;
        self.applied_force_body_a = self.applied_force_body_a + lin_axis_a.scale(f);
        self.applied_torque_body_a = self.applied_torque_body_a + ang_axis_a.scale(f);
        self.applied_force_body_b = self.applied_force_body_b + lin_axis_b.scale(f);
        self.applied_torque_body_b = self.applied_torque_body_b + ang_axis_b.scale(f);
    }
}

/// btConstraintInfo1.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtConstraintInfo1 {
    pub num_constraint_rows: i32,
    pub nub: i32, // number of unbounded rows (motors etc.)
}

/// One row of btConstraintInfo2 (upstream parallel raw arrays + rowskip).
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintRow {
    pub j1_linear_axis: Vec3,
    pub j1_angular_axis: Vec3,
    pub j2_linear_axis: Vec3,
    pub j2_angular_axis: Vec3,
    pub constraint_error: f32,
    pub cfm: f32,
    pub lower_limit: f32,
    pub upper_limit: f32,
}

/// btConstraintInfo2 with owned rows.
#[derive(Clone, Debug)]
pub struct BtConstraintInfo2 {
    pub fps: f32,
    pub erp: f32,
    pub rows: Vec<ConstraintRow>,
    pub num_iterations: i32,
    pub damping: f32,
}
impl BtConstraintInfo2 {
    pub fn new(time_step: f32, erp: f32, num_rows: usize) -> Self {
        Self { fps: if time_step > 0.0 { 1.0/time_step } else { 0.0 }, erp,
               rows: vec![ConstraintRow::default(); num_rows],
               num_iterations: 0, damping: 1.0 }
    }
}

/// Serialized forms (btTypedConstraintData / DoubleData): plain data.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtTypedConstraintData {
    pub constraint_type: i32,
    pub user_constraint_type: i32,
    pub user_constraint_id: i32,
    pub needs_feedback: i32,
    pub override_num_solver_iterations: i32,
    pub breaking_impulse_threshold: f32,
    pub is_enabled: i32,
    pub applied_impulse: f32,
    pub dbg_draw_size: f32,
    pub padding: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BtTypedConstraintDoubleData {
    pub constraint_type: i32,
    pub user_constraint_type: i32,
    pub user_constraint_id: i32,
    pub needs_feedback: i32,
    pub override_num_solver_iterations: i32,
    pub breaking_impulse_threshold: f64,
    pub is_enabled: i32,
    pub applied_impulse: f64,
    pub dbg_draw_size: f64,
}

/// Base state shared by every typed constraint (btTypedConstraint).
#[derive(Clone, Debug)]
pub struct BtTypedConstraint {
    pub constraint_type: BtTypedConstraintType,
    pub body_a: i32,
    pub body_b: i32, // -1 / fixed-body id when single-body
    pub user_constraint_type: i32,
    pub user_constraint_id: i32,
    pub user_constraint_ptr_id: u64,
    pub breaking_impulse_threshold: f32,
    pub is_enabled: bool,
    pub needs_feedback: bool,
    pub override_num_solver_iterations: i32,
    pub applied_impulse: f32,
    pub dbg_draw_size: f32,
    pub joint_feedback: Option<BtJointFeedback>,
    uid: i32,
}

static NEXT_UID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);

impl BtTypedConstraint {
    pub fn new(constraint_type: BtTypedConstraintType, body_a: i32, body_b: i32) -> Self {
        Self { constraint_type, body_a, body_b,
            user_constraint_type: -1, user_constraint_id: -1,
            user_constraint_ptr_id: 0,
            breaking_impulse_threshold: f32::MAX,
            is_enabled: true, needs_feedback: false,
            override_num_solver_iterations: 0,
            applied_impulse: 0.0, dbg_draw_size: 5.0,
            joint_feedback: None,
            uid: NEXT_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
    }
    pub fn uid(&self) -> i32 { self.uid }
    pub fn rigid_body_a(&self) -> i32 { self.body_a }
    pub fn rigid_body_b(&self) -> i32 { self.body_b }
    pub fn set_enabled(&mut self, enabled: bool) { self.is_enabled = enabled; }
    pub fn enabled(&self) -> bool { self.is_enabled }
    pub fn set_breaking_impulse_threshold(&mut self, t: f32) {
        self.breaking_impulse_threshold = t; }
    pub fn breaking_impulse_threshold(&self) -> f32 { self.breaking_impulse_threshold }
    pub fn internal_set_applied_impulse(&mut self, v: f32) { self.applied_impulse = v; }
    pub fn internal_get_applied_impulse(&self) -> f32 { self.applied_impulse }
    pub fn set_override_num_solver_iterations(&mut self, n: i32) {
        self.override_num_solver_iterations = n; }
    pub fn override_num_solver_iterations(&self) -> i32 {
        self.override_num_solver_iterations }
    pub fn set_joint_feedback(&mut self, feedback: Option<BtJointFeedback>) {
        self.needs_feedback = feedback.is_some();
        self.joint_feedback = feedback;
    }
    pub fn needs_feedback(&self) -> bool { self.needs_feedback }
    /// True when the applied impulse broke the constraint this step;
    /// upstream then disables it (world checks and removes/breaks).
    pub fn check_breaking(&mut self) -> bool {
        if self.applied_impulse.abs() > self.breaking_impulse_threshold {
            self.is_enabled = false; true } else { false }
    }
    pub fn serialize_data(&self) -> BtTypedConstraintData {
        BtTypedConstraintData {
            constraint_type: self.constraint_type as i32,
            user_constraint_type: self.user_constraint_type,
            user_constraint_id: self.user_constraint_id,
            needs_feedback: self.needs_feedback as i32,
            override_num_solver_iterations: self.override_num_solver_iterations,
            breaking_impulse_threshold: self.breaking_impulse_threshold,
            is_enabled: self.is_enabled as i32,
            applied_impulse: self.applied_impulse,
            dbg_draw_size: self.dbg_draw_size, padding: 0 }
    }
    pub fn serialize_double_data(&self) -> BtTypedConstraintDoubleData {
        BtTypedConstraintDoubleData {
            constraint_type: self.constraint_type as i32,
            user_constraint_type: self.user_constraint_type,
            user_constraint_id: self.user_constraint_id,
            needs_feedback: self.needs_feedback as i32,
            override_num_solver_iterations: self.override_num_solver_iterations,
            breaking_impulse_threshold: self.breaking_impulse_threshold as f64,
            is_enabled: self.is_enabled as i32,
            applied_impulse: self.applied_impulse as f64,
            dbg_draw_size: self.dbg_draw_size as f64 }
    }
    /// getMotorFactor: fraction of full motor impulse usable given the
    /// current position/velocity relative to limits (upstream formula).
    pub fn motor_factor(pos: f32, low_lim: f32, upp_lim: f32,
                        vel: f32, time_fact: f32) -> f32 {
        if low_lim > upp_lim { return 1.0; }
        let lim_fact = if vel > 0.0 {
            if pos >= upp_lim { 0.0 }
            else if pos < low_lim { 1.0 }
            else { (upp_lim - pos) * time_fact / vel }
        } else if vel < 0.0 {
            if pos <= low_lim { 0.0 }
            else if pos > upp_lim { 1.0 }
            else { (low_lim - pos) * time_fact / vel }
        } else { 1.0 };
        lim_fact.clamp(0.0, 1.0)
    }
}

/// Trait every concrete constraint implements (getInfo1/getInfo2/buildJacobian).
pub trait TypedConstraint {
    fn base(&self) -> &BtTypedConstraint;
    fn base_mut(&mut self) -> &mut BtTypedConstraint;
    fn build_jacobian(&mut self) {}
    fn get_info1(&self, info: &mut BtConstraintInfo1);
    fn get_info2(&mut self, info: &mut BtConstraintInfo2);
    fn set_param(&mut self, _num: i32, _value: f32, _axis: i32) {}
    fn get_param(&self, _num: i32, _axis: i32) -> f32 { 0.0 }
    fn flags(&self) -> i32 { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motor_factor_limits() {
        // moving toward upper limit, far away: full factor
        assert_eq!(BtTypedConstraint::motor_factor(0.0,-1.0,1.0,0.1,60.0), 1.0);
        // at limit moving outward: zero
        assert_eq!(BtTypedConstraint::motor_factor(1.0,-1.0,1.0,1.0,60.0), 0.0);
        // free joint (low>upp): always 1
        assert_eq!(BtTypedConstraint::motor_factor(5.0,1.0,-1.0,1.0,60.0), 1.0);
        // approaching: partial
        let f = BtTypedConstraint::motor_factor(0.99,-1.0,1.0,1.0,60.0);
        assert!(f > 0.0 && f < 1.0);
    }
    #[test]
    fn breaking_disables() {
        let mut c = BtTypedConstraint::new(BtTypedConstraintType::Hinge, 0, 1);
        c.set_breaking_impulse_threshold(10.0);
        c.internal_set_applied_impulse(5.0);
        assert!(!c.check_breaking() && c.enabled());
        c.internal_set_applied_impulse(-20.0);
        assert!(c.check_breaking() && !c.enabled());
    }
    #[test]
    fn serialize_roundtrip_fields() {
        let mut c = BtTypedConstraint::new(BtTypedConstraintType::Slider, 2, 3);
        c.user_constraint_id = 42;
        let d = c.serialize_data();
        assert_eq!(d.constraint_type, 7);
        assert_eq!(d.user_constraint_id, 42);
        assert_eq!(BtTypedConstraintType::from_i32(d.constraint_type),
                   Some(BtTypedConstraintType::Slider));
    }
}
