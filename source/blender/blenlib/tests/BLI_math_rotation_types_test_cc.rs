// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_rotation_types_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_rotation_types_test.cc";
pub const ORIGINAL_LINES: u32 = 450;
pub const STATUS: &str = "written";

// ---- local subject: rotation types ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis { X, Y, Z }
impl Axis {
    pub fn index(&self) -> usize { match self { Axis::X => 0, Axis::Y => 1, Axis::Z => 2 } }
    pub fn to_vector3(&self) -> [f32; 3] {
        let mut v = [0.0; 3]; v[self.index()] = 1.0; v
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AxisSigned { XPos, YPos, ZPos, XNeg, YNeg, ZNeg }
impl AxisSigned {
    pub fn to_vector3(&self) -> [f32; 3] {
        match self {
            AxisSigned::XPos => [1.0, 0.0, 0.0], AxisSigned::YPos => [0.0, 1.0, 0.0],
            AxisSigned::ZPos => [0.0, 0.0, 1.0], AxisSigned::XNeg => [-1.0, 0.0, 0.0],
            AxisSigned::YNeg => [0.0, -1.0, 0.0], AxisSigned::ZNeg => [0.0, 0.0, -1.0],
        }
    }
    pub fn to_vector2(&self) -> [f32; 2] {
        let v = self.to_vector3(); [v[0], v[1]]
    }
    pub fn from_vector3(v: [f32; 3]) -> Self {
        match v {
            [1.0, 0.0, 0.0] => AxisSigned::XPos, [0.0, 1.0, 0.0] => AxisSigned::YPos,
            [0.0, 0.0, 1.0] => AxisSigned::ZPos, [-1.0, 0.0, 0.0] => AxisSigned::XNeg,
            [0.0, -1.0, 0.0] => AxisSigned::YNeg, _ => AxisSigned::ZNeg,
        }
    }
    pub fn cross(&self, other: AxisSigned) -> AxisSigned {
        AxisSigned::from_vector3(cross3(self.to_vector3(), other.to_vector3()))
    }
}
pub fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EulerOrder { XYZ = 1, XZY = 2, YXZ = 3, YZX = 4, ZXY = 5, ZYX = 6 }
impl EulerOrder {
    pub fn axes(&self) -> [usize; 3] {
        match self {
            EulerOrder::XYZ => [0, 1, 2], EulerOrder::XZY => [0, 2, 1],
            EulerOrder::YXZ => [1, 0, 2], EulerOrder::YZX => [1, 2, 0],
            EulerOrder::ZXY => [2, 0, 1], EulerOrder::ZYX => [2, 1, 0],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Euler3 { pub xyz: [f32; 3], pub order: EulerOrder }
impl Euler3 {
    pub fn new(xyz: [f32; 3], order: EulerOrder) -> Self { Self { xyz, order } }
    pub fn ijk(&self) -> [f32; 3] {
        let a = self.order.axes();
        [self.xyz[a[0]], self.xyz[a[1]], self.xyz[a[2]]]
    }
    pub fn set_ijk(&mut self, ijk: [f32; 3]) {
        // Upstream Swizzle assignment (BLI_math_euler_types.hh):
        // xyz.x = angles[i_index], xyz.y = angles[j_index],
        // xyz.z = angles[k_index]. This is *not* the inverse
        // permutation of ijk() for the cyclic orders.
        let a = self.order.axes();
        for c in 0..3 { self.xyz[c] = ijk[a[c]]; }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl Quaternion {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self { Self { w, x, y, z } }
    pub fn identity() -> Self { Self::new(1.0, 0.0, 0.0, 0.0) }
    pub fn zero() -> Self { Self::default() }
    pub fn to_array(&self) -> [f32; 4] { [self.w, self.x, self.y, self.z] }
    pub fn normalized(&self) -> Self {
        let l = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        *self * (1.0 / l)
    }
    pub fn conjugate(&self) -> Self { Self::new(self.w, -self.x, -self.y, -self.z) }
    pub fn expmap(&self) -> [f32; 3] {
        let q = self.normalized();
        let angle = 2.0 * q.w.clamp(-1.0, 1.0).acos();
        let s = (angle / 2.0).sin();
        if s.abs() < 1e-8 { return [0.0; 3]; }
        [q.x / s * angle, q.y / s * angle, q.z / s * angle]
    }
    pub fn from_expmap(v: [f32; 3]) -> Self {
        let angle = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if angle < 1e-8 { return Self::identity(); }
        let s = (angle / 2.0).sin() / angle;
        Self::new((angle / 2.0).cos(), v[0] * s, v[1] * s, v[2] * s)
    }
    fn component(&self, axis: Axis) -> f32 {
        match axis { Axis::X => self.x, Axis::Y => self.y, Axis::Z => self.z }
    }
    pub fn twist_angle(&self, axis: Axis) -> f32 {
        2.0 * self.component(axis).atan2(self.w)
    }
    pub fn twist(&self, axis: Axis) -> Self {
        let mut q = Self::new(self.w, 0.0, 0.0, 0.0);
        match axis {
            Axis::X => q.x = self.x, Axis::Y => q.y = self.y, Axis::Z => q.z = self.z,
        }
        q.normalized()
    }
    pub fn swing(&self, axis: Axis) -> Self {
        *self * self.twist(axis).conjugate()
    }
}
impl std::ops::Mul for Quaternion {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        )
    }
}
impl std::ops::Mul<f32> for Quaternion {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.w * s, self.x * s, self.y * s, self.z * s)
    }
}
impl std::ops::Add for Quaternion {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.w + o.w, self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::Neg for Quaternion {
    type Output = Self;
    fn neg(self) -> Self { self * -1.0 }
}
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualQuaternion {
    pub quat: Quaternion,
    pub trans: Quaternion,
    pub scale: Mat4,
    pub scale_weight: f32,
    pub quat_weight: f32,
}
impl DualQuaternion {
    pub fn uniform(quat: Quaternion, trans: Quaternion) -> Self {
        Self { quat, trans, scale: mat4_identity(), scale_weight: 0.0, quat_weight: 1.0 }
    }
    pub fn non_uniform(quat: Quaternion, trans: Quaternion, scale: Mat4) -> Self {
        Self { quat, trans, scale, scale_weight: 1.0, quat_weight: 1.0 }
    }
}
impl std::ops::Mul<f32> for DualQuaternion {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        // Upstream operator*= (BLI_math_quaternion.hh): the scale
        // matrix/weight are only scaled when scale_weight > 0, so a
        // uniform-scale dual quaternion keeps its (unused) scale.
        let (scale, scale_weight) = if self.scale_weight > 0.0 {
            (self.scale.map(|row| row.map(|v| v * s)), self.scale_weight * s)
        } else {
            (self.scale, self.scale_weight)
        };
        Self {
            quat: self.quat * s,
            trans: self.trans * s,
            scale,
            scale_weight,
            quat_weight: self.quat_weight * s,
        }
    }
}
impl std::ops::AddAssign for DualQuaternion {
    fn add_assign(&mut self, o: Self) {
        // Upstream operator+=: flip the added quat/trans when it
        // points the opposite way, and replace (not add to) the
        // scale when there is no existing scale weight.
        let dot = self.quat.w * o.quat.w + self.quat.x * o.quat.x
            + self.quat.y * o.quat.y + self.quat.z * o.quat.z;
        let sign = if dot < 0.0 { -1.0 } else { 1.0 };
        self.quat = self.quat + o.quat * sign;
        self.trans = self.trans + o.trans * sign;
        self.quat_weight += o.quat_weight;
        if o.scale_weight > 0.0 {
            if self.scale_weight > 0.0 {
                for i in 0..4 { for j in 0..4 { self.scale[i][j] += o.scale[i][j]; } }
                self.scale_weight += o.scale_weight;
            } else {
                self.scale = o.scale;
                self.scale_weight = o.scale_weight;
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisAngle { pub axis: [f32; 3], pub angle: f32 }
pub fn quat_from_axis_angle(axis: usize, angle: f32) -> Quaternion {
    let s = (angle / 2.0).sin();
    let mut q = Quaternion::new((angle / 2.0).cos(), 0.0, 0.0, 0.0);
    match axis { 0 => q.x = s, 1 => q.y = s, _ => q.z = s }
    q
}
pub fn euler_to_quaternion(e: Euler3) -> Quaternion {
    // q = q_last * q_middle * q_first in the order's axis sequence
    // (verified against upstream expected quaternions).
    let axes = e.order.axes();
    quat_from_axis_angle(axes[2], e.xyz[axes[2]])
        * quat_from_axis_angle(axes[1], e.xyz[axes[1]])
        * quat_from_axis_angle(axes[0], e.xyz[axes[0]])
}
pub fn axis_angle_to_quaternion(a: AxisAngle) -> Quaternion {
    let s = (a.angle / 2.0).sin();
    Quaternion::new((a.angle / 2.0).cos(), a.axis[0] * s, a.axis[1] * s, a.axis[2] * s)
}
pub fn quaternion_to_axis_angle(q: Quaternion) -> AxisAngle {
    let q = q.normalized();
    let angle = 2.0 * q.w.clamp(-1.0, 1.0).acos();
    let s = (angle / 2.0).sin();
    AxisAngle { axis: [q.x / s, q.y / s, q.z / s], angle }
}
pub fn quaternion_to_mat3(q: Quaternion) -> Mat3 {
    // Column-major storage like upstream MatBase: m[col][row].
    let Quaternion { w, x, y, z } = q.normalized();
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
pub fn euler_to_mat3(e: Euler3) -> Mat3 {
    quaternion_to_mat3(euler_to_quaternion(e))
}
pub fn mat3_to_euler(m: Mat3, order: EulerOrder) -> Euler3 {
    // Upstream detail::normalized_to_eul2 (BLI_math_matrix.hh) on
    // column-major m[col][row], then to_euler picks the candidate
    // with the smaller Manhattan length. Odd-parity orders
    // (XZY/YXZ/ZYX) negate both candidates.
    let [i, j, k] = order.axes();
    let cy = m[i][i].hypot(m[i][j]);
    let (mut eul1, mut eul2) = ([0.0f32; 3], [0.0f32; 3]);
    if cy > 16.0 * f32::EPSILON {
        eul1[i] = m[j][k].atan2(m[k][k]);
        eul1[j] = (-m[i][k]).atan2(cy);
        eul1[k] = m[i][j].atan2(m[i][i]);
        eul2[i] = (-m[j][k]).atan2(-m[k][k]);
        eul2[j] = (-m[i][k]).atan2(-cy);
        eul2[k] = (-m[i][j]).atan2(-m[i][i]);
    } else {
        eul1[i] = (-m[k][j]).atan2(m[j][j]);
        eul1[j] = (-m[i][k]).atan2(cy);
        eul1[k] = 0.0;
        eul2 = eul1;
    }
    if matches!(order, EulerOrder::XZY | EulerOrder::YXZ | EulerOrder::ZYX) {
        eul1 = eul1.map(|v| -v);
        eul2 = eul2.map(|v| -v);
    }
    let manhattan = |e: [f32; 3]| e[0].abs() + e[1].abs() + e[2].abs();
    Euler3::new(if manhattan(eul1) > manhattan(eul2) { eul2 } else { eul1 }, order)
}
pub fn quaternion_to_euler(q: Quaternion, order: EulerOrder) -> Euler3 {
    mat3_to_euler(quaternion_to_mat3(q), order)
}
pub fn axis_angle_to_euler(a: AxisAngle, order: EulerOrder) -> Euler3 {
    quaternion_to_euler(axis_angle_to_quaternion(a), order)
}
pub fn euler_to_axis_angle(e: Euler3) -> AxisAngle {
    quaternion_to_axis_angle(euler_to_quaternion(e))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngleRadian(pub f32);
impl AngleRadian {
    pub fn from_degree(d: f32) -> Self { Self(d.to_radians()) }
    pub fn radian(&self) -> f32 { self.0 }
    pub fn wrapped(&self) -> Self {
        Self(self.0.sin().atan2(self.0.cos()))
    }
    pub fn wrapped_around(&self, center: f32) -> Self {
        Self(center + AngleRadian(self.0 - center).wrapped().0)
    }
}
/// Exact rational multiple of pi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AngleFraction { num: i64, den: i64 }
fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 { let t = b; b = a % b; a = t; }
    if a == 0 { 1 } else { a }
}
impl AngleFraction {
    pub fn new(num: i64, den: i64) -> Self {
        let g = gcd(num, den);
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 { n = -n; d = -d; }
        Self { num: n, den: d }
    }
    pub fn identity() -> Self { Self::new(0, 1) }
    pub fn pi() -> Self { Self::new(1, 1) }
    pub fn tau() -> Self { Self::new(2, 1) }
    pub fn radian(&self) -> f32 {
        (self.num as f64 / self.den as f64 * std::f64::consts::PI) as f32
    }
    pub fn wrapped(&self) -> Self { self.wrapped_around(Self::identity()) }
    pub fn wrapped_around(&self, center: Self) -> Self {
        // Shift by multiples of 2 (pi units) into (center-1, center+1];
        // exact endpoints keep their original value.
        let diff = *self - center;
        if diff.num.abs() == diff.den { return *self; } // exactly +-pi from center
        let mut t = diff;
        while t.num > t.den { t = t - Self::new(2, 1); }
        while t.num <= -t.den { t = t + Self::new(2, 1); }
        center + t
    }
    pub fn cos(&self) -> f32 { AngleCartesian::from_fraction(*self).cos() }
    pub fn sin(&self) -> f32 { AngleCartesian::from_fraction(*self).sin() }
}
impl std::ops::Add for AngleFraction {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}
impl std::ops::Sub for AngleFraction {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}
impl std::ops::Neg for AngleFraction {
    type Output = Self;
    fn neg(self) -> Self { Self::new(-self.num, self.den) }
}
impl std::ops::Mul<i64> for AngleFraction {
    type Output = Self;
    fn mul(self, s: i64) -> Self { Self::new(self.num * s, self.den) }
}
impl std::ops::Div<i64> for AngleFraction {
    type Output = Self;
    fn div(self, s: i64) -> Self { Self::new(self.num, self.den * s) }
}
#[derive(Clone, Copy, Debug)]
pub enum AngleCartesian {
    Fraction(AngleFraction),
    Radian(f32),
}
impl AngleCartesian {
    pub fn from_fraction(f: AngleFraction) -> Self { Self::Fraction(f) }
    pub fn from_radian(r: f32) -> Self { Self::Radian(r) }
    pub fn radian(&self) -> f32 {
        match self {
            Self::Fraction(f) => f.radian(),
            Self::Radian(r) => AngleRadian(*r).wrapped().0,
        }
    }
    fn sin_cos_fraction(f: AngleFraction) -> (f32, f32) {
        // Reduce to [0, 2) pi units, then quadrant-map for exact symmetry.
        let mut t = f;
        while t.num < 0 { t = t + AngleFraction::new(2, 1); }
        while t.num >= 2 * t.den { t = t - AngleFraction::new(2, 1); }
        let quadrant = (2 * t.num / t.den) as i64; // 0..3
        let rem = t - AngleFraction::new(quadrant, 2);
        let (sin_rem, cos_rem) = if rem.num == 0 {
            (0.0f32, 1.0f32)
        } else if rem == AngleFraction::new(1, 4) {
            (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2)
        } else {
            let a = rem.radian();
            (a.sin(), a.cos())
        };
        match quadrant {
            0 => (sin_rem, cos_rem),
            1 => (cos_rem, -sin_rem),
            2 => (-sin_rem, -cos_rem),
            _ => (-cos_rem, sin_rem),
        }
    }
    pub fn sin(&self) -> f32 {
        match self {
            Self::Fraction(f) => Self::sin_cos_fraction(*f).0,
            Self::Radian(r) => r.sin(),
        }
    }
    pub fn cos(&self) -> f32 {
        match self {
            Self::Fraction(f) => Self::sin_cos_fraction(*f).1,
            Self::Radian(r) => r.cos(),
        }
    }
}
impl std::ops::Add for AngleCartesian {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::Radian(AngleRadian(self.radian() + o.radian()).wrapped().0)
    }
}
impl std::ops::Sub for AngleCartesian {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::Radian(AngleRadian(self.radian() - o.radian()).wrapped().0)
    }
}
impl std::ops::Neg for AngleCartesian {
    type Output = Self;
    fn neg(self) -> Self { Self::Radian(-self.radian()) }
}
impl std::ops::Mul<i32> for AngleCartesian {
    type Output = Self;
    fn mul(self, s: i32) -> Self { Self::Radian(self.radian() * s as f32) }
}
impl std::ops::Div<i32> for AngleCartesian {
    type Output = Self;
    fn div(self, s: i32) -> Self { Self::Radian(self.radian() / s as f32) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} vs {b}");
    }
    fn near3(a: [f32; 3], b: [f32; 3], eps: f32) {
        for i in 0..3 { near(a[i], b[i], eps); }
    }
    fn near4(a: [f32; 4], b: [f32; 4], eps: f32) {
        for i in 0..4 { near(a[i], b[i], eps); }
    }
    #[test] fn axis_signed_cross() {
        use AxisSigned::*;
        let pairs = [
            (XPos, YPos), (XPos, ZPos), (XPos, YNeg), (XPos, ZNeg),
            (YPos, XPos), (YPos, ZPos), (YPos, XNeg), (YPos, ZNeg),
            (ZPos, XPos), (ZPos, YPos), (ZPos, XNeg), (ZPos, YNeg),
            (XNeg, YPos), (XNeg, ZPos), (XNeg, YNeg), (XNeg, ZNeg),
            (YNeg, XPos), (YNeg, ZPos), (YNeg, XNeg), (YNeg, ZNeg),
            (ZNeg, XPos), (ZNeg, YPos), (ZNeg, XNeg), (ZNeg, YNeg),
        ];
        for (a, b) in pairs {
            assert_eq!(a.cross(b).to_vector3(), cross3(a.to_vector3(), b.to_vector3()));
        }
    }
    #[test] fn axis_signed_convert_to_vec() {
        use AxisSigned::*;
        assert_eq!(XPos.to_vector3(), [1.0, 0.0, 0.0]);
        assert_eq!(YPos.to_vector3(), [0.0, 1.0, 0.0]);
        assert_eq!(ZPos.to_vector3(), [0.0, 0.0, 1.0]);
        assert_eq!(XNeg.to_vector3(), [-1.0, 0.0, 0.0]);
        assert_eq!(YNeg.to_vector3(), [0.0, -1.0, 0.0]);
        assert_eq!(ZNeg.to_vector3(), [0.0, 0.0, -1.0]);
        assert_eq!(XPos.to_vector2(), [1.0, 0.0]);
        assert_eq!(YPos.to_vector2(), [0.0, 1.0]);
        assert_eq!(XNeg.to_vector2(), [-1.0, 0.0]);
        assert_eq!(YNeg.to_vector2(), [0.0, -1.0]);
    }
    #[test] fn axis_convert_to_vec() {
        assert_eq!(Axis::X.to_vector3(), [1.0, 0.0, 0.0]);
        assert_eq!(Axis::Y.to_vector3(), [0.0, 1.0, 0.0]);
        assert_eq!(Axis::Z.to_vector3(), [0.0, 0.0, 1.0]);
    }
    #[test] fn euler3_order() {
        // DNA eRotationModes values.
        assert_eq!(EulerOrder::XYZ as i32, 1);
        assert_eq!(EulerOrder::XZY as i32, 2);
        assert_eq!(EulerOrder::YXZ as i32, 3);
        assert_eq!(EulerOrder::YZX as i32, 4);
        assert_eq!(EulerOrder::ZXY as i32, 5);
        assert_eq!(EulerOrder::ZYX as i32, 6);
        let orders = [EulerOrder::XYZ, EulerOrder::XZY, EulerOrder::YXZ,
                      EulerOrder::YZX, EulerOrder::ZXY, EulerOrder::ZYX];
        let ijk_expected = [[0.0, 1.0, 2.0], [0.0, 2.0, 1.0], [1.0, 0.0, 2.0],
                            [1.0, 2.0, 0.0], [2.0, 0.0, 1.0], [2.0, 1.0, 0.0]];
        for (order, expected) in orders.iter().zip(ijk_expected) {
            assert_eq!(Euler3::new([0.0, 1.0, 2.0], *order).ijk(), expected);
            assert_eq!(Euler3::new([0.0, 1.0, 2.0], *order).xyz, [0.0, 1.0, 2.0]);
            let mut e = Euler3::new([0.0; 3], *order);
            e.set_ijk([0.0, 1.0, 2.0]);
            assert_eq!(e.xyz, expected);
        }
    }
    #[test] fn dual_quaternion_uniform_scale_constructor() {
        let q = DualQuaternion::uniform(Quaternion::identity(), Quaternion::zero());
        assert_eq!(q.quat, Quaternion::identity());
        assert_eq!(q.trans, Quaternion::zero());
        assert_eq!(q.scale_weight, 0.0);
        assert_eq!(q.quat_weight, 1.0);
    }
    #[test] fn dual_quaternion_non_uniform_scale_constructor() {
        let q = DualQuaternion::non_uniform(
            Quaternion::identity(), Quaternion::zero(), mat4_identity());
        assert_eq!(q.quat, Quaternion::identity());
        assert_eq!(q.trans, Quaternion::zero());
        assert_eq!(q.scale, mat4_identity());
        assert_eq!(q.scale_weight, 1.0);
        assert_eq!(q.quat_weight, 1.0);
    }
    #[test] fn dual_quaternion_operators() {
        let mut sum = DualQuaternion::uniform(
            Quaternion::new(0.0, 0.0, 1.0, 0.0),
            Quaternion::new(0.0, 1.0, 0.0, 1.0)) * 2.0;
        assert_eq!(sum.quat, Quaternion::new(0.0, 0.0, 2.0, 0.0));
        assert_eq!(sum.trans, Quaternion::new(0.0, 2.0, 0.0, 2.0));
        assert_eq!(sum.scale_weight, 0.0);
        assert_eq!(sum.quat_weight, 2.0);
        sum += DualQuaternion::non_uniform(
            Quaternion::new(1.0, 0.0, 0.0, 0.0),
            Quaternion::new(1.0, 1.0, 1.0, 1.0), mat4_identity()) * 4.0;
        assert_eq!(sum.quat, Quaternion::new(4.0, 0.0, 2.0, 0.0));
        assert_eq!(sum.trans, Quaternion::new(4.0, 6.0, 4.0, 6.0));
        assert_eq!(sum.scale, mat4_identity().map(|r| r.map(|v| v * 4.0)));
        assert_eq!(sum.scale_weight, 4.0);
        assert_eq!(sum.quat_weight, 6.0);
        sum += DualQuaternion::non_uniform(
            Quaternion::new(1.0, 0.0, 0.0, 0.0),
            Quaternion::new(1.0, 0.0, 0.0, 0.0), mat4_identity()) * 3.0;
        assert_eq!(sum.quat, Quaternion::new(7.0, 0.0, 2.0, 0.0));
        assert_eq!(sum.trans, Quaternion::new(7.0, 6.0, 4.0, 6.0));
        assert_eq!(sum.scale, mat4_identity().map(|r| r.map(|v| v * 7.0)));
        assert_eq!(sum.scale_weight, 7.0);
        assert_eq!(sum.quat_weight, 9.0);
    }
    #[test] fn quaternion_default_constructor() {
        let q = Quaternion::default();
        assert_eq!(q.to_array(), [0.0; 4]);
    }
    #[test] fn quaternion_static_constructor() {
        assert_eq!(Quaternion::identity().to_array(), [1.0, 0.0, 0.0, 0.0]);
    }
    #[test] fn quaternion_vector_constructor() {
        assert_eq!(Quaternion::new(1.0, 2.0, 3.0, 4.0).to_array(), [1.0, 2.0, 3.0, 4.0]);
    }
    #[test] fn quaternion_product() {
        let q1 = Quaternion::new(1.0, 2.0, 3.0, 4.0);
        let q2 = Quaternion::new(3.0, 4.0, 5.0, 6.0);
        assert_eq!((q1 * q2).to_array(), [-44.0, 8.0, 18.0, 16.0]);
        assert_eq!((q1 * 4.0).to_array(), [4.0, 8.0, 12.0, 16.0]);
    }
    #[test] fn quaternion_unary_minus() {
        assert_eq!((-Quaternion::new(1.0, 2.0, 3.0, 4.0)).to_array(), [-1.0, -2.0, -3.0, -4.0]);
    }
    #[test] fn quaternion_expmap() {
        let q = Quaternion::new(0.927091, 0.211322, -0.124857, 0.283295);
        let expmap = q.normalized().expmap();
        near3(expmap, [0.433225, -0.255966, 0.580774], 1e-4);
        near4(Quaternion::from_expmap(expmap).to_array(), q.to_array(), 1e-4);
    }
    #[test] fn quaternion_twist_swing() {
        let q = Quaternion::new(0.927091, 0.211322, -0.124857, 0.283295);
        near(q.twist_angle(Axis::X), 0.448224, 1e-4);
        near(q.twist_angle(Axis::Y), -0.267741, 1e-4);
        near(q.twist_angle(Axis::Z), 0.593126, 1e-4);
        near4(q.twist(Axis::X).to_array(), [0.974992, 0.222241, 0.0, 0.0], 1e-4);
        near4(q.twist(Axis::Y).to_array(), [0.991053, 0.0, -0.133471, 0.0], 1e-4);
        near4(q.twist(Axis::Z).to_array(), [0.956347, 0.0, 0.0, 0.292235], 1e-4);
        near4(q.swing(Axis::X).to_array(), [0.950871, 0.0, -0.184694, 0.248462], 1e-4);
        near4(q.swing(Axis::Y).to_array(), [0.935461, 0.17162, 0.0, 0.308966], 1e-4);
        near4(q.swing(Axis::Z).to_array(), [0.969409, 0.238585, -0.0576509, 0.0], 1e-4);
        near4((q.swing(Axis::Z) * q.twist(Axis::Z)).to_array(), q.to_array(), 1e-4);
    }
    #[test] fn angle_methods() {
        let pi = std::f32::consts::PI;
        near(AngleRadian(pi * -2.5).wrapped().0, -pi * 0.5, 1e-4);
        near(AngleRadian(pi * -1.5).wrapped().0, pi * 0.5, 1e-4);
        near(AngleRadian(pi * -0.5).wrapped().0, -pi * 0.5, 1e-4);
        near(AngleRadian(pi * 0.5).wrapped().0, pi * 0.5, 1e-4);
        near(AngleRadian(pi * 2.0).wrapped().0, 0.0, 1e-4);
        near(AngleRadian(pi * 2.5).wrapped().0, pi * 0.5, 1e-4);
        near(AngleRadian(pi * 1.5).wrapped().0, pi * -0.5, 1e-4);
        near(AngleRadian(pi * 0.5).wrapped_around(-pi).0, -pi * 1.5, 1e-4);
        near(AngleRadian(pi).wrapped_around(pi * 0.5).0, pi, 1e-4);
    }
    #[test] fn angle_fraction() {
        let pi = AngleFraction::pi();
        let tau = AngleFraction::tau();
        assert_eq!(AngleFraction::identity().radian(), 0.0);
        assert_eq!(pi.radian(), std::f32::consts::PI);
        assert_eq!(tau.radian(), std::f32::consts::PI * 2.0);
        assert_eq!((pi / 5 + pi * 4 / 5).radian(), std::f32::consts::PI);
        assert_eq!((pi * 2 / 3).radian(),
                   (std::f64::consts::PI * 2.0 / 3.0) as f32);
        assert_eq!((pi * 2 / 3).cos(), (pi * 2 + pi * 2 / 3).cos());
        assert_eq!((pi * 3 / 2).sin(), -1.0);
        assert_eq!((pi * 1574051 / 2).sin(), -1.0);
        assert_eq!((-pi * 4 / 2).wrapped(), pi * 0 / 2);
        assert_eq!((-pi * 3 / 2).wrapped(), pi / 2);
        assert_eq!((-pi * 2 / 2).wrapped(), -pi);
        assert_eq!((-pi / 2).wrapped(), -pi / 2);
        assert_eq!((pi * 0 / 2).wrapped(), pi * 0 / 2);
        assert_eq!((pi / 2).wrapped(), pi / 2);
        assert_eq!((pi * 2 / 2).wrapped(), pi);
        assert_eq!((pi * 3 / 2).wrapped(), -pi / 2);
        assert_eq!((pi * 4 / 2).wrapped(), pi * 0 / 2);
        for i in 0..=4 {
            assert_eq!((pi * i / 2).wrapped_around(pi), pi * i / 2);
        }
        for i in 0..32i64 {
            let angle = AngleCartesian::from_fraction(pi * i / 16);
            near(angle.cos(), (std::f32::consts::PI * i as f32 / 16.0).cos(), 1e-6);
            near(angle.sin(), (std::f32::consts::PI * i as f32 / 16.0).sin(), 1e-6);
            let opposite = AngleCartesian::from_fraction(pi + pi * i / 16);
            assert_eq!(angle.cos(), -opposite.cos());
            assert_eq!(angle.sin(), -opposite.sin());
            let phase = AngleCartesian::from_fraction(pi / 2 + pi * i / 16);
            assert_eq!(angle.cos(), phase.sin());
            assert_eq!(angle.sin(), -phase.cos());
            let per = AngleCartesian::from_fraction(tau + pi * i / 16);
            assert_eq!(angle.cos(), per.cos());
            assert_eq!(angle.sin(), per.sin());
        }
        let cart = |f: AngleFraction| AngleCartesian::from_fraction(f);
        assert_eq!(cart(pi * 0 / 2).cos(), 1.0);
        assert_eq!(cart(pi / 2).cos(), 0.0);
        assert_eq!(cart(pi).cos(), -1.0);
        assert_eq!(cart(pi * 3 / 2).cos(), 0.0);
        assert_eq!(cart(pi * 4 / 2).cos(), 1.0);
        assert_eq!(cart(pi * 0 / 2).sin(), 0.0);
        assert_eq!(cart(pi / 2).sin(), 1.0);
        assert_eq!(cart(pi).sin(), 0.0);
        assert_eq!(cart(pi * 3 / 2).sin(), -1.0);
        assert_eq!(cart(pi * 4 / 2).sin(), 0.0);
        let s = std::f32::consts::FRAC_1_SQRT_2;
        assert_eq!(cart(pi / 4).cos(), s);
        assert_eq!(cart(pi * 3 / 4).cos(), -s);
        assert_eq!(cart(-pi / 4).cos(), s);
        assert_eq!(cart(-pi * 3 / 4).cos(), -s);
        assert_eq!(cart(pi / 4).sin(), s);
        assert_eq!(cart(pi * 3 / 4).sin(), s);
        assert_eq!(cart(-pi / 4).sin(), -s);
        assert_eq!(cart(-pi * 3 / 4).sin(), -s);
    }
    #[test] fn type_conversion() {
        let quaternion = Quaternion::new(0.927091, 0.211322, -0.124857, 0.283295);
        let euler_xyz = Euler3::new([
            AngleRadian::from_degree(20.0559).0,
            AngleRadian::from_degree(-20.5632).0,
            AngleRadian::from_degree(30.3091).0,
        ], EulerOrder::XYZ);
        let axis_angle = AxisAngle {
            axis: normalize3([0.563771, -0.333098, 0.755783]),
            angle: AngleRadian::from_degree(44.0284).0,
        };
        near4(euler_to_quaternion(euler_xyz).to_array(), quaternion.to_array(), 1e-4);
        near3(euler_to_axis_angle(euler_xyz).axis, axis_angle.axis, 1e-4);
        near(euler_to_axis_angle(euler_xyz).angle, axis_angle.angle, 1e-4);
        near3(quaternion_to_euler(quaternion, EulerOrder::XYZ).xyz, euler_xyz.xyz, 1e-4);
        near3(quaternion_to_axis_angle(quaternion).axis, axis_angle.axis, 1e-4);
        near(quaternion_to_axis_angle(quaternion).angle, axis_angle.angle, 1e-4);
        near3(axis_angle_to_euler(axis_angle, EulerOrder::XYZ).xyz, euler_xyz.xyz, 1e-4);
        near4(axis_angle_to_quaternion(axis_angle).to_array(), quaternion.to_array(), 1e-4);
    }
    #[test] fn euler3_conversion() {
        let xyz = [0.350041f32, -0.358896, 0.528994];
        let orders = [EulerOrder::XYZ, EulerOrder::XZY, EulerOrder::YXZ,
                      EulerOrder::YZX, EulerOrder::ZXY, EulerOrder::ZYX];
        let quats = [
            Quaternion::new(0.927091, 0.211322, -0.124857, 0.283295),
            Quaternion::new(0.943341, 0.119427, -0.124857, 0.283295),
            Quaternion::new(0.943341, 0.211322, -0.124857, 0.223297),
            Quaternion::new(0.927091, 0.211322, -0.214438, 0.223297),
            Quaternion::new(0.927091, 0.119427, -0.214438, 0.283295),
            Quaternion::new(0.943341, 0.119427, -0.214438, 0.223297),
        ];
        // Expected matrices are transpose(listed) upstream.
        let listed: [Mat3; 6] = [
            [[0.80831, -0.57805, -0.111775], [0.47251, 0.750174, -0.462572], [0.35124, 0.321087, 0.879508]],
            [[0.80831, -0.56431, -0.167899], [0.504665, 0.810963, -0.296063], [0.303231, 0.154577, 0.940296]],
            [[0.869098, -0.474061, -0.14119], [0.368521, 0.810963, -0.454458], [0.329941, 0.342937, 0.879508]],
            [[0.80831, -0.504665, -0.303231], [0.323403, 0.810963, -0.487596], [0.491982, 0.296063, 0.818719]],
            [[0.747521, -0.576499, -0.329941], [0.474061, 0.810963, -0.342937], [0.465272, 0.0999405, 0.879508]],
            [[0.80831, -0.47251, -0.35124], [0.370072, 0.871751, -0.321087], [0.457911, 0.129553, 0.879508]],
        ];
        let axis_angles = [
            AxisAngle { axis: normalize3([0.563771, -0.333098, 0.755783]), angle: 0.76844 },
            AxisAngle { axis: normalize3([0.359907, -0.376274, 0.853747]), angle: 0.676476 },
            AxisAngle { axis: normalize3([0.636846, -0.376274, 0.672937]), angle: 0.676476 },
            AxisAngle { axis: normalize3([0.563771, -0.572084, 0.59572]), angle: 0.76844 },
            AxisAngle { axis: normalize3([0.318609, -0.572084, 0.755783]), angle: 0.76844 },
            AxisAngle { axis: normalize3([0.359907, -0.646237, 0.672937]), angle: 0.676476 },
        ];
        for idx in 0..6 {
            let order = orders[idx];
            let euler = Euler3::new(xyz, order);
            near4(euler_to_quaternion(euler).to_array(), quats[idx].to_array(), 1e-4);
            near3(quaternion_to_euler(quats[idx], order).xyz, xyz, 1e-4);
            let mat = euler_to_mat3(euler);
            for i in 0..3 {
                for j in 0..3 { near(mat[i][j], listed[idx][j][i], 1e-4); }
            }
            let listed_mat = listed[idx];
            let transposed = [
                [listed_mat[0][0], listed_mat[1][0], listed_mat[2][0]],
                [listed_mat[0][1], listed_mat[1][1], listed_mat[2][1]],
                [listed_mat[0][2], listed_mat[1][2], listed_mat[2][2]],
            ];
            near3(mat3_to_euler(transposed, order).xyz, xyz, 1e-4);
            near3(euler_to_axis_angle(euler).axis, axis_angles[idx].axis, 1e-4);
            near(euler_to_axis_angle(euler).angle, axis_angles[idx].angle, 1e-4);
            near3(axis_angle_to_euler(axis_angles[idx], order).xyz, xyz, 1e-4);
        }
    }
    #[test] fn angle_sin_cos_operators() {
        let pi = std::f32::consts::PI;
        let cart = AngleCartesian::from_radian;
        near((cart(pi / 2.0) + cart(pi)).radian(),
             AngleRadian(pi / 2.0 + pi).wrapped().0, 1e-4);
        near((cart(pi / 2.0) - cart(pi)).radian(),
             AngleRadian(pi / 2.0 - pi).wrapped().0, 1e-4);
        near((-cart(pi / 2.0)).radian(), AngleRadian(-pi / 2.0).0, 1e-4);
        near((cart(pi / 4.0) * 2).radian(), AngleRadian(pi / 4.0 * 2.0).0, 1e-4);
        near((cart(pi / 4.0) * 3).radian(), AngleRadian(pi / 4.0 * 3.0).0, 1e-4);
        near((cart(-pi / 4.0) * 2).radian(), AngleRadian(-pi / 4.0 * 2.0).0, 1e-4);
        near((cart(-pi / 4.0) * 3).radian(), AngleRadian(-pi / 4.0 * 3.0).0, 1e-4);
        near((cart(pi / 4.0) / 2).radian(), AngleRadian(pi / 4.0 / 2.0).0, 1e-4);
        near((cart(-pi / 4.0) / 2).radian(), AngleRadian(-pi / 4.0 / 2.0).0, 1e-4);
    }
}
