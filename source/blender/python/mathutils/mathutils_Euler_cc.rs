//! Rust port of `source/blender/python/mathutils/mathutils_Euler.cc`.
//!
//! The `mathutils.Euler` type: three angles (radians) plus a rotation
//! order. Conversions to matrix/quaternion, axis rotation and
//! compatibility adjustment are ported as pure Rust math (order `XYZ`
//! means the X rotation is applied first, i.e. `R = Rz * Ry * Rx`);
//! the Python API surface is in the descriptor tables. No CPython FFI.

use std::f32::consts::{PI, TAU};

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Euler.cc";
pub const ORIGINAL_LINES: u32 = 1077;
pub const STATUS: &str = "written-partial: CPython type/buffer protocol modelled, no FFI";

pub const TYPE_NAME: &str = "Euler";
pub const TYPE_DOC: &str = "Euler(angles=(0.0, 0.0, 0.0), order='XYZ', /)";
pub const EULER_SIZE: usize = 3;

/// Rotation order codes (`eEulerRotationOrders`, values saved to files).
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
    pub const ALL: [Self; 6] =
        [Self::Xyz, Self::Xzy, Self::Yxz, Self::Yzx, Self::Zxy, Self::Zyx];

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

    /// Axis indices `(i, j, k)` named by the order string.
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

    /// Permutation parity: even orders (XYZ, YZX, ZXY) are `+1`.
    fn parity_sign(self) -> f32 {
        match self {
            Self::Xyz | Self::Yzx | Self::Zxy => 1.0,
            Self::Xzy | Self::Yxz | Self::Zyx => -1.0,
        }
    }
}

/// Port of `euler_order_from_string`.
pub fn euler_order_from_string(text: &str, error_prefix: &str) -> Result<EulerOrder, String> {
    EulerOrder::ALL
        .into_iter()
        .find(|order| order.as_str() == text)
        .ok_or_else(|| format!("{error_prefix}: invalid euler order '{text}'"))
}

/// Local stand-in quaternion `(w, x, y, z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat(pub [f32; 4]);

impl Quat {
    pub fn axis_angle(axis: [f32; 3], angle: f32) -> Self {
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if len == 0.0 {
            return Quat([1.0, 0.0, 0.0, 0.0]);
        }
        let s = (angle * 0.5).sin() / len;
        Quat([(angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s])
    }

    /// Hamilton product `self * rhs` (applies `rhs` first).
    pub fn mul(self, rhs: Quat) -> Quat {
        let [w1, x1, y1, z1] = self.0;
        let [w2, x2, y2, z2] = rhs.0;
        Quat([
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
            w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
            w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        ])
    }

    pub fn normalized(self) -> Quat {
        let len = self.0.iter().map(|c| c * c).sum::<f32>().sqrt();
        if len == 0.0 {
            Quat([1.0, 0.0, 0.0, 0.0])
        } else {
            Quat(self.0.map(|c| c / len))
        }
    }

    /// Row-major rotation matrix.
    pub fn to_mat3(self) -> [[f32; 3]; 3] {
        let [w, x, y, z] = self.normalized().0;
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
            [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
            [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
        ]
    }

    pub fn from_mat3(m: &[[f32; 3]; 3]) -> Quat {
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
        Quat(q).normalized()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenError;
impl std::fmt::Display for FrozenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Euler is frozen (cannot be modified)")
    }
}
impl std::error::Error for FrozenError {}

/// An Euler rotation: angles in radians, stored per axis (x, y, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Euler {
    pub eul: [f32; 3],
    pub order: EulerOrder,
    pub frozen: bool,
    pub wrapped: bool,
}

impl Default for Euler {
    fn default() -> Self {
        Self::new([0.0; 3], EulerOrder::DEFAULT)
    }
}

impl Euler {
    pub fn new(angles: [f32; 3], order: EulerOrder) -> Self {
        Self { eul: angles, order, frozen: false, wrapped: false }
    }

    pub fn wrap(angles: [f32; 3], order: EulerOrder) -> Self {
        Self { eul: angles, order, frozen: false, wrapped: true }
    }

    pub fn x(&self) -> f32 {
        self.eul[0]
    }
    pub fn y(&self) -> f32 {
        self.eul[1]
    }
    pub fn z(&self) -> f32 {
        self.eul[2]
    }
    pub fn order_str(&self) -> &'static str {
        self.order.as_str()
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

    pub fn set_axis(&mut self, axis: usize, value: f32) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.eul[axis] = value;
        Ok(())
    }
    pub fn set_x(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_axis(0, value)
    }
    pub fn set_y(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_axis(1, value)
    }
    pub fn set_z(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_axis(2, value)
    }
    pub fn set_order(&mut self, order: EulerOrder) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.order = order;
        Ok(())
    }

    pub fn freeze(&mut self) -> &Self {
        self.frozen = true;
        self
    }
    pub fn copy(&self) -> Self {
        Self::new(self.eul, self.order)
    }

    /// `zero()`: reset all angles to 0, keeping the order.
    pub fn zero(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.eul = [0.0; 3];
        Ok(())
    }

    pub fn len(&self) -> usize {
        EULER_SIZE
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn item(&self, index: i32) -> Option<f32> {
        let index = if index < 0 { index + 3 } else { index };
        usize::try_from(index).ok().and_then(|i| self.eul.get(i).copied())
    }
    pub fn set_item(&mut self, index: i32, value: f32) -> Result<bool, FrozenError> {
        let index = if index < 0 { index + 3 } else { index };
        match usize::try_from(index) {
            Ok(i) if i < 3 => {
                self.set_axis(i, value)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
    pub fn slice(&self, start: i32, stop: i32) -> Vec<f32> {
        let norm = |i: i32| (if i < 0 { i + 3 } else { i }).clamp(0, 3) as usize;
        let (start, stop) = (norm(start), norm(stop));
        if start >= stop {
            Vec::new()
        } else {
            self.eul[start..stop].to_vec()
        }
    }
    pub fn set_slice(&mut self, start: i32, values: &[f32]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let start = (if start < 0 { start + 3 } else { start }).clamp(0, 3) as usize;
        for (offset, value) in values.iter().enumerate() {
            if start + offset < 3 {
                self.eul[start + offset] = *value;
            }
        }
        Ok(())
    }

    pub fn to_tuple_ex(&self, ndigits: i32) -> [f64; 3] {
        self.eul.map(|c| {
            if ndigits >= 0 {
                let factor = 10f64.powi(ndigits);
                (f64::from(c) * factor).round() / factor
            } else {
                f64::from(c)
            }
        })
    }

    /// Quaternion for this rotation: `q = q_k * q_j * q_i` for order
    /// `(i, j, k)`, so the first-named axis rotation applies first.
    pub fn to_quaternion(&self) -> Quat {
        let [i, j, k] = self.order.axes();
        let axis_quat = |axis: usize| {
            let mut unit = [0.0f32; 3];
            unit[axis] = 1.0;
            Quat::axis_angle(unit, self.eul[axis])
        };
        axis_quat(k).mul(axis_quat(j)).mul(axis_quat(i))
    }

    /// Row-major 3x3 rotation matrix (`to_matrix()` upstream returns a
    /// 3x3 mathutils Matrix).
    pub fn to_matrix(&self) -> [[f32; 3]; 3] {
        self.to_quaternion().to_mat3()
    }

    /// Build from a rotation matrix in the given order. The middle angle
    /// is taken in `[-pi/2, pi/2]`; gimbal lock folds the first angle
    /// into the last, matching the upstream extraction.
    pub fn from_matrix(m: &[[f32; 3]; 3], order: EulerOrder) -> Self {
        let [i, j, k] = order.axes();
        let p = order.parity_sign();
        // R = R_k(g) R_j(b) R_i(a); m[k][i] = -p * sin(b).
        let sin_b = (-p * m[k][i]).clamp(-1.0, 1.0);
        let b = sin_b.asin();
        let (a, g) = if b.cos().abs() > 1e-6 {
            let a = (-p * m[k][j]).atan2(m[k][k]);
            let g = (p * m[j][i]).atan2(m[i][i]);
            (a, g)
        } else {
            (0.0, (-p * m[i][j]).atan2(m[j][j]))
        };
        let mut eul = [0.0f32; 3];
        eul[i] = a;
        eul[j] = b;
        eul[k] = g;
        Self::new(eul, order)
    }

    pub fn from_quaternion(q: Quat, order: EulerOrder) -> Self {
        Self::from_matrix(&q.to_mat3(), order)
    }

    /// The alternate representation of the same rotation:
    /// first/last angles shifted by pi, middle reflected.
    fn alternate(&self) -> [f32; 3] {
        let [i, j, k] = self.order.axes();
        let mut eul = self.eul;
        eul[i] += PI;
        eul[j] = PI - eul[j];
        eul[k] += PI;
        eul
    }

    /// Shift each angle by whole turns to sit closest to `reference`.
    fn shifted_near(mut eul: [f32; 3], reference: [f32; 3]) -> [f32; 3] {
        for axis in 0..3 {
            let diff = eul[axis] - reference[axis];
            eul[axis] -= (diff / TAU).round() * TAU;
        }
        eul
    }

    /// `make_compatible(other)`: rewrite this euler (same rotation) so
    /// its angles are as close as possible to `other`, avoiding flips
    /// when interpolating.
    pub fn make_compatible(&mut self, other: [f32; 3]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let candidates = [
            Self::shifted_near(self.eul, other),
            Self::shifted_near(self.alternate(), other),
        ];
        let distance = |eul: [f32; 3]| {
            eul.iter().zip(other).map(|(a, b)| (a - b) * (a - b)).sum::<f32>()
        };
        self.eul = if distance(candidates[1]) < distance(candidates[0]) {
            candidates[1]
        } else {
            candidates[0]
        };
        Ok(())
    }

    /// Rewrite from a rotation matrix, choosing the representation
    /// closest to the current angles (upstream compatible conversion).
    fn set_from_matrix_compatible(&mut self, m: &[[f32; 3]; 3]) {
        let old = self.eul;
        self.eul = Self::from_matrix(m, self.order).eul;
        let _ = self.make_compatible(old);
    }

    /// `rotate_axis(axis, angle)`: rotate around a local axis
    /// (post-multiply), axis one of `'X'`, `'Y'`, `'Z'`.
    pub fn rotate_axis(&mut self, axis: char, angle: f32) -> Result<(), String> {
        let axis_index = match axis {
            'X' => 0,
            'Y' => 1,
            'Z' => 2,
            _ => {
                return Err(
                    "Euler.rotate_axis(): expected axis to be 'X', 'Y' or 'Z'".to_string()
                )
            }
        };
        if self.frozen {
            return Err(FrozenError.to_string());
        }
        let mut unit = [0.0f32; 3];
        unit[axis_index] = 1.0;
        let q = self.to_quaternion().mul(Quat::axis_angle(unit, angle));
        self.set_from_matrix_compatible(&q.to_mat3());
        Ok(())
    }

    /// `rotate(other)`: apply another rotation on top of this one
    /// (pre-multiply): `R = R_other * R_self`.
    pub fn rotate_quaternion(&mut self, other: Quat) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let q = other.mul(self.to_quaternion());
        self.set_from_matrix_compatible(&q.to_mat3());
        Ok(())
    }

    pub fn rotate_euler(&mut self, other: &Euler) -> Result<(), FrozenError> {
        self.rotate_quaternion(other.to_quaternion())
    }

    pub fn rotate_matrix(&mut self, other: &[[f32; 3]; 3]) -> Result<(), FrozenError> {
        self.rotate_quaternion(Quat::from_mat3(other))
    }

    pub fn hash(&self) -> Option<u64> {
        if !self.frozen {
            return None;
        }
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for component in self.eul {
            for byte in component.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        Some(hash ^ (self.order as u64))
    }

    pub fn rich_compare(&self, other: &Euler, op: CompareOp) -> Option<bool> {
        match op {
            CompareOp::Eq => Some(self.eul == other.eul && self.order == other.order),
            CompareOp::Ne => Some(self.eul != other.eul || self.order != other.order),
            _ => None,
        }
    }

    pub fn repr(&self) -> String {
        format!(
            "Euler(({:?}, {:?}, {:?}), '{}')",
            self.eul[0],
            self.eul[1],
            self.eul[2],
            self.order.as_str()
        )
    }
}

impl std::fmt::Display for Euler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "<Euler (x={:.4}, y={:.4}, z={:.4}), order='{}'>",
            self.eul[0],
            self.eul[1],
            self.eul[2],
            self.order.as_str()
        )
    }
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

/// Buffer-protocol view: 3 contiguous `f32`, writable unless frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferInfo {
    pub item_count: usize,
    pub item_size: usize,
    pub readonly: bool,
}

impl Euler {
    pub fn buffer_info(&self) -> BufferInfo {
        BufferInfo { item_count: 3, item_size: 4, readonly: self.frozen }
    }
}

// -- Python API descriptor tables ---------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSetDef {
    pub name: &'static str,
    pub writable: bool,
}

/// `Euler_getseters`, in declaration order.
pub const GETSETTERS: &[GetSetDef] = &[
    GetSetDef { name: "x", writable: true },
    GetSetDef { name: "y", writable: true },
    GetSetDef { name: "z", writable: true },
    GetSetDef { name: "order", writable: true },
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

/// `Euler_methods`, in declaration order.
pub const METHODS: &[MethodDef] = &[
    MethodDef { name: "zero", flags: "METH_NOARGS" },
    MethodDef { name: "to_matrix", flags: "METH_NOARGS" },
    MethodDef { name: "to_quaternion", flags: "METH_NOARGS" },
    MethodDef { name: "rotate_axis", flags: "METH_VARARGS" },
    MethodDef { name: "rotate", flags: "METH_O" },
    MethodDef { name: "make_compatible", flags: "METH_O" },
    MethodDef { name: "copy", flags: "METH_NOARGS" },
    MethodDef { name: "__copy__", flags: "METH_NOARGS" },
    MethodDef { name: "__deepcopy__", flags: "METH_VARARGS" },
    MethodDef { name: "freeze", flags: "METH_NOARGS" },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn single_axis_quaternion() {
        let e = Euler::new([PI / 2.0, 0.0, 0.0], EulerOrder::Xyz);
        let q = e.to_quaternion();
        assert!(close(q.0[0], (PI / 4.0).cos()) && close(q.0[1], (PI / 4.0).sin()));
    }

    #[test]
    fn xyz_applies_x_first() {
        // X 90 then Y 90 (order XYZ): q = qy * qx = (0.5, 0.5, 0.5, -0.5).
        let e = Euler::new([PI / 2.0, PI / 2.0, 0.0], EulerOrder::Xyz);
        let q = e.to_quaternion();
        for (got, want) in q.0.iter().zip([0.5, 0.5, 0.5, -0.5]) {
            assert!(close(*got, want), "{q:?}");
        }
    }

    #[test]
    fn matrix_round_trip_all_orders() {
        for order in EulerOrder::ALL {
            let e = Euler::new([0.3, -0.5, 1.1], order);
            let back = Euler::from_matrix(&e.to_matrix(), order);
            let q1 = e.to_quaternion();
            let q2 = back.to_quaternion();
            let dot: f32 = q1.0.iter().zip(q2.0).map(|(a, b)| a * b).sum();
            assert!(close(dot.abs(), 1.0), "{order:?} {e:?} -> {back:?}");
        }
    }

    #[test]
    fn make_compatible_unwraps_turns() {
        let mut e = Euler::new([0.1 + TAU, 0.2, 0.3], EulerOrder::Xyz);
        e.make_compatible([0.1, 0.2, 0.3]).unwrap();
        assert!(close(e.eul[0], 0.1));
    }

    #[test]
    fn rotate_axis_and_rotate() {
        let mut e = Euler::default();
        e.rotate_axis('Z', PI / 2.0).unwrap();
        assert!(close(e.eul[2], PI / 2.0));
        assert!(e.rotate_axis('W', 1.0).is_err());
        let mut f = Euler::default();
        f.rotate_euler(&Euler::new([PI / 2.0, 0.0, 0.0], EulerOrder::Xyz)).unwrap();
        assert!(close(f.eul[0], PI / 2.0));
    }

    #[test]
    fn order_parsing() {
        assert_eq!(euler_order_from_string("YXZ", "Euler").unwrap(), EulerOrder::Yxz);
        assert!(euler_order_from_string("XXY", "Euler").is_err());
    }
}
