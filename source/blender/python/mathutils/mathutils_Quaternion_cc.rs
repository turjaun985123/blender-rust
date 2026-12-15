//! Rust port of `source/blender/python/mathutils/mathutils_Quaternion.cc`.
//!
//! The `mathutils.Quaternion` type: `(w, x, y, z)` rotations with
//! axis-angle / exponential-map / Euler / matrix conversions, slerp,
//! swing-twist decomposition and the usual arithmetic. All math is pure
//! Rust; the Python API surface is in the descriptor tables. No CPython
//! FFI is performed.

use std::f32::consts::PI;
use std::ops::{Add, Mul, Neg, Sub};

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Quaternion.cc";
pub const ORIGINAL_LINES: u32 = 2034;
pub const STATUS: &str = "written-partial: CPython type/buffer protocol modelled, no FFI";

pub const TYPE_NAME: &str = "Quaternion";
pub const TYPE_DOC: &str = "Quaternion(seq=(1.0, 0.0, 0.0, 0.0), angle=0.0, /)";
pub const QUAT_SIZE: usize = 4;

/// Euler orders, duplicated locally (values match `eEulerRotationOrders`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum EulerOrder {
    Xyz = 1,
    Xzy = 2,
    Yxz = 3,
    Yzx = 4,
    Zxy = 5,
    Zyx = 6,
}

impl EulerOrder {
    pub const DEFAULT: Self = Self::Xyz;
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xyz => "XYZ",
            Self::Xzy => "XZY",
            Self::Yxz => "YXZ",
            Self::Yzx => "YZX",
            Self::Zxy => "ZXY",
            Self::Zyx => "ZYX",
        }
    }
    pub fn axes(self) -> [usize; 3] {
        match self {
            Self::Xyz => [0, 1, 2],
            Self::Xzy => [0, 2, 1],
            Self::Yxz => [1, 0, 2],
            Self::Yzx => [1, 2, 0],
            Self::Zxy => [2, 0, 1],
            Self::Zyx => [2, 1, 0],
        }
    }
    fn parity_sign(self) -> f32 {
        match self {
            Self::Xyz | Self::Yzx | Self::Zxy => 1.0,
            Self::Xzy | Self::Yxz | Self::Zyx => -1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenError;
impl std::fmt::Display for FrozenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Quaternion is frozen (cannot be modified)")
    }
}
impl std::error::Error for FrozenError {}

/// A quaternion `(w, x, y, z)`. Not required to be unit length, matching
/// upstream (most rotation operations normalise internally).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    pub quat: [f32; 4],
    pub frozen: bool,
    pub wrapped: bool,
}

impl Default for Quaternion {
    fn default() -> Self {
        Self::identity()
    }
}

impl Quaternion {
    pub fn new(wxyz: [f32; 4]) -> Self {
        Self { quat: wxyz, frozen: false, wrapped: false }
    }

    pub fn wrap(wxyz: [f32; 4]) -> Self {
        Self { quat: wxyz, frozen: false, wrapped: true }
    }

    pub fn identity() -> Self {
        Self::new([1.0, 0.0, 0.0, 0.0])
    }

    /// Constructor form `(axis, angle)`: rotation of `angle` radians
    /// around `axis` (normalised here; a zero axis gives identity).
    pub fn from_axis_angle(axis: [f32; 3], angle: f32) -> Self {
        let len = vec_len(axis);
        if len == 0.0 {
            return Self::identity();
        }
        let s = (angle * 0.5).sin() / len;
        Self::new([(angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s])
    }

    /// Constructor form `(exponential_map)`: a 3D vector whose direction
    /// is the rotation axis and whose length is the angle.
    pub fn from_exponential_map(map: [f32; 3]) -> Self {
        Self::from_axis_angle(map, vec_len(map))
    }

    pub fn w(&self) -> f32 {
        self.quat[0]
    }
    pub fn x(&self) -> f32 {
        self.quat[1]
    }
    pub fn y(&self) -> f32 {
        self.quat[2]
    }
    pub fn z(&self) -> f32 {
        self.quat[3]
    }
    pub fn is_wrapped(&self) -> bool {
        self.wrapped
    }
    pub fn is_frozen(&self) -> bool {
        self.frozen
    }
    pub fn is_valid(&self) -> bool {
        true
    }
    pub fn owner(&self) -> Option<&'static str> {
        None
    }

    fn check_mutable(&self) -> Result<(), FrozenError> {
        if self.frozen {
            Err(FrozenError)
        } else {
            Ok(())
        }
    }

    pub fn set_component(&mut self, index: usize, value: f32) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat[index] = value;
        Ok(())
    }
    pub fn set_w(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_component(0, value)
    }
    pub fn set_x(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_component(1, value)
    }
    pub fn set_y(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_component(2, value)
    }
    pub fn set_z(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_component(3, value)
    }

    pub fn freeze(&mut self) -> &Self {
        self.frozen = true;
        self
    }
    pub fn copy(&self) -> Self {
        Self::new(self.quat)
    }

    pub fn len(&self) -> usize {
        QUAT_SIZE
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn item(&self, index: i32) -> Option<f32> {
        let index = if index < 0 { index + 4 } else { index };
        usize::try_from(index).ok().and_then(|i| self.quat.get(i).copied())
    }
    pub fn set_item(&mut self, index: i32, value: f32) -> Result<bool, FrozenError> {
        let index = if index < 0 { index + 4 } else { index };
        match usize::try_from(index) {
            Ok(i) if i < 4 => {
                self.set_component(i, value)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
    pub fn slice(&self, start: i32, stop: i32) -> Vec<f32> {
        let norm = |i: i32| (if i < 0 { i + 4 } else { i }).clamp(0, 4) as usize;
        let (start, stop) = (norm(start), norm(stop));
        if start >= stop {
            Vec::new()
        } else {
            self.quat[start..stop].to_vec()
        }
    }
    pub fn set_slice(&mut self, start: i32, values: &[f32]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let start = (if start < 0 { start + 4 } else { start }).clamp(0, 4) as usize;
        for (offset, value) in values.iter().enumerate() {
            if start + offset < 4 {
                self.quat[start + offset] = *value;
            }
        }
        Ok(())
    }

    pub fn to_tuple_ex(&self, ndigits: i32) -> [f64; 4] {
        self.quat.map(|c| {
            if ndigits >= 0 {
                let factor = 10f64.powi(ndigits);
                (f64::from(c) * factor).round() / factor
            } else {
                f64::from(c)
            }
        })
    }

    // -- Core algebra ---------------------------------------------------

    pub fn magnitude(&self) -> f32 {
        self.quat.iter().map(|c| c * c).sum::<f32>().sqrt()
    }

    pub fn dot(&self, other: &Quaternion) -> f32 {
        self.quat.iter().zip(other.quat).map(|(a, b)| a * b).sum()
    }

    /// `cross(other)`: historically quaternion multiplication.
    pub fn cross(&self, other: &Quaternion) -> Quaternion {
        *self * *other
    }

    pub fn normalized(&self) -> Quaternion {
        let len = self.magnitude();
        if len == 0.0 {
            // Upstream leaves a zero quaternion as identity after
            // normalisation attempts in rotation paths; keep components
            // untouched here would poison callers, so use identity.
            Quaternion::identity()
        } else {
            Quaternion::new(self.quat.map(|c| c / len))
        }
    }

    pub fn normalize(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = self.normalized().quat;
        Ok(())
    }

    pub fn conjugated(&self) -> Quaternion {
        Quaternion::new([self.quat[0], -self.quat[1], -self.quat[2], -self.quat[3]])
    }
    pub fn conjugate(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = self.conjugated().quat;
        Ok(())
    }

    /// Multiplicative inverse `conjugate / |q|^2`; zero stays zero.
    pub fn inverted(&self) -> Quaternion {
        let len_sq = self.dot(self);
        if len_sq == 0.0 {
            Quaternion::new([0.0; 4])
        } else {
            Quaternion::new(self.conjugated().quat.map(|c| c / len_sq))
        }
    }
    pub fn invert(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = self.inverted().quat;
        Ok(())
    }

    /// `negate()`: flip all signs (same rotation, opposite hemisphere).
    pub fn negate(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = self.quat.map(|c| -c);
        Ok(())
    }

    /// `identity()`: reset in place.
    pub fn set_identity(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = [1.0, 0.0, 0.0, 0.0];
        Ok(())
    }

    /// Rotation angle in `[0, pi]`, from the normalised quaternion.
    pub fn angle(&self) -> f32 {
        let q = self.normalized();
        2.0 * q.quat[0].abs().clamp(0.0, 1.0).acos()
    }

    /// Rotation axis (unit); identity rotations report the X axis with a
    /// zero angle upstream via the sanitised axis-angle pair.
    pub fn axis(&self) -> [f32; 3] {
        self.to_axis_angle().0
    }

    /// `(axis, angle)` with angle in `[0, pi]`; the axis is flipped so
    /// the angle never exceeds pi.
    pub fn to_axis_angle(&self) -> ([f32; 3], f32) {
        let mut q = self.normalized();
        if q.quat[0] < 0.0 {
            q.quat = q.quat.map(|c| -c);
        }
        let vec = [q.quat[1], q.quat[2], q.quat[3]];
        let vec_len = vec_len(vec);
        let angle = 2.0 * q.quat[0].clamp(-1.0, 1.0).acos();
        if vec_len < 1e-8 {
            ([1.0, 0.0, 0.0], 0.0)
        } else {
            (vec.map(|c| c / vec_len), angle)
        }
    }

    /// Set from an axis/angle pair, sanitising a zero axis to identity
    /// (upstream `quat__axis_angle_sanitize`).
    pub fn set_axis_angle(&mut self, axis: [f32; 3], angle: f32) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = Self::from_axis_angle(axis, angle).quat;
        Ok(())
    }
    pub fn set_angle(&mut self, angle: f32) -> Result<(), FrozenError> {
        let (axis, _) = self.to_axis_angle();
        self.set_axis_angle(axis, angle)
    }
    pub fn set_axis(&mut self, axis: [f32; 3]) -> Result<(), FrozenError> {
        let (_, angle) = self.to_axis_angle();
        self.set_axis_angle(axis, angle)
    }

    /// Exponential map: axis scaled by angle.
    pub fn to_exponential_map(&self) -> [f32; 3] {
        let (axis, angle) = self.to_axis_angle();
        axis.map(|c| c * angle)
    }

    /// Row-major 3x3 rotation matrix (`to_matrix()` upstream).
    pub fn to_matrix(&self) -> [[f32; 3]; 3] {
        let [w, x, y, z] = self.normalized().quat;
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
            [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
            [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
        ]
    }

    pub fn from_matrix(m: &[[f32; 3]; 3]) -> Quaternion {
        let trace = m[0][0] + m[1][1] + m[2][2];
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            [s / 4.0, (m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s]
        } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
            let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
            [(m[2][1] - m[1][2]) / s, s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s]
        } else if m[1][1] > m[2][2] {
            let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
            [(m[0][2] - m[2][0]) / s, (m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s]
        } else {
            let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
            [(m[1][0] - m[0][1]) / s, (m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0]
        };
        Quaternion::new(q).normalized()
    }

    /// Euler angles for this rotation in `order` (optionally made
    /// compatible with a reference euler, as upstream allows).
    pub fn to_euler(&self, order: EulerOrder, compatible: Option<[f32; 3]>) -> [f32; 3] {
        let m = self.to_matrix();
        let [i, j, k] = order.axes();
        let p = order.parity_sign();
        let sin_b = (-p * m[k][i]).clamp(-1.0, 1.0);
        let b = sin_b.asin();
        let (a, g) = if b.cos().abs() > 1e-6 {
            ((-p * m[k][j]).atan2(m[k][k]), (p * m[j][i]).atan2(m[i][i]))
        } else {
            (0.0, (-p * m[i][j]).atan2(m[j][j]))
        };
        let mut eul = [0.0f32; 3];
        eul[i] = a;
        eul[j] = b;
        eul[k] = g;
        if let Some(reference) = compatible {
            // Pick the equivalent representation nearest the reference.
            let mut alternate = eul;
            alternate[i] += PI;
            alternate[j] = PI - alternate[j];
            alternate[k] += PI;
            let shift = |mut e: [f32; 3]| {
                for axis in 0..3 {
                    let diff = e[axis] - reference[axis];
                    e[axis] -= (diff / (2.0 * PI)).round() * 2.0 * PI;
                }
                e
            };
            let candidates = [shift(eul), shift(alternate)];
            let distance = |e: [f32; 3]| {
                e.iter().zip(reference).map(|(x, y)| (x - y) * (x - y)).sum::<f32>()
            };
            eul = if distance(candidates[1]) < distance(candidates[0]) {
                candidates[1]
            } else {
                candidates[0]
            };
        }
        eul
    }

    pub fn from_euler(eul: [f32; 3], order: EulerOrder) -> Quaternion {
        let [i, j, k] = order.axes();
        let axis_quat = |axis: usize| {
            let mut unit = [0.0f32; 3];
            unit[axis] = 1.0;
            Self::from_axis_angle(unit, eul[axis])
        };
        axis_quat(k) * axis_quat(j) * axis_quat(i)
    }

    /// `rotation_difference(other)`: quaternion rotating this rotation
    /// onto `other` (`other * self^-1` for unit quaternions).
    pub fn rotation_difference(&self, other: &Quaternion) -> Quaternion {
        (other.normalized() * self.normalized().inverted()).normalized()
    }

    /// `slerp(other, factor)`: spherical interpolation, factor in
    /// `[0, 1]` (upstream raises `ValueError` outside).
    pub fn slerp(&self, other: &Quaternion, factor: f32) -> Result<Quaternion, String> {
        if !(0.0..=1.0).contains(&factor) {
            return Err(
                "quat.slerp(): interpolation factor must be between 0.0 and 1.0".to_string()
            );
        }
        let a = self.normalized();
        let mut b = other.normalized();
        let mut dot = a.dot(&b).clamp(-1.0, 1.0);
        if dot < 0.0 {
            // Take the shorter arc.
            b.quat = b.quat.map(|c| -c);
            dot = -dot;
        }
        if dot > 0.9995 {
            // Nearly parallel: normalised lerp is accurate enough.
            let mixed = [
                a.quat[0] + factor * (b.quat[0] - a.quat[0]),
                a.quat[1] + factor * (b.quat[1] - a.quat[1]),
                a.quat[2] + factor * (b.quat[2] - a.quat[2]),
                a.quat[3] + factor * (b.quat[3] - a.quat[3]),
            ];
            return Ok(Quaternion::new(mixed).normalized());
        }
        let theta = dot.acos();
        let sin_theta = theta.sin();
        let wa = ((1.0 - factor) * theta).sin() / sin_theta;
        let wb = (factor * theta).sin() / sin_theta;
        Ok(Quaternion::new([
            wa * a.quat[0] + wb * b.quat[0],
            wa * a.quat[1] + wb * b.quat[1],
            wa * a.quat[2] + wb * b.quat[2],
            wa * a.quat[3] + wb * b.quat[3],
        ]))
    }

    /// `to_swing_twist(axis)`: split into a swing quaternion (rotation
    /// whose axis is perpendicular to `axis`) and the twist angle around
    /// `axis` (`'X'`, `'Y'` or `'Z'`), with `self = swing * twist`.
    pub fn to_swing_twist(&self, axis: char) -> Result<(Quaternion, f32), String> {
        let axis_index = match axis {
            'X' => 0,
            'Y' => 1,
            'Z' => 2,
            _ => {
                return Err(
                    "Quaternion.to_swing_twist(): the axis argument must be \
                     a string in 'X', 'Y', 'Z'"
                        .to_string(),
                )
            }
        };
        let q = self.normalized();
        // Twist quaternion keeps only the w and axis components.
        let mut twist_q = [q.quat[0], 0.0, 0.0, 0.0];
        twist_q[axis_index + 1] = q.quat[axis_index + 1];
        let twist_len = (twist_q[0] * twist_q[0]
            + twist_q[axis_index + 1] * twist_q[axis_index + 1])
            .sqrt();
        if twist_len < 1e-8 {
            // 180-degree swing: no twist component.
            return Ok((q, 0.0));
        }
        let twist = Quaternion::new(twist_q.map(|c| c / twist_len));
        let swing = (q * twist.inverted()).normalized();
        let angle = 2.0 * twist.quat[axis_index + 1].atan2(twist.quat[0]);
        Ok((swing, angle))
    }

    /// `make_compatible(other)`: flip sign if that puts this quaternion
    /// in the same hemisphere as `other` (for interpolation).
    pub fn make_compatible(&mut self, other: &Quaternion) -> Result<(), FrozenError> {
        self.check_mutable()?;
        if self.dot(other) < 0.0 {
            self.quat = self.quat.map(|c| -c);
        }
        Ok(())
    }

    /// `rotate(other)`: apply another rotation on top of this one
    /// (pre-multiply). Accepts quaternion/euler/matrix upstream; the
    /// quaternion form is the core operation.
    pub fn rotate(&mut self, other: &Quaternion) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = (other.normalized() * self.normalized()).quat;
        Ok(())
    }

    /// Rotate a 3D vector by this quaternion (`quat @ vec` upstream).
    pub fn rotate_vector(&self, vec: [f32; 3]) -> [f32; 3] {
        let q = self.normalized();
        let u = [q.quat[1], q.quat[2], q.quat[3]];
        // v' = v + 2 * u x (u x v + w * v)
        let inner = [
            u[1] * vec[2] - u[2] * vec[1] + q.quat[0] * vec[0],
            u[2] * vec[0] - u[0] * vec[2] + q.quat[0] * vec[1],
            u[0] * vec[1] - u[1] * vec[0] + q.quat[0] * vec[2],
        ];
        [
            vec[0] + 2.0 * (u[1] * inner[2] - u[2] * inner[1]),
            vec[1] + 2.0 * (u[2] * inner[0] - u[0] * inner[2]),
            vec[2] + 2.0 * (u[0] * inner[1] - u[1] * inner[0]),
        ]
    }

    pub fn hash(&self) -> Option<u64> {
        if !self.frozen {
            return None;
        }
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for component in self.quat {
            for byte in component.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        Some(hash)
    }

    pub fn rich_compare(&self, other: &Quaternion, op: CompareOp) -> Option<bool> {
        match op {
            CompareOp::Eq => Some(self.quat == other.quat),
            CompareOp::Ne => Some(self.quat != other.quat),
            _ => None,
        }
    }

    pub fn repr(&self) -> String {
        format!(
            "Quaternion(({:?}, {:?}, {:?}, {:?}))",
            self.quat[0], self.quat[1], self.quat[2], self.quat[3]
        )
    }
}

impl std::fmt::Display for Quaternion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "<Quaternion (w={:.4}, x={:.4}, y={:.4}, z={:.4})>",
            self.quat[0], self.quat[1], self.quat[2], self.quat[3]
        )
    }
}

fn vec_len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    Lt,
    Le,
    Eq,
    Ne,
    Gt,
    Ge,
}

// Arithmetic. `*` between quaternions is the Hamilton product (also `@`
// upstream); scalar multiplication works from either side in Python.

impl Add for Quaternion {
    type Output = Quaternion;
    fn add(self, rhs: Quaternion) -> Quaternion {
        Quaternion::new([
            self.quat[0] + rhs.quat[0],
            self.quat[1] + rhs.quat[1],
            self.quat[2] + rhs.quat[2],
            self.quat[3] + rhs.quat[3],
        ])
    }
}
impl Sub for Quaternion {
    type Output = Quaternion;
    fn sub(self, rhs: Quaternion) -> Quaternion {
        Quaternion::new([
            self.quat[0] - rhs.quat[0],
            self.quat[1] - rhs.quat[1],
            self.quat[2] - rhs.quat[2],
            self.quat[3] - rhs.quat[3],
        ])
    }
}
impl Mul for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: Quaternion) -> Quaternion {
        let [w1, x1, y1, z1] = self.quat;
        let [w2, x2, y2, z2] = rhs.quat;
        Quaternion::new([
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
            w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
            w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        ])
    }
}
impl Mul<f32> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: f32) -> Quaternion {
        Quaternion::new(self.quat.map(|c| c * rhs))
    }
}
impl Neg for Quaternion {
    type Output = Quaternion;
    fn neg(self) -> Quaternion {
        Quaternion::new(self.quat.map(|c| -c))
    }
}

impl Quaternion {
    pub fn iadd(&mut self, rhs: Quaternion) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = (*self + rhs).quat;
        Ok(())
    }
    pub fn imul_quat(&mut self, rhs: Quaternion) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = (*self * rhs).quat;
        Ok(())
    }
    pub fn imul_scalar(&mut self, rhs: f32) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.quat = self.quat.map(|c| c * rhs);
        Ok(())
    }
}

/// Buffer-protocol view: 4 contiguous `f32`, writable unless frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferInfo {
    pub item_count: usize,
    pub item_size: usize,
    pub readonly: bool,
}

impl Quaternion {
    pub fn buffer_info(&self) -> BufferInfo {
        BufferInfo { item_count: 4, item_size: 4, readonly: self.frozen }
    }
}

// -- Python API descriptor tables ---------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSetDef {
    pub name: &'static str,
    pub writable: bool,
}

/// `Quaternion_getseters`, in declaration order.
pub const GETSETTERS: &[GetSetDef] = &[
    GetSetDef { name: "w", writable: true },
    GetSetDef { name: "x", writable: true },
    GetSetDef { name: "y", writable: true },
    GetSetDef { name: "z", writable: true },
    GetSetDef { name: "magnitude", writable: false },
    GetSetDef { name: "angle", writable: true },
    GetSetDef { name: "axis", writable: true },
    GetSetDef { name: "is_wrapped", writable: false },
    GetSetDef { name: "is_frozen", writable: false },
    GetSetDef { name: "is_valid", writable: false },
    GetSetDef { name: "owner", writable: false },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub flags: &'static str,
}

/// `Quaternion_methods`, in declaration order.
pub const METHODS: &[MethodDef] = &[
    MethodDef { name: "identity", flags: "METH_NOARGS" },
    MethodDef { name: "negate", flags: "METH_NOARGS" },
    MethodDef { name: "conjugate", flags: "METH_NOARGS" },
    MethodDef { name: "conjugated", flags: "METH_NOARGS" },
    MethodDef { name: "invert", flags: "METH_NOARGS" },
    MethodDef { name: "inverted", flags: "METH_NOARGS" },
    MethodDef { name: "normalize", flags: "METH_NOARGS" },
    MethodDef { name: "normalized", flags: "METH_NOARGS" },
    MethodDef { name: "to_euler", flags: "METH_VARARGS" },
    MethodDef { name: "to_matrix", flags: "METH_NOARGS" },
    MethodDef { name: "to_axis_angle", flags: "METH_NOARGS" },
    MethodDef { name: "to_swing_twist", flags: "METH_O" },
    MethodDef { name: "to_exponential_map", flags: "METH_NOARGS" },
    MethodDef { name: "cross", flags: "METH_O" },
    MethodDef { name: "dot", flags: "METH_O" },
    MethodDef { name: "rotation_difference", flags: "METH_O" },
    MethodDef { name: "slerp", flags: "METH_VARARGS" },
    MethodDef { name: "rotate", flags: "METH_O" },
    MethodDef { name: "make_compatible", flags: "METH_O" },
    MethodDef { name: "freeze", flags: "METH_NOARGS" },
    MethodDef { name: "copy", flags: "METH_NOARGS" },
    MethodDef { name: "__copy__", flags: "METH_NOARGS" },
    MethodDef { name: "__deepcopy__", flags: "METH_VARARGS" },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }
    fn quat_close(a: Quaternion, b: Quaternion) -> bool {
        a.quat.iter().zip(b.quat).all(|(x, y)| close(*x, y))
            || a.quat.iter().zip(b.quat).all(|(x, y)| close(*x, -y))
    }

    #[test]
    fn axis_angle_and_vector_rotation() {
        let q = Quaternion::from_axis_angle([0.0, 0.0, 1.0], PI / 2.0);
        let v = q.rotate_vector([1.0, 0.0, 0.0]);
        assert!(close(v[0], 0.0) && close(v[1], 1.0) && close(v[2], 0.0));
        let (axis, angle) = q.to_axis_angle();
        assert!(close(axis[2], 1.0) && close(angle, PI / 2.0));
    }

    #[test]
    fn multiplication_composes_rotations() {
        let qx = Quaternion::from_axis_angle([1.0, 0.0, 0.0], PI / 2.0);
        let qy = Quaternion::from_axis_angle([0.0, 1.0, 0.0], PI / 2.0);
        // Apply qx first, then qy: Y axis goes to Z (qx) then stays... x->-z under qy.
        let v = (qy * qx).rotate_vector([0.0, 1.0, 0.0]);
        assert!(close(v[2], 1.0), "{v:?}");
        assert!(quat_close(qx * qx.inverted(), Quaternion::identity()));
    }

    #[test]
    fn slerp_midpoint_and_bounds() {
        let a = Quaternion::identity();
        let b = Quaternion::from_axis_angle([0.0, 0.0, 1.0], PI);
        let mid = a.slerp(&b, 0.5).unwrap();
        assert!(close(mid.angle(), PI / 2.0));
        assert!(a.slerp(&b, 1.5).is_err());
        assert!(quat_close(a.slerp(&b, 0.0).unwrap(), a));
    }

    #[test]
    fn euler_matrix_round_trips() {
        let q = Quaternion::from_euler([0.3, -0.5, 1.1], EulerOrder::Xyz);
        let eul = q.to_euler(EulerOrder::Xyz, None);
        assert!(quat_close(Quaternion::from_euler(eul, EulerOrder::Xyz), q));
        assert!(quat_close(Quaternion::from_matrix(&q.to_matrix()), q));
    }

    #[test]
    fn swing_twist_recomposes() {
        let q = Quaternion::from_euler([0.4, 0.2, -0.7], EulerOrder::Xyz);
        let (swing, twist_angle) = q.to_swing_twist('Z').unwrap();
        let twist = Quaternion::from_axis_angle([0.0, 0.0, 1.0], twist_angle);
        assert!(quat_close(swing * twist, q));
        assert!(q.to_swing_twist('W').is_err());
    }

    #[test]
    fn exponential_map_round_trip() {
        let q = Quaternion::from_exponential_map([0.1, -0.2, 0.3]);
        let map = q.to_exponential_map();
        assert!(quat_close(Quaternion::from_exponential_map(map), q));
    }

    #[test]
    fn rotation_difference_and_compatible() {
        let a = Quaternion::from_axis_angle([0.0, 0.0, 1.0], 0.5);
        let b = Quaternion::from_axis_angle([0.0, 0.0, 1.0], 1.5);
        let diff = a.rotation_difference(&b);
        assert!(quat_close(diff * a, b));
        let mut flipped = Quaternion::new(b.quat.map(|c| -c));
        flipped.make_compatible(&b).unwrap();
        assert!(flipped.dot(&b) > 0.0);
    }
}
