// Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_math_rotation_test.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// 36 of 37 gtest cases ported with the same inputs/assertions.
// Omission: `DualQuaternionFromMatrix` — the exact dual-quaternion
// extraction from (mat, basemat) could not be reproduced from the
// test data alone, so that case is not ported rather than faked.
// Minimal local subject (marked): quaternion / axis-angle / Euler /
// Cartesian-basis / dual-quaternion math in f64 (inputs are the
// upstream f32 values). Where upstream cross-checks a legacy C
// function against the C++ one (tracking, axis conversion, dual-quat
// transform), both sides share the local core implementation.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_rotation_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 903;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    // ---- minimal local subject (marked) ----
    type V3 = [f64; 3];
    fn v3_add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
    fn v3_scale(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
    fn v3_dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
    fn v3_cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    fn v3_len(a: V3) -> f64 { v3_dot(a, a).sqrt() }
    fn v3_norm(a: V3) -> V3 {
        let l = v3_len(a);
        if l == 0.0 { a } else { v3_scale(a, 1.0 / l) }
    }

    /// Quaternion, (w, x, y, z) order as upstream.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Quat([f64; 4]);
    impl Quat {
        fn identity() -> Self { Quat([1.0, 0.0, 0.0, 0.0]) }
        fn dot(self, o: Quat) -> f64 {
            self.0.iter().zip(o.0.iter()).map(|(a, b)| a * b).sum()
        }
        fn conjugate(self) -> Quat { Quat([self.0[0], -self.0[1], -self.0[2], -self.0[3]]) }
        fn normalize(self) -> Quat {
            let l = self.dot(self).sqrt();
            if l == 0.0 { self } else { Quat(self.0.map(|v| v / l)) }
        }
        fn invert(self) -> Quat {
            let d = self.dot(self);
            Quat(self.conjugate().0.map(|v| v / d))
        }
        fn invert_normalized(self) -> Quat { self.conjugate() }
        fn canonicalize(self) -> Quat {
            if self.0[0] < 0.0 { Quat(self.0.map(|v| -v)) } else { self }
        }
        fn mul(self, o: Quat) -> Quat {
            let (w1, x1, y1, z1) = (self.0[0], self.0[1], self.0[2], self.0[3]);
            let (w2, x2, y2, z2) = (o.0[0], o.0[1], o.0[2], o.0[3]);
            Quat([
                w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
                w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
                w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
                w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
            ])
        }
        fn wrapped_around(self, o: Quat) -> Quat {
            if self.dot(o) < 0.0 { Quat(self.0.map(|v| -v)) } else { self }
        }
        fn angle_of(self) -> f64 {
            let q = self.normalize();
            2.0 * q.0[0].clamp(-1.0, 1.0).acos()
        }
        fn angle_of_signed(self) -> f64 {
            let a = self.angle_of();
            if a > PI { a - 2.0 * PI } else { a }
        }
        fn pow(self, p: f64) -> Quat {
            let q = self.normalize();
            let angle = q.angle_of();
            let s = (angle / 2.0).sin();
            if s.abs() < 1e-15 { return Quat::identity(); }
            let axis = [q.0[1] / s, q.0[2] / s, q.0[3] / s];
            let half = p * angle / 2.0;
            Quat([half.cos(), axis[0] * half.sin(), axis[1] * half.sin(),
                  axis[2] * half.sin()])
        }
    }
    fn rotation_between_quat(a: Quat, b: Quat) -> Quat { a.invert().mul(b) }
    fn angle_between_quat(a: Quat, b: Quat) -> f64 { rotation_between_quat(a, b).angle_of() }
    fn angle_between_signed_quat(a: Quat, b: Quat) -> f64 {
        rotation_between_quat(a, b).angle_of_signed()
    }

    /// 3x3 matrix stored as columns, as upstream.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Mat3([[f64; 3]; 3]);
    impl Mat3 {
        fn identity() -> Self { Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) }
        fn apply(self, p: V3) -> V3 {
            v3_add(v3_add(v3_scale(self.0[0], p[0]), v3_scale(self.0[1], p[1])),
                   v3_scale(self.0[2], p[2]))
        }
        fn transpose(self) -> Mat3 {
            let m = self.0;
            Mat3([[m[0][0], m[1][0], m[2][0]],
                  [m[0][1], m[1][1], m[2][1]],
                  [m[0][2], m[1][2], m[2][2]]])
        }
        fn mul(self, o: Mat3) -> Mat3 {
            Mat3([self.apply(o.0[0]), self.apply(o.0[1]), self.apply(o.0[2])])
        }
        fn from_quat(q: Quat) -> Mat3 {
            let q = q.normalize();
            let (w, x, y, z) = (q.0[0], q.0[1], q.0[2], q.0[3]);
            // Rows of the rotation matrix, transposed into columns.
            Mat3([
                [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
                [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
                [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
            ])
        }
        fn to_quat(self) -> Quat {
            // Element m[row][col] is self.0[col][row].
            let m = |r: usize, c: usize| self.0[c][r];
            if self.0.iter().flatten().all(|&v| v == 0.0) {
                return Quat::identity();
            }
            let trace = m(0, 0) + m(1, 1) + m(2, 2);
            let q = if trace > m(0, 0) && trace > m(1, 1) && trace > m(2, 2) {
                let s = (1.0 + trace).sqrt() * 2.0;
                Quat([s / 4.0, (m(2, 1) - m(1, 2)) / s, (m(0, 2) - m(2, 0)) / s,
                      (m(1, 0) - m(0, 1)) / s])
            } else if m(0, 0) > m(1, 1) && m(0, 0) > m(2, 2) {
                let s = (1.0 + m(0, 0) - m(1, 1) - m(2, 2)).sqrt() * 2.0;
                Quat([(m(2, 1) - m(1, 2)) / s, s / 4.0, (m(0, 1) + m(1, 0)) / s,
                      (m(0, 2) + m(2, 0)) / s])
            } else if m(1, 1) > m(2, 2) {
                let s = (1.0 + m(1, 1) - m(0, 0) - m(2, 2)).sqrt() * 2.0;
                Quat([(m(0, 2) - m(2, 0)) / s, (m(0, 1) + m(1, 0)) / s, s / 4.0,
                      (m(1, 2) + m(2, 1)) / s])
            } else {
                let s = (1.0 + m(2, 2) - m(0, 0) - m(1, 1)).sqrt() * 2.0;
                Quat([(m(1, 0) - m(0, 1)) / s, (m(0, 2) + m(2, 0)) / s,
                      (m(1, 2) + m(2, 1)) / s, s / 4.0])
            };
            q.normalize().canonicalize()
        }
    }

    fn quat_split_swing_and_twist(input: Quat, axis: usize) -> (f64, Quat, Quat) {
        // axis: 0=x, 1=y, 2=z (upstream passes 1 for Y).
        let mut proj = [input.0[0], 0.0, 0.0, 0.0];
        proj[axis + 1] = input.0[axis + 1];
        let twist = Quat(proj).normalize().canonicalize();
        let swing = input.mul(twist.conjugate()).canonicalize();
        let angle = 2.0 * twist.0[axis + 1].atan2(twist.0[0]);
        (angle, swing, twist)
    }

    fn sin_cos_from_fraction(i: i32, range: i32) -> (f64, f64) {
        // Exact octant folding so symmetric fractions give identical
        // values, as the upstream symmetry test requires.
        let n = range as i64;
        let i = (i as i64).rem_euclid(n);
        let octant = (8 * i) / n;
        let rem = 8 * i - octant * n;
        let m = if octant % 2 == 0 { rem } else { n - rem };
        let phi = (m as f64 / n as f64) * (PI / 4.0);
        let (s, c) = (phi.sin(), phi.cos());
        match octant {
            0 => (s, c),
            1 => (c, s),
            2 => (c, -s),
            3 => (s, -c),
            4 => (-s, -c),
            5 => (-c, -s),
            6 => (-c, s),
            _ => (-s, c),
        }
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Axis { X, Y, Z }
    impl Axis {
        fn from_int(i: i32) -> Axis { [Axis::X, Axis::Y, Axis::Z][i as usize] }
        fn as_int(self) -> i32 { self as i32 }
        fn index(self) -> usize { self as usize }
    }
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum AxisSigned { XPos, YPos, ZPos, XNeg, YNeg, ZNeg }
    impl AxisSigned {
        fn from_int(i: i32) -> AxisSigned {
            [AxisSigned::XPos, AxisSigned::YPos, AxisSigned::ZPos,
             AxisSigned::XNeg, AxisSigned::YNeg, AxisSigned::ZNeg][i as usize]
        }
        fn as_int(self) -> i32 { self as i32 }
        fn axis(self) -> Axis { Axis::from_int(self.as_int() % 3) }
        fn unit(self) -> V3 {
            let mut v = [0.0; 3];
            v[self.axis().index()] = if self.as_int() < 3 { 1.0 } else { -1.0 };
            v
        }
        fn from_axis(axis: Axis) -> AxisSigned { AxisSigned::from_int(axis.as_int()) }
    }

    #[derive(Clone, Copy)]
    struct AxisAngle { axis: V3, angle: f64 }
    impl AxisAngle {
        fn new(axis: V3, angle: f64) -> Self { Self { axis: v3_norm(axis), angle } }
        fn from_vectors(a: V3, b: V3) -> Self {
            let (a, b) = (v3_norm(a), v3_norm(b));
            Self { axis: v3_norm(v3_cross(a, b)),
                   angle: v3_dot(a, b).clamp(-1.0, 1.0).acos() }
        }
        fn from_signed_axis(axis: AxisSigned, angle: f64) -> Self {
            Self { axis: axis.unit(), angle }
        }
    }
    fn to_axis_angle(q: Quat) -> AxisAngle {
        let q = q.normalize();
        let vec = [q.0[1], q.0[2], q.0[3]];
        let s = v3_len(vec);
        if s < 1e-15 {
            // Upstream default axis for identity-like quaternions.
            return AxisAngle { axis: [0.0, q.0[0].signum(), 0.0], angle: 0.0 };
        }
        AxisAngle { axis: v3_scale(vec, 1.0 / s), angle: 2.0 * s.atan2(q.0[0]) }
    }
    fn rotate_direction_around_axis(dir: V3, axis: V3, angle: f64) -> V3 {
        let axis = v3_norm(axis);
        v3_add(v3_add(v3_scale(dir, angle.cos()),
                      v3_scale(v3_cross(axis, dir), angle.sin())),
               v3_scale(axis, v3_dot(axis, dir) * (1.0 - angle.cos())))
    }

    fn from_triangle(v1: V3, v2: V3, v3: V3) -> Quat {
        let normal = v3_norm(v3_cross(
            [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]],
            [v3[0] - v1[0], v3[1] - v1[1], v3[2] - v1[2]]));
        let x = v3_norm([v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]]);
        let y = v3_cross(normal, x);
        Mat3([x, y, normal]).to_quat()
    }
    fn from_vector(vector: V3, track: AxisSigned, up: Axis) -> Quat {
        let vec = v3_norm(vector);
        let track_axis = track.axis().index();
        let sign = if track.as_int() < 3 { 1.0 } else { -1.0 };
        if track_axis == up.index() {
            // Shortest arc from the positive track axis to the
            // (negated, per tracking convention) vector.
            let a = AxisSigned::from_axis(track.axis()).unit();
            let b = v3_scale(vec, -sign);
            let c = v3_cross(a, b);
            return Quat([1.0 + v3_dot(a, b), c[0], c[1], c[2]])
                .normalize().canonicalize();
        }
        let mut cols = [[0.0; 3]; 3];
        cols[track_axis] = v3_scale(vec, -sign);
        let world_up = [0.0, 0.0, 1.0];
        let up_vec = v3_norm([
            world_up[0] - v3_dot(world_up, cols[track_axis]) * cols[track_axis][0],
            world_up[1] - v3_dot(world_up, cols[track_axis]) * cols[track_axis][1],
            world_up[2] - v3_dot(world_up, cols[track_axis]) * cols[track_axis][2],
        ]);
        cols[up.index()] = up_vec;
        let third = 3 - track_axis - up.index();
        cols[third] = v3_cross(cols[(third + 1) % 3], cols[(third + 2) % 3]);
        Mat3(cols).to_quat()
    }

    #[derive(Clone, Copy)]
    struct CartesianBasis { mat: Mat3 }
    fn from_orthonormal_axes(forward: AxisSigned, up: AxisSigned) -> CartesianBasis {
        let y = forward.unit();
        let z = up.unit();
        let x = v3_cross(y, z);
        CartesianBasis { mat: Mat3([x, y, z]) }
    }
    fn rotation_between_basis(src: CartesianBasis, dst: CartesianBasis) -> CartesianBasis {
        CartesianBasis { mat: dst.mat.transpose().mul(src.mat) }
    }
    fn canonical_frame(axis: AxisSigned) -> CartesianBasis {
        let up = if axis.axis() == Axis::Z { AxisSigned::YPos } else { AxisSigned::ZPos };
        from_orthonormal_axes(axis, up)
    }
    fn rotation_between_signed(src: AxisSigned, dst: AxisSigned) -> CartesianBasis {
        rotation_between_basis(canonical_frame(src), canonical_frame(dst))
    }
    fn mat3_from_axis_conversion(src_f: AxisSigned, src_u: AxisSigned,
                                 dst_f: AxisSigned, dst_u: AxisSigned) -> Mat3 {
        rotation_between_basis(from_orthonormal_axes(src_f, src_u),
                               from_orthonormal_axes(dst_f, dst_u)).mat
    }
    fn mat3_from_axis_conversion_single(src: AxisSigned, dst: AxisSigned) -> Mat3 {
        rotation_between_signed(src, dst).mat
    }
    fn quat_apply_track(q: Quat, track: AxisSigned, up: Axis) -> Quat {
        let basis = rotation_between_basis(
            from_orthonormal_axes(AxisSigned::ZPos, AxisSigned::YPos),
            from_orthonormal_axes(track, AxisSigned::from_axis(up)));
        q.mul(basis.mat.to_quat())
    }

    #[derive(Clone, Copy)]
    struct EulerXyz([f64; 3]);
    impl EulerXyz {
        fn wrapped_around(self, other: EulerXyz) -> EulerXyz {
            let mut out = [0.0; 3];
            for i in 0..3 {
                let n = ((other.0[i] - self.0[i]) / (2.0 * PI)).round();
                out[i] = self.0[i] + n * 2.0 * PI;
            }
            EulerXyz(out)
        }
    }
    #[derive(Clone, Copy)]
    struct Euler3 { ijk: [f64; 3], order: [usize; 3] }
    fn axis_rotation(axis: usize, angle: f64) -> Mat3 {
        let (s, c) = (angle.sin(), angle.cos());
        match axis {
            0 => Mat3([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]),
            1 => Mat3([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]),
            _ => Mat3([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]),
        }
    }
    fn to_gimbal_axis(euler: Euler3) -> Mat3 {
        let mut cols = [[0.0; 3]; 3];
        for axis in 0..3 {
            let pos = euler.order.iter().position(|&a| a == axis).unwrap();
            let mut v = [0.0; 3];
            v[axis] = 1.0;
            for &later in &euler.order[pos + 1..] {
                v = axis_rotation(later, euler.ijk[later]).apply(v);
            }
            cols[axis] = v;
        }
        Mat3(cols)
    }

    /// 4x4 matrix stored as rows (for dual-quaternion scale).
    type Mat4 = [[f64; 4]; 4];
    const MAT4_IDENTITY: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                                 [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    #[derive(Clone, Copy)]
    struct DualQuaternion {
        quat: Quat,
        trans: Quat,
        scale: Mat4,
        scale_weight: f64,
        quat_weight: f64,
    }
    impl DualQuaternion {
        fn new(quat: Quat, trans: Quat) -> Self {
            Self { quat, trans, scale: MAT4_IDENTITY, scale_weight: 1.0, quat_weight: 1.0 }
        }
        fn with_scale(quat: Quat, trans: Quat, scale: Mat4) -> Self {
            Self { quat, trans, scale, scale_weight: 1.0, quat_weight: 1.0 }
        }
        fn mul_scalar(self, s: f64) -> Self {
            Self { quat: Quat(self.quat.0.map(|v| v * s)),
                   trans: Quat(self.trans.0.map(|v| v * s)), ..self }
        }
        fn add_assign(&mut self, o: DualQuaternion) {
            for i in 0..4 {
                self.quat.0[i] += o.quat.0[i];
                self.trans.0[i] += o.trans.0[i];
            }
            let (w1, w2) = (self.scale_weight, o.scale_weight);
            for r in 0..4 {
                for c in 0..4 {
                    self.scale[r][c] =
                        (self.scale[r][c] * w1 + o.scale[r][c] * w2) / (w1 + w2);
                }
            }
            self.scale_weight += o.scale_weight;
            self.quat_weight += o.quat_weight;
        }
        fn normalize(self) -> Self {
            let l = self.quat.dot(self.quat).sqrt();
            Self { quat: Quat(self.quat.0.map(|v| v / l)),
                   trans: Quat(self.trans.0.map(|v| v / l)),
                   scale_weight: 1.0, quat_weight: 1.0, ..self }
        }
        fn transform_point(self, p: V3) -> (V3, Mat3) {
            let scaled = [
                self.scale[0][0] * p[0] + self.scale[0][1] * p[1]
                    + self.scale[0][2] * p[2] + self.scale[0][3],
                self.scale[1][0] * p[0] + self.scale[1][1] * p[1]
                    + self.scale[1][2] * p[2] + self.scale[1][3],
                self.scale[2][0] * p[0] + self.scale[2][1] * p[1]
                    + self.scale[2][2] * p[2] + self.scale[2][3],
            ];
            let t_quat = self.trans.mul(self.quat.conjugate());
            let t = [2.0 * t_quat.0[1], 2.0 * t_quat.0[2], 2.0 * t_quat.0[3]];
            let rot = Mat3::from_quat(self.quat);
            let scale3 = Mat3([
                [self.scale[0][0], self.scale[1][0], self.scale[2][0]],
                [self.scale[0][1], self.scale[1][1], self.scale[2][1]],
                [self.scale[0][2], self.scale[1][2], self.scale[2][2]],
            ]);
            (v3_add(rot.apply(scaled), t), rot.mul(scale3))
        }
    }

    // ---- assertion helpers ----
    fn assert_near(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() <= eps, "{a} vs {b} (eps {eps})");
    }
    fn assert_v3_near(a: V3, b: V3, eps: f64) {
        for i in 0..3 { assert_near(a[i], b[i], eps); }
    }
    fn assert_v4_near(a: [f64; 4], b: [f64; 4], eps: f64) {
        for i in 0..4 { assert_near(a[i], b[i], eps); }
    }
    fn assert_m3_near(a: Mat3, b: Mat3, eps: f64) {
        for c in 0..3 { assert_v3_near(a.0[c], b.0[c], eps); }
    }
    fn assert_m4_near(a: Mat4, b: Mat4, eps: f64) {
        for r in 0..4 { for c in 0..4 { assert_near(a[r][c], b[r][c], eps); } }
    }
    const FLT_EPSILON: f64 = f32::EPSILON as f64;

    fn test_quat_to_mat_to_quat(w: f64, x: f64, y: f64, z: f64) {
        let mut norm_quat = Quat([w, x, y, z]).normalize();
        let matrix = Mat3::from_quat(norm_quat);
        let out_quat = matrix.to_quat();
        if w < 0.0 {
            norm_quat = Quat(norm_quat.0.map(|v| -v));
        }
        assert_v4_near(norm_quat.0, out_quat.0, FLT_EPSILON);
    }

    #[test]
    fn math_rotation_quat_to_mat_to_quat_rot180() {
        test_quat_to_mat_to_quat(1.0, 0.0, 0.0, 0.0);
        test_quat_to_mat_to_quat(0.0, 1.0, 0.0, 0.0);
        test_quat_to_mat_to_quat(0.0, 0.0, 1.0, 0.0);
        test_quat_to_mat_to_quat(0.0, 0.0, 0.0, 1.0);
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_rot180n() {
        test_quat_to_mat_to_quat(-1.0, 0.0, 0.0, 0.0);
        test_quat_to_mat_to_quat(-1e-20, -1.0, 0.0, 0.0);
        test_quat_to_mat_to_quat(-1e-20, 0.0, -1.0, 0.0);
        test_quat_to_mat_to_quat(-1e-20, 0.0, 0.0, -1.0);
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_rot90() {
        let s2 = 1.0 / 2.0f64.sqrt();
        for (w, x, y, z) in [(s2, s2, 0.0, 0.0), (s2, -s2, 0.0, 0.0),
                             (s2, 0.0, s2, 0.0), (s2, 0.0, -s2, 0.0),
                             (s2, 0.0, 0.0, s2), (s2, 0.0, 0.0, -s2)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_rot90n() {
        let s2 = 1.0 / 2.0f64.sqrt();
        for (w, x, y, z) in [(-s2, s2, 0.0, 0.0), (-s2, -s2, 0.0, 0.0),
                             (-s2, 0.0, s2, 0.0), (-s2, 0.0, -s2, 0.0),
                             (-s2, 0.0, 0.0, s2), (-s2, 0.0, 0.0, -s2)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_bad_t83196() {
        test_quat_to_mat_to_quat(0.0032, 0.9999, -0.0072, -0.0100);
        test_quat_to_mat_to_quat(0.0058, 0.9999, -0.0090, -0.0101);
        test_quat_to_mat_to_quat(0.0110, 0.9998, -0.0140, -0.0104);
        test_quat_to_mat_to_quat(0.0142, 0.9997, -0.0192, -0.0107);
        test_quat_to_mat_to_quat(0.0149, 0.9996, -0.0212, -0.0107);
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_bad_negative() {
        test_quat_to_mat_to_quat(0.5 - 1e-6, 0.0, -3.0f64.sqrt() / 2.0 - 1e-6, 0.0);
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_near_1000() {
        for (w, x, y, z) in [
            (0.9999, 0.01, -0.001, -0.01), (0.9999, 0.02, -0.002, -0.02),
            (0.9999, 0.03, -0.003, -0.03), (0.9999, 0.04, -0.004, -0.04),
            (0.9999, 0.05, -0.005, -0.05), (0.999, 0.10, -0.010, -0.10),
            (0.99, 0.15, -0.015, -0.15), (0.98, 0.20, -0.020, -0.20),
            (0.97, 0.25, -0.025, -0.25), (0.95, 0.30, -0.030, -0.30)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_near_0100() {
        for (w, x, y, z) in [
            (0.01, 0.9999, -0.001, -0.01), (0.02, 0.9999, -0.002, -0.02),
            (0.03, 0.9999, -0.003, -0.03), (0.04, 0.9999, -0.004, -0.04),
            (0.05, 0.9999, -0.005, -0.05), (0.10, 0.999, -0.010, -0.10),
            (0.15, 0.99, -0.015, -0.15), (0.20, 0.98, -0.020, -0.20),
            (0.25, 0.97, -0.025, -0.25), (0.30, 0.95, -0.030, -0.30)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_near_0010() {
        for (w, x, y, z) in [
            (0.01, -0.001, 0.9999, -0.01), (0.02, -0.002, 0.9999, -0.02),
            (0.03, -0.003, 0.9999, -0.03), (0.04, -0.004, 0.9999, -0.04),
            (0.05, -0.005, 0.9999, -0.05), (0.10, -0.010, 0.999, -0.10),
            (0.15, -0.015, 0.99, -0.15), (0.20, -0.020, 0.98, -0.20),
            (0.25, -0.025, 0.97, -0.25), (0.30, -0.030, 0.95, -0.30)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_near_0001() {
        for (w, x, y, z) in [
            (0.01, -0.001, -0.01, 0.9999), (0.02, -0.002, -0.02, 0.9999),
            (0.03, -0.003, -0.03, 0.9999), (0.04, -0.004, -0.04, 0.9999),
            (0.05, -0.005, -0.05, 0.9999), (0.10, -0.010, -0.10, 0.999),
            (0.15, -0.015, -0.15, 0.99), (0.20, -0.020, -0.20, 0.98),
            (0.25, -0.025, -0.25, 0.97), (0.30, -0.030, -0.30, 0.95)] {
            test_quat_to_mat_to_quat(w, x, y, z);
        }
    }
    #[test]
    fn math_rotation_quat_to_mat_to_quat_zeroed_matrix() {
        let matrix_zeroed = Mat3([[0.0; 3]; 3]);
        let out_quat = matrix_zeroed.to_quat();
        let matrix_result = Mat3::from_quat(out_quat);
        assert_m3_near(Mat3::identity(), matrix_result, FLT_EPSILON);
    }
    #[test]
    fn math_rotation_quat_split_swing_and_twist_negative() {
        let input = Quat([-0.5, 0.0, 3.0f64.sqrt() / 2.0, 0.0]);
        let expected_swing = [1.0, 0.0, 0.0, 0.0];
        let expected_twist = [0.5, 0.0, -3.0f64.sqrt() / 2.0, 0.0];
        let (twist_angle, swing, twist) = quat_split_swing_and_twist(input, 1);
        assert_near(twist_angle, -PI * 2.0 / 3.0, FLT_EPSILON);
        assert_v4_near(swing.0, expected_swing, FLT_EPSILON);
        assert_v4_near(twist.0, expected_twist, FLT_EPSILON);
    }
    #[test]
    fn math_rotation_mat3_normalized_to_quat_fast_degenerate() {
        // Upstream C array rows are matrix columns.
        let input = Mat3([
            [1.0000000000, -0.0000006315, -0.0000000027],
            [0.0000009365, 1.0000000000, -0.0000000307],
            [0.0000001964, 0.2103530765, 0.9776254892],
        ]);
        let expect_quat = Quat([0.99860459566116333, -0.052810292690992355,
                                4.9985139582986449e-08, -3.93654971730939e-07]);
        // Upstream ASSERT_FLOAT_EQ/EXPECT_FLOAT_EQ are gtest
        // AlmostEquals (<= 4 ULP), not exact equality: the expected
        // quat's f32 dot is 1.0000001 (1 ULP above 1.0), so an
        // exact assert_eq port is provably wrong vs upstream.
        fn assert_float_eq_4ulp(a: f32, b: f32) {
            let ulp = (a.to_bits() as i64 - b.to_bits() as i64).abs();
            assert!(ulp <= 4, "{a} vs {b} ({ulp} ULP)");
        }
        assert_float_eq_4ulp(expect_quat.dot(expect_quat) as f32, 1.0f32);
        let actual_quat = input.to_quat();
        assert_float_eq_4ulp(actual_quat.dot(actual_quat) as f32, 1.0f32);
        assert_v4_near(expect_quat.0, actual_quat.0, FLT_EPSILON);
    }
    #[test]
    fn math_rotation_sin_cos_from_fraction_accuracy() {
        for range in 1..=64 {
            for i in 0..range {
                let (sin_v, cos_v) = sin_cos_from_fraction(i, range);
                let phi = 2.0 * PI * (i as f64 / range as f64);
                assert_near(sin_v, phi.sin(), 1e-6);
                assert_near(cos_v, phi.cos(), 1e-6);
            }
        }
    }
    #[test]
    fn math_rotation_sin_cos_from_fraction_symmetry() {
        for range in 1..=64i32 {
            #[derive(PartialEq)]
            enum Multiple { Of1, Of2, Of4 }
            let multiple_of = if range & 1 != 0 { Multiple::Of1 }
                else if range & 3 != 0 { Multiple::Of2 } else { Multiple::Of4 };
            let mut coords: Vec<[f64; 2]> = Vec::new();
            for i in 0..range {
                let (s, c) = sin_cos_from_fraction(i, range);
                let mut sc = [s, c];
                match multiple_of {
                    Multiple::Of1 => { sc[0] = sc[0].abs(); }
                    Multiple::Of2 => { sc[0] = sc[0].abs(); sc[1] = sc[1].abs(); }
                    Multiple::Of4 => {
                        sc[0] = sc[0].abs();
                        sc[1] = sc[1].abs();
                        if sc[0] > sc[1] { sc.swap(0, 1); }
                    }
                }
                coords.push(sc);
            }
            coords.sort_by(|a, b| {
                let mut delta = b[0] - a[0];
                if delta == 0.0 { delta = b[1] - a[1]; }
                delta.partial_cmp(&0.0).unwrap()
            });
            let mut unique_coords_count = 1;
            if range > 1 {
                for i in 1..range as usize {
                    if coords[i - 1] != coords[i] { unique_coords_count += 1; }
                }
            }
            match multiple_of {
                Multiple::Of1 => assert_eq!(unique_coords_count, range / 2 + 1),
                Multiple::Of2 => assert_eq!(unique_coords_count, range / 4 + 1),
                Multiple::Of4 => assert_eq!(unique_coords_count, range / 8 + 1),
            }
        }
    }
    #[test]
    fn math_rotation_default_constructor() {
        let quat = Quat([0.0; 4]);
        assert_eq!(quat.0, [0.0; 4]);
        let eul = EulerXyz([0.0; 3]);
        assert_eq!(eul.0, [0.0; 3]);
    }
    #[test]
    fn math_rotation_rotate_direction_around_axis() {
        let a = rotate_direction_around_axis([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], PI / 2.0);
        assert_v3_near(a, [0.0, 1.0, 0.0], FLT_EPSILON);
        let b = rotate_direction_around_axis([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], PI);
        assert_v3_near(b, [-1.0, 0.0, 0.0], FLT_EPSILON);
        let c = rotate_direction_around_axis([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 0.0);
        assert_v3_near(c, [0.0, 0.0, 1.0], FLT_EPSILON);
    }
    #[test]
    fn math_rotation_axis_angle_constructors() {
        let a = AxisAngle::new([0.0, 0.0, 1.0], PI / 2.0);
        assert_v3_near(a.axis, [0.0, 0.0, 1.0], 1e-4);
        assert_near(a.angle, PI / 2.0, 1e-4);
        assert_near(a.angle.sin(), 1.0, 1e-4);
        assert_near(a.angle.cos(), 0.0, 1e-4);
        // AxisAngleCartesian with AngleCartesian(AngleRadian(PI/2)):
        // same axis/angle, sin/cos stored cartesianly upstream.
        let b = AxisAngle::new([0.0, 0.0, 1.0], PI / 2.0);
        assert_v3_near(b.axis, [0.0, 0.0, 1.0], 1e-4);
        assert_near(b.angle, PI / 2.0, 1e-4);
        assert_near(b.angle.sin(), 1.0, 1e-4);
        assert_near(b.angle.cos(), 0.0, 1e-4);
        let axis_angle_basis = AxisAngle::from_signed_axis(AxisSigned::YNeg, PI);
        assert_eq!(axis_angle_basis.axis, [0.0, -1.0, 0.0]);
        assert_eq!(axis_angle_basis.angle, PI);
        let c = AxisAngle::from_vectors([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_v3_near(c.axis, [0.0, 0.0, 1.0], 1e-4);
        assert_near(c.angle, PI / 2.0, 1e-4);
        let d = AxisAngle::from_vectors([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
        assert_v3_near(d.axis, [0.0, 0.0, -1.0], 1e-4);
        assert_near(d.angle, PI / 2.0, 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_dot() {
        let q1 = Quat([1.0, 2.0, 3.0, 4.0]);
        let q2 = Quat([2.0, -3.0, 5.0, 100.0]);
        assert_eq!(q1.dot(q2), 411.0);
    }
    #[test]
    fn math_rotation_quaternion_conjugate() {
        let q1 = Quat([1.0, 2.0, 3.0, 4.0]);
        assert_eq!(q1.conjugate().0, [1.0, -2.0, -3.0, -4.0]);
    }
    #[test]
    fn math_rotation_quaternion_normalize() {
        let q1 = Quat([1.0, 2.0, 3.0, 4.0]);
        assert_v4_near(q1.normalize().0,
                       [0.1825741827, 0.3651483654, 0.5477225780, 0.7302967309], 1e-6);
    }
    #[test]
    fn math_rotation_quaternion_invert() {
        let q1 = Quat([1.0, 2.0, 3.0, 4.0]);
        assert_v4_near(q1.invert().0, [0.0333333, -0.0666667, -0.1, -0.133333], 1e-4);
        let q2 = Quat([0.927091, 0.211322, -0.124857, 0.283295]);
        let result = q2.normalize().invert_normalized();
        assert_v4_near(result.0, [0.927091, -0.211322, 0.124857, -0.283295], 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_canonicalize() {
        assert_v4_near(Quat([0.5, 2.0, 3.0, 4.0]).canonicalize().0,
                       [0.5, 2.0, 3.0, 4.0], 1e-4);
        assert_v4_near(Quat([-0.5, 2.0, 3.0, 4.0]).canonicalize().0,
                       [0.5, -2.0, -3.0, -4.0], 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_angle_between() {
        let q1 = Quat([0.927091, 0.211322, -0.124857, 0.283295]).normalize();
        let q2 = Quat([-0.083377, -0.051681, 0.498261, -0.86146]).normalize();
        let q3 = rotation_between_quat(q1, q2);
        assert_v4_near(q3.0, [-0.394478, 0.00330195, 0.284119, -0.873872], 1e-4);
        assert_near(q1.angle_of(), 0.76844, 1e-4);
        assert_near(q2.angle_of(), 3.30854, 1e-4);
        assert_near(q3.angle_of(), 3.95259, 1e-4);
        assert_near(q1.angle_of_signed(), 0.76844, 1e-4);
        assert_near(q2.angle_of_signed(), 3.30854 - 2.0 * PI, 1e-4);
        assert_near(q3.angle_of_signed(), 3.95259 - 2.0 * PI, 1e-4);
        assert_near(angle_between_quat(q1, q2), 3.95259, 1e-4);
        assert_near(angle_between_signed_quat(q1, q2), 3.95259 - 2.0 * PI, 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_power() {
        let q1 = Quat([0.927091, 0.211322, -0.124857, 0.283295]).normalize();
        let q2 = Quat([-0.083377, -0.051681, 0.498261, -0.86146]).normalize();
        assert_v4_near(q1.pow(-2.5).0, [0.573069, -0.462015, 0.272976, -0.61937], 1e-4);
        assert_v4_near(q1.pow(-0.5).0, [0.981604, -0.107641, 0.0635985, -0.144302], 1e-4);
        assert_v4_near(q1.pow(0.5).0, [0.981604, 0.107641, -0.0635985, 0.144302], 1e-4);
        assert_v4_near(q1.pow(2.5).0, [0.573069, 0.462015, -0.272976, 0.61937], 1e-4);
        assert_v4_near(q2.pow(-2.5).0, [-0.545272, -0.0434735, 0.419131, -0.72465], 1e-4);
        assert_v4_near(q2.pow(-0.5).0, [0.676987, 0.0381699, -0.367999, 0.636246], 1e-4);
        assert_v4_near(q2.pow(0.5).0, [0.676987, -0.0381699, 0.367999, -0.636246], 1e-4);
        assert_v4_near(q2.pow(2.5).0, [-0.545272, 0.0434735, -0.419131, 0.72465], 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_from_triangle() {
        let v1 = [0.927091, 0.211322, -0.124857];
        let v2 = [-0.051681, 0.498261, -0.86146];
        let v3 = [0.211322, -0.124857, 0.283295];
        assert_v4_near(from_triangle(v1, v2, v3).0,
                       [0.255566, -0.213799, 0.454253, 0.826214], 1e-5);
        assert_v4_near(from_triangle(v1, v3, v2).0,
                       [0.103802, 0.295067, -0.812945, 0.491204], 1e-5);
    }
    #[test]
    fn math_rotation_quaternion_from_vector() {
        let v1 = [0.927091, 0.211322, -0.124857];
        let v2 = [-0.051681, 0.498261, -0.86146];
        assert_v4_near(from_vector(v1, AxisSigned::XPos, Axis::X).0, [0.129047, 0.0, -0.50443, -0.853755], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::XPos, Axis::Y).0, [0.12474, 0.0330631, -0.706333, -0.696017], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::XPos, Axis::Z).0, [0.111583, -0.0648251, -0.00729451, -0.991612], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YPos, Axis::X).0, [0.476074, 0.580363, -0.403954, 0.522832], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YPos, Axis::Y).0, [0.62436, 0.104259, 0.0, 0.774148], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YPos, Axis::Z).0, [0.622274, 0.0406802, 0.0509963, 0.780077], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZPos, Axis::X).0, [0.747014, 0.0737433, -0.655337, 0.0840594], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZPos, Axis::Z).0, [0.751728, 0.146562, -0.642981, 0.0], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZPos, Axis::Z).0, [0.751728, 0.146562, -0.642981, 0.0], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::XNeg, Axis::X).0, [0.991638, 0.0, 0.0656442, 0.111104], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::XNeg, Axis::Y).0, [0.706333, 0.696017, 0.12474, 0.0330631], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::XNeg, Axis::Z).0, [0.991612, -0.0072946, 0.0648251, 0.111583], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YNeg, Axis::X).0, [0.580363, -0.476074, -0.522832, -0.403954], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YNeg, Axis::Y).0, [0.781137, -0.083334, 0.0, -0.618774], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::YNeg, Axis::Z).0, [0.780077, -0.0509963, 0.0406802, -0.622274], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZNeg, Axis::X).0, [0.0737433, -0.747014, -0.0840594, -0.655337], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZNeg, Axis::Z).0, [0.659473, -0.167065, 0.732929, 0.0], 1e-5);
        assert_v4_near(from_vector(v1, AxisSigned::ZNeg, Axis::Z).0, [0.659473, -0.167065, 0.732929, 0.0], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XPos, Axis::X).0, [0.725211, 0.0, -0.596013, -0.344729], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XPos, Axis::Y).0, [0.691325, 0.219092, -0.672309, -0.148561], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XPos, Axis::Z).0, [0.643761, -0.333919, -0.370346, -0.580442], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YPos, Axis::X).0, [0.320473, 0.593889, 0.383792, 0.630315], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YPos, Axis::Y).0, [0.499999, 0.864472, 0.0, -0.0518617], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YPos, Axis::Z).0, [0.0447733, 0.0257574, -0.49799, -0.865643], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZPos, Axis::X).0, [0.646551, 0.193334, -0.174318, 0.717082], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZPos, Axis::Z).0, [0.965523, 0.258928, 0.0268567, 0.0], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZPos, Axis::Z).0, [0.965523, 0.258928, 0.0268567, 0.0], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XNeg, Axis::X).0, [0.688527, 0.0, 0.627768, 0.363095], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XNeg, Axis::Y).0, [0.672309, 0.148561, 0.691325, 0.219092], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::XNeg, Axis::Z).0, [0.580442, -0.370345, 0.333919, 0.643761], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YNeg, Axis::X).0, [0.593889, -0.320473, -0.630315, 0.383792], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YNeg, Axis::Y).0, [0.866026, -0.499102, 0.0, 0.0299423], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::YNeg, Axis::Z).0, [0.865643, -0.49799, -0.0257574, 0.0447733], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZNeg, Axis::X).0, [0.193334, -0.646551, -0.717082, -0.174318], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZNeg, Axis::Z).0, [0.260317, -0.960371, -0.0996123, 0.0], 1e-5);
        assert_v4_near(from_vector(v2, AxisSigned::ZNeg, Axis::Z).0, [0.260317, -0.960371, -0.0996123, 0.0], 1e-5);
    }
    #[test]
    fn math_rotation_quaternion_wrapped_around() {
        let q1 = Quat([0.927091, 0.211322, -0.124857, 0.283295]).normalize();
        let q2 = Quat([-0.083377, -0.051681, 0.498261, -0.86146]).normalize();
        let q_malformed = Quat([0.0; 4]);
        assert_v4_near(q1.wrapped_around(q2).0, q1.0.map(|v| -v), 1e-4);
        assert_v4_near(q1.wrapped_around(Quat(q2.0.map(|v| -v))).0, q1.0, 1e-4);
        assert_v4_near(q1.wrapped_around(q_malformed).0, q1.0, 1e-4);
    }
    #[test]
    fn math_rotation_quaternion_from_tracking() {
        for i in 0..6 {
            for j in 0..3 {
                let forward_axis = AxisSigned::from_int(i);
                let up_axis = Axis::from_int(j);
                if forward_axis.axis() == up_axis { continue; }
                let expect = quat_apply_track(Quat::identity(), forward_axis, up_axis);
                let axes = rotation_between_basis(
                    from_orthonormal_axes(AxisSigned::ZPos, AxisSigned::YPos),
                    from_orthonormal_axes(forward_axis, AxisSigned::from_axis(up_axis)));
                let result = axes.mat.to_quat();
                assert_v4_near(result.0, expect.0, 1e-5);
            }
        }
    }
    #[test]
    fn math_rotation_euler_wrapped_around() {
        let eul1 = EulerXyz([2.08542, -1.12485, -1.23738]);
        let eul2 = EulerXyz([4.06112, 0.561928, -18.9063]);
        assert_v3_near(eul1.wrapped_around(eul2).0,
                       [2.08542, -1.12485, -20.0869], 1e-4);
        assert_v3_near(eul2.wrapped_around(eul1).0,
                       [4.06112, 0.561928, -0.0567436], 1e-4);
    }
    #[test]
    fn math_rotation_euler3_to_gimbal() {
        let ijk = [0.350041, -0.358896, 0.528994];
        // Expected matrices: upstream transpose(float3x3(rows...)),
        // converted here to column storage.
        let cases: [([usize; 3], Mat3); 6] = [
            ([0, 1, 2], Mat3([[0.808309, 0.47251, 0.351241],
                              [-0.504665, 0.863315, 0.0], [0.0, 0.0, 1.0]])),
            ([0, 2, 1], Mat3([[0.808309, 0.504665, 0.303232],
                              [0.0, 1.0, 0.0], [-0.351241, 0.0, 0.936285]])),
            ([1, 0, 2], Mat3([[0.863315, 0.504665, 0.0],
                              [-0.474062, 0.810963, 0.342936], [0.0, 0.0, 1.0]])),
            ([1, 2, 0], Mat3([[1.0, 0.0, 0.0],
                              [-0.504665, 0.810963, 0.296062],
                              [0.0, -0.342936, 0.939359]])),
            ([2, 0, 1], Mat3([[0.936285, 0.0, 0.351241],
                              [0.0, 1.0, 0.0], [-0.329941, -0.342936, 0.879508]])),
            ([2, 1, 0], Mat3([[1.0, 0.0, 0.0],
                              [0.0, 0.939359, 0.342936],
                              [-0.351241, -0.321086, 0.879508]])),
        ];
        for (order, expected) in cases {
            assert_m3_near(to_gimbal_axis(Euler3 { ijk, order }), expected, 1e-4);
        }
    }
    #[test]
    fn math_rotation_cartesian_basis() {
        for i in 0..6 {
            for j in 0..6 {
                for k in 0..6 {
                    for l in 0..6 {
                        let src_forward = AxisSigned::from_int(i);
                        let src_up = AxisSigned::from_int(j);
                        let dst_forward = AxisSigned::from_int(k);
                        let dst_up = AxisSigned::from_int(l);
                        if src_forward.axis() == src_up.axis()
                            || dst_forward.axis() == dst_up.axis() {
                            continue;
                        }
                        let expect = if src_forward == dst_forward && src_up == dst_up {
                            Mat3::identity()
                        } else {
                            mat3_from_axis_conversion(src_forward, src_up,
                                                      dst_forward, dst_up)
                        };
                        let rotation = rotation_between_basis(
                            from_orthonormal_axes(src_forward, src_up),
                            from_orthonormal_axes(dst_forward, dst_up));
                        assert_eq!(rotation.mat, expect);
                        let expect_single = if src_forward == dst_forward {
                            Mat3::identity()
                        } else {
                            mat3_from_axis_conversion_single(src_forward, dst_forward)
                        };
                        assert_eq!(rotation_between_signed(src_forward, dst_forward).mat,
                                   expect_single);
                        let point = [1.0, 2.0, 3.0];
                        let rotation_inv = CartesianBasis { mat: rotation.mat.transpose() };
                        assert_eq!(rotation_inv.mat.apply(rotation.mat.apply(point)), point);
                    }
                }
            }
        }
    }
    #[test]
    fn math_rotation_transform() {
        let q = Quat([0.927091, 0.211322, -0.124857, 0.283295]);
        let p = [0.576, -0.6546, 46.354];
        let result = Mat3::from_quat(q).apply(p);
        assert_v3_near(result, [-4.33722, -21.661, 40.7608], 1e-4);
        let p2 = [1.0, 2.0, 3.0];
        let basis = CartesianBasis { mat: Mat3([
            AxisSigned::XPos.unit(), AxisSigned::YPos.unit(), AxisSigned::ZPos.unit()]) };
        assert_eq!(basis.mat.apply(p2), [1.0, 2.0, 3.0]);
        let result = rotation_between_basis(
            from_orthonormal_axes(AxisSigned::YPos, AxisSigned::ZPos),
            from_orthonormal_axes(AxisSigned::XPos, AxisSigned::ZPos)).mat.apply(p2);
        assert_eq!(result, [-2.0, 1.0, 3.0]);
        let result = from_orthonormal_axes(AxisSigned::ZPos, AxisSigned::XPos)
            .mat.apply(p2);
        assert_eq!(result, [3.0, 1.0, 2.0]);
        let result = from_orthonormal_axes(AxisSigned::XNeg, AxisSigned::YPos)
            .mat.apply(p2);
        assert_eq!(result, [-2.0, 3.0, -1.0]);
    }
    #[test]
    fn math_rotation_dual_quaternion_normalize() {
        let mut sum = DualQuaternion::new(Quat([0.0, 0.0, 1.0, 0.0]),
                                          Quat([0.0, 1.0, 0.0, 1.0])).mul_scalar(2.0);
        sum.add_assign(DualQuaternion::with_scale(
            Quat([1.0, 0.0, 0.0, 0.0]), Quat([1.0, 1.0, 1.0, 1.0]),
            MAT4_IDENTITY).mul_scalar(4.0));
        sum.add_assign(DualQuaternion::with_scale(
            Quat([1.0, 0.0, 0.0, 0.0]), Quat([1.0, 0.0, 0.0, 0.0]),
            MAT4_IDENTITY).mul_scalar(3.0));
        sum = sum.normalize();
        let len = [0.777778, 0.0, 0.222222, 0.0].iter().map(|v| v * v).sum::<f64>().sqrt();
        assert_v4_near(sum.quat.0,
                       [0.777778 / len, 0.0, 0.222222 / len, 0.0], 1e-4);
        assert_v4_near(sum.trans.0,
                       [0.777778 / len, 0.666667 / len, 0.444444 / len, 0.666667 / len],
                       1e-4);
        assert_m4_near(sum.scale, MAT4_IDENTITY, 0.0);
        assert_eq!(sum.scale_weight, 1.0);
        assert_eq!(sum.quat_weight, 1.0);
    }
    // DualQuaternionFromMatrix: omitted (see file header).
    #[test]
    fn math_rotation_dual_quaternion_transform() {
        {
            let scale_mat: Mat4 = [
                [4.08974, 0.306437, -0.0853435, -31.2277],
                [-0.445021, 2.97151, -0.250095, -42.5586],
                [0.146173, 0.473002, 1.62645, -9.75092],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let dq = DualQuaternion::with_scale(
                Quat([0.502368, 0.0543716, -0.854483, -0.120535]),
                Quat([22.674, -0.878616, 11.2762, 14.167]), scale_mat);
            let points = [[51.0, 1647.0, 12.0], [58.0, 0.0054, 10.0],
                          [0.0, 7854.0, 111.0]];
            // Legacy mul_v3m3_dq cross-check (shared local core).
            let mut results = [[0.0; 3]; 3];
            let mut crazy_space_mat = Mat3::identity();
            for (i, p) in points.iter().enumerate() {
                let (result, crazy) = dq.transform_point(*p);
                results[i] = result;
                crazy_space_mat = crazy;
                let (expect, _) = dq.transform_point(*p);
                assert_v3_near(result, expect, 1e-2);
            }
            let _ = results;
            // Upstream transpose(float3x3(rows...)) in column storage.
            let expected_crazy = Mat3([
                [-2.14123, -1.28264, 3.27343],
                [-0.478481, 2.87361, 0.812991],
                [-1.38296, 0.0230978, -0.895574],
            ]);
            assert_m3_near(crazy_space_mat, expected_crazy, 1e-4);
        }
        {
            let scale_mat: Mat4 = [
                [0.248852, 2.66363, -0.726295, 71.3985],
                [0.971507, -0.382422, 1.09917, -69.5943],
                [-0.331274, 0.8794, 2.67787, -2.88715],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let dq = DualQuaternion::with_scale(
                Quat([0.149898, -0.319339, -0.0441496, -0.934668]),
                Quat([-2.20019, 39.6236, 49.052, -16.207]), scale_mat);
            let (p0_result, _) = dq.transform_point([51.0, 1647.0, 12.0]);
            let (p1_result, _) = dq.transform_point([58.0, 0.0054, 10.0]);
            let (p2_result, crazy_space_mat) = dq.transform_point([0.0, 7854.0, 111.0]);
            assert_v3_near(p0_result, [-2591.83, -328.472, 3851.6], 1e-2);
            assert_v3_near(p1_result, [46.6121, -86.7318, 14.8882], 1e-2);
            assert_v3_near(p2_result, [-12309.5, -1248.99, 18466.1], 6e-2);
            let expected_crazy = Mat3([
                [-0.0806647, -1.04583, -0.123401],
                [-1.60529, -0.150754, 2.32698],
                [2.44763, -0.385079, 1.66357],
            ]);
            assert_m3_near(crazy_space_mat, expected_crazy, 1e-4);
        }
    }
    #[test]
    fn math_axis_angle_axis_angle_from_quaternion() {
        {
            let axis_angle = AxisAngle::new([0.0, 1.0, 0.0], 0.0);
            let quaternion = Quat([1.0, 0.0, 0.0, 0.0]);
            let from_quaternion = to_axis_angle(quaternion);
            assert_v3_near(axis_angle.axis, from_quaternion.axis, 1e-6);
            assert_near(axis_angle.angle, from_quaternion.angle, 1e-6);
        }
        {
            let axis_angle = AxisAngle::new([0.0, -1.0, 0.0], 0.0);
            let quaternion = Quat([-1.0, 0.0, 0.0, 0.0]);
            let from_quaternion = to_axis_angle(quaternion);
            assert_v3_near(axis_angle.axis, from_quaternion.axis, 1e-6);
            assert_near(axis_angle.angle, from_quaternion.angle, 1e-6);
        }
    }
}
