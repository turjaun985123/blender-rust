//! `AnimTransformable`: unified loc/rot/scale access for objects and
//! pose bones, with rotation-mode conversion (euler orders,
//! quaternion, axis-angle), blending (lerp/slerp), mirroring and
//! per-axis mutability. RNA pointer binding is replaced by owned
//! value arrays; RNA paths are still constructed as strings.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/transformable.cc";
pub const ORIGINAL_LINES: u32 = 679;
pub const STATUS: &str = "written-partial: RNA pointer binding to Object/PoseChannel replaced by owned value arrays; world-space matrix from depsgraph recorded as input";

pub mod axis_mutable {
    pub const X: u8 = 1 << 0;
    pub const Y: u8 = 1 << 1;
    pub const Z: u8 = 1 << 2;
    pub const ALL: u8 = (1 << 8) - 1;
}
pub fn is_axis_mutable(axis_flag: u8, axis: usize) -> bool {
    axis < 8 && axis_flag & (1u8 << axis) != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode {
    Quaternion,
    AxisAngle,
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}
impl RotationMode {
    pub fn is_euler(self) -> bool {
        !matches!(self, Self::Quaternion | Self::AxisAngle)
    }
    pub fn value_count(self) -> usize {
        match self {
            Self::Quaternion | Self::AxisAngle => 4,
            _ => 3,
        }
    }
    /// Axis order indices for euler modes (`RotationModeIndices`).
    pub fn euler_order(self) -> [usize; 3] {
        match self {
            Self::Xyz => [0, 1, 2],
            Self::Xzy => [0, 2, 1],
            Self::Yxz => [1, 0, 2],
            Self::Yzx => [1, 2, 0],
            Self::Zxy => [2, 0, 1],
            Self::Zyx => [2, 1, 0],
            _ => [0, 1, 2],
        }
    }
    pub fn rna_property(self) -> &'static str {
        match self {
            Self::Quaternion => "rotation_quaternion",
            Self::AxisAngle => "rotation_axis_angle",
            _ => "rotation_euler",
        }
    }
}

pub type Quat = [f32; 4]; // w, x, y, z
pub fn quat_identity() -> Quat { [1.0, 0.0, 0.0, 0.0] }
pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]).sqrt();
    if len < f32::EPSILON { quat_identity() }
    else { [q[0]/len, q[1]/len, q[2]/len, q[3]/len] }
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3],
        a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2],
        a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1],
        a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0],
    ]
}
pub fn quat_from_axis_angle(axis: [f32; 3], angle: f32) -> Quat {
    let len = (axis[0]*axis[0] + axis[1]*axis[1] + axis[2]*axis[2]).sqrt();
    if len < f32::EPSILON || angle.abs() < f32::EPSILON {
        return quat_identity();
    }
    let s = (angle / 2.0).sin() / len;
    quat_normalize([(angle / 2.0).cos(), axis[0]*s, axis[1]*s, axis[2]*s])
}
pub fn quat_to_axis_angle(q: Quat) -> ([f32; 3], f32) {
    let q = quat_normalize(q);
    let w = q[0].clamp(-1.0, 1.0);
    let angle = 2.0 * w.acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-6 {
        ([1.0, 0.0, 0.0], 0.0)
    } else {
        ([q[1]/s, q[2]/s, q[3]/s], angle)
    }
}
pub fn quat_from_euler(euler: [f32; 3], mode: RotationMode) -> Quat {
    let order = mode.euler_order();
    let mut result = quat_identity();
    // Intrinsic rotations applied in order: q = q_first * q_second * q_third
    // built by right-multiplication in reverse application sequence.
    for &axis in order.iter() {
        let mut unit = [0.0; 3];
        unit[axis] = 1.0;
        result = quat_mul(result, quat_from_axis_angle(unit, euler[axis]));
    }
    quat_normalize(result)
}
pub fn quat_to_euler(q: Quat, mode: RotationMode) -> [f32; 3] {
    // Convert via rotation matrix, extracting angles for the order.
    let m = quat_to_matrix3(q);
    euler_from_matrix3(&m, mode)
}
pub fn quat_to_matrix3(q: Quat) -> [[f32; 3]; 3] {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w)],
        [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
        [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y)],
    ]
}
fn euler_from_matrix3(m: &[[f32; 3]; 3], mode: RotationMode) -> [f32; 3] {
    // General Tait-Bryan extraction for order (i, j, k), i != j != k.
    let [i, j, k] = mode.euler_order();
    let sign = if (j + 3 - i) % 3 == 1 { 1.0 } else { -1.0 };
    let middle = (sign * m[i][k]).clamp(-1.0, 1.0).asin();
    let (first, third) = if middle.cos().abs() > 1e-6 {
        (
            (sign * m[j][k]).atan2(m[k][k]),
            (sign * m[i][j]).atan2(m[i][i]),
        )
    } else {
        ((sign * m[j][i]).atan2(m[j][j]), 0.0)
    };
    let mut euler = [0.0; 3];
    euler[i] = first;
    euler[j] = middle;
    euler[k] = third;
    euler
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
        return quat_normalize([
            a[0] + (b[0]-a[0])*f, a[1] + (b[1]-a[1])*f,
            a[2] + (b[2]-a[2])*f, a[3] + (b[3]-a[3])*f,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - f) * theta).sin() / sin_theta;
    let wb = (f * theta).sin() / sin_theta;
    [
        wa*a[0] + wb*b[0], wa*a[1] + wb*b[1],
        wa*a[2] + wb*b[2], wa*a[3] + wb*b[3],
    ]
}

/// A rotation in a specific mode; `values` length follows the mode
/// (axis-angle stores [angle, x, y, z] as in RNA).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    pub values: [f32; 4],
    pub mode: RotationMode,
}
impl Rotation {
    pub fn identity(mode: RotationMode) -> Self {
        let values = match mode {
            RotationMode::Quaternion => [1.0, 0.0, 0.0, 0.0],
            RotationMode::AxisAngle => [0.0, 1.0, 0.0, 0.0],
            _ => [0.0; 4],
        };
        Self { values, mode }
    }
    pub fn to_quat(&self) -> Quat {
        match self.mode {
            RotationMode::Quaternion => quat_normalize(self.values),
            RotationMode::AxisAngle => quat_from_axis_angle(
                [self.values[1], self.values[2], self.values[3]], self.values[0]),
            mode => quat_from_euler(
                [self.values[0], self.values[1], self.values[2]], mode),
        }
    }
    pub fn from_quat(q: Quat, mode: RotationMode, reference: Option<&Rotation>) -> Self {
        let values = match mode {
            RotationMode::Quaternion => quat_normalize(q),
            RotationMode::AxisAngle => {
                let (axis, angle) = quat_to_axis_angle(q);
                [angle, axis[0], axis[1], axis[2]]
            }
            _ => {
                let mut euler = quat_to_euler(q, mode);
                if let Some(reference) = reference {
                    if reference.mode.is_euler() {
                        // Keep continuity with the reference euler by
                        // shifting each angle by full turns.
                        for axis in 0..3 {
                            while euler[axis] - reference.values[axis]
                                > std::f32::consts::PI {
                                euler[axis] -= 2.0 * std::f32::consts::PI;
                            }
                            while euler[axis] - reference.values[axis]
                                < -std::f32::consts::PI {
                                euler[axis] += 2.0 * std::f32::consts::PI;
                            }
                        }
                    }
                }
                [euler[0], euler[1], euler[2], 0.0]
            }
        };
        Self { values, mode }
    }
    pub fn converted_to_mode(&self, mode: RotationMode,
                             reference_euler: Option<&Rotation>) -> Rotation {
        if self.mode == mode {
            return *self;
        }
        Self::from_quat(self.to_quat(), mode, reference_euler)
    }
    /// Mirror on the Y-Z plane, in place.
    pub fn mirror(&mut self) {
        match self.mode {
            RotationMode::Quaternion => {
                self.values[2] = -self.values[2];
                self.values[3] = -self.values[3];
            }
            RotationMode::AxisAngle => {
                self.values[1] = -self.values[1];
            }
            _ => {
                self.values[1] = -self.values[1];
                self.values[2] = -self.values[2];
            }
        }
    }
}

pub fn blend_linear(current: f32, target: f32, factor: f32) -> f32 {
    current + (target - current) * factor.clamp(0.0, 1.0)
}
pub fn interpolate_axis_angle(a: &Rotation, b: &Rotation, factor: f32) -> Rotation {
    let qa = a.converted_to_mode(RotationMode::Quaternion, None).values;
    let qb = b.converted_to_mode(RotationMode::Quaternion, None).values;
    Rotation::from_quat(quat_slerp(qa, qb, factor), RotationMode::AxisAngle, None)
}
/// Mode-aware rotation interpolation: lerp euler, slerp quaternion /
/// axis-angle. Result is in `a`'s mode.
pub fn rotation_interpolated(a: &Rotation, b: &Rotation, factor: f32,
                             axis_flag: u8) -> Rotation {
    let target = b.converted_to_mode(a.mode, Some(a));
    let mut out = *a;
    match a.mode {
        RotationMode::Quaternion => {
            out.values = quat_slerp(a.values, target.values, factor);
            // Axis constraints: restore non-mutable components.
            for axis in 0..3 {
                if !is_axis_mutable(axis_flag, axis) {
                    out.values[axis + 1] = a.values[axis + 1];
                }
            }
            out.values = quat_normalize(out.values);
        }
        RotationMode::AxisAngle => {
            out = interpolate_axis_angle(a, &target, factor);
            if !is_axis_mutable(axis_flag, 0) {
                out.values[1] = a.values[1];
            }
        }
        _ => {
            for axis in 0..3 {
                if is_axis_mutable(axis_flag, axis) {
                    out.values[axis] =
                        blend_linear(a.values[axis], target.values[axis], factor);
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformableType { PoseBone, Object }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyType { Location, Rotation, Scale }

/// Owned stand-in for `AnimTransformable`.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimTransformable {
    pub kind: TransformableType,
    pub owner_name: String,
    pub name: String,
    pub fcurve_group_name: String,
    pub location: [f32; 3],
    pub scale: [f32; 3],
    /// Stored rotation values per mode family, as upstream keeps all
    /// three representations on the struct.
    pub rotation_euler: [f32; 3],
    pub rotation_quaternion: Quat,
    pub rotation_axis_angle: [f32; 4],
    pub rotation_mode: RotationMode,
    /// World matrix supplied by depsgraph evaluation (input only).
    pub world_matrix: [[f32; 4]; 4],
}
impl AnimTransformable {
    pub fn object(name: &str) -> Self {
        Self {
            kind: TransformableType::Object,
            owner_name: name.to_string(),
            name: name.to_string(),
            fcurve_group_name: String::new(),
            location: [0.0; 3],
            scale: [1.0; 3],
            rotation_euler: [0.0; 3],
            rotation_quaternion: quat_identity(),
            rotation_axis_angle: [0.0, 1.0, 0.0, 0.0],
            rotation_mode: RotationMode::Xyz,
            world_matrix: identity4(),
        }
    }
    pub fn pose_bone(owner: &str, bone: &str) -> Self {
        let mut t = Self::object(owner);
        t.kind = TransformableType::PoseBone;
        t.name = bone.to_string();
        t.fcurve_group_name = bone.to_string();
        t.rotation_mode = RotationMode::Quaternion;
        t
    }
    pub fn rna_path(&self) -> String {
        match self.kind {
            TransformableType::Object => String::new(),
            TransformableType::PoseBone => format!("pose.bones[\"{}\"]", self.name),
        }
    }
    pub fn rna_path_to_property_name(&self, property: &str) -> String {
        let base = self.rna_path();
        if base.is_empty() { property.to_string() }
        else { format!("{base}.{property}") }
    }
    pub fn rna_path_to_property(&self, prop: PropertyType) -> String {
        let property = match prop {
            PropertyType::Location => "location",
            PropertyType::Scale => "scale",
            PropertyType::Rotation => self.rotation_mode.rna_property(),
        };
        self.rna_path_to_property_name(property)
    }
    pub fn rna_path_to_rotation(&self, mode: RotationMode) -> String {
        self.rna_path_to_property_name(mode.rna_property())
    }
    pub fn rna_path_to_rotation_mode(&self) -> String {
        self.rna_path_to_property_name("rotation_mode")
    }
    pub fn get_property(&self, prop: PropertyType) -> [f32; 4] {
        match prop {
            PropertyType::Location =>
                [self.location[0], self.location[1], self.location[2], 0.0],
            PropertyType::Scale => [self.scale[0], self.scale[1], self.scale[2], 0.0],
            PropertyType::Rotation => self.get_rotation().values,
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
                    if is_axis_mutable(axis_flag, axis) {
                        target[axis] = values[axis];
                    }
                }
            }
            PropertyType::Rotation => {
                let mut rotation = self.get_rotation();
                for axis in 0..rotation.mode.value_count().min(values.len()) {
                    let mutable_axis = if rotation.mode == RotationMode::Quaternion {
                        axis.saturating_sub(1)
                    } else {
                        axis
                    };
                    if axis == 0 && rotation.mode == RotationMode::Quaternion
                        || is_axis_mutable(axis_flag, mutable_axis) {
                        rotation.values[axis] = values[axis];
                    }
                }
                self.set_rotation(&rotation);
            }
        }
    }
    pub fn blend_property_to(&mut self, prop: PropertyType, target: &[f32],
                             factor: f32, axis_flag: u8) {
        if prop == PropertyType::Rotation {
            let target_rotation = Rotation {
                values: [target.first().copied().unwrap_or(0.0),
                         target.get(1).copied().unwrap_or(0.0),
                         target.get(2).copied().unwrap_or(0.0),
                         target.get(3).copied().unwrap_or(0.0)],
                mode: self.rotation_mode,
            };
            self.blend_rotation_to(&target_rotation, factor, axis_flag);
            return;
        }
        let current = self.get_property(prop);
        let blended: Vec<f32> = (0..3)
            .map(|axis| blend_linear(current[axis],
                                     target.get(axis).copied().unwrap_or(current[axis]),
                                     factor))
            .collect();
        self.set_property(prop, &blended, axis_flag);
    }
    pub fn get_rotation_for_mode(&self, mode: RotationMode) -> Rotation {
        // Stored values for that mode, NOT a conversion.
        let values = match mode {
            RotationMode::Quaternion => self.rotation_quaternion,
            RotationMode::AxisAngle => self.rotation_axis_angle,
            _ => [self.rotation_euler[0], self.rotation_euler[1],
                  self.rotation_euler[2], 0.0],
        };
        Rotation { values, mode }
    }
    pub fn get_rotation(&self) -> Rotation {
        self.get_rotation_for_mode(self.rotation_mode)
    }
    pub fn set_rotation(&mut self, rotation: &Rotation) {
        let converted = rotation.converted_to_mode(
            self.rotation_mode, Some(&self.get_rotation()));
        match self.rotation_mode {
            RotationMode::Quaternion =>
                self.rotation_quaternion = quat_normalize(converted.values),
            RotationMode::AxisAngle => self.rotation_axis_angle = converted.values,
            _ => self.rotation_euler =
                [converted.values[0], converted.values[1], converted.values[2]],
        }
    }
    pub fn get_rotation_mode(&self) -> RotationMode { self.rotation_mode }
    /// Only sets the mode; rotation values/animation untouched.
    pub fn set_rotation_mode(&mut self, mode: RotationMode) {
        self.rotation_mode = mode;
    }
    pub fn blend_rotation_to(&mut self, target: &Rotation, factor: f32, axis_flag: u8) {
        let blended = rotation_interpolated(&self.get_rotation(), target, factor, axis_flag);
        self.set_rotation(&blended);
    }
    pub fn get_world_space(&self) -> [[f32; 4]; 4] { self.world_matrix }
}

pub fn identity4() -> [[f32; 4]; 4] {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}

/// Context selection stand-in: selected objects and pose bones.
#[derive(Clone, Debug, Default)]
pub struct TransformableContext {
    pub selected_objects: Vec<String>,
    pub selected_bones: Vec<(String, String)>, // (owner, bone)
    pub pose_mode: bool,
}
pub fn selected_transformables_from_context(ctx: &TransformableContext)
    -> Vec<AnimTransformable> {
    if ctx.pose_mode && !ctx.selected_bones.is_empty() {
        ctx.selected_bones.iter()
            .map(|(owner, bone)| AnimTransformable::pose_bone(owner, bone))
            .collect()
    } else {
        ctx.selected_objects.iter()
            .map(|name| AnimTransformable::object(name))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn approx(a: f32, b: f32) -> bool { (a - b).abs() < 1e-5 }
    #[test]
    fn euler_quat_roundtrip_all_orders() {
        for mode in [RotationMode::Xyz, RotationMode::Xzy, RotationMode::Yxz,
                     RotationMode::Yzx, RotationMode::Zxy, RotationMode::Zyx] {
            let rotation = Rotation { values: [0.3, -0.2, 0.5, 0.0], mode };
            let back = rotation
                .converted_to_mode(RotationMode::Quaternion, None)
                .converted_to_mode(mode, None);
            for axis in 0..3 {
                assert!(approx(back.values[axis], rotation.values[axis]),
                        "{mode:?} axis {axis}: {} vs {}", back.values[axis], rotation.values[axis]);
            }
        }
    }
    #[test]
    fn axis_angle_and_mirror() {
        let rotation = Rotation {
            values: [std::f32::consts::FRAC_PI_2, 0.0, 0.0, 1.0],
            mode: RotationMode::AxisAngle,
        };
        let quat = rotation.converted_to_mode(RotationMode::Quaternion, None);
        assert!(approx(quat.values[0], (std::f32::consts::FRAC_PI_4).cos()));
        let mut euler = Rotation { values: [0.1, 0.2, 0.3, 0.0], mode: RotationMode::Xyz };
        euler.mirror();
        assert_eq!(euler.values, [0.1, -0.2, -0.3, 0.0]);
    }
    #[test]
    fn blend_and_axis_constraints() {
        let mut t = AnimTransformable::object("Cube");
        t.blend_property_to(PropertyType::Location, &[10.0, 10.0, 10.0],
                            0.5, axis_mutable::X | axis_mutable::Z);
        assert_eq!(t.location, [5.0, 0.0, 5.0]);
        let target = Rotation { values: [0.0, 0.0, 1.0, 0.0], mode: RotationMode::Xyz };
        t.blend_rotation_to(&target, 0.5, axis_mutable::ALL);
        assert!(approx(t.rotation_euler[2], 0.5));
        // Non-mutable Z stays.
        t.blend_rotation_to(&target, 1.0, axis_mutable::X);
        assert!(approx(t.rotation_euler[2], 0.5));
    }
    #[test]
    fn paths_and_stored_modes() {
        let mut bone = AnimTransformable::pose_bone("Armature", "Arm.L");
        assert_eq!(bone.rna_path_to_property(PropertyType::Location),
                   "pose.bones[\"Arm.L\"].location");
        assert_eq!(bone.rna_path_to_rotation_mode(),
                   "pose.bones[\"Arm.L\"].rotation_mode");
        bone.rotation_euler = [0.1, 0.2, 0.3];
        // get_rotation_for_mode returns stored euler even in quat mode.
        assert_eq!(bone.get_rotation_for_mode(RotationMode::Xyz).values[1], 0.2);
        assert_eq!(bone.get_rotation().mode, RotationMode::Quaternion);
        let object = AnimTransformable::object("Cube");
        assert_eq!(object.rna_path_to_property(PropertyType::Scale), "scale");
    }
    #[test]
    fn selection_from_context() {
        let ctx = TransformableContext {
            selected_objects: vec!["Cube".into()],
            selected_bones: vec![("Armature".into(), "Arm.L".into())],
            pose_mode: true,
        };
        let selected = selected_transformables_from_context(&ctx);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].kind, TransformableType::PoseBone);
    }
}
