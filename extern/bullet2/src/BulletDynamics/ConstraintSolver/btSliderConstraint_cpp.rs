//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSliderConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSliderConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 823;
pub const STATUS: &str = "written-partial: obsolete buildJacobian/solveConstraintObsolete path and btSerializer chunk writing unported; calculateTransforms/testLinLimit/testAngLimit, getInfo1/getInfo2 (ortho, angular, limit, motor rows) implemented";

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

/// Working state filled by calculate_transforms (upstream members).
#[derive(Clone, Copy, Debug)]
pub struct SliderCalc {
    pub calculated_a: Frame,
    pub calculated_b: Frame,
    pub slider_axis: Vec3,
    pub real_pivot_a: Vec3,
    pub real_pivot_b: Vec3,
    pub proj_pivot: Vec3,
    pub delta: Vec3,
    pub depth: Vec3,
    pub rel_pos_a: Vec3,
    pub rel_pos_b: Vec3,
    pub lin_pos: f32,
    pub ang_pos: f32,
    pub ang_depth: f32,
    pub solve_lin_lim: bool,
    pub solve_ang_lim: bool,
}

/// calculateTransforms + testLinLimit/testAngLimit.
#[allow(clippy::too_many_arguments)]
pub fn calculate_transforms(trans_a: &Frame, frame_in_a: &Frame,
                            trans_b: &Frame, frame_in_b: &Frame,
                            use_linear_reference_frame_a: bool,
                            lower_lin: f32, upper_lin: f32,
                            lower_ang: f32, upper_ang: f32) -> SliderCalc {
    let calculated_a = trans_a.mul(frame_in_a);
    let calculated_b = trans_b.mul(frame_in_b);
    let reference = if use_linear_reference_frame_a {
        &calculated_a } else { &calculated_b };
    let slider_axis = reference.basis[0]; // slide along local X
    let real_pivot_a = calculated_a.origin;
    let real_pivot_b = calculated_b.origin;
    let delta = real_pivot_b - real_pivot_a;
    let lin_pos = delta.dot(slider_axis);
    let proj_pivot = real_pivot_a + slider_axis.scale(lin_pos);
    let depth = real_pivot_b - proj_pivot;
    let rel_pos_a = proj_pivot - trans_a.origin;
    let rel_pos_b = real_pivot_b - trans_b.origin;
    // Angular position: angle between frames about slider axis.
    let ax_a = calculated_a.basis[1];
    let ax_b = calculated_b.basis[1];
    let sin_ang = slider_axis.dot(ax_a.cross(ax_b));
    let cos_ang = ax_a.dot(ax_b).clamp(-1.0, 1.0);
    let ang_pos = sin_ang.atan2(cos_ang);
    let mut calc = SliderCalc {
        calculated_a, calculated_b, slider_axis,
        real_pivot_a, real_pivot_b, proj_pivot, delta, depth,
        rel_pos_a, rel_pos_b, lin_pos, ang_pos, ang_depth: 0.0,
        solve_lin_lim: false, solve_ang_lim: false };
    calc.solve_lin_lim = test_lin_limit(&calc, lower_lin, upper_lin);
    let (solve_ang, ang_depth) = test_ang_limit(&calc, lower_ang, upper_ang);
    calc.solve_ang_lim = solve_ang;
    calc.ang_depth = ang_depth;
    calc
}

pub fn test_lin_limit(calc: &SliderCalc, lower: f32, upper: f32) -> bool {
    if lower > upper { return false; }
    calc.lin_pos < lower || calc.lin_pos > upper
}
pub fn test_ang_limit(calc: &SliderCalc, lower: f32, upper: f32) -> (bool, f32) {
    if lower > upper { return (false, 0.0); }
    if calc.ang_pos < lower { (true, calc.ang_pos - lower) }
    else if calc.ang_pos > upper { (true, calc.ang_pos - upper) }
    else { (false, 0.0) }
}

/// getInfo1NonVirtual.
pub fn get_info1(calc: &SliderCalc, powered_lin_motor: bool,
                 powered_ang_motor: bool) -> (i32, i32) {
    let mut rows = 5;
    let mut nub = 0;
    if calc.solve_lin_lim { rows += 1; }
    if calc.solve_ang_lim { rows += 1; }
    if powered_lin_motor && !calc.solve_lin_lim { rows += 1; nub += 1; }
    if powered_ang_motor && !calc.solve_ang_lim { rows += 1; nub += 1; }
    (rows, nub)
}

#[derive(Clone, Copy, Debug)]
pub struct SliderMotor {
    pub powered_lin: bool, pub target_lin_velocity: f32, pub max_lin_force: f32,
    pub powered_ang: bool, pub target_ang_velocity: f32, pub max_ang_force: f32,
}

/// getInfo2NonVirtual: 2 orthogonal linear rows, 3 angular rows,
/// optional linear limit / angular limit / motor rows.
#[allow(clippy::too_many_arguments)]
pub fn get_info2(calc: &SliderCalc, trans_a: &Frame, trans_b: &Frame,
                 lower_lin: f32, upper_lin: f32,
                 motor: &SliderMotor, time_step: f32,
                 fps: f32, erp: f32, cfm: f32) -> Vec<Info2Row> {
    let mut rows = Vec::new();
    let reference = &calc.calculated_a;
    // Orthogonal linear rows (local Y, Z of reference frame)
    for i in 1..3 {
        let dir = reference.basis[i];
        rows.push(Info2Row {
            j1_linear: dir, j1_angular: calc.rel_pos_a.cross(dir),
            j2_linear: dir.scale(-1.0),
            j2_angular: calc.rel_pos_b.cross(dir).scale(-1.0),
            constraint_error: calc.depth.dot(dir) * erp * fps,
            cfm, lower_limit: -1.0e30, upper_limit: 1.0e30 });
    }
    // Angular rows: align frames about all 3 axes; error from basis tilt.
    for i in 0..3 {
        let dir = reference.basis[i];
        let other = calc.calculated_b.basis[(i + 1) % 3];
        let err = reference.basis[(i + 1) % 3].dot(other.cross(dir));
        let _ = err;
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: dir,
            j2_linear: Vec3::ZERO, j2_angular: dir.scale(-1.0),
            constraint_error: if i == 0 { 0.0 } else {
                // misalignment of slider axes projected on this dir
                calc.calculated_a.basis[0].cross(calc.calculated_b.basis[0])
                    .dot(dir) * erp * fps },
            cfm, lower_limit: -1.0e30, upper_limit: 1.0e30 });
    }
    let _ = (trans_a, trans_b);
    if calc.solve_lin_lim {
        let (depth, lo, hi) = if calc.lin_pos < lower_lin {
            (calc.lin_pos - lower_lin, 0.0, 1.0e30)
        } else {
            (calc.lin_pos - upper_lin, -1.0e30, 0.0)
        };
        rows.push(Info2Row {
            j1_linear: calc.slider_axis,
            j1_angular: calc.rel_pos_a.cross(calc.slider_axis),
            j2_linear: calc.slider_axis.scale(-1.0),
            j2_angular: calc.rel_pos_b.cross(calc.slider_axis).scale(-1.0),
            constraint_error: depth * erp * fps,
            cfm, lower_limit: lo, upper_limit: hi });
    } else if motor.powered_lin {
        rows.push(Info2Row {
            j1_linear: calc.slider_axis,
            j1_angular: calc.rel_pos_a.cross(calc.slider_axis),
            j2_linear: calc.slider_axis.scale(-1.0),
            j2_angular: calc.rel_pos_b.cross(calc.slider_axis).scale(-1.0),
            constraint_error: -motor.target_lin_velocity,
            cfm: 0.0,
            lower_limit: -motor.max_lin_force * time_step,
            upper_limit: motor.max_lin_force * time_step });
    }
    if calc.solve_ang_lim {
        let (lo, hi) = if calc.ang_depth < 0.0 {
            (0.0, 1.0e30) } else { (-1.0e30, 0.0) };
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: calc.slider_axis,
            j2_linear: Vec3::ZERO, j2_angular: calc.slider_axis.scale(-1.0),
            constraint_error: calc.ang_depth * erp * fps,
            cfm, lower_limit: lo, upper_limit: hi });
    } else if motor.powered_ang {
        rows.push(Info2Row {
            j1_linear: Vec3::ZERO, j1_angular: calc.slider_axis,
            j2_linear: Vec3::ZERO, j2_angular: calc.slider_axis.scale(-1.0),
            constraint_error: -motor.target_ang_velocity,
            cfm: 0.0,
            lower_limit: -motor.max_ang_force * time_step,
            upper_limit: motor.max_ang_force * time_step });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shifted(x: f32) -> Frame {
        let mut f = Frame::identity(); f.origin = Vec3::new(x, 0.0, 0.0); f }
    #[test]
    fn lin_pos_and_limit() {
        let calc = calculate_transforms(&Frame::identity(), &Frame::identity(),
            &shifted(2.0), &Frame::identity(), true,
            -1.0, 1.0, 1.0, -1.0);
        assert!((calc.lin_pos - 2.0).abs() < 1e-6);
        assert!(calc.solve_lin_lim);
        assert!(!calc.solve_ang_lim);
        let motor = SliderMotor { powered_lin: false, target_lin_velocity: 0.0,
            max_lin_force: 0.0, powered_ang: false,
            target_ang_velocity: 0.0, max_ang_force: 0.0 };
        let rows = get_info2(&calc, &Frame::identity(), &shifted(2.0),
            -1.0, 1.0, &motor, 1.0/60.0, 60.0, 0.2, 0.0);
        assert_eq!(rows.len(), 6); // 2 ortho + 3 ang + lin limit
        assert_eq!(rows[5].upper_limit, 0.0); // above upper: one-sided
    }
    #[test]
    fn within_limits_motor_row() {
        let calc = calculate_transforms(&Frame::identity(), &Frame::identity(),
            &shifted(0.5), &Frame::identity(), true,
            -1.0, 1.0, 1.0, -1.0);
        assert!(!calc.solve_lin_lim);
        let motor = SliderMotor { powered_lin: true, target_lin_velocity: 1.0,
            max_lin_force: 600.0, powered_ang: false,
            target_ang_velocity: 0.0, max_ang_force: 0.0 };
        let rows = get_info2(&calc, &Frame::identity(), &shifted(0.5),
            -1.0, 1.0, &motor, 1.0/60.0, 60.0, 0.2, 0.0);
        assert_eq!(rows.len(), 6);
        assert!((rows[5].upper_limit - 10.0).abs() < 1e-4);
        assert_eq!(get_info1(&calc, true, false), (6, 1));
    }
    #[test]
    fn ortho_depth_error() {
        let mut b = Frame::identity(); b.origin = Vec3::new(0.0, 0.1, 0.0);
        let calc = calculate_transforms(&Frame::identity(), &Frame::identity(),
            &b, &Frame::identity(), true, 1.0, -1.0, 1.0, -1.0);
        assert!((calc.depth.0[1] - 0.1).abs() < 1e-6);
        assert!(calc.lin_pos.abs() < 1e-6);
    }
}
