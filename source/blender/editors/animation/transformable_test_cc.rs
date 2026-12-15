//! Tests for `AnimTransformable`: get/set values, rotation modes,
//! blending toward targets, and axis constraints. The transformable
//! is re-implemented over owned arrays (no Object/PoseChannel DNA).

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/transformable_test.cc";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";

pub mod axis_mutable {
    pub const X: u8 = 1 << 0;
    pub const Y: u8 = 1 << 1;
    pub const Z: u8 = 1 << 2;
    pub const ALL: u8 = (1 << 8) - 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode { Quaternion, AxisAngle, Xyz, Zyx }
impl RotationMode {
    pub fn value_count(self) -> usize {
        match self { Self::Quaternion | Self::AxisAngle => 4, _ => 3 }
    }
}

pub type Quat = [f32; 4];
pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]).sqrt();
    if len < f32::EPSILON { [1.0, 0.0, 0.0, 0.0] }
    else { [q[0]/len, q[1]/len, q[2]/len, q[3]/len] }
}
fn quat_mul(a: Quat, b: Quat) -> Quat {
    [a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
     a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
     a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]]
}
fn quat_axis(axis: usize, angle: f32) -> Quat {
    let mut q = [(angle / 2.0).cos(), 0.0, 0.0, 0.0];
    q[axis + 1] = (angle / 2.0).sin();
    q
}
pub fn quat_from_euler(euler: [f32; 3], mode: RotationMode) -> Quat {
    let order: [usize; 3] = match mode {
        RotationMode::Zyx => [2, 1, 0],
        _ => [0, 1, 2],
    };
    let mut result = [1.0, 0.0, 0.0, 0.0];
    for &axis in &order {
        result = quat_mul(result, quat_axis(axis, euler[axis]));
    }
    quat_normalize(result)
}
pub fn quat_to_euler_xyz(q: Quat) -> [f32; 3] {
    let [w, x, y, z] = quat_normalize(q);
    let m = [
        [1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w)],
        [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
        [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y)],
    ];
    // XYZ order extraction.
    let middle = m[0][2].clamp(-1.0, 1.0).asin();
    if middle.cos().abs() > 1e-6 {
        [(-m[1][2]).atan2(m[2][2]), middle, (-m[0][1]).atan2(m[0][0])]
    } else {
        [m[2][1].atan2(m[1][1]), middle, 0.0]
    }
}
pub fn quat_slerp(a: Quat, b: Quat, factor: f32) -> Quat {
    let a = quat_normalize(a);
    let mut b = quat_normalize(b);
    let mut dot = a[0]*b[0] + a[1]*b[1] + a[2]*b[2] + a[3]*b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
    }
    let f = factor.clamp(0.0, 1.0);
    if dot > 0.9995 {
        return quat_normalize([a[0]+(b[0]-a[0])*f, a[1]+(b[1]-a[1])*f,
                               a[2]+(b[2]-a[2])*f, a[3]+(b[3]-a[3])*f]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let wa = ((1.0 - f) * theta).sin() / theta.sin();
    let wb = (f * theta).sin() / theta.sin();
    [wa*a[0]+wb*b[0], wa*a[1]+wb*b[1], wa*a[2]+wb*b[2], wa*a[3]+wb*b[3]]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    pub values: [f32; 4],
    pub mode: RotationMode,
}
impl Rotation {
    pub fn to_quat(&self) -> Quat {
        match self.mode {
            RotationMode::Quaternion => quat_normalize(self.values),
            RotationMode::AxisAngle => {
                let axis = [self.values[1], self.values[2], self.values[3]];
                let len = (axis[0]*axis[0] + axis[1]*axis[1] + axis[2]*axis[2]).sqrt();
                if len < f32::EPSILON {
                    [1.0, 0.0, 0.0, 0.0]
                } else {
                    let s = (self.values[0] / 2.0).sin() / len;
                    quat_normalize([(self.values[0] / 2.0).cos(),
                                    axis[0]*s, axis[1]*s, axis[2]*s])
                }
            }
            mode => quat_from_euler(
                [self.values[0], self.values[1], self.values[2]], mode),
        }
    }
    pub fn converted_to_mode(&self, mode: RotationMode) -> Rotation {
        if self.mode == mode {
            return *self;
        }
        let q = self.to_quat();
        let values = match mode {
            RotationMode::Quaternion => q,
            RotationMode::AxisAngle => {
                let w = q[0].clamp(-1.0, 1.0);
                let s = (1.0 - w * w).sqrt();
                if s < 1e-6 {
                    [0.0, 1.0, 0.0, 0.0]
                } else {
                    [2.0 * w.acos(), q[1]/s, q[2]/s, q[3]/s]
                }
            }
            _ => {
                let euler = quat_to_euler_xyz(q);
                [euler[0], euler[1], euler[2], 0.0]
            }
        };
        Rotation { values, mode }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyType { Location, Rotation, Scale }

#[derive(Clone, Debug, PartialEq)]
pub struct AnimTransformable {
    pub location: [f32; 3],
    pub scale: [f32; 3],
    pub rotation_euler: [f32; 3],
    pub rotation_quaternion: Quat,
    pub rotation_axis_angle: [f32; 4],
    pub rotation_mode: RotationMode,
}
impl Default for AnimTransformable {
    fn default() -> Self {
        Self {
            location: [0.0; 3],
            scale: [1.0; 3],
            rotation_euler: [0.0; 3],
            rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
            rotation_axis_angle: [0.0, 1.0, 0.0, 0.0],
            rotation_mode: RotationMode::Xyz,
        }
    }
}
impl AnimTransformable {
    pub fn get_property(&self, prop: PropertyType) -> Vec<f32> {
        match prop {
            PropertyType::Location => self.location.to_vec(),
            PropertyType::Scale => self.scale.to_vec(),
            PropertyType::Rotation => {
                let rotation = self.get_rotation();
                rotation.values[..rotation.mode.value_count()].to_vec()
            }
        }
    }
    pub fn set_property(&mut self, prop: PropertyType, values: &[f32], axis_flag: u8) {
        match prop {
            PropertyType::Location | PropertyType::Scale => {
                let target = if prop == PropertyType::Location {
                    &mut self.location
                } else {
                    &mut self.scale
                };
                for axis in 0..3.min(values.len()) {
                    if axis_flag & (1u8 << axis) != 0 {
                        target[axis] = values[axis];
                    }
                }
            }
            PropertyType::Rotation => {
                let mut values4 = [0.0; 4];
                values4[..values.len().min(4)].copy_from_slice(&values[..values.len().min(4)]);
                self.set_rotation(&Rotation { values: values4, mode: self.rotation_mode });
            }
        }
    }
    pub fn blend_property_to(&mut self, prop: PropertyType, target: &[f32],
                             factor: f32, axis_flag: u8) {
        let current = self.get_property(prop);
        let blended: Vec<f32> = current.iter().enumerate().map(|(i, &c)| {
            c + (target.get(i).copied().unwrap_or(c) - c) * factor.clamp(0.0, 1.0)
        }).collect();
        self.set_property(prop, &blended, axis_flag);
    }
    pub fn get_rotation(&self) -> Rotation {
        let values = match self.rotation_mode {
            RotationMode::Quaternion => self.rotation_quaternion,
            RotationMode::AxisAngle => self.rotation_axis_angle,
            _ => [self.rotation_euler[0], self.rotation_euler[1],
                  self.rotation_euler[2], 0.0],
        };
        Rotation { values, mode: self.rotation_mode }
    }
    pub fn set_rotation(&mut self, rotation: &Rotation) {
        let converted = rotation.converted_to_mode(self.rotation_mode);
        match self.rotation_mode {
            RotationMode::Quaternion =>
                self.rotation_quaternion = quat_normalize(converted.values),
            RotationMode::AxisAngle => self.rotation_axis_angle = converted.values,
            _ => self.rotation_euler =
                [converted.values[0], converted.values[1], converted.values[2]],
        }
    }
    pub fn blend_rotation_to(&mut self, target: &Rotation, factor: f32, axis_flag: u8) {
        let current = self.get_rotation();
        let target = target.converted_to_mode(current.mode);
        let blended = match current.mode {
            RotationMode::Quaternion | RotationMode::AxisAngle => Rotation {
                values: quat_slerp(current.to_quat(), target.to_quat(), factor),
                mode: RotationMode::Quaternion,
            }.converted_to_mode(current.mode),
            _ => {
                let mut values = current.values;
                for axis in 0..3 {
                    if axis_flag & (1u8 << axis) != 0 {
                        values[axis] += (target.values[axis] - values[axis])
                            * factor.clamp(0.0, 1.0);
                    }
                }
                Rotation { values, mode: current.mode }
            }
        };
        self.set_rotation(&blended);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn approx(a: f32, b: f32) -> bool { (a - b).abs() < 1e-5 }
    fn assert_vec_approx(actual: &[f32], expected: &[f32]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!(approx(*a, *e), "{a} != {e}");
        }
    }

    #[test]
    fn transformable_get_values() {
        let mut t = AnimTransformable::default();
        t.location = [1.0, 2.0, 3.0];
        t.scale = [2.0, 2.0, 2.0];
        assert_vec_approx(&t.get_property(PropertyType::Location), &[1.0, 2.0, 3.0]);
        assert_vec_approx(&t.get_property(PropertyType::Scale), &[2.0, 2.0, 2.0]);
        t.set_property(PropertyType::Location, &[4.0, 5.0, 6.0], axis_mutable::ALL);
        assert_eq!(t.location, [4.0, 5.0, 6.0]);
        // Rotation value count follows the mode.
        assert_eq!(t.get_property(PropertyType::Rotation).len(), 3);
        t.rotation_mode = RotationMode::Quaternion;
        assert_eq!(t.get_property(PropertyType::Rotation).len(), 4);
    }

    #[test]
    fn transformable_rotation() {
        let mut t = AnimTransformable::default();
        // Set euler, read back; convert to quaternion and back.
        t.set_rotation(&Rotation {
            values: [0.3, -0.2, 0.5, 0.0], mode: RotationMode::Xyz,
        });
        assert_vec_approx(&t.rotation_euler, &[0.3, -0.2, 0.5]);
        let quat = t.get_rotation().converted_to_mode(RotationMode::Quaternion);
        let mut q = AnimTransformable {
            rotation_mode: RotationMode::Quaternion,
            ..Default::default()
        };
        q.set_rotation(&quat);
        let back = q.get_rotation().converted_to_mode(RotationMode::Xyz);
        assert_vec_approx(&back.values[..3], &[0.3, -0.2, 0.5]);
        // Setting a quaternion rotation on an euler transformable converts.
        t.set_rotation(&quat);
        assert_vec_approx(&t.rotation_euler, &[0.3, -0.2, 0.5]);
        // Axis-angle: 90 degrees about Z.
        let aa = Rotation {
            values: [std::f32::consts::FRAC_PI_2, 0.0, 0.0, 1.0],
            mode: RotationMode::AxisAngle,
        };
        let euler = aa.converted_to_mode(RotationMode::Xyz);
        assert!(approx(euler.values[2], std::f32::consts::FRAC_PI_2));
    }

    #[test]
    fn transformable_blend_to() {
        let mut t = AnimTransformable::default();
        t.blend_property_to(PropertyType::Location, &[10.0, 20.0, 30.0],
                            0.0, axis_mutable::ALL);
        assert_eq!(t.location, [0.0, 0.0, 0.0]);
        t.blend_property_to(PropertyType::Location, &[10.0, 20.0, 30.0],
                            0.5, axis_mutable::ALL);
        assert_eq!(t.location, [5.0, 10.0, 15.0]);
        t.blend_property_to(PropertyType::Location, &[10.0, 20.0, 30.0],
                            1.0, axis_mutable::ALL);
        assert_eq!(t.location, [10.0, 20.0, 30.0]);
        t.blend_property_to(PropertyType::Scale, &[3.0, 3.0, 3.0],
                            0.5, axis_mutable::ALL);
        assert_eq!(t.scale, [2.0, 2.0, 2.0]);
    }

    #[test]
    fn transformable_blend_rotation_to() {
        let mut t = AnimTransformable::default();
        let target = Rotation { values: [0.0, 0.0, 1.0, 0.0], mode: RotationMode::Xyz };
        t.blend_rotation_to(&target, 0.0, axis_mutable::ALL);
        assert!(approx(t.rotation_euler[2], 0.0));
        t.blend_rotation_to(&target, 0.5, axis_mutable::ALL);
        assert!(approx(t.rotation_euler[2], 0.5));
        t.blend_rotation_to(&target, 1.0, axis_mutable::ALL);
        assert!(approx(t.rotation_euler[2], 1.0));
        // Quaternion slerp halfway to 180-degree Z rotation is 90 degrees.
        let mut q = AnimTransformable {
            rotation_mode: RotationMode::Quaternion,
            ..Default::default()
        };
        let half_turn = Rotation {
            values: [0.0, 0.0, 0.0, 1.0], mode: RotationMode::Quaternion,
        };
        q.blend_rotation_to(&half_turn, 0.5, axis_mutable::ALL);
        let euler = q.get_rotation().converted_to_mode(RotationMode::Xyz);
        assert!(approx(euler.values[2].abs(), std::f32::consts::FRAC_PI_2));
    }

    #[test]
    fn transformable_axis_constraints() {
        let mut t = AnimTransformable::default();
        t.set_property(PropertyType::Location, &[1.0, 2.0, 3.0],
                       axis_mutable::X | axis_mutable::Z);
        assert_eq!(t.location, [1.0, 0.0, 3.0]);
        t.blend_property_to(PropertyType::Location, &[10.0, 10.0, 10.0],
                            1.0, axis_mutable::Y);
        assert_eq!(t.location, [1.0, 10.0, 3.0]);
        // Rotation blend respects non-mutable axes (euler).
        let target = Rotation { values: [1.0, 1.0, 1.0, 0.0], mode: RotationMode::Xyz };
        t.blend_rotation_to(&target, 1.0, axis_mutable::X);
        assert_vec_approx(&t.rotation_euler, &[1.0, 0.0, 0.0]);
        // No mutable axes: nothing changes.
        t.blend_property_to(PropertyType::Scale, &[9.0, 9.0, 9.0], 1.0, 0);
        assert_eq!(t.scale, [1.0, 1.0, 1.0]);
    }
}
