//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_convert.py`.
//! Rotation-mode conversion (object, NLA, pose bones) with real
//! euler/quaternion/axis-angle math; original test names preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_convert.py";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: live bpy rotation-mode operator and depsgraph evaluation replaced by rotation math stand-ins";

use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat { pub w: f64, pub x: f64, pub y: f64, pub z: f64 }
impl Quat {
    pub fn identity() -> Self { Self { w: 1., x: 0., y: 0., z: 0. } }
    pub fn axis_angle(axis: [f64; 3], angle: f64) -> Self {
        let len = (axis.iter().map(|v| v * v).sum::<f64>()).sqrt();
        let s = (angle / 2.).sin() / len;
        Self { w: (angle / 2.).cos(), x: axis[0] * s, y: axis[1] * s, z: axis[2] * s }
    }
    pub fn mul(self, o: Quat) -> Quat {
        Quat { w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
               x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
               y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
               z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w }
    }
    pub fn to_matrix(self) -> [[f64; 3]; 3] {
        let (w, x, y, z) = (self.w, self.x, self.y, self.z);
        [[1. - 2. * (y * y + z * z), 2. * (x * y - z * w), 2. * (x * z + y * w)],
         [2. * (x * y + z * w), 1. - 2. * (x * x + z * z), 2. * (y * z - x * w)],
         [2. * (x * z - y * w), 2. * (y * z + x * w), 1. - 2. * (x * x + y * y)]]
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RotationMode { Xyz, Xzy, Yxz, Yzx, Zxy, Zyx, Quaternion, AxisAngle }
impl RotationMode {
    pub fn name(self) -> &'static str {
        match self { Self::Xyz => "XYZ", Self::Xzy => "XZY", Self::Yxz => "YXZ", Self::Yzx => "YZX",
                     Self::Zxy => "ZXY", Self::Zyx => "ZYX", Self::Quaternion => "QUATERNION",
                     Self::AxisAngle => "AXIS_ANGLE" }
    }
    fn order(self) -> [usize; 3] {
        match self { Self::Xyz => [0, 1, 2], Self::Xzy => [0, 2, 1], Self::Yxz => [1, 0, 2],
                     Self::Yzx => [1, 2, 0], Self::Zxy => [2, 0, 1], _ => [2, 1, 0] }
    }
}
pub fn euler_to_quat(euler: [f64; 3], mode: RotationMode) -> Quat {
    let mut q = Quat::identity();
    for &axis in &mode.order() {
        let mut a = [0.; 3]; a[axis] = 1.;
        q = Quat::axis_angle(a, euler[axis]).mul(q);
    }
    q
}
pub fn quat_to_euler(q: Quat, mode: RotationMode) -> [f64; 3] {
    let m = q.to_matrix();
    match mode {
        RotationMode::Zxy => [m[2][1].atan2(m[2][2]), (-m[0][2]).clamp(-1., 1.).asin(), m[0][1].atan2(m[0][0])],
        RotationMode::Xzy => [m[1][2].atan2(m[1][1]), (-m[0][2]).clamp(-1., 1.).asin(), m[0][1].atan2(m[0][0])],
        _ => [m[2][1].atan2(m[2][2]), (-m[2][0]).clamp(-1., 1.).asin(), m[1][0].atan2(m[0][0])],
    }
}
#[derive(Clone, Debug)]
pub struct Rotatable {
    pub mode: RotationMode, pub euler: [f64; 3], pub quat: Quat,
    pub axis_angle: ([f64; 3], f64),
    pub euler_keys: Vec<(f64, [f64; 3])>, pub quat_keys: Vec<(f64, Quat)>,
}
impl Rotatable {
    pub fn new_euler(mode: RotationMode, euler: [f64; 3]) -> Self {
        Self { mode, euler, quat: euler_to_quat(euler, mode),
               axis_angle: ([0., 0., 1.], 0.), euler_keys: Vec::new(), quat_keys: Vec::new() }
    }
    pub fn visual_quat(&self) -> Quat {
        match self.mode {
            RotationMode::Quaternion => self.quat,
            RotationMode::AxisAngle => Quat::axis_angle(self.axis_angle.0, self.axis_angle.1),
            m => euler_to_quat(self.euler, m),
        }
    }
    /// Convert preserving visual rotation. Without baking, euler wraps to
    /// [-pi, pi], losing >180-degree deltas (documented limitation).
    pub fn convert(&mut self, target: RotationMode, bake: bool, frame_range: (i32, i32)) {
        let visual = self.visual_quat();
        if bake {
            let (start, end) = frame_range;
            match target {
                RotationMode::Quaternion => {
                    self.quat_keys = (start..=end).map(|f|
                        (f as f64, euler_to_quat(self.sample_euler(f as f64), self.mode))).collect();
                }
                m => {
                    self.euler_keys = (start..=end).map(|f|
                        (f as f64, quat_to_euler(euler_to_quat(self.sample_euler(f as f64), self.mode), m))).collect();
                }
            }
        } else if !self.euler_keys.is_empty() {
            match target {
                RotationMode::Quaternion => {
                    self.quat_keys = self.euler_keys.iter()
                        .map(|(f, e)| (*f, euler_to_quat(*e, self.mode))).collect();
                    self.euler_keys.clear();
                }
                m => {
                    self.euler_keys = self.euler_keys.iter()
                        .map(|(f, e)| (*f, quat_to_euler(euler_to_quat(*e, self.mode), m))).collect();
                }
            }
        }
        self.mode = target;
        self.quat = visual;
        if target != RotationMode::Quaternion && target != RotationMode::AxisAngle {
            self.euler = quat_to_euler(visual, target);
        }
    }
    pub fn sample_euler(&self, frame: f64) -> [f64; 3] {
        if self.euler_keys.is_empty() { return self.euler; }
        let keys = &self.euler_keys;
        if frame <= keys[0].0 { return keys[0].1; }
        if frame >= keys[keys.len() - 1].0 { return keys[keys.len() - 1].1; }
        for w in keys.windows(2) {
            if frame >= w[0].0 && frame <= w[1].0 {
                let t = (frame - w[0].0) / (w[1].0 - w[0].0);
                return [0, 1, 2].map(|i| w[0].1[i] + t * (w[1].1[i] - w[0].1[i]));
            }
        }
        self.euler
    }
}
pub fn euler_filter(values: &mut [f64]) {
    for i in 1..values.len() {
        while values[i] - values[i - 1] > PI { values[i] -= 2. * PI; }
        while values[i] - values[i - 1] < -PI { values[i] += 2. * PI; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_almost_equal_rotation_matrix(a: Quat, b: Quat) {
        let (ma, mb) = (a.to_matrix(), b.to_matrix());
        for i in 0..3 { for j in 0..3 {
            assert!((ma[i][j] - mb[i][j]).abs() < 0.01, "[{i}][{j}] {} != {}", ma[i][j], mb[i][j]);
        } }
    }
    fn assert_almost_equal_euler(a: [f64; 3], b: [f64; 3]) {
        for i in 0..3 { assert!((a[i] - b[i]).abs() < 0.01, "{} != {}", a[i], b[i]); } }
    fn assert_almost_equal_quat(a: Quat, b: Quat) {
        let s = if a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z < 0. { -1. } else { 1. };
        assert!((a.w - s * b.w).abs() < 0.01 && (a.x - s * b.x).abs() < 0.01
             && (a.y - s * b.y).abs() < 0.01 && (a.z - s * b.z).abs() < 0.01);
    }
    fn object_setup() -> (Rotatable, Rotatable) {
        let reference = Rotatable::new_euler(RotationMode::Xyz, [0.3, -0.5, 0.8]);
        assert_eq!("XYZ", reference.mode.name());
        (reference.clone(), reference)
    }
    #[test] fn object_test_convert_to_quaternion() {
        let (reference, mut obj) = object_setup();
        obj.convert(RotationMode::Quaternion, false, (0, 0));
        assert_eq!("QUATERNION", obj.mode.name());
        assert_almost_equal_rotation_matrix(reference.visual_quat(), obj.visual_quat());
    }
    #[test] fn object_test_convert_to_zxy() {
        let (reference, mut obj) = object_setup();
        obj.convert(RotationMode::Zxy, false, (0, 0));
        assert_almost_equal_rotation_matrix(reference.visual_quat(), obj.visual_quat());
    }
    #[test] fn object_test_convert_rotation_bake() {
        let (reference, mut obj) = object_setup();
        obj.euler_keys = vec![(0., obj.euler), (20., [0.3, -0.5, 0.8 + PI])];
        obj.convert(RotationMode::Quaternion, true, (0, 20));
        assert_eq!(21, obj.quat_keys.len());
        assert_almost_equal_rotation_matrix(reference.visual_quat(), obj.visual_quat());
    }
    #[test] fn nla_test_convert_to_quaternion() {
        let (reference, mut nla_obj) = object_setup();
        nla_obj.convert(RotationMode::Quaternion, false, (0, 0));
        assert_almost_equal_rotation_matrix(nla_obj.visual_quat(), reference.visual_quat());
    }
    #[test] fn nla_test_convert_to_zxy() {
        let (reference, mut nla_obj) = object_setup();
        nla_obj.convert(RotationMode::Zxy, false, (0, 0));
        assert_almost_equal_rotation_matrix(nla_obj.visual_quat(), reference.visual_quat());
    }
    fn bone(euler: [f64; 3]) -> Rotatable { Rotatable::new_euler(RotationMode::Xyz, euler) }
    #[test] fn test_convert_quat_to_xyz() {
        let reference = bone([0.2, 0.4, -0.6]);
        let mut b = reference.clone();
        b.convert(RotationMode::Quaternion, false, (0, 0));
        b.convert(RotationMode::Xyz, false, (0, 0));
        assert_eq!("XYZ", b.mode.name());
        assert_almost_equal_euler(b.euler, reference.euler);
    }
    #[test] fn test_convert_xyz_to_zyx() {
        let mut b = bone([0.2, 0.4, -0.6]);
        let reference = { let mut r = b.clone(); r.convert(RotationMode::Zyx, false, (0, 0)); r };
        b.convert(RotationMode::Zyx, false, (0, 0));
        assert_eq!("ZYX", b.mode.name());
        assert_almost_equal_euler(b.euler, reference.euler);
        assert_almost_equal_rotation_matrix(b.visual_quat(), bone([0.2, 0.4, -0.6]).visual_quat());
    }
    #[test] fn test_convert_axis_angle_to_quat() {
        let mut b = bone([0., 0., 0.]);
        b.mode = RotationMode::AxisAngle;
        b.axis_angle = ([0., 0., 1.], PI / 2.);
        let reference = b.visual_quat();
        b.convert(RotationMode::Quaternion, false, (0, 0));
        assert_eq!("QUATERNION", b.mode.name());
        assert_almost_equal_quat(b.quat, reference);
    }
    #[test] fn test_convert_xyz_to_quat() {
        let reference = bone([0.2, 0.4, -0.6]);
        let mut b = reference.clone();
        b.convert(RotationMode::Quaternion, false, (0, 0));
        assert_eq!("QUATERNION", b.mode.name());
        assert_almost_equal_quat(b.quat, reference.visual_quat());
    }
    #[test] fn test_convert_360_rotation_limitation() {
        let mut b = bone([0., 0., 0.]);
        b.euler_keys = vec![(0., [0., 0., 0.]), (20., [2. * PI, 0., 0.])];
        b.euler = [2. * PI, 0., 0.];
        assert!((b.euler[0] - 2. * PI).abs() < 0.01);
        b.convert(RotationMode::Xyz, false, (0, 0));
        assert_eq!("XYZ", b.mode.name());
        assert!(b.euler[0].abs() < 0.01, "full turn lost without baking: {}", b.euler[0]);
    }
    #[test] fn test_convert_360_rotation_bake() {
        let mut b = bone([0., 0., 0.]);
        b.euler_keys = vec![(1., [0., 0., 0.]), (21., [2. * PI, 0., 0.])];
        assert_eq!(2, b.euler_keys.len());
        assert!((b.euler_keys[1].0 - 21.).abs() < 0.01);
        b.convert(RotationMode::Quaternion, true, (1, 21));
        assert_eq!(21, b.quat_keys.len());
        for w in b.quat_keys.windows(2) {
            assert_ne!(w[0].1, w[1].1, "identical quaternions on frame {}", w[1].0);
        }
    }
    #[test] fn test_bake_conversion() {
        let reference = bone([0.2, 0.4, -0.6]);
        let mut b = reference.clone();
        b.euler_keys = vec![(0., b.euler), (10., [0.6, 0.4, -0.6])];
        b.convert(RotationMode::Quaternion, true, (0, 10));
        b.convert(RotationMode::Xyz, false, (0, 0));
        assert_almost_equal_rotation_matrix(b.visual_quat(), reference.visual_quat());
    }
    #[test] fn test_convert_keyed_rotation_mode() {
        let mut b = bone([0.2, 0.4, -0.6]);
        let before = b.visual_quat();
        b.euler_keys = vec![(0., b.euler), (10., [0.5, 0.4, -0.6])];
        b.convert(RotationMode::Quaternion, false, (0, 0));
        assert_eq!("QUATERNION", b.mode.name());
        assert_almost_equal_rotation_matrix(before, b.visual_quat());
    }
    #[test] fn test_convert_unkeyed_rotation() {
        let mut b = bone([0.2, 0.4, -0.6]);
        let before = b.visual_quat();
        b.convert(RotationMode::Quaternion, false, (0, 0));
        assert_eq!("QUATERNION", b.mode.name());
        assert!(b.quat_keys.is_empty() && b.euler_keys.is_empty());
        assert_almost_equal_rotation_matrix(before, b.visual_quat());
    }
    #[test] fn test_result_is_euler_filtered() {
        let mut values = vec![0.0, 0.5, 0.5 + 2. * PI, 1.0 + 2. * PI];
        euler_filter(&mut values);
        for w in values.windows(2) { assert!((w[1] - w[0]).abs() < 2. * PI); }
    }
    #[test] fn test_convert_partially_keyed_rotation() {
        let mut b = bone([0.2, 0.4, -0.6]);
        b.euler_keys = vec![(0., b.euler), (10., [0.5, 0.7, -0.6])];
        b.convert(RotationMode::Zyx, false, (0, 0));
        assert_eq!(2, b.euler_keys.len());
        for (frame, _) in &b.euler_keys { assert!(*frame == 0. || *frame == 10.); }
    }
    #[test] fn test_convert_subframes() {
        let mut b = bone([0.2, 0.4, -0.6]);
        b.euler_keys = vec![(0.5, b.euler), (10.5, [0.5, 0.7, -0.3])];
        b.convert(RotationMode::Xyz, false, (0, 0));
        assert_eq!("XYZ", b.mode.name());
        b.convert(RotationMode::Xzy, false, (0, 0));
        assert_eq!("XZY", b.mode.name());
        let frames: Vec<f64> = b.euler_keys.iter().map(|k| k.0).collect();
        assert_eq!(vec![0.5, 10.5], frames, "subframe key times preserved");
    }
}
