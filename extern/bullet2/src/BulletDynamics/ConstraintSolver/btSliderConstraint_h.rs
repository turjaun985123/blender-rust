//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSliderConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSliderConstraint.h";
pub const ORIGINAL_LINES: u32 = 349;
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
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

/// Slider frame: slide axis is local X (upstream convention).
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
    pub fn mul(&self, other: &Frame) -> Frame {
        Frame { basis: [self.rotate(other.basis[0]), self.rotate(other.basis[1]),
                        self.rotate(other.basis[2])],
                origin: self.transform_point(other.origin) } }
}

/// btSliderFlags.
pub mod flags {
    pub const BT_SLIDER_FLAGS_CFM_DIRLIN: i32 = 1 << 0;
    pub const BT_SLIDER_FLAGS_ERP_DIRLIN: i32 = 1 << 1;
    pub const BT_SLIDER_FLAGS_CFM_DIRANG: i32 = 1 << 2;
    pub const BT_SLIDER_FLAGS_ERP_DIRANG: i32 = 1 << 3;
    pub const BT_SLIDER_FLAGS_CFM_ORTLIN: i32 = 1 << 4;
    pub const BT_SLIDER_FLAGS_ERP_ORTLIN: i32 = 1 << 5;
    pub const BT_SLIDER_FLAGS_CFM_ORTANG: i32 = 1 << 6;
    pub const BT_SLIDER_FLAGS_ERP_ORTANG: i32 = 1 << 7;
    pub const BT_SLIDER_FLAGS_CFM_LIMLIN: i32 = 1 << 8;
    pub const BT_SLIDER_FLAGS_ERP_LIMLIN: i32 = 1 << 9;
    pub const BT_SLIDER_FLAGS_CFM_LIMANG: i32 = 1 << 10;
    pub const BT_SLIDER_FLAGS_ERP_LIMANG: i32 = 1 << 11;
}

/// Softness/restitution/damping/cfm group (dir/ortho/limit x lin/ang).
#[derive(Clone, Copy, Debug)]
pub struct SliderParams {
    pub softness: f32, pub restitution: f32, pub damping: f32, pub cfm: f32,
}
impl Default for SliderParams {
    fn default() -> Self {
        Self { softness: 1.0, restitution: 0.0, damping: 1.0, cfm: 0.0 } } }

/// btSliderConstraint state.
#[derive(Clone, Copy, Debug)]
pub struct BtSliderConstraint {
    pub body_a: i32,
    pub body_b: i32,
    pub frame_in_a: Frame,
    pub frame_in_b: Frame,
    pub use_linear_reference_frame_a: bool,
    pub lower_lin_limit: f32,
    pub upper_lin_limit: f32,
    pub lower_ang_limit: f32,
    pub upper_ang_limit: f32,
    pub dir_lin: SliderParams,
    pub dir_ang: SliderParams,
    pub lim_lin: SliderParams,
    pub lim_ang: SliderParams,
    pub ortho_lin: SliderParams,
    pub ortho_ang: SliderParams,
    pub solve_lin_lim: bool,
    pub solve_ang_lim: bool,
    pub flags: i32,
    pub jac_lin_diag_ab_inv: [f32;3],
    pub time_step: f32,
    pub calculated_transform_a: Frame,
    pub calculated_transform_b: Frame,
    pub slider_axis: Vec3,
    pub real_pivot_a_in_w: Vec3,
    pub real_pivot_b_in_w: Vec3,
    pub proj_pivot_in_w: Vec3,
    pub delta: Vec3,
    pub depth: Vec3,
    pub rel_pos_a: Vec3,
    pub rel_pos_b: Vec3,
    pub lin_pos: f32,
    pub ang_pos: f32,
    pub ang_depth: f32,
    pub k_angle: f32,
    pub powered_lin_motor: bool,
    pub target_lin_motor_velocity: f32,
    pub max_lin_motor_force: f32,
    pub accumulated_lin_motor_impulse: f32,
    pub powered_ang_motor: bool,
    pub target_ang_motor_velocity: f32,
    pub max_ang_motor_force: f32,
    pub accumulated_ang_motor_impulse: f32,
    pub use_solve_constraint_obsolete: bool,
    pub use_offset_for_constraint_frame: bool,
    pub is_enabled: bool,
    pub applied_impulse: f32,
    pub breaking_impulse_threshold: f32,
}

impl BtSliderConstraint {
    pub fn new(body_a: i32, body_b: i32, frame_in_a: Frame, frame_in_b: Frame,
               use_linear_reference_frame_a: bool) -> Self {
        Self { body_a, body_b, frame_in_a, frame_in_b,
            use_linear_reference_frame_a,
            lower_lin_limit: 1.0, upper_lin_limit: -1.0,
            lower_ang_limit: 1.0, upper_ang_limit: -1.0,
            dir_lin: SliderParams::default(), dir_ang: SliderParams::default(),
            lim_lin: SliderParams::default(), lim_ang: SliderParams::default(),
            ortho_lin: SliderParams::default(), ortho_ang: SliderParams::default(),
            solve_lin_lim: false, solve_ang_lim: false, flags: 0,
            jac_lin_diag_ab_inv: [0.0;3], time_step: 0.0,
            calculated_transform_a: Frame::identity(),
            calculated_transform_b: Frame::identity(),
            slider_axis: Vec3::ZERO,
            real_pivot_a_in_w: Vec3::ZERO, real_pivot_b_in_w: Vec3::ZERO,
            proj_pivot_in_w: Vec3::ZERO, delta: Vec3::ZERO, depth: Vec3::ZERO,
            rel_pos_a: Vec3::ZERO, rel_pos_b: Vec3::ZERO,
            lin_pos: 0.0, ang_pos: 0.0, ang_depth: 0.0, k_angle: 0.0,
            powered_lin_motor: false, target_lin_motor_velocity: 0.0,
            max_lin_motor_force: 0.0, accumulated_lin_motor_impulse: 0.0,
            powered_ang_motor: false, target_ang_motor_velocity: 0.0,
            max_ang_motor_force: 0.0, accumulated_ang_motor_impulse: 0.0,
            use_solve_constraint_obsolete: false,
            use_offset_for_constraint_frame: false,
            is_enabled: true, applied_impulse: 0.0,
            breaking_impulse_threshold: f32::MAX }
    }
    pub fn set_lower_lin_limit(&mut self, v: f32) { self.lower_lin_limit = v; }
    pub fn set_upper_lin_limit(&mut self, v: f32) { self.upper_lin_limit = v; }
    pub fn set_lower_ang_limit(&mut self, v: f32) { self.lower_ang_limit = v; }
    pub fn set_upper_ang_limit(&mut self, v: f32) { self.upper_ang_limit = v; }
    pub fn lower_lin_limit(&self) -> f32 { self.lower_lin_limit }
    pub fn upper_lin_limit(&self) -> f32 { self.upper_lin_limit }
    pub fn lower_ang_limit(&self) -> f32 { self.lower_ang_limit }
    pub fn upper_ang_limit(&self) -> f32 { self.upper_ang_limit }
    pub fn set_powered_lin_motor(&mut self, on: bool) { self.powered_lin_motor = on; }
    pub fn set_target_lin_motor_velocity(&mut self, v: f32) {
        self.target_lin_motor_velocity = v; }
    pub fn set_max_lin_motor_force(&mut self, v: f32) { self.max_lin_motor_force = v; }
    pub fn set_powered_ang_motor(&mut self, on: bool) { self.powered_ang_motor = on; }
    pub fn set_target_ang_motor_velocity(&mut self, v: f32) {
        self.target_ang_motor_velocity = v; }
    pub fn set_max_ang_motor_force(&mut self, v: f32) { self.max_ang_motor_force = v; }
    pub fn linear_pos(&self) -> f32 { self.lin_pos }
    pub fn angular_pos(&self) -> f32 { self.ang_pos }
    pub fn flags(&self) -> i32 { self.flags }

    /// getInfo1: 5 base rows (2 ortho lin + 3 ang) + limit/motor rows.
    pub fn info1(&self) -> (i32, i32) {
        let mut rows = 5;
        let mut nub = 0;
        if self.solve_lin_lim { rows += 1; }
        if self.solve_ang_lim { rows += 1; }
        if self.powered_lin_motor && !self.solve_lin_lim { rows += 1; nub += 1; }
        if self.powered_ang_motor && !self.solve_ang_lim { rows += 1; nub += 1; }
        (rows, nub)
    }
    /// setParam/getParam with axis selecting the parameter group
    /// (upstream encodes group in axis for slider: see .cpp port table).
    pub fn set_param(&mut self, num: i32, value: f32, axis: i32) {
        let (group, flag) = match axis {
            0 => (&mut self.dir_lin, flags::BT_SLIDER_FLAGS_CFM_DIRLIN),
            1 => (&mut self.dir_ang, flags::BT_SLIDER_FLAGS_CFM_DIRANG),
            2 => (&mut self.ortho_lin, flags::BT_SLIDER_FLAGS_CFM_ORTLIN),
            3 => (&mut self.ortho_ang, flags::BT_SLIDER_FLAGS_CFM_ORTANG),
            4 => (&mut self.lim_lin, flags::BT_SLIDER_FLAGS_CFM_LIMLIN),
            _ => (&mut self.lim_ang, flags::BT_SLIDER_FLAGS_CFM_LIMANG),
        };
        match num {
            3 => { group.cfm = value; self.flags |= flag; }        // CFM
            1 => { group.softness = value; self.flags |= flag << 1; } // ERP-ish
            _ => {}
        }
    }
    pub fn get_param(&self, num: i32, axis: i32) -> f32 {
        let group = match axis {
            0 => &self.dir_lin, 1 => &self.dir_ang, 2 => &self.ortho_lin,
            3 => &self.ortho_ang, 4 => &self.lim_lin, _ => &self.lim_ang,
        };
        match num { 3 => group.cfm, 1 => group.softness, _ => 0.0 }
    }
    pub fn calculate_serialize_buffer_size(&self) -> usize {
        std::mem::size_of::<BtSliderConstraintFloatData>() }
    pub fn serialize(&self) -> BtSliderConstraintFloatData {
        BtSliderConstraintFloatData {
            constraint_type: 7, // SLIDER_CONSTRAINT_TYPE
            frame_a_origin: self.frame_in_a.origin.0,
            frame_b_origin: self.frame_in_b.origin.0,
            lower_lin_limit: self.lower_lin_limit,
            upper_lin_limit: self.upper_lin_limit,
            lower_ang_limit: self.lower_ang_limit,
            upper_ang_limit: self.upper_ang_limit,
            use_linear_reference_frame_a: self.use_linear_reference_frame_a as i32,
            use_offset_for_constraint_frame: self.use_offset_for_constraint_frame as i32 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BtSliderConstraintFloatData {
    pub constraint_type: i32,
    pub frame_a_origin: [f32;3],
    pub frame_b_origin: [f32;3],
    pub lower_lin_limit: f32,
    pub upper_lin_limit: f32,
    pub lower_ang_limit: f32,
    pub upper_ang_limit: f32,
    pub use_linear_reference_frame_a: i32,
    pub use_offset_for_constraint_frame: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BtSliderConstraintDoubleData {
    pub constraint_type: i32,
    pub frame_a_origin: [f64;3],
    pub frame_b_origin: [f64;3],
    pub lower_lin_limit: f64,
    pub upper_lin_limit: f64,
    pub lower_ang_limit: f64,
    pub upper_ang_limit: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn info1_counts() {
        let mut s = BtSliderConstraint::new(0, 1, Frame::identity(),
                                            Frame::identity(), true);
        assert_eq!(s.info1(), (5, 0));
        s.set_powered_lin_motor(true);
        assert_eq!(s.info1(), (6, 1));
        s.solve_lin_lim = true; // motor row replaced by limit row
        assert_eq!(s.info1(), (6, 0));
    }
    #[test]
    fn param_groups() {
        let mut s = BtSliderConstraint::new(0, 1, Frame::identity(),
                                            Frame::identity(), true);
        s.set_param(3, 0.01, 4);
        assert_eq!(s.get_param(3, 4), 0.01);
        assert_ne!(s.flags() & flags::BT_SLIDER_FLAGS_CFM_LIMLIN, 0);
    }
}
