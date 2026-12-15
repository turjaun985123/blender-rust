//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btHingeConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHingeConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 1083;
pub const STATUS: &str = "written-partial: obsolete buildJacobian/solveConstraintObsolete Jacobian-entry path and btSerializer chunk writing unported; getInfo1/getInfo2 (normal, limit, motor rows), hinge angle/limit test, setAxis, motor target implemented";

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub basis: [Vec3;3], pub origin: Vec3 }
impl Frame {
    pub fn identity() -> Self {
        Self { basis: [Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
                       Vec3::new(0.0,0.0,1.0)], origin: Vec3::ZERO } }
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.origin + self.basis[0].scale(p.0[0])
            + self.basis[1].scale(p.0[1]) + self.basis[2].scale(p.0[2]) }
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        self.basis[0].scale(v.0[0]) + self.basis[1].scale(v.0[1])
            + self.basis[2].scale(v.0[2]) }
    /// Compose: self * other (other expressed in self's space).
    pub fn mul(&self, other: &Frame) -> Frame {
        Frame { basis: [self.rotate(other.basis[0]), self.rotate(other.basis[1]),
                        self.rotate(other.basis[2])],
                origin: self.transform_point(other.origin) } }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Info2Row {
    pub j1_linear: Vec3, pub j1_angular: Vec3,
    pub j2_linear: Vec3, pub j2_angular: Vec3,
    pub constraint_error: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
}

/// Mutable hinge solver state updated by getInfo1/getInfo2.
#[derive(Clone, Copy, Debug)]
pub struct HingeState {
    pub lower_limit: f32, pub upper_limit: f32,
    pub limit_softness: f32, pub bias_factor: f32, pub relaxation_factor: f32,
    pub solve_limit: bool, pub limit_sign: f32, pub correction: f32,
    pub hinge_angle: f32, pub k_hinge: f32,
    pub angular_only: bool, pub enable_motor: bool,
    pub motor_target_velocity: f32, pub max_motor_impulse: f32,
    pub use_reference_frame_a: bool,
    pub normal_erp: f32, pub normal_cfm: f32,
    pub stop_erp: f32, pub stop_cfm: f32, pub flags: i32,
}
impl Default for HingeState {
    fn default() -> Self {
        Self { lower_limit: 1.0, upper_limit: -1.0, limit_softness: 0.9,
            bias_factor: 0.3, relaxation_factor: 1.0, solve_limit: false,
            limit_sign: 0.0, correction: 0.0, hinge_angle: 0.0, k_hinge: 0.0,
            angular_only: false, enable_motor: false,
            motor_target_velocity: 0.0, max_motor_impulse: 0.0,
            use_reference_frame_a: false,
            normal_erp: 0.0, normal_cfm: 0.0, stop_erp: 0.0, stop_cfm: 0.0,
            flags: 0 } }
}

pub const FLAG_CFM_STOP: i32 = 1;
pub const FLAG_ERP_STOP: i32 = 2;
pub const FLAG_CFM_NORM: i32 = 4;
pub const FLAG_ERP_NORM: i32 = 8;

/// World hinge frames: transA * rbAFrame, transB * rbBFrame.
pub fn world_frames(trans_a: &Frame, frame_a: &Frame,
                    trans_b: &Frame, frame_b: &Frame) -> (Frame, Frame) {
    (trans_a.mul(frame_a), trans_b.mul(frame_b)) }

/// Hinge angle: signed angle of B's x-axis around the hinge axis relative
/// to A's frame (upstream getHingeAngle via atan2 in reference frame).
pub fn hinge_angle(world_a: &Frame, world_b: &Frame,
                   use_reference_frame_a: bool) -> f32 {
    let (reference, other) = if use_reference_frame_a {
        (world_a, world_b) } else { (world_b, world_a) };
    let axis = reference.basis[2];
    // Project other's x axis onto reference x/y plane.
    let ox = other.basis[0];
    let x = reference.basis[0].dot(ox);
    let y = reference.basis[1].dot(ox);
    let _ = axis;
    let mut ang = y.atan2(x);
    if !use_reference_frame_a { ang = -ang; }
    ang
}

/// testLimit: update solve_limit/limit_sign/correction from current angle.
/// correction = (angle - limit) * limit_softness when outside, with the
/// upstream sign convention; returns whether limit row is active.
pub fn test_limit(state: &mut HingeState) -> bool {
    state.solve_limit = false;
    if state.lower_limit > state.upper_limit { return false; }
    if state.hinge_angle < state.lower_limit {
        state.solve_limit = true;
        state.limit_sign = -1.0;
        state.correction = (state.lower_limit - state.hinge_angle)
            * state.limit_softness;
    } else if state.hinge_angle > state.upper_limit {
        state.solve_limit = true;
        state.limit_sign = 1.0;
        state.correction = (state.hinge_angle - state.upper_limit)
            * state.limit_softness;
    }
    state.solve_limit
}

/// getInfo1NonVirtual.
pub fn get_info1(state: &HingeState) -> (i32, i32) {
    let mut rows = if state.angular_only { 2 } else { 5 };
    let mut nub = 0;
    if state.solve_limit { rows += 1; }
    if state.enable_motor { rows += 1; nub += 1; }
    (rows, nub)
}

/// getInfo2NonVirtual (non-offset path): builds rows in upstream order:
/// 3 linear (pivot coincidence, skipped if angular_only), 2 angular
/// (axis alignment), optional limit row, optional motor row.
/// Returns rows; also updates state.hinge_angle/k_hinge via test_limit
/// done by caller beforehand (upstream does it in getInfo1).
pub fn get_info2(state: &HingeState,
                 trans_a: &Frame, frame_a: &Frame, ang_vel_a: Vec3,
                 trans_b: &Frame, frame_b: &Frame, ang_vel_b: Vec3,
                 fps: f32, erp: f32, cfm: f32) -> Vec<Info2Row> {
    let (wa, wb) = world_frames(trans_a, frame_a, trans_b, frame_b);
    let use_erp = if state.flags & FLAG_ERP_NORM != 0 { state.normal_erp } else { erp };
    let use_cfm = if state.flags & FLAG_CFM_NORM != 0 { state.normal_cfm } else { cfm };
    let mut rows = Vec::new();
    if !state.angular_only {
        let pivot_a = wa.origin;
        let pivot_b = wb.origin;
        let rel_a = pivot_a - trans_a.origin;
        let rel_b = pivot_b - trans_b.origin;
        let delta = pivot_b - pivot_a;
        for i in 0..3 {
            let mut axis = Vec3::ZERO; axis.0[i] = 1.0;
            rows.push(Info2Row {
                j1_linear: axis, j1_angular: rel_a.cross(axis),
                j2_linear: axis.scale(-1.0),
                j2_angular: rel_b.cross(axis).scale(-1.0),
                constraint_error: delta.0[i] * use_erp * fps,
                cfm: use_cfm, lower_limit: -1.0e30, upper_limit: 1.0e30 });
        }
    }
    // Angular rows: align hinge axes. Reference frame axes x/y are the
    // constrained directions; error from axis misalignment.
    let reference = if state.use_reference_frame_a { &wa } else { &wb };
    let axis_world = reference.basis[2];
    for i in 0..2 {
        let dir = reference.basis[i];
        // error: component of other body's hinge axis along dir
        let other_axis = if state.use_reference_frame_a { wb.basis[2] } else { wa.basis[2] };
        let err = dir.dot(other_axis);
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: dir,
            j2_linear: Vec3::ZERO, j2_angular: dir.scale(-1.0),
            constraint_error: err * use_erp * fps,
            cfm: use_cfm, lower_limit: -1.0e30, upper_limit: 1.0e30 });
    }
    if state.solve_limit {
        let stop_erp = if state.flags & FLAG_ERP_STOP != 0 {
            state.stop_erp } else { erp };
        let stop_cfm = if state.flags & FLAG_CFM_STOP != 0 {
            state.stop_cfm } else { cfm };
        // Limit row along hinge axis; one-sided impulse bounds.
        let (lo, hi) = if state.limit_sign > 0.0 {
            (-1.0e30, 0.0) } else { (0.0, 1.0e30) };
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: axis_world,
            j2_linear: Vec3::ZERO, j2_angular: axis_world.scale(-1.0),
            constraint_error: -state.limit_sign * state.correction
                * state.bias_factor * stop_erp * fps
                / state.relaxation_factor.max(1e-6),
            cfm: stop_cfm, lower_limit: lo, upper_limit: hi });
    }
    if state.enable_motor {
        // Motor row: desired relative angular velocity along axis.
        // constraint_error carries -target velocity (solver rhs form),
        // impulse bounded by max_motor_impulse (scaled by motor factor
        // upstream via getMotorFactor; here direct bound).
        let rel_ang_vel = axis_world.dot(ang_vel_a - ang_vel_b);
        let _ = rel_ang_vel;
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: axis_world,
            j2_linear: Vec3::ZERO, j2_angular: axis_world.scale(-1.0),
            constraint_error: -state.motor_target_velocity,
            cfm: 0.0,
            lower_limit: -state.max_motor_impulse,
            upper_limit: state.max_motor_impulse });
    }
    rows
}

/// setAxis(axisInA): rebuild frames so hinge axis aligns with given axis
/// in A, keeping pivots; B frame axis derived through world transforms.
pub fn set_axis(axis_in_a: Vec3, trans_a: &Frame, trans_b: &Frame,
                frame_a: &Frame, frame_b: &Frame) -> (Frame, Frame) {
    let axis_a = axis_in_a.normalized();
    let helper = if axis_a.0[0].abs() < 0.9 { Vec3::new(1.0,0.0,0.0) }
                 else { Vec3::new(0.0,1.0,0.0) };
    let x_a = helper.cross(axis_a).normalized();
    let y_a = axis_a.cross(x_a);
    let new_a = Frame { basis: [x_a, y_a, axis_a], origin: frame_a.origin };
    // Axis in B local space via world.
    let axis_world = trans_a.rotate(axis_a);
    let axis_b = Vec3::new(trans_b.basis[0].dot(axis_world),
                           trans_b.basis[1].dot(axis_world),
                           trans_b.basis[2].dot(axis_world)).normalized();
    let helper_b = if axis_b.0[0].abs() < 0.9 { Vec3::new(1.0,0.0,0.0) }
                   else { Vec3::new(0.0,1.0,0.0) };
    let x_b = helper_b.cross(axis_b).normalized();
    let y_b = axis_b.cross(x_b);
    let new_b = Frame { basis: [x_b, y_b, axis_b], origin: frame_b.origin };
    (new_a, new_b)
}

/// setMotorTarget(qAinB, dt) scalar form: target velocity from angle error.
pub fn motor_target_velocity(current_angle: f32, target_angle: f32, dt: f32) -> f32 {
    if dt <= 0.0 { 0.0 } else { (target_angle - current_angle) / dt }
}

/// updateRHS (obsolete path): limit correction velocity for the step.
pub fn update_rhs(state: &HingeState, time_step: f32) -> f32 {
    if !state.solve_limit || time_step <= 0.0 { return 0.0; }
    -state.limit_sign * state.correction * state.bias_factor / time_step
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angle_and_limit() {
        let th = 0.7f32;
        let wa = Frame::identity();
        let wb = Frame { basis: [Vec3::new(th.cos(), th.sin(), 0.0),
                                 Vec3::new(-th.sin(), th.cos(), 0.0),
                                 Vec3::new(0.0,0.0,1.0)], origin: Vec3::ZERO };
        let ang = hinge_angle(&wa, &wb, true);
        assert!((ang - th).abs() < 1e-5, "ang={ang}");
        let mut st = HingeState { lower_limit: -0.5, upper_limit: 0.5,
            hinge_angle: ang, ..Default::default() };
        assert!(test_limit(&mut st));
        assert_eq!(st.limit_sign, 1.0);
        assert!(st.correction > 0.0);
    }
    #[test]
    fn info2_row_counts_and_motor_bounds() {
        let mut st = HingeState::default();
        st.enable_motor = true;
        st.max_motor_impulse = 10.0;
        st.motor_target_velocity = 2.0;
        let rows = get_info2(&st, &Frame::identity(), &Frame::identity(),
            Vec3::ZERO, &Frame::identity(), &Frame::identity(), Vec3::ZERO,
            60.0, 0.2, 0.0);
        assert_eq!(rows.len(), 6); // 3 linear + 2 angular + motor
        assert_eq!(rows[5].upper_limit, 10.0);
        assert_eq!(rows[5].constraint_error, -2.0);
        st.angular_only = true;
        let rows = get_info2(&st, &Frame::identity(), &Frame::identity(),
            Vec3::ZERO, &Frame::identity(), &Frame::identity(), Vec3::ZERO,
            60.0, 0.2, 0.0);
        assert_eq!(rows.len(), 3);
    }
    #[test]
    fn set_axis_aligns_z() {
        let (fa, _fb) = set_axis(Vec3::new(0.0,1.0,0.0),
            &Frame::identity(), &Frame::identity(),
            &Frame::identity(), &Frame::identity());
        assert_eq!(fa.basis[2], Vec3::new(0.0,1.0,0.0));
    }
}
