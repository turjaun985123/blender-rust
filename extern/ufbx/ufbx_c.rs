//! Rust port of upstream `extern/ufbx/ufbx.c` — ufbx, the single-file
//! FBX loader by Samuli Raivio (upstream v0.24.0, see
//! `extern/ufbx/README.blender`).
//!
//! Third-party licence: ufbx is dual-licensed — choose either the MIT
//! License (Copyright (c) 2020 Samuli Raivio) or the public-domain
//! Unlicense; full text in `extern/ufbx/LICENSE`. This port is an
//! independent reimplementation of the file's behaviour in idiomatic
//! Rust (owned `Vec`/`String` data instead of the C arena/string-pool,
//! `Result` instead of the C error stack); no C code is copied verbatim.
//!
//! What is implemented for real:
//! * math helpers: vectors, quaternions (incl. Euler orders and slerp),
//!   affine 4x3 matrices, transforms, coordinate-axis conversion;
//! * a self-contained DEFLATE/zlib inflate (stored, fixed-Huffman and
//!   dynamic-Huffman blocks) for compressed binary-FBX arrays;
//! * binary FBX parsing (pre-7500 32-bit and 7500+ 64-bit node records,
//!   all scalar/string/blob/array property types) into a DOM tree;
//! * ASCII FBX parsing (comments, quoted strings, bare words, `*N { a: }`
//!   arrays, header version) into the same DOM tree, plus a basic
//!   Wavefront `.obj` reader (the original also accepts `.obj`);
//! * DOM -> scene interpretation: objects/connections graph, typed
//!   `Properties70` properties, node hierarchy, meshes (positions,
//!   polygon indices/faces with fan triangulation, normal/UV/colour
//!   layers in Direct and IndexToDirect modes, material indices),
//!   materials, textures/videos, lights, cameras, bones/empties,
//!   skin/blend deformer skeletons (clusters, weights, channels),
//!   animation stacks/layers/curve-nodes/curves with keyframes;
//! * animation evaluation: curve sampling (constant/linear/cubic
//!   Hermite with tangents, pre/post extrapolation), applying animated
//!   `Lcl Translation/Rotation/Scaling` (and visibility) to node local
//!   transforms, and world-matrix propagation through the hierarchy.
//!
//! Named omissions are listed in [`STATUS`]; this is honestly partial —
//! the original is 33,305 lines and much of it (subdivision surfaces,
//! NURBS evaluation, geometry caches, threading, the full material
//! shader-mapping tables, pre-7000 Take animation, constraint solving,
//! scene baking, XML/.mtl side files, exact float-printing/bigint
//! parsing) is not ported here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/ufbx/ufbx.c";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33305;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: binary+ASCII FBX DOM parsing, DEFLATE inflate, math, scene interpretation (nodes/meshes/materials/lights/cameras/skin+blend skeletons/animation curves) and animation/world-transform evaluation ported; omitted: subdivision surfaces, NURBS curve/surface evaluation, geometry caches (mcx/pc2), threading/task pool, arena allocator and string-pool internals, full PBR/FBX material shader-mapping tables, shader/texture-layer graphs, pre-7000 Take animation, constraint solving, animation baking, pose/character/selection/display-layer/audio interpretation, XML and .mtl side-file parsing, external-file loading, exact bigint float parsing/printing, progress/cancel callbacks, file-IO streaming (memory input only), DOM retention options and most load/evaluate options";

/// Packed ufbx version this port corresponds to (0.24.0).
pub const UFBX_SOURCE_VERSION: u32 = 24_000;
/// Sentinel for a missing index (`UFBX_NO_INDEX`).
pub const UFBX_NO_INDEX: u32 = u32::MAX;
/// FBX internal time ticks per second (KTime).
pub const FBX_TICKS_PER_SECOND: i64 = 46_186_158_000;
/// Magic prefix of a binary FBX file (23 bytes incl. NUL, 0x1A, NUL).
pub const BINARY_MAGIC: &[u8] = b"Kaydara FBX Binary  \x00\x1a\x00";

use std::collections::HashMap;
use std::fmt;

// ---------------------------------------------------------------- errors

/// Error kinds, mirroring the broad classes of `ufbx_error_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Unknown,
    OutOfMemory,
    MemoryLimit,
    Io,
    Cancelled,
    UnrecognizedFileFormat,
    TruncatedFile,
    InvalidData,
    UnsupportedVersion,
    UnsupportedFeature,
}

/// Load/parse error: kind plus a human-readable message and, when known,
/// the byte offset in the input where parsing failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
    pub offset: Option<usize>,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Error { kind, message: message.into(), offset: None }
    }
    pub fn at(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }
    fn invalid(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::InvalidData, message)
    }
    fn truncated(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::TruncatedFile, message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.offset {
            Some(off) => write!(f, "{:?} at byte {}: {}", self.kind, off, self.message),
            None => write!(f, "{:?}: {}", self.kind, self.message),
        }
    }
}
impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ------------------------------------------------------------------ math

/// `ufbx_real` defaults to `double`.
pub type Real = f64;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: Real,
    pub y: Real,
}
impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub fn new(x: Real, y: Real) -> Self {
        Vec2 { x, y }
    }
    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
    pub fn mul(self, s: Real) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }
    pub fn dot(self, o: Vec2) -> Real {
        self.x * o.x + self.y * o.y
    }
    pub fn length(self) -> Real {
        self.dot(self).sqrt()
    }
    pub fn lerp(self, o: Vec2, t: Real) -> Vec2 {
        self.add(o.sub(self).mul(t))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: Real,
    pub y: Real,
    pub z: Real,
}
impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: Real, y: Real, z: Real) -> Self {
        Vec3 { x, y, z }
    }
    pub fn splat(v: Real) -> Vec3 {
        Vec3::new(v, v, v)
    }
    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn mul(self, s: Real) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn mul_components(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn neg(self) -> Vec3 {
        self.mul(-1.0)
    }
    pub fn dot(self, o: Vec3) -> Real {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn length_squared(self) -> Real {
        self.dot(self)
    }
    pub fn length(self) -> Real {
        self.length_squared().sqrt()
    }
    /// Normalised, or zero for a (near-)zero vector — matching the
    /// original's guarded normalise rather than producing NaNs.
    pub fn normalized(self) -> Vec3 {
        let len = self.length();
        if len > 1e-12 {
            self.mul(1.0 / len)
        } else {
            Vec3::ZERO
        }
    }
    pub fn lerp(self, o: Vec3, t: Real) -> Vec3 {
        self.add(o.sub(self).mul(t))
    }
    pub fn get(self, axis: usize) -> Real {
        match axis {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
    pub fn set(&mut self, axis: usize, v: Real) {
        match axis {
            0 => self.x = v,
            1 => self.y = v,
            _ => self.z = v,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec4 {
    pub x: Real,
    pub y: Real,
    pub z: Real,
    pub w: Real,
}
impl Vec4 {
    pub const ZERO: Vec4 = Vec4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
    pub fn new(x: Real, y: Real, z: Real, w: Real) -> Self {
        Vec4 { x, y, z, w }
    }
    pub fn add(self, o: Vec4) -> Vec4 {
        Vec4::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
    }
    pub fn sub(self, o: Vec4) -> Vec4 {
        Vec4::new(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w)
    }
    pub fn mul(self, s: Real) -> Vec4 {
        Vec4::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    pub fn dot(self, o: Vec4) -> Real {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    pub fn lerp(self, o: Vec4, t: Real) -> Vec4 {
        self.add(o.sub(self).mul(t))
    }
    pub fn xyz(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }
}

/// Order in which Euler axes are *applied* (`Xyz` means `Z*Y*X`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RotationOrder {
    #[default]
    Xyz,
    Xzy,
    Yzx,
    Yxz,
    Zxy,
    Zyx,
    Spheric,
}
impl RotationOrder {
    pub fn from_i64(v: i64) -> RotationOrder {
        match v {
            1 => RotationOrder::Xzy,
            2 => RotationOrder::Yzx,
            3 => RotationOrder::Yxz,
            4 => RotationOrder::Zxy,
            5 => RotationOrder::Zyx,
            6 => RotationOrder::Spheric,
            _ => RotationOrder::Xyz,
        }
    }
    /// Axis indices in application order.
    fn axes(self) -> [usize; 3] {
        match self {
            RotationOrder::Xyz => [0, 1, 2],
            RotationOrder::Xzy => [0, 2, 1],
            RotationOrder::Yzx => [1, 2, 0],
            RotationOrder::Yxz => [1, 0, 2],
            RotationOrder::Zxy => [2, 0, 1],
            RotationOrder::Zyx | RotationOrder::Spheric => [2, 1, 0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: Real,
    pub y: Real,
    pub z: Real,
    pub w: Real,
}
impl Default for Quat {
    fn default() -> Self {
        Quat::IDENTITY
    }
}
impl Quat {
    pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    pub fn new(x: Real, y: Real, z: Real, w: Real) -> Self {
        Quat { x, y, z, w }
    }
    pub fn from_axis_angle(axis: Vec3, radians: Real) -> Quat {
        let a = axis.normalized();
        let s = (radians * 0.5).sin();
        Quat::new(a.x * s, a.y * s, a.z * s, (radians * 0.5).cos())
    }
    /// Euler angles in *degrees* (FBX property convention).
    pub fn from_euler_degrees(euler: Vec3, order: RotationOrder) -> Quat {
        let mut q = Quat::IDENTITY;
        for axis in order.axes() {
            let mut unit = Vec3::ZERO;
            unit.set(axis, 1.0);
            let qa = Quat::from_axis_angle(unit, euler.get(axis).to_radians());
            q = qa.mul(q);
        }
        q.normalized()
    }
    /// Inverse of [`Quat::from_euler_degrees`] for the common orders;
    /// extracted through the rotation matrix. Gimbal-lock cases fold the
    /// third angle into the first, as the original does.
    pub fn to_euler_degrees(self, order: RotationOrder) -> Vec3 {
        let m = Matrix::from_quat(self);
        // m.cols[c] is basis column c; element (row r, col c) = cols[c].get(r)
        let e = |r: usize, c: usize| m.cols[c].get(r);
        let axes = order.axes();
        let (a, b, c) = (axes[0], axes[1], axes[2]);
        // For R = Rc * Rb * Ra, sin of the middle angle appears at
        // (row a, col c) with a sign depending on axis parity.
        let parity = if (a + 1) % 3 == b { 1.0 } else { -1.0 };
        let sin_b = (parity * e(a, c)).clamp(-1.0, 1.0);
        let angle_b = sin_b.asin();
        let (angle_a, angle_c) = if sin_b.abs() < 0.999_999 {
            (
                (-parity * e(b, c)).atan2(e(c, c)),
                (-parity * e(a, b)).atan2(e(a, a)),
            )
        } else {
            ((parity * e(c, b)).atan2(e(b, b)), 0.0)
        };
        let mut out = Vec3::ZERO;
        out.set(a, angle_a.to_degrees());
        out.set(b, angle_b.to_degrees());
        out.set(c, angle_c.to_degrees());
        out
    }
    pub fn mul(self, o: Quat) -> Quat {
        Quat::new(
            self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        )
    }
    pub fn conjugate(self) -> Quat {
        Quat::new(-self.x, -self.y, -self.z, self.w)
    }
    pub fn dot(self, o: Quat) -> Real {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    pub fn normalized(self) -> Quat {
        let len = self.dot(self).sqrt();
        if len > 1e-12 {
            let inv = 1.0 / len;
            Quat::new(self.x * inv, self.y * inv, self.z * inv, self.w * inv)
        } else {
            Quat::IDENTITY
        }
    }
    pub fn inverse(self) -> Quat {
        let d = self.dot(self);
        if d > 1e-12 {
            let c = self.conjugate();
            Quat::new(c.x / d, c.y / d, c.z / d, c.w / d)
        } else {
            Quat::IDENTITY
        }
    }
    pub fn rotate_vec3(self, v: Vec3) -> Vec3 {
        let qv = Vec3::new(self.x, self.y, self.z);
        let t = qv.cross(v).mul(2.0);
        v.add(t.mul(self.w)).add(qv.cross(t))
    }
    pub fn slerp(self, o: Quat, t: Real) -> Quat {
        let mut other = o;
        let mut dot = self.dot(o);
        if dot < 0.0 {
            dot = -dot;
            other = Quat::new(-o.x, -o.y, -o.z, -o.w);
        }
        if dot > 0.9995 {
            return Quat::new(
                self.x + t * (other.x - self.x),
                self.y + t * (other.y - self.y),
                self.z + t * (other.z - self.z),
                self.w + t * (other.w - self.w),
            )
            .normalized();
        }
        let theta = dot.clamp(-1.0, 1.0).acos();
        let sin_theta = theta.sin();
        let a = ((1.0 - t) * theta).sin() / sin_theta;
        let b = (t * theta).sin() / sin_theta;
        Quat::new(
            a * self.x + b * other.x,
            a * self.y + b * other.y,
            a * self.z + b * other.z,
            a * self.w + b * other.w,
        )
    }
}

/// Translation + quaternion rotation + scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}
impl Transform {
    pub const IDENTITY: Transform = Transform {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };
    pub fn to_matrix(self) -> Matrix {
        Matrix::from_transform(self)
    }
    /// Compose: apply `o` first, then `self` (via matrices, then
    /// decompose — exact for the uniform/axis-aligned scales FBX uses).
    pub fn mul(self, o: Transform) -> Transform {
        self.to_matrix().mul(o.to_matrix()).to_transform()
    }
    pub fn inverse(self) -> Transform {
        self.to_matrix().inverse().to_transform()
    }
    pub fn transform_point(self, p: Vec3) -> Vec3 {
        self.rotation
            .rotate_vec3(p.mul_components(self.scale))
            .add(self.translation)
    }
}

/// Affine 4x3 matrix: `cols[0..3]` basis, `cols[3]` translation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub cols: [Vec3; 4],
}
impl Default for Matrix {
    fn default() -> Self {
        Matrix::IDENTITY
    }
}
impl Matrix {
    pub const IDENTITY: Matrix = Matrix {
        cols: [
            Vec3 { x: 1.0, y: 0.0, z: 0.0 },
            Vec3 { x: 0.0, y: 1.0, z: 0.0 },
            Vec3 { x: 0.0, y: 0.0, z: 1.0 },
            Vec3::ZERO,
        ],
    };
    pub fn from_cols(x: Vec3, y: Vec3, z: Vec3, t: Vec3) -> Matrix {
        Matrix { cols: [x, y, z, t] }
    }
    pub fn from_quat(q: Quat) -> Matrix {
        let q = q.normalized();
        Matrix::from_cols(
            q.rotate_vec3(Vec3::new(1.0, 0.0, 0.0)),
            q.rotate_vec3(Vec3::new(0.0, 1.0, 0.0)),
            q.rotate_vec3(Vec3::new(0.0, 0.0, 1.0)),
            Vec3::ZERO,
        )
    }
    pub fn from_transform(t: Transform) -> Matrix {
        let r = Matrix::from_quat(t.rotation);
        Matrix::from_cols(
            r.cols[0].mul(t.scale.x),
            r.cols[1].mul(t.scale.y),
            r.cols[2].mul(t.scale.z),
            t.translation,
        )
    }
    /// 16 row-major values as stored in FBX `Transform`/`TransformLink`
    /// arrays (the 4th row is ignored).
    pub fn from_row_major16(v: &[Real]) -> Matrix {
        let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
        Matrix::from_cols(
            Vec3::new(g(0), g(4), g(8)),
            Vec3::new(g(1), g(5), g(9)),
            Vec3::new(g(2), g(6), g(10)),
            Vec3::new(g(3), g(7), g(11)),
        )
    }
    pub fn transform_point(self, p: Vec3) -> Vec3 {
        self.cols[0]
            .mul(p.x)
            .add(self.cols[1].mul(p.y))
            .add(self.cols[2].mul(p.z))
            .add(self.cols[3])
    }
    pub fn transform_direction(self, d: Vec3) -> Vec3 {
        self.cols[0]
            .mul(d.x)
            .add(self.cols[1].mul(d.y))
            .add(self.cols[2].mul(d.z))
    }
    /// Normal transform via the inverse-transpose (cofactor) matrix.
    pub fn transform_normal(self, n: Vec3) -> Vec3 {
        let (a, b, c) = (self.cols[0], self.cols[1], self.cols[2]);
        let cof = Matrix::from_cols(b.cross(c), c.cross(a), a.cross(b), Vec3::ZERO);
        cof.transform_direction(n).normalized()
    }
    pub fn mul(self, o: Matrix) -> Matrix {
        Matrix::from_cols(
            self.transform_direction(o.cols[0]),
            self.transform_direction(o.cols[1]),
            self.transform_direction(o.cols[2]),
            self.transform_point(o.cols[3]),
        )
    }
    pub fn determinant(self) -> Real {
        self.cols[0].dot(self.cols[1].cross(self.cols[2]))
    }
    pub fn inverse(self) -> Matrix {
        let (a, b, c) = (self.cols[0], self.cols[1], self.cols[2]);
        let det = self.determinant();
        if det.abs() < 1e-20 {
            return Matrix::IDENTITY;
        }
        let inv_det = 1.0 / det;
        // Rows of the inverse are the scaled cofactors; columns follow.
        let r0 = b.cross(c).mul(inv_det);
        let r1 = c.cross(a).mul(inv_det);
        let r2 = a.cross(b).mul(inv_det);
        let linear = Matrix::from_cols(
            Vec3::new(r0.x, r1.x, r2.x),
            Vec3::new(r0.y, r1.y, r2.y),
            Vec3::new(r0.z, r1.z, r2.z),
            Vec3::ZERO,
        );
        let t = linear.transform_direction(self.cols[3]).neg();
        Matrix { cols: [linear.cols[0], linear.cols[1], linear.cols[2], t] }
    }
    pub fn to_transform(self) -> Transform {
        let mut scale = Vec3::new(
            self.cols[0].length(),
            self.cols[1].length(),
            self.cols[2].length(),
        );
        if self.determinant() < 0.0 {
            scale.x = -scale.x;
        }
        let basis = Matrix::from_cols(
            if scale.x.abs() > 1e-12 { self.cols[0].mul(1.0 / scale.x) } else { Vec3::new(1.0, 0.0, 0.0) },
            if scale.y.abs() > 1e-12 { self.cols[1].mul(1.0 / scale.y) } else { Vec3::new(0.0, 1.0, 0.0) },
            if scale.z.abs() > 1e-12 { self.cols[2].mul(1.0 / scale.z) } else { Vec3::new(0.0, 0.0, 1.0) },
            Vec3::ZERO,
        );
        Transform {
            translation: self.cols[3],
            rotation: basis.to_quat(),
            scale,
        }
    }
    pub fn to_quat(self) -> Quat {
        let e = |r: usize, c: usize| self.cols[c].get(r);
        let trace = e(0, 0) + e(1, 1) + e(2, 2);
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Quat::new((e(2, 1) - e(1, 2)) / s, (e(0, 2) - e(2, 0)) / s, (e(1, 0) - e(0, 1)) / s, 0.25 * s)
        } else if e(0, 0) > e(1, 1) && e(0, 0) > e(2, 2) {
            let s = (1.0 + e(0, 0) - e(1, 1) - e(2, 2)).max(0.0).sqrt() * 2.0;
            if s < 1e-12 { return Quat::IDENTITY; }
            Quat::new(0.25 * s, (e(0, 1) + e(1, 0)) / s, (e(0, 2) + e(2, 0)) / s, (e(2, 1) - e(1, 2)) / s)
        } else if e(1, 1) > e(2, 2) {
            let s = (1.0 + e(1, 1) - e(0, 0) - e(2, 2)).max(0.0).sqrt() * 2.0;
            if s < 1e-12 { return Quat::IDENTITY; }
            Quat::new((e(0, 1) + e(1, 0)) / s, 0.25 * s, (e(1, 2) + e(2, 1)) / s, (e(0, 2) - e(2, 0)) / s)
        } else {
            let s = (1.0 + e(2, 2) - e(0, 0) - e(1, 1)).max(0.0).sqrt() * 2.0;
            if s < 1e-12 { return Quat::IDENTITY; }
            Quat::new((e(0, 2) + e(2, 0)) / s, (e(1, 2) + e(2, 1)) / s, 0.25 * s, (e(1, 0) - e(0, 1)) / s)
        };
        q.normalized()
    }
}

/// A signed coordinate axis (`ufbx_coordinate_axis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateAxis {
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
    Unknown,
}
impl CoordinateAxis {
    pub fn vector(self) -> Vec3 {
        match self {
            CoordinateAxis::PositiveX => Vec3::new(1.0, 0.0, 0.0),
            CoordinateAxis::NegativeX => Vec3::new(-1.0, 0.0, 0.0),
            CoordinateAxis::PositiveY => Vec3::new(0.0, 1.0, 0.0),
            CoordinateAxis::NegativeY => Vec3::new(0.0, -1.0, 0.0),
            CoordinateAxis::PositiveZ => Vec3::new(0.0, 0.0, 1.0),
            CoordinateAxis::NegativeZ => Vec3::new(0.0, 0.0, -1.0),
            CoordinateAxis::Unknown => Vec3::ZERO,
        }
    }
    /// FBX `CoordAxis`/`CoordAxisSign` property pair.
    pub fn from_axis_sign(axis: i64, sign: i64) -> CoordinateAxis {
        match (axis, sign >= 0) {
            (0, true) => CoordinateAxis::PositiveX,
            (0, false) => CoordinateAxis::NegativeX,
            (1, true) => CoordinateAxis::PositiveY,
            (1, false) => CoordinateAxis::NegativeY,
            (2, true) => CoordinateAxis::PositiveZ,
            (2, false) => CoordinateAxis::NegativeZ,
            _ => CoordinateAxis::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordinateAxes {
    pub right: CoordinateAxis,
    pub up: CoordinateAxis,
    pub front: CoordinateAxis,
}
impl CoordinateAxes {
    pub const RIGHT_HANDED_Y_UP: CoordinateAxes = CoordinateAxes {
        right: CoordinateAxis::PositiveX,
        up: CoordinateAxis::PositiveY,
        front: CoordinateAxis::PositiveZ,
    };
    pub const RIGHT_HANDED_Z_UP: CoordinateAxes = CoordinateAxes {
        right: CoordinateAxis::PositiveX,
        up: CoordinateAxis::PositiveZ,
        front: CoordinateAxis::NegativeY,
    };
    pub const LEFT_HANDED_Y_UP: CoordinateAxes = CoordinateAxes {
        right: CoordinateAxis::PositiveX,
        up: CoordinateAxis::PositiveY,
        front: CoordinateAxis::NegativeZ,
    };
    pub const LEFT_HANDED_Z_UP: CoordinateAxes = CoordinateAxes {
        right: CoordinateAxis::PositiveX,
        up: CoordinateAxis::PositiveZ,
        front: CoordinateAxis::PositiveY,
    };
    /// Matrix mapping vectors expressed in these axes to plain XYZ.
    pub fn to_matrix(self) -> Matrix {
        Matrix::from_cols(self.right.vector(), self.up.vector(), self.front.vector(), Vec3::ZERO)
    }
    /// Matrix converting coordinates from `self` axes into `target` axes.
    pub fn conversion_to(self, target: CoordinateAxes) -> Matrix {
        target.to_matrix().inverse().mul(self.to_matrix())
    }
}

// --------------------------------------------------------------- utility

/// FNV-1a 64-bit hash (the original's string hashing is a custom
/// variant; the exact hash values are not part of the file format).
pub fn hash_bytes(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn hash_str(s: &str) -> u64 {
    hash_bytes(s.as_bytes())
}

/// Case-insensitive ASCII prefix scan (`ufbxi_scan_ignorecase` role):
/// returns the remainder of `s` after `prefix`, if it matches.
pub fn scan_ignorecase<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let (sb, pb) = (s.as_bytes(), prefix.as_bytes());
    if sb.len() < pb.len() {
        return None;
    }
    if sb[..pb.len()].eq_ignore_ascii_case(pb) {
        // Prefix is ASCII, so this is a char boundary.
        Some(&s[pb.len()..])
    } else {
        None
    }
}

/// Parse a decimal float the way ASCII FBX writes them, including
/// `inf`/`-inf`/`nan` spellings and a leading `+`. Returns the value
/// and bytes consumed. (Exact bigint-correct rounding is omitted;
/// Rust's parser is correctly rounded for the same inputs.)
pub fn parse_double(s: &[u8]) -> Option<(f64, usize)> {
    let mut i = 0;
    while i < s.len() && (s[i] == b' ' || s[i] == b'\t') {
        i += 1;
    }
    let start = i;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        i += 1;
    }
    let rest = &s[i..];
    for (word, val) in [
        (&b"inf"[..], f64::INFINITY),
        (&b"infinity"[..], f64::INFINITY),
        (&b"nan"[..], f64::NAN),
        (&b"1.#inf"[..], f64::INFINITY),
        (&b"1.#nan"[..], f64::NAN),
        (&b"1.#ind"[..], f64::NAN),
    ] {
        if rest.len() >= word.len() && rest[..word.len()].eq_ignore_ascii_case(word) {
            let neg = start < s.len() && s[start] == b'-';
            return Some((if neg { -val } else { val }, i + word.len()));
        }
    }
    let mut seen_digit = false;
    let mut seen_dot = false;
    while i < s.len() {
        match s[i] {
            b'0'..=b'9' => {
                seen_digit = true;
                i += 1;
            }
            b'.' if !seen_dot => {
                seen_dot = true;
                i += 1;
            }
            b'e' | b'E' if seen_digit => {
                let mut j = i + 1;
                if j < s.len() && (s[j] == b'+' || s[j] == b'-') {
                    j += 1;
                }
                if j < s.len() && s[j].is_ascii_digit() {
                    i = j;
                    while i < s.len() && s[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                break;
            }
            _ => break,
        }
    }
    if !seen_digit {
        return None;
    }
    let text = std::str::from_utf8(&s[start..i]).ok()?;
    text.parse::<f64>().ok().map(|v| (v, i))
}

/// Parse a signed 64-bit integer prefix; returns value and bytes used.
pub fn parse_int64(s: &[u8]) -> Option<(i64, usize)> {
    let mut i = 0;
    while i < s.len() && (s[i] == b' ' || s[i] == b'\t') {
        i += 1;
    }
    let start = i;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        i += 1;
    }
    let digits_start = i;
    let mut value: i128 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        value = value.saturating_mul(10).saturating_add((s[i] - b'0') as i128);
        i += 1;
    }
    if i == digits_start {
        return None;
    }
    if s[start] == b'-' {
        value = -value;
    }
    Some((value.clamp(i64::MIN as i128, i64::MAX as i128) as i64, i))
}

/// Parse an unsigned integer in `radix` (2..=36), saturating.
pub fn parse_uint32_radix(s: &[u8], radix: u32) -> Option<(u32, usize)> {
    if !(2..=36).contains(&radix) {
        return None;
    }
    let mut i = 0;
    let mut value: u64 = 0;
    let mut any = false;
    while i < s.len() {
        let d = match s[i] {
            b'0'..=b'9' => (s[i] - b'0') as u32,
            b'a'..=b'z' => (s[i] - b'a') as u32 + 10,
            b'A'..=b'Z' => (s[i] - b'A') as u32 + 10,
            _ => break,
        };
        if d >= radix {
            break;
        }
        any = true;
        value = value
            .saturating_mul(radix as u64)
            .saturating_add(d as u64)
            .min(u32::MAX as u64);
        i += 1;
    }
    if any {
        Some((value as u32, i))
    } else {
        None
    }
}

pub fn f64_to_i32(v: f64) -> i32 {
    if v.is_nan() {
        0
    } else {
        v.clamp(i32::MIN as f64, i32::MAX as f64) as i32
    }
}
pub fn f64_to_i64(v: f64) -> i64 {
    if v.is_nan() {
        0
    } else {
        v.clamp(i64::MIN as f64, i64::MAX as f64) as i64
    }
}

/// Interning string pool: equal strings share one allocation index.
/// (The C pool also owns the bytes; here indices into `strings`.)
#[derive(Debug, Default)]
pub struct StringPool {
    map: HashMap<String, u32>,
    pub strings: Vec<String>,
}
impl StringPool {
    pub fn new() -> Self {
        StringPool::default()
    }
    pub fn intern(&mut self, s: &str) -> u32 {
        if let Some(&idx) = self.map.get(s) {
            return idx;
        }
        let idx = self.strings.len() as u32;
        self.strings.push(s.to_string());
        self.map.insert(s.to_string(), idx);
        idx
    }
    pub fn get(&self, idx: u32) -> &str {
        self.strings.get(idx as usize).map(|s| s.as_str()).unwrap_or("")
    }
    pub fn len(&self) -> usize {
        self.strings.len()
    }
    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }
}

/// FBX time (KTime ticks) to seconds.
pub fn fbx_time_to_seconds(ticks: i64) -> f64 {
    ticks as f64 / FBX_TICKS_PER_SECOND as f64
}
pub fn seconds_to_fbx_time(seconds: f64) -> i64 {
    (seconds * FBX_TICKS_PER_SECOND as f64).round() as i64
}

// --------------------------------------------------------------- DEFLATE
//
// The original embeds its own inflate for zlib-compressed binary FBX
// arrays. This is the same algorithm: LSB-first bit stream, canonical
// Huffman codes, length/distance extra-bit tables, 32 KiB window.

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_count: u32,
}
impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0, bit_buf: 0, bit_count: 0 }
    }
    fn bits(&mut self, count: u32) -> Result<u32> {
        while self.bit_count < count {
            if self.pos >= self.data.len() {
                return Err(Error::truncated("deflate stream ends early"));
            }
            self.bit_buf |= (self.data[self.pos] as u32) << self.bit_count;
            self.pos += 1;
            self.bit_count += 8;
        }
        let mask = if count == 32 { u32::MAX } else { (1u32 << count) - 1 };
        let value = self.bit_buf & mask;
        self.bit_buf >>= count;
        self.bit_count -= count;
        Ok(value)
    }
    fn align_byte(&mut self) {
        let drop = self.bit_count % 8;
        self.bit_buf >>= drop;
        self.bit_count -= drop;
    }
}

/// Canonical Huffman decoder built from per-symbol code lengths.
struct Huffman {
    /// (code, length, symbol) sorted by (length, code); decoded by
    /// walking bits — simple and adequate for FBX array sizes.
    entries: Vec<(u32, u32, u16)>,
    max_len: u32,
}
impl Huffman {
    fn from_lengths(lengths: &[u8]) -> Result<Huffman> {
        let max_len = lengths.iter().copied().max().unwrap_or(0) as u32;
        if max_len > 15 {
            return Err(Error::invalid("deflate code length over 15"));
        }
        let mut bl_count = [0u32; 16];
        for &l in lengths {
            if l > 0 {
                bl_count[l as usize] += 1;
            }
        }
        // Over-subscription check (Kraft), allowing the single-code and
        // empty special cases zlib permits.
        let mut left: i32 = 1;
        for len in 1..=15usize {
            left <<= 1;
            left -= bl_count[len] as i32;
            if left < 0 {
                return Err(Error::invalid("over-subscribed deflate Huffman code"));
            }
        }
        let mut next_code = [0u32; 16];
        let mut code = 0u32;
        for len in 1..=15usize {
            code = (code + bl_count[len - 1]) << 1;
            next_code[len] = code;
        }
        let mut entries = Vec::new();
        for (sym, &l) in lengths.iter().enumerate() {
            if l > 0 {
                entries.push((next_code[l as usize], l as u32, sym as u16));
                next_code[l as usize] += 1;
            }
        }
        Ok(Huffman { entries, max_len })
    }
    fn decode(&self, br: &mut BitReader) -> Result<u16> {
        if self.entries.is_empty() {
            return Err(Error::invalid("empty deflate Huffman code"));
        }
        if self.entries.len() == 1 {
            // Single-symbol code: still consume its bits if any.
            let len = self.entries[0].1;
            if len > 0 {
                let _ = br.bits(len)?;
            }
            return Ok(self.entries[0].2);
        }
        let mut code: u32 = 0;
        for len in 1..=self.max_len {
            code = (code << 1) | br.bits(1)?;
            for &(c, l, sym) in &self.entries {
                if l == len && c == code {
                    return Ok(sym);
                }
            }
        }
        Err(Error::invalid("invalid deflate Huffman code"))
    }
}

const LENGTH_BASE: [u32; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u32; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
    13, 13,
];
const CLEN_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn inflate_block(
    br: &mut BitReader,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
    expected: Option<usize>,
) -> Result<()> {
    loop {
        let sym = lit.decode(br)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            257..=285 => {
                let idx = (sym - 257) as usize;
                let length = LENGTH_BASE[idx] + br.bits(LENGTH_EXTRA[idx])?;
                let dsym = dist.decode(br)? as usize;
                if dsym >= 30 {
                    return Err(Error::invalid("invalid deflate distance symbol"));
                }
                let distance = (DIST_BASE[dsym] + br.bits(DIST_EXTRA[dsym])?) as usize;
                if distance == 0 || distance > out.len() {
                    return Err(Error::invalid("deflate distance too far back"));
                }
                let start = out.len() - distance;
                for i in 0..length as usize {
                    let b = out[start + i];
                    out.push(b);
                }
            }
            _ => return Err(Error::invalid("invalid deflate literal/length symbol")),
        }
        if let Some(exp) = expected {
            if out.len() > exp {
                return Err(Error::invalid("deflate output larger than declared array"));
            }
        }
    }
}

/// Raw DEFLATE decompression. `expected` caps the output size when the
/// caller knows it (binary FBX arrays always do).
pub fn inflate(data: &[u8], expected: Option<usize>) -> Result<Vec<u8>> {
    let mut br = BitReader::new(data);
    let mut out: Vec<u8> = Vec::with_capacity(expected.unwrap_or(0).min(1 << 26));
    loop {
        let last = br.bits(1)? != 0;
        let block_type = br.bits(2)?;
        match block_type {
            0 => {
                br.align_byte();
                // Stored block: LEN/NLEN then raw bytes. After aligning,
                // whole bytes may still sit in the bit buffer.
                let mut header = [0u8; 4];
                for h in header.iter_mut() {
                    *h = br.bits(8)? as u8;
                }
                let len = u16::from_le_bytes([header[0], header[1]]) as usize;
                let nlen = u16::from_le_bytes([header[2], header[3]]);
                if len as u16 != !nlen {
                    return Err(Error::invalid("stored deflate block LEN/NLEN mismatch"));
                }
                for _ in 0..len {
                    out.push(br.bits(8)? as u8);
                }
            }
            1 => {
                let mut lit_lengths = [0u8; 288];
                for (i, l) in lit_lengths.iter_mut().enumerate() {
                    *l = match i {
                        0..=143 => 8,
                        144..=255 => 9,
                        256..=279 => 7,
                        _ => 8,
                    };
                }
                let lit = Huffman::from_lengths(&lit_lengths)?;
                let dist = Huffman::from_lengths(&[5u8; 30])?;
                inflate_block(&mut br, &lit, &dist, &mut out, expected)?;
            }
            2 => {
                let hlit = br.bits(5)? as usize + 257;
                let hdist = br.bits(5)? as usize + 1;
                let hclen = br.bits(4)? as usize + 4;
                let mut clen = [0u8; 19];
                for &idx in CLEN_ORDER.iter().take(hclen) {
                    clen[idx] = br.bits(3)? as u8;
                }
                let clen_huff = Huffman::from_lengths(&clen)?;
                let total = hlit + hdist;
                let mut lengths = vec![0u8; total];
                let mut i = 0;
                while i < total {
                    let sym = clen_huff.decode(&mut br)?;
                    match sym {
                        0..=15 => {
                            lengths[i] = sym as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return Err(Error::invalid("deflate repeat with no previous length"));
                            }
                            let prev = lengths[i - 1];
                            let repeat = 3 + br.bits(2)? as usize;
                            if i + repeat > total {
                                return Err(Error::invalid("deflate code lengths overflow"));
                            }
                            for _ in 0..repeat {
                                lengths[i] = prev;
                                i += 1;
                            }
                        }
                        17 => {
                            let repeat = 3 + br.bits(3)? as usize;
                            if i + repeat > total {
                                return Err(Error::invalid("deflate code lengths overflow"));
                            }
                            i += repeat;
                        }
                        18 => {
                            let repeat = 11 + br.bits(7)? as usize;
                            if i + repeat > total {
                                return Err(Error::invalid("deflate code lengths overflow"));
                            }
                            i += repeat;
                        }
                        _ => return Err(Error::invalid("invalid deflate code-length symbol")),
                    }
                }
                if lengths.get(256).copied().unwrap_or(0) == 0 {
                    return Err(Error::invalid("deflate block missing end-of-block code"));
                }
                let lit = Huffman::from_lengths(&lengths[..hlit])?;
                let dist = Huffman::from_lengths(&lengths[hlit..])?;
                inflate_block(&mut br, &lit, &dist, &mut out, expected)?;
            }
            _ => return Err(Error::invalid("reserved deflate block type")),
        }
        if last {
            break;
        }
    }
    if let Some(exp) = expected {
        if out.len() != exp {
            return Err(Error::invalid(format!(
                "deflate output size {} does not match declared {}",
                out.len(),
                exp
            )));
        }
    }
    Ok(out)
}

/// zlib stream (2-byte header + deflate + Adler-32), as used for
/// compressed binary-FBX arrays. The Adler-32 is verified.
pub fn zlib_decompress(data: &[u8], expected: Option<usize>) -> Result<Vec<u8>> {
    if data.len() < 2 {
        return Err(Error::truncated("zlib stream too short"));
    }
    let (cmf, flg) = (data[0], data[1]);
    if (cmf as u32 * 256 + flg as u32) % 31 != 0 || cmf & 0x0f != 8 {
        // Some exporters write raw deflate; fall back to that.
        return inflate(data, expected);
    }
    if flg & 0x20 != 0 {
        return Err(Error::new(ErrorKind::UnsupportedFeature, "zlib preset dictionary"));
    }
    let body = if data.len() >= 6 { &data[2..data.len() - 4] } else { &data[2..] };
    let out = inflate(body, expected)?;
    if data.len() >= 6 {
        let stored = u32::from_be_bytes([
            data[data.len() - 4],
            data[data.len() - 3],
            data[data.len() - 2],
            data[data.len() - 1],
        ]);
        if stored != adler32(&out) {
            return Err(Error::invalid("zlib Adler-32 mismatch"));
        }
    }
    Ok(out)
}

pub fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += byte as u32;
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

// ------------------------------------------------------------------- DOM
//
// Both parsers produce this tree (the original's `ufbx_dom_node`),
// which the scene interpretation then walks. Binary arrays keep their
// element type; ASCII arrays are homogeneous numbers/strings and are
// stored as f64/i64/string lists by the ASCII parser.

#[derive(Debug, Clone, PartialEq)]
pub enum DomValue {
    /// Integer scalar (`Y`/`C`/`I`/`L`, ASCII integer).
    Int(i64),
    /// Float scalar (`F`/`D`, ASCII float).
    Float(f64),
    /// String (`S`, ASCII quoted/bare word). Binary FBX separates
    /// name/class with a `\x00\x01` pair; kept raw here, split by
    /// [`split_fbx_name`].
    Str(String),
    /// Raw blob (`R`).
    Blob(Vec<u8>),
    ArrayI32(Vec<i32>),
    ArrayI64(Vec<i64>),
    ArrayF32(Vec<f32>),
    ArrayF64(Vec<f64>),
    ArrayBool(Vec<bool>),
    ArrayBlob(Vec<Vec<u8>>),
}

impl DomValue {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            DomValue::Int(v) => Some(*v),
            DomValue::Float(v) => Some(f64_to_i64(*v)),
            DomValue::Str(s) => parse_int64(s.as_bytes()).map(|(v, _)| v),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            DomValue::Int(v) => Some(*v as f64),
            DomValue::Float(v) => Some(*v),
            DomValue::Str(s) => parse_double(s.as_bytes()).map(|(v, _)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            DomValue::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            DomValue::Int(v) => Some(*v != 0),
            DomValue::Float(v) => Some(*v != 0.0),
            DomValue::Str(s) => match s.as_str() {
                "true" | "True" | "TRUE" | "1" | "Y" | "y" => Some(true),
                "false" | "False" | "FALSE" | "0" | "N" | "n" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
    /// Numeric array contents as f64, whatever the stored element type.
    pub fn as_f64_array(&self) -> Option<Vec<f64>> {
        match self {
            DomValue::ArrayF64(v) => Some(v.clone()),
            DomValue::ArrayF32(v) => Some(v.iter().map(|&x| x as f64).collect()),
            DomValue::ArrayI32(v) => Some(v.iter().map(|&x| x as f64).collect()),
            DomValue::ArrayI64(v) => Some(v.iter().map(|&x| x as f64).collect()),
            DomValue::ArrayBool(v) => Some(v.iter().map(|&x| if x { 1.0 } else { 0.0 }).collect()),
            DomValue::Int(v) => Some(vec![*v as f64]),
            DomValue::Float(v) => Some(vec![*v]),
            _ => None,
        }
    }
    pub fn as_i64_array(&self) -> Option<Vec<i64>> {
        match self {
            DomValue::ArrayI64(v) => Some(v.clone()),
            DomValue::ArrayI32(v) => Some(v.iter().map(|&x| x as i64).collect()),
            DomValue::ArrayF64(v) => Some(v.iter().map(|&x| f64_to_i64(x)).collect()),
            DomValue::ArrayF32(v) => Some(v.iter().map(|&x| f64_to_i64(x as f64)).collect()),
            DomValue::Int(v) => Some(vec![*v]),
            DomValue::Float(v) => Some(vec![f64_to_i64(*v)]),
            _ => None,
        }
    }
    pub fn array_len(&self) -> Option<usize> {
        match self {
            DomValue::ArrayI32(v) => Some(v.len()),
            DomValue::ArrayI64(v) => Some(v.len()),
            DomValue::ArrayF32(v) => Some(v.len()),
            DomValue::ArrayF64(v) => Some(v.len()),
            DomValue::ArrayBool(v) => Some(v.len()),
            DomValue::ArrayBlob(v) => Some(v.len()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DomNode {
    pub name: String,
    pub values: Vec<DomValue>,
    pub children: Vec<DomNode>,
}

impl DomNode {
    pub fn new(name: impl Into<String>) -> DomNode {
        DomNode { name: name.into(), values: Vec::new(), children: Vec::new() }
    }
    pub fn child(&self, name: &str) -> Option<&DomNode> {
        self.children.iter().find(|c| c.name == name)
    }
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a DomNode> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }
    /// Walk a `/`-separated path of child names.
    pub fn find_path(&self, path: &str) -> Option<&DomNode> {
        let mut node = self;
        for part in path.split('/').filter(|p| !p.is_empty()) {
            node = node.child(part)?;
        }
        Some(node)
    }
    pub fn value_i64(&self, index: usize) -> Option<i64> {
        self.values.get(index).and_then(|v| v.as_i64())
    }
    pub fn value_f64(&self, index: usize) -> Option<f64> {
        self.values.get(index).and_then(|v| v.as_f64())
    }
    pub fn value_str(&self, index: usize) -> Option<&str> {
        self.values.get(index).and_then(|v| v.as_str())
    }
    /// First value as a numeric array (the common `Vertices: *N { a: }`
    /// / binary-array shape), also accepting a flat list of scalars as
    /// written by old ASCII exporters.
    pub fn numeric_array(&self) -> Vec<f64> {
        if let Some(first) = self.values.first() {
            if let Some(arr) = first.as_f64_array() {
                if first.array_len().is_some() {
                    return arr;
                }
            }
        }
        // ASCII form: child `a` holds the scalars, or values are scalars.
        if let Some(a) = self.child("a") {
            return a.values.iter().filter_map(|v| v.as_f64()).collect();
        }
        self.values.iter().filter_map(|v| v.as_f64()).collect()
    }
    pub fn integer_array(&self) -> Vec<i64> {
        if let Some(first) = self.values.first() {
            if first.array_len().is_some() {
                if let Some(arr) = first.as_i64_array() {
                    return arr;
                }
            }
        }
        if let Some(a) = self.child("a") {
            return a.values.iter().filter_map(|v| v.as_i64()).collect();
        }
        self.values.iter().filter_map(|v| v.as_i64()).collect()
    }
}

/// Split an FBX object name value: binary files store
/// `"Name\x00\x01Class"`, ASCII files store `"Class::Name"` (or just
/// the name). Returns `(name, class)`.
pub fn split_fbx_name(raw: &str) -> (String, String) {
    if let Some(pos) = raw.find('\u{0}') {
        let name = &raw[..pos];
        let class = raw[pos..].trim_start_matches(['\u{0}', '\u{1}']);
        return (name.to_string(), class.to_string());
    }
    if let Some(pos) = raw.find("::") {
        return (raw[pos + 2..].to_string(), raw[..pos].to_string());
    }
    (raw.to_string(), String::new())
}

// ---------------------------------------------------------- binary parse

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.remaining() < n {
            return Err(Error::truncated("binary FBX ends unexpectedly").at(self.pos));
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u32_le(&mut self) -> Result<u32> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u64_le(&mut self) -> Result<u64> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }
    fn i16_le(&mut self) -> Result<i16> {
        let b = self.take(2)?;
        Ok(i16::from_le_bytes([b[0], b[1]]))
    }
    fn i32_le(&mut self) -> Result<i32> {
        Ok(self.u32_le()? as i32)
    }
    fn i64_le(&mut self) -> Result<i64> {
        Ok(self.u64_le()? as i64)
    }
    fn f32_le(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32_le()?))
    }
    fn f64_le(&mut self) -> Result<f64> {
        Ok(f64::from_bits(self.u64_le()?))
    }
}

fn read_binary_array<T>(
    r: &mut Reader,
    elem_size: usize,
    mut decode: impl FnMut(&[u8]) -> T,
) -> Result<Vec<T>> {
    let count = r.u32_le()? as usize;
    let encoding = r.u32_le()?;
    let compressed_len = r.u32_le()? as usize;
    let raw_len = count
        .checked_mul(elem_size)
        .ok_or_else(|| Error::invalid("binary FBX array size overflow"))?;
    let bytes: Vec<u8> = match encoding {
        0 => r.take(raw_len)?.to_vec(),
        1 => {
            let compressed = r.take(compressed_len)?;
            zlib_decompress(compressed, Some(raw_len))
                .map_err(|e| e.at(r.pos.saturating_sub(compressed_len)))?
        }
        _ => {
            return Err(Error::new(
                ErrorKind::UnsupportedFeature,
                format!("binary FBX array encoding {encoding}"),
            )
            .at(r.pos))
        }
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(decode(&bytes[i * elem_size..(i + 1) * elem_size]));
    }
    Ok(out)
}

fn read_binary_value(r: &mut Reader) -> Result<DomValue> {
    let kind = r.u8()?;
    let value = match kind {
        b'Y' => DomValue::Int(r.i16_le()? as i64),
        b'C' => DomValue::Int(if r.u8()? != 0 { 1 } else { 0 }),
        b'I' => DomValue::Int(r.i32_le()? as i64),
        b'L' => DomValue::Int(r.i64_le()?),
        b'F' => DomValue::Float(r.f32_le()? as f64),
        b'D' => DomValue::Float(r.f64_le()?),
        b'S' => {
            let len = r.u32_le()? as usize;
            let bytes = r.take(len)?;
            DomValue::Str(String::from_utf8_lossy(bytes).into_owned())
        }
        b'R' => {
            let len = r.u32_le()? as usize;
            DomValue::Blob(r.take(len)?.to_vec())
        }
        b'f' => DomValue::ArrayF32(read_binary_array(r, 4, |b| {
            f32::from_le_bytes([b[0], b[1], b[2], b[3]])
        })?),
        b'd' => DomValue::ArrayF64(read_binary_array(r, 8, |b| {
            f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
        })?),
        b'i' => DomValue::ArrayI32(read_binary_array(r, 4, |b| {
            i32::from_le_bytes([b[0], b[1], b[2], b[3]])
        })?),
        b'l' => DomValue::ArrayI64(read_binary_array(r, 8, |b| {
            i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
        })?),
        b'b' => DomValue::ArrayBool(read_binary_array(r, 1, |b| b[0] != 0)?),
        b'c' => DomValue::ArrayBool(read_binary_array(r, 1, |b| b[0] != 0)?),
        _ => {
            return Err(Error::invalid(format!(
                "unknown binary FBX property type {:?}",
                kind as char
            ))
            .at(r.pos - 1))
        }
    };
    Ok(value)
}

/// Parse one binary node record; `Ok(None)` for the all-zero sentinel
/// that terminates a child list (and the top level).
fn read_binary_node(r: &mut Reader, version: u32, depth: usize) -> Result<Option<DomNode>> {
    if depth > 512 {
        return Err(Error::invalid("binary FBX nesting too deep").at(r.pos));
    }
    let wide = version >= 7500;
    let start = r.pos;
    let (end_offset, num_props, prop_len) = if wide {
        (r.u64_le()? as usize, r.u64_le()? as usize, r.u64_le()? as usize)
    } else {
        (r.u32_le()? as usize, r.u32_le()? as usize, r.u32_le()? as usize)
    };
    let name_len = r.u8()? as usize;
    if end_offset == 0 && num_props == 0 && prop_len == 0 && name_len == 0 {
        return Ok(None);
    }
    if end_offset <= start || end_offset > r.data.len() {
        return Err(Error::invalid("binary FBX node end offset out of range").at(start));
    }
    let name_bytes = r.take(name_len)?;
    let name = String::from_utf8_lossy(name_bytes).into_owned();
    let props_start = r.pos;
    let mut values = Vec::with_capacity(num_props.min(1 << 20));
    for _ in 0..num_props {
        values.push(read_binary_value(r)?);
    }
    // Property list length is authoritative for skipping: tolerate
    // exporters whose values parse shorter/longer than declared by
    // resyncing to the declared end when it is ahead of us.
    let props_end = props_start + prop_len;
    if r.pos < props_end && props_end <= end_offset {
        r.pos = props_end;
    }
    let mut children = Vec::new();
    if r.pos < end_offset {
        // Nested list, terminated by a sentinel record.
        loop {
            if r.pos >= end_offset {
                break;
            }
            match read_binary_node(r, version, depth + 1)? {
                Some(child) => children.push(child),
                None => break,
            }
        }
    }
    r.pos = end_offset;
    Ok(Some(DomNode { name, values, children }))
}

/// Result of parsing a file into the DOM.
#[derive(Debug, Clone)]
pub struct DomDocument {
    pub root: DomNode,
    /// FBX version (e.g. 7400), 0 when unknown.
    pub version: u32,
    pub format: FileFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    BinaryFbx,
    AsciiFbx,
    Obj,
}

pub fn parse_binary_fbx(data: &[u8]) -> Result<DomDocument> {
    if data.len() < BINARY_MAGIC.len() + 4 || &data[..BINARY_MAGIC.len()] != BINARY_MAGIC {
        return Err(Error::new(ErrorKind::UnrecognizedFileFormat, "missing Kaydara FBX Binary magic"));
    }
    let mut r = Reader { data, pos: BINARY_MAGIC.len() };
    let version = r.u32_le()?;
    if !(1000..=10000).contains(&version) {
        return Err(Error::new(
            ErrorKind::UnsupportedVersion,
            format!("binary FBX version {version}"),
        ));
    }
    let mut root = DomNode::new("");
    loop {
        if r.remaining() == 0 {
            break;
        }
        // Trailing footer (16-byte id + padding) follows the sentinel;
        // a short remainder cannot be a node record.
        let record_min = if version >= 7500 { 25 } else { 13 };
        if r.remaining() < record_min {
            break;
        }
        match read_binary_node(&mut r, version, 0)? {
            Some(node) => root.children.push(node),
            None => break,
        }
    }
    Ok(DomDocument { root, version, format: FileFormat::BinaryFbx })
}

// ----------------------------------------------------------- ASCII parse
//
// Grammar (as written by the FBX SDK and Blender's exporter):
//   node  := IDENT ':' value (',' value)* ('{' node* '}')?
//   value := NUMBER | '"' ... '"' | BAREWORD | '*' NUMBER   (array size)
//   array := IDENT ':' '*' N '{' 'a' ':' number (',' number)* '}'
// Comments run from ';' to end of line. The header comment
// "; FBX 7.4.0 project file" carries the version.

struct AsciiParser<'a> {
    data: &'a [u8],
    pos: usize,
    version: u32,
}

impl<'a> AsciiParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }
    /// Skip whitespace and `;` comments, harvesting the FBX version
    /// from the header comment on the way.
    fn skip_space_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => self.pos += 1,
                Some(b';') => {
                    let start = self.pos;
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                    if self.version == 0 {
                        self.version = parse_ascii_version(&self.data[start..self.pos]);
                    }
                }
                _ => break,
            }
        }
    }
    fn expect(&mut self, byte: u8) -> Result<()> {
        self.skip_space_and_comments();
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(Error::invalid(format!("expected {:?} in ASCII FBX", byte as char)).at(self.pos))
        }
    }
    fn parse_ident(&mut self) -> Result<String> {
        self.skip_space_and_comments();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' || c == b'-' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(Error::invalid("expected identifier in ASCII FBX").at(self.pos));
        }
        Ok(String::from_utf8_lossy(&self.data[start..self.pos]).into_owned())
    }
    fn parse_string(&mut self) -> Result<String> {
        // Opening quote already peeked.
        self.pos += 1;
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c == b'"' {
                let s = String::from_utf8_lossy(&self.data[start..self.pos]).into_owned();
                self.pos += 1;
                return Ok(s);
            }
            self.pos += 1;
        }
        Err(Error::truncated("unterminated string in ASCII FBX").at(start))
    }
    fn parse_value(&mut self) -> Result<DomValue> {
        self.skip_space_and_comments();
        match self.peek() {
            Some(b'"') => Ok(DomValue::Str(self.parse_string()?)),
            Some(b'*') => {
                // Array length marker: value is the declared count; the
                // elements live in the child `a:` node.
                self.pos += 1;
                let (n, used) = parse_int64(&self.data[self.pos..])
                    .ok_or_else(|| Error::invalid("bad ASCII FBX array length").at(self.pos))?;
                self.pos += used;
                Ok(DomValue::Int(n))
            }
            Some(c) if c.is_ascii_digit() || c == b'-' || c == b'+' || c == b'.' => {
                let rest = &self.data[self.pos..];
                // Integer if the whole token is an integer.
                if let Some((iv, used)) = parse_int64(rest) {
                    let after = rest.get(used).copied();
                    if !matches!(after, Some(b'.') | Some(b'e') | Some(b'E')) {
                        self.pos += used;
                        return Ok(DomValue::Int(iv));
                    }
                }
                let (fv, used) = parse_double(rest)
                    .ok_or_else(|| Error::invalid("bad number in ASCII FBX").at(self.pos))?;
                self.pos += used;
                Ok(DomValue::Float(fv))
            }
            Some(_) => {
                // Bare word (enum names like `ByPolygonVertex`, `Y`, ...).
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'/' | b'\\') {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if self.pos == start {
                    return Err(Error::invalid("unexpected character in ASCII FBX").at(self.pos));
                }
                let word = String::from_utf8_lossy(&self.data[start..self.pos]).into_owned();
                // inf/nan written bare.
                if let Some((v, used)) = parse_double(word.as_bytes()) {
                    if used == word.len() && !v.is_finite() {
                        return Ok(DomValue::Float(v));
                    }
                }
                Ok(DomValue::Str(word))
            }
            None => Err(Error::truncated("ASCII FBX ends inside a value").at(self.pos)),
        }
    }
    fn parse_node(&mut self, depth: usize) -> Result<DomNode> {
        if depth > 512 {
            return Err(Error::invalid("ASCII FBX nesting too deep").at(self.pos));
        }
        let name = self.parse_ident()?;
        self.expect(b':')?;
        let mut node = DomNode::new(name);
        // Values until '{' or end of line / '}' / EOF. A value list
        // continues across lines only after a comma (array `a:` lists).
        loop {
            self.skip_space_and_comments();
            match self.peek() {
                Some(b'{') => {
                    self.pos += 1;
                    loop {
                        self.skip_space_and_comments();
                        match self.peek() {
                            Some(b'}') => {
                                self.pos += 1;
                                return Ok(node);
                            }
                            Some(_) => {
                                let child = self.parse_node(depth + 1)?;
                                node.children.push(child);
                            }
                            None => {
                                return Err(Error::truncated("ASCII FBX ends inside a node").at(self.pos))
                            }
                        }
                    }
                }
                Some(b'}') | None => return Ok(node),
                Some(_) => {
                    // Peek: an identifier followed by ':' starts the
                    // next sibling, not a value of this node. This is
                    // how value-less nodes are written.
                    let save = self.pos;
                    if let Ok(_ident) = self.parse_ident() {
                        self.skip_space_and_comments();
                        if self.peek() == Some(b':') {
                            self.pos = save;
                            return Ok(node);
                        }
                    }
                    self.pos = save;
                    let value = self.parse_value()?;
                    node.values.push(value);
                    self.skip_space_and_comments();
                    if self.peek() == Some(b',') {
                        self.pos += 1;
                        // Trailing comma before '{'/'}' is tolerated.
                        self.skip_space_and_comments();
                        if matches!(self.peek(), Some(b'{') | Some(b'}')) {
                            continue;
                        }
                    } else if self.peek() != Some(b'{') {
                        // No comma and no block: node is complete; the
                        // next token belongs to a sibling/parent. But a
                        // same-line second value without comma is also
                        // seen in the wild for `P:` rows — those always
                        // use commas, so stop here.
                        return Ok(node);
                    }
                }
            }
        }
    }
}

/// `; FBX 7.4.0 project file` -> 7400.
fn parse_ascii_version(comment: &[u8]) -> u32 {
    let text = String::from_utf8_lossy(comment);
    let Some(pos) = text.find("FBX") else { return 0 };
    let rest = text[pos + 3..].trim_start();
    let mut parts = [0u32; 3];
    let mut count = 0;
    for part in rest.split('.') {
        if count >= 3 {
            break;
        }
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            break;
        }
        parts[count] = digits.parse().unwrap_or(0);
        count += 1;
        // A part with trailing non-digit text ends the version.
        if digits.len() != part.len() {
            break;
        }
    }
    if count == 0 {
        0
    } else {
        parts[0] * 1000 + parts[1] * 100 + parts[2] * 10
    }
}

pub fn parse_ascii_fbx(data: &[u8]) -> Result<DomDocument> {
    // Strip a UTF-8 BOM if present.
    let data = data.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(data);
    let mut parser = AsciiParser { data, pos: 0, version: 0 };
    let mut root = DomNode::new("");
    loop {
        parser.skip_space_and_comments();
        match parser.peek() {
            None => break,
            Some(b'}') => {
                return Err(Error::invalid("unbalanced '}' in ASCII FBX").at(parser.pos));
            }
            Some(_) => {
                let node = parser.parse_node(0)?;
                root.children.push(node);
            }
        }
    }
    if root.children.is_empty() {
        return Err(Error::new(ErrorKind::UnrecognizedFileFormat, "no ASCII FBX nodes found"));
    }
    let version = if parser.version != 0 {
        parser.version
    } else {
        root.find_path("FBXHeaderExtension/FBXVersion")
            .and_then(|n| n.value_i64(0))
            .map(|v| v as u32)
            .unwrap_or(0)
    };
    Ok(DomDocument { root, version, format: FileFormat::AsciiFbx })
}

// ------------------------------------------------------------------- obj
//
// The original falls back to Wavefront .obj (with .mtl side file,
// omitted here). We produce the same DOM shape the scene builder
// understands via a synthetic structure handled in `load_obj_scene`.

#[derive(Debug, Clone, Default)]
pub struct ObjMesh {
    pub name: String,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    /// (position, uv, normal) index triples, 0-based, `UFBX_NO_INDEX`
    /// for absent uv/normal; faces are fan-triangulated.
    pub triangles: Vec<[(u32, u32, u32); 3]>,
    pub material: String,
}

pub fn parse_obj(data: &[u8]) -> Result<Vec<ObjMesh>> {
    let text = String::from_utf8_lossy(data);
    let mut meshes: Vec<ObjMesh> = Vec::new();
    let mut current = ObjMesh { name: "obj".to_string(), ..Default::default() };
    let mut have_faces = false;
    let mut flush = |meshes: &mut Vec<ObjMesh>, current: &mut ObjMesh, have_faces: &mut bool| {
        if *have_faces {
            meshes.push(std::mem::take(current));
            *have_faces = false;
        }
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(keyword) = parts.next() else { continue };
        let args: Vec<&str> = parts.collect();
        let num = |i: usize| args.get(i).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        match keyword {
            "v" => current.positions.push(Vec3::new(num(0), num(1), num(2))),
            "vn" => current.normals.push(Vec3::new(num(0), num(1), num(2))),
            "vt" => current.uvs.push(Vec2::new(num(0), num(1))),
            "o" | "g" => {
                if have_faces {
                    let (pos, nor, uv) = (
                        std::mem::take(&mut current.positions),
                        std::mem::take(&mut current.normals),
                        std::mem::take(&mut current.uvs),
                    );
                    flush(&mut meshes, &mut current, &mut have_faces);
                    current.positions = pos;
                    current.normals = nor;
                    current.uvs = uv;
                }
                if let Some(name) = args.first() {
                    current.name = name.to_string();
                }
            }
            "usemtl" => {
                if let Some(name) = args.first() {
                    current.material = name.to_string();
                }
            }
            "f" => {
                let resolve = |idx: i64, count: usize| -> u32 {
                    if idx > 0 {
                        (idx - 1) as u32
                    } else if idx < 0 {
                        (count as i64 + idx).max(0) as u32
                    } else {
                        UFBX_NO_INDEX
                    }
                };
                let mut corners: Vec<(u32, u32, u32)> = Vec::new();
                for arg in &args {
                    let fields: Vec<&str> = arg.split('/').collect();
                    let p = fields.first().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                    let t = fields.get(1).and_then(|s| s.parse::<i64>().ok());
                    let n = fields.get(2).and_then(|s| s.parse::<i64>().ok());
                    corners.push((
                        resolve(p, current.positions.len()),
                        t.map(|v| resolve(v, current.uvs.len())).unwrap_or(UFBX_NO_INDEX),
                        n.map(|v| resolve(v, current.normals.len())).unwrap_or(UFBX_NO_INDEX),
                    ));
                }
                if corners.len() >= 3 {
                    have_faces = true;
                    for i in 1..corners.len() - 1 {
                        current.triangles.push([corners[0], corners[i], corners[i + 1]]);
                    }
                }
            }
            _ => {}
        }
    }
    flush(&mut meshes, &mut current, &mut have_faces);
    if meshes.is_empty() {
        return Err(Error::new(ErrorKind::UnrecognizedFileFormat, "no faces in .obj data"));
    }
    Ok(meshes)
}

/// Sniff the format and parse into the DOM (`.obj` is returned as an
/// empty DOM with `format == Obj`; use [`load_memory`] for scenes).
pub fn parse_dom(data: &[u8]) -> Result<DomDocument> {
    if data.starts_with(BINARY_MAGIC) {
        parse_binary_fbx(data)
    } else {
        // ASCII FBX has `NodeName:` lines / an FBX header comment;
        // .obj has v/f lines. Prefer FBX when either marker is present.
        let head = &data[..data.len().min(4096)];
        let head_text = String::from_utf8_lossy(head);
        if head_text.contains("FBX") || head_text.contains(':') {
            parse_ascii_fbx(data)
        } else {
            // Validate as obj, but DOM callers get an empty tree.
            let _ = parse_obj(data)?;
            Ok(DomDocument { root: DomNode::new(""), version: 0, format: FileFormat::Obj })
        }
    }
}

// ------------------------------------------------------------ properties
//
// `Properties70 { P: "Name", "Type", "Label", "Flags", values... }`.
// The original resolves these against per-element default tables; here
// the raw typed values are kept and looked up by name, with the same
// coercions (number -> vec3 splat, etc.) at the call sites.

#[derive(Debug, Clone, PartialEq)]
pub enum PropValue {
    Bool(bool),
    Int(i64),
    Real(f64),
    Vec2(Vec2),
    Vec3(Vec3),
    Vec4(Vec4),
    String(String),
    Blob(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub name: String,
    /// FBX type name as written (`"double"`, `"Vector3D"`, `"Color"`,
    /// `"enum"`, `"KString"`, ...).
    pub type_name: String,
    pub label: String,
    pub flags: String,
    pub value: PropValue,
    /// All numeric components as written (for types wider than Vec4).
    pub components: Vec<f64>,
}

impl Prop {
    pub fn as_f64(&self) -> f64 {
        match &self.value {
            PropValue::Real(v) => *v,
            PropValue::Int(v) => *v as f64,
            PropValue::Bool(v) => if *v { 1.0 } else { 0.0 },
            PropValue::Vec2(v) => v.x,
            PropValue::Vec3(v) => v.x,
            PropValue::Vec4(v) => v.x,
            PropValue::String(s) => parse_double(s.as_bytes()).map(|(v, _)| v).unwrap_or(0.0),
            PropValue::Blob(_) => 0.0,
        }
    }
    pub fn as_i64(&self) -> i64 {
        match &self.value {
            PropValue::Int(v) => *v,
            PropValue::Bool(v) => if *v { 1 } else { 0 },
            _ => f64_to_i64(self.as_f64()),
        }
    }
    pub fn as_bool(&self) -> bool {
        match &self.value {
            PropValue::Bool(v) => *v,
            PropValue::String(s) => matches!(s.as_str(), "true" | "True" | "1" | "Y"),
            _ => self.as_f64() != 0.0,
        }
    }
    pub fn as_vec3(&self) -> Vec3 {
        match &self.value {
            PropValue::Vec3(v) => *v,
            PropValue::Vec4(v) => v.xyz(),
            PropValue::Vec2(v) => Vec3::new(v.x, v.y, 0.0),
            _ => Vec3::splat(self.as_f64()),
        }
    }
    pub fn as_vec4(&self) -> Vec4 {
        match &self.value {
            PropValue::Vec4(v) => *v,
            PropValue::Vec3(v) => Vec4::new(v.x, v.y, v.z, 1.0),
            PropValue::Vec2(v) => Vec4::new(v.x, v.y, 0.0, 1.0),
            _ => {
                let s = self.as_f64();
                Vec4::new(s, s, s, 1.0)
            }
        }
    }
    pub fn as_str(&self) -> &str {
        match &self.value {
            PropValue::String(s) => s,
            _ => "",
        }
    }
    /// Animatable properties carry the `A` flag (or `A+` etc.).
    pub fn is_animatable(&self) -> bool {
        self.flags.contains('A')
    }
    pub fn is_user_defined(&self) -> bool {
        self.flags.contains('U')
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Props {
    pub props: Vec<Prop>,
}
impl Props {
    pub fn find(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.name == name)
    }
    pub fn get_f64(&self, name: &str, default: f64) -> f64 {
        self.find(name).map(|p| p.as_f64()).unwrap_or(default)
    }
    pub fn get_i64(&self, name: &str, default: i64) -> i64 {
        self.find(name).map(|p| p.as_i64()).unwrap_or(default)
    }
    pub fn get_bool(&self, name: &str, default: bool) -> bool {
        self.find(name).map(|p| p.as_bool()).unwrap_or(default)
    }
    pub fn get_vec3(&self, name: &str, default: Vec3) -> Vec3 {
        self.find(name).map(|p| p.as_vec3()).unwrap_or(default)
    }
    pub fn get_vec4(&self, name: &str, default: Vec4) -> Vec4 {
        self.find(name).map(|p| p.as_vec4()).unwrap_or(default)
    }
    pub fn get_str<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.find(name).map(|p| p.as_str()).unwrap_or(default)
    }
    pub fn set(&mut self, prop: Prop) {
        if let Some(existing) = self.props.iter_mut().find(|p| p.name == prop.name) {
            *existing = prop;
        } else {
            self.props.push(prop);
        }
    }
}

/// Parse a `Properties70` (or legacy `Properties60`) node.
pub fn parse_props(node: &DomNode) -> Props {
    let mut out = Props::default();
    for p in node.children_named("P") {
        let Some(name) = p.value_str(0) else { continue };
        let type_name = p.value_str(1).unwrap_or("").to_string();
        let label = p.value_str(2).unwrap_or("").to_string();
        let flags = p.value_str(3).unwrap_or("").to_string();
        let raw = &p.values[4.min(p.values.len())..];
        let components: Vec<f64> = raw.iter().filter_map(|v| v.as_f64()).collect();
        let value = match raw.first() {
            Some(DomValue::Str(s)) => PropValue::String(s.clone()),
            Some(DomValue::Blob(b)) => PropValue::Blob(b.clone()),
            _ => {
                let lower = type_name.to_ascii_lowercase();
                if lower.contains("bool") {
                    PropValue::Bool(components.first().copied().unwrap_or(0.0) != 0.0)
                } else if lower == "int"
                    || lower == "enum"
                    || lower == "integer"
                    || lower == "longlong"
                    || lower == "object"
                {
                    PropValue::Int(raw.first().and_then(|v| v.as_i64()).unwrap_or(0))
                } else {
                    match components.len() {
                        0 => PropValue::Real(0.0),
                        1 => PropValue::Real(components[0]),
                        2 => PropValue::Vec2(Vec2::new(components[0], components[1])),
                        3 => PropValue::Vec3(Vec3::new(components[0], components[1], components[2])),
                        _ => PropValue::Vec4(Vec4::new(
                            components[0],
                            components[1],
                            components[2],
                            components[3],
                        )),
                    }
                }
            }
        };
        out.props.push(Prop {
            name: name.to_string(),
            type_name,
            label,
            flags,
            value,
            components,
        });
    }
    out
}

/// Properties of an element node, from whichever container it uses.
fn element_props(node: &DomNode) -> Props {
    if let Some(p70) = node.child("Properties70") {
        parse_props(p70)
    } else if let Some(p60) = node.child("Properties60") {
        parse_props(p60)
    } else {
        Props::default()
    }
}

// ----------------------------------------------------------------- scene

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ElementType {
    #[default]
    Unknown,
    Node,
    Mesh,
    Light,
    Camera,
    Bone,
    Empty,
    LineCurve,
    NurbsCurve,
    NurbsSurface,
    SkinDeformer,
    SkinCluster,
    BlendDeformer,
    BlendChannel,
    BlendShape,
    CacheDeformer,
    CacheFile,
    Material,
    Texture,
    Video,
    Shader,
    AnimStack,
    AnimLayer,
    AnimValue,
    AnimCurve,
    DisplayLayer,
    SelectionSet,
    SelectionNode,
    Character,
    Constraint,
    AudioLayer,
    AudioClip,
    Pose,
    MetadataObject,
    Marker,
    LodGroup,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    /// `OO` object-object or `OP` object-property.
    pub kind: String,
    pub src: i64,
    pub dst: i64,
    /// Property name for `OP` connections.
    pub dst_prop: String,
}

/// One FBX object (an entry under `Objects:`), before/after linking.
/// Scene collections below reference these by index.
#[derive(Debug, Clone)]
pub struct Element {
    pub id: i64,
    pub name: String,
    /// Class/subclass as written, e.g. `Model`/`Mesh`, `Geometry`/`Mesh`.
    pub class: String,
    pub subclass: String,
    pub element_type: ElementType,
    pub props: Props,
    /// Index into the typed collection for this element, if any.
    pub typed_index: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InheritMode {
    #[default]
    Normal,
    IgnoreParentScale,
    ComponentwiseScale,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub element: usize,
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub is_root: bool,
    /// Attached mesh/light/camera/etc element indices.
    pub attribs: Vec<usize>,
    pub mesh: Option<usize>,
    pub light: Option<usize>,
    pub camera: Option<usize>,
    pub materials: Vec<usize>,
    pub local_transform: Transform,
    /// Euler rotation as written (degrees) + order, kept because
    /// animation curves animate the Euler components.
    pub euler_rotation: Vec3,
    pub rotation_order: RotationOrder,
    pub pre_rotation: Vec3,
    pub post_rotation: Vec3,
    pub rotation_pivot: Vec3,
    pub scaling_pivot: Vec3,
    pub rotation_offset: Vec3,
    pub scaling_offset: Vec3,
    pub inherit_mode: InheritMode,
    pub visible: bool,
    /// World matrix, filled by [`Scene::update_world_transforms`].
    pub world_matrix: Matrix,
    pub world_transform: Transform,
}

impl Node {
    fn new(element: usize, name: String) -> Node {
        Node {
            element,
            name,
            parent: None,
            children: Vec::new(),
            is_root: false,
            attribs: Vec::new(),
            mesh: None,
            light: None,
            camera: None,
            materials: Vec::new(),
            local_transform: Transform::IDENTITY,
            euler_rotation: Vec3::ZERO,
            rotation_order: RotationOrder::Xyz,
            pre_rotation: Vec3::ZERO,
            post_rotation: Vec3::ZERO,
            rotation_pivot: Vec3::ZERO,
            scaling_pivot: Vec3::ZERO,
            rotation_offset: Vec3::ZERO,
            scaling_offset: Vec3::ZERO,
            inherit_mode: InheritMode::Normal,
            visible: true,
            world_matrix: Matrix::IDENTITY,
            world_transform: Transform::IDENTITY,
        }
    }
    /// Local matrix including pivots/offsets/pre/post rotation, in the
    /// FBX order: T * Roff * Rp * Rpre * R * Rpost^-1 * Rp^-1 *
    /// Soff * Sp * S * Sp^-1.
    pub fn local_matrix(&self) -> Matrix {
        self.local_matrix_with(self.local_transform.translation, self.euler_rotation, self.local_transform.scale)
    }
    pub fn local_matrix_with(&self, translation: Vec3, euler_degrees: Vec3, scale: Vec3) -> Matrix {
        let t = |v: Vec3| Matrix::from_cols(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            v,
        );
        let r = |e: Vec3| Matrix::from_quat(Quat::from_euler_degrees(e, self.rotation_order));
        let s = Matrix::from_cols(
            Vec3::new(scale.x, 0.0, 0.0),
            Vec3::new(0.0, scale.y, 0.0),
            Vec3::new(0.0, 0.0, scale.z),
            Vec3::ZERO,
        );
        t(translation)
            .mul(t(self.rotation_offset))
            .mul(t(self.rotation_pivot))
            .mul(r(self.pre_rotation))
            .mul(r(euler_degrees))
            .mul(r(self.post_rotation).inverse())
            .mul(t(self.rotation_pivot.neg()))
            .mul(t(self.scaling_offset))
            .mul(t(self.scaling_pivot))
            .mul(s)
            .mul(t(self.scaling_pivot.neg()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingMode {
    ByPolygonVertex,
    ByPolygon,
    ByVertex,
    ByEdge,
    AllSame,
    None,
}
impl MappingMode {
    fn from_str(s: &str) -> MappingMode {
        match s {
            "ByPolygonVertex" => MappingMode::ByPolygonVertex,
            "ByPolygon" => MappingMode::ByPolygon,
            "ByVertice" | "ByVertex" | "ByControlPoint" => MappingMode::ByVertex,
            "ByEdge" => MappingMode::ByEdge,
            "AllSame" => MappingMode::AllSame,
            _ => MappingMode::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceMode {
    Direct,
    IndexToDirect,
    Index,
}
impl ReferenceMode {
    fn from_str(s: &str) -> ReferenceMode {
        match s {
            "IndexToDirect" => ReferenceMode::IndexToDirect,
            "Index" => ReferenceMode::Index,
            _ => ReferenceMode::Direct,
        }
    }
}

/// A resolved per-corner attribute layer (normals/UVs/colours).
#[derive(Debug, Clone)]
pub struct Vec3Layer {
    pub name: String,
    pub mapping: MappingMode,
    /// Values already resolved through the index array, in file order.
    pub values: Vec<Vec3>,
    pub indices: Vec<i64>,
}
#[derive(Debug, Clone)]
pub struct Vec2Layer {
    pub name: String,
    pub mapping: MappingMode,
    pub values: Vec<Vec2>,
    pub indices: Vec<i64>,
}
#[derive(Debug, Clone)]
pub struct Vec4Layer {
    pub name: String,
    pub mapping: MappingMode,
    pub values: Vec<Vec4>,
    pub indices: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    /// First corner index into `Mesh::corner_indices`.
    pub index_begin: u32,
    pub num_indices: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub element: usize,
    pub name: String,
    pub positions: Vec<Vec3>,
    /// Raw `PolygonVertexIndex`: negative entry `~i` ends a polygon.
    pub polygon_vertex_index: Vec<i32>,
    /// Corner -> position index, polygons concatenated.
    pub corner_indices: Vec<u32>,
    pub faces: Vec<Face>,
    /// Fan-triangulated corner triples (indices into corner list).
    pub triangles: Vec<[u32; 3]>,
    pub normal_layers: Vec<Vec3Layer>,
    pub uv_layers: Vec<Vec2Layer>,
    pub color_layers: Vec<Vec4Layer>,
    /// Per-face material slot, or `UFBX_NO_INDEX`.
    pub face_materials: Vec<u32>,
    pub materials: Vec<usize>,
    pub skin_deformers: Vec<usize>,
    pub blend_deformers: Vec<usize>,
    pub bbox_min: Vec3,
    pub bbox_max: Vec3,
}

impl Mesh {
    pub fn num_corners(&self) -> usize {
        self.corner_indices.len()
    }
    /// Resolve a layer value for a corner, honouring mapping mode.
    /// `face_of_corner` is precomputed by the caller when needed; this
    /// helper covers the common ByPolygonVertex/ByVertex/AllSame cases
    /// and ByPolygon via a linear face lookup.
    pub fn normal_at(&self, layer: usize, corner: usize) -> Option<Vec3> {
        let layer = self.normal_layers.get(layer)?;
        let idx = self.layer_index(layer.mapping, &layer.indices, corner)?;
        layer.values.get(idx).copied()
    }
    pub fn uv_at(&self, layer: usize, corner: usize) -> Option<Vec2> {
        let layer = self.uv_layers.get(layer)?;
        let idx = self.layer_index(layer.mapping, &layer.indices, corner)?;
        layer.values.get(idx).copied()
    }
    pub fn color_at(&self, layer: usize, corner: usize) -> Option<Vec4> {
        let layer = self.color_layers.get(layer)?;
        let idx = self.layer_index(layer.mapping, &layer.indices, corner)?;
        layer.values.get(idx).copied()
    }
    fn layer_index(&self, mapping: MappingMode, indices: &[i64], corner: usize) -> Option<usize> {
        let raw = match mapping {
            MappingMode::ByPolygonVertex => {
                if indices.is_empty() {
                    corner as i64
                } else {
                    *indices.get(corner)?
                }
            }
            MappingMode::ByVertex => {
                let vertex = *self.corner_indices.get(corner)? as usize;
                if indices.is_empty() {
                    vertex as i64
                } else {
                    *indices.get(vertex)?
                }
            }
            MappingMode::ByPolygon => {
                let face = self.face_of_corner(corner)?;
                if indices.is_empty() {
                    face as i64
                } else {
                    *indices.get(face)?
                }
            }
            MappingMode::AllSame => {
                if indices.is_empty() {
                    0
                } else {
                    *indices.first()?
                }
            }
            MappingMode::ByEdge | MappingMode::None => return None,
        };
        if raw < 0 {
            None
        } else {
            Some(raw as usize)
        }
    }
    pub fn face_of_corner(&self, corner: usize) -> Option<usize> {
        self.faces.iter().position(|f| {
            corner >= f.index_begin as usize
                && corner < (f.index_begin + f.num_indices) as usize
        })
    }
    /// Geometric face normal (Newell's method).
    pub fn face_normal(&self, face: usize) -> Vec3 {
        if self.positions.is_empty() {
            return Vec3::ZERO;
        }
        let Some(f) = self.faces.get(face) else { return Vec3::ZERO };
        let mut n = Vec3::ZERO;
        for i in 0..f.num_indices as usize {
            let a = self.positions[self.corner_indices[f.index_begin as usize + i] as usize];
            let b = self.positions
                [self.corner_indices[f.index_begin as usize + (i + 1) % f.num_indices as usize] as usize];
            n.x += (a.y - b.y) * (a.z + b.z);
            n.y += (a.z - b.z) * (a.x + b.x);
            n.z += (a.x - b.x) * (a.y + b.y);
        }
        n.normalized()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Material {
    pub element: usize,
    pub name: String,
    pub shading_model: String,
    pub diffuse_color: Vec4,
    pub diffuse_factor: f64,
    pub specular_color: Vec4,
    pub specular_factor: f64,
    pub shininess: f64,
    pub emissive_color: Vec4,
    pub emissive_factor: f64,
    pub ambient_color: Vec4,
    pub ambient_factor: f64,
    pub transparent_color: Vec4,
    pub transparency_factor: f64,
    pub opacity: f64,
    pub roughness: f64,
    pub metallic: f64,
    /// (property name, texture element index) from OP connections.
    pub textures: Vec<(String, usize)>,
    pub props: Props,
}

#[derive(Debug, Clone, Default)]
pub struct Texture {
    pub element: usize,
    pub name: String,
    pub filename: String,
    pub relative_filename: String,
    pub uv_set: String,
    pub translation: Vec3,
    pub rotation: Vec3,
    pub scaling: Vec3,
    pub wrap_u: String,
    pub wrap_v: String,
    /// Embedded video element, if connected.
    pub video: Option<usize>,
    pub props: Props,
}

#[derive(Debug, Clone, Default)]
pub struct Video {
    pub element: usize,
    pub name: String,
    pub filename: String,
    pub relative_filename: String,
    /// Embedded image bytes (`Content` blob), if present.
    pub content: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightType {
    #[default]
    Point,
    Directional,
    Spot,
    Area,
    Volume,
}
#[derive(Debug, Clone)]
pub struct Light {
    pub element: usize,
    pub name: String,
    pub light_type: LightType,
    pub color: Vec3,
    pub intensity: f64,
    pub inner_angle: f64,
    pub outer_angle: f64,
    pub cast_shadows: bool,
    pub props: Props,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectionMode {
    #[default]
    Perspective,
    Orthographic,
}
#[derive(Debug, Clone)]
pub struct Camera {
    pub element: usize,
    pub name: String,
    pub projection: ProjectionMode,
    pub field_of_view_x: f64,
    pub field_of_view_y: f64,
    pub near_plane: f64,
    pub far_plane: f64,
    pub aspect_width: f64,
    pub aspect_height: f64,
    pub focal_length: f64,
    pub props: Props,
}

#[derive(Debug, Clone, Default)]
pub struct SkinCluster {
    pub element: usize,
    pub name: String,
    /// Bone node element index (via connection), if resolved.
    pub bone_element: Option<usize>,
    pub vertex_indices: Vec<i32>,
    pub weights: Vec<f64>,
    pub transform: Matrix,
    pub transform_link: Matrix,
}

#[derive(Debug, Clone, Default)]
pub struct SkinDeformer {
    pub element: usize,
    pub name: String,
    pub clusters: Vec<usize>,
    pub skinning_method: String,
}

#[derive(Debug, Clone, Default)]
pub struct BlendShape {
    pub element: usize,
    pub name: String,
    pub vertex_indices: Vec<i32>,
    pub position_offsets: Vec<Vec3>,
    pub normal_offsets: Vec<Vec3>,
}

#[derive(Debug, Clone, Default)]
pub struct BlendChannel {
    pub element: usize,
    pub name: String,
    pub deform_percent: f64,
    pub shapes: Vec<usize>,
    pub full_weights: Vec<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct BlendDeformer {
    pub element: usize,
    pub name: String,
    pub channels: Vec<usize>,
}

// -------------------------------------------------------------- animation

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Interpolation {
    ConstantNext,
    #[default]
    Linear,
    Cubic,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExtrapolationMode {
    #[default]
    Constant,
    Repetition,
    Mirror,
    Slope,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tangent {
    /// (dt, dv) slope handle; `dv/dt` is the derivative.
    pub dx: f64,
    pub dy: f64,
}
impl Default for Tangent {
    fn default() -> Self {
        Tangent { dx: 0.0, dy: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe {
    /// Seconds.
    pub time: f64,
    pub value: f64,
    pub interpolation: Interpolation,
    pub left_tangent: Tangent,
    pub right_tangent: Tangent,
}

#[derive(Debug, Clone, Default)]
pub struct AnimCurve {
    pub element: usize,
    pub name: String,
    pub keyframes: Vec<Keyframe>,
    pub pre_extrapolation: ExtrapolationMode,
    pub post_extrapolation: ExtrapolationMode,
    pub min_time: f64,
    pub max_time: f64,
    pub min_value: f64,
    pub max_value: f64,
}

impl AnimCurve {
    fn finish(&mut self) {
        self.keyframes
            .sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap_or(std::cmp::Ordering::Equal));
        if let (Some(first), Some(last)) = (self.keyframes.first(), self.keyframes.last()) {
            self.min_time = first.time;
            self.max_time = last.time;
        }
        self.min_value = self.keyframes.iter().map(|k| k.value).fold(f64::INFINITY, f64::min);
        self.max_value = self.keyframes.iter().map(|k| k.value).fold(f64::NEG_INFINITY, f64::max);
        if self.keyframes.is_empty() {
            self.min_value = 0.0;
            self.max_value = 0.0;
        }
    }
    /// Sample the curve at `time` seconds (`ufbx_evaluate_curve`).
    pub fn evaluate(&self, time: f64, default_value: f64) -> f64 {
        let keys = &self.keyframes;
        if keys.is_empty() {
            return default_value;
        }
        if keys.len() == 1 {
            return keys[0].value;
        }
        let mut t = time;
        if t < self.min_time {
            t = extrapolate_time(t, self.min_time, self.max_time, self.pre_extrapolation);
            if t < self.min_time {
                return match self.pre_extrapolation {
                    ExtrapolationMode::Slope => {
                        let (a, b) = (keys[0], keys[1]);
                        let slope = tangent_slope(a.right_tangent, a, b);
                        a.value + slope * (time - a.time)
                    }
                    _ => keys[0].value,
                };
            }
        }
        if t > self.max_time {
            t = extrapolate_time(t, self.min_time, self.max_time, self.post_extrapolation);
            if t > self.max_time {
                return match self.post_extrapolation {
                    ExtrapolationMode::Slope => {
                        let n = keys.len();
                        let (a, b) = (keys[n - 2], keys[n - 1]);
                        let slope = tangent_slope(b.left_tangent, a, b);
                        b.value + slope * (time - b.time)
                    }
                    _ => keys[keys.len() - 1].value,
                };
            }
        }
        // Binary search for the segment [i, i+1] containing t.
        let mut lo = 0usize;
        let mut hi = keys.len() - 1;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if keys[mid].time <= t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (a, b) = (keys[lo], keys[lo + 1]);
        if t <= a.time {
            return a.value;
        }
        if t >= b.time {
            return b.value;
        }
        let span = b.time - a.time;
        if span <= 0.0 {
            return b.value;
        }
        let u = (t - a.time) / span;
        match a.interpolation {
            Interpolation::ConstantNext => a.value,
            Interpolation::Linear => a.value + (b.value - a.value) * u,
            Interpolation::Cubic => {
                // Cubic Hermite with FBX tangents (dy/dx slopes).
                let m0 = tangent_slope(a.right_tangent, a, b) * span;
                let m1 = tangent_slope(b.left_tangent, a, b) * span;
                let u2 = u * u;
                let u3 = u2 * u;
                (2.0 * u3 - 3.0 * u2 + 1.0) * a.value
                    + (u3 - 2.0 * u2 + u) * m0
                    + (-2.0 * u3 + 3.0 * u2) * b.value
                    + (u3 - u2) * m1
            }
        }
    }
}

fn tangent_slope(tangent: Tangent, a: Keyframe, b: Keyframe) -> f64 {
    if tangent.dx.abs() > 1e-12 {
        tangent.dy / tangent.dx
    } else if (b.time - a.time).abs() > 1e-12 {
        (b.value - a.value) / (b.time - a.time)
    } else {
        0.0
    }
}

fn extrapolate_time(t: f64, min: f64, max: f64, mode: ExtrapolationMode) -> f64 {
    let span = max - min;
    if span <= 0.0 {
        return t;
    }
    match mode {
        ExtrapolationMode::Constant | ExtrapolationMode::Slope => t,
        ExtrapolationMode::Repetition => min + (t - min).rem_euclid(span),
        ExtrapolationMode::Mirror => {
            let cycle = (t - min).rem_euclid(2.0 * span);
            if cycle <= span {
                min + cycle
            } else {
                min + 2.0 * span - cycle
            }
        }
    }
}

/// An `AnimationCurveNode`: animated property components of one target
/// element (e.g. `d|X`, `d|Y`, `d|Z` of `Lcl Translation`).
#[derive(Debug, Clone, Default)]
pub struct AnimValue {
    pub element: usize,
    pub name: String,
    /// Target element index and property name from the OP connection.
    pub target_element: Option<usize>,
    pub target_prop: String,
    /// Component curves by connection property (`d|X` etc.).
    pub curves: Vec<(String, usize)>,
    pub props: Props,
}
impl AnimValue {
    pub fn curve_for(&self, component: &str) -> Option<usize> {
        self.curves.iter().find(|(n, _)| n == component).map(|(_, c)| *c)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AnimLayer {
    pub element: usize,
    pub name: String,
    pub weight: f64,
    pub anim_values: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct AnimStack {
    pub element: usize,
    pub name: String,
    pub layers: Vec<usize>,
    pub time_begin: f64,
    pub time_end: f64,
}

// ------------------------------------------------------------------ scene

#[derive(Debug, Clone, Default)]
pub struct Metadata {
    pub version: u32,
    pub exporter: String,
    pub exporter_version: String,
    pub creator: String,
    pub original_filename: String,
    pub axes: CoordinateAxes,
    pub unit_meters: f64,
    pub frame_rate: f64,
    pub time_mode: i64,
    pub ambient_color: Vec3,
    pub props: Props,
}
impl Default for CoordinateAxes {
    fn default() -> Self {
        CoordinateAxes::RIGHT_HANDED_Y_UP
    }
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub metadata: Metadata,
    pub format: Option<FileFormat>,
    pub elements: Vec<Element>,
    pub connections: Vec<Connection>,
    pub nodes: Vec<Node>,
    pub root_node: Option<usize>,
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub videos: Vec<Video>,
    pub lights: Vec<Light>,
    pub cameras: Vec<Camera>,
    pub skin_deformers: Vec<SkinDeformer>,
    pub skin_clusters: Vec<SkinCluster>,
    pub blend_deformers: Vec<BlendDeformer>,
    pub blend_channels: Vec<BlendChannel>,
    pub blend_shapes: Vec<BlendShape>,
    pub anim_stacks: Vec<AnimStack>,
    pub anim_layers: Vec<AnimLayer>,
    pub anim_values: Vec<AnimValue>,
    pub anim_curves: Vec<AnimCurve>,
    /// Non-fatal problems found while interpreting (missing targets,
    /// unknown classes, ...), like the original's warnings list.
    pub warnings: Vec<String>,
}

impl Scene {
    pub fn element_by_id(&self, id: i64) -> Option<usize> {
        self.elements.iter().position(|e| e.id == id)
    }
    pub fn find_node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
    pub fn find_material(&self, name: &str) -> Option<usize> {
        self.materials.iter().position(|m| m.name == name)
    }
    /// Recompute every node's world matrix/transform from locals.
    pub fn update_world_transforms(&mut self) {
        // Parents may not precede children in `nodes`; walk from roots.
        let roots: Vec<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.parent.is_none())
            .map(|(i, _)| i)
            .collect();
        for root in roots {
            self.update_subtree(root, Matrix::IDENTITY, Vec3::ONE, 0);
        }
    }
    fn update_subtree(&mut self, index: usize, parent_world: Matrix, parent_scale: Vec3, depth: usize) {
        if depth > self.nodes.len() {
            return; // cyclic hierarchy in a malformed file
        }
        let (local, inherit, scale) = {
            let node = &self.nodes[index];
            (node.local_matrix(), node.inherit_mode, node.local_transform.scale)
        };
        let world = match inherit {
            InheritMode::Normal => parent_world.mul(local),
            InheritMode::IgnoreParentScale => {
                // Strip parent scale: use parent rotation/translation only.
                let parent_t = parent_world.to_transform();
                let unscaled = Matrix::from_transform(Transform {
                    translation: parent_t.translation,
                    rotation: parent_t.rotation,
                    scale: Vec3::ONE,
                });
                unscaled.mul(local)
            }
            InheritMode::ComponentwiseScale => {
                let parent_t = parent_world.to_transform();
                let compensated = Matrix::from_transform(Transform {
                    translation: parent_t.translation,
                    rotation: parent_t.rotation,
                    scale: Vec3::new(
                        if parent_scale.x.abs() > 1e-12 { 1.0 / parent_scale.x } else { 1.0 },
                        if parent_scale.y.abs() > 1e-12 { 1.0 / parent_scale.y } else { 1.0 },
                        if parent_scale.z.abs() > 1e-12 { 1.0 / parent_scale.z } else { 1.0 },
                    ),
                });
                parent_world.mul(compensated).mul(local)
            }
        };
        let children = self.nodes[index].children.clone();
        self.nodes[index].world_matrix = world;
        self.nodes[index].world_transform = world.to_transform();
        let world_scale = Vec3::new(
            parent_scale.x * scale.x,
            parent_scale.y * scale.y,
            parent_scale.z * scale.z,
        );
        for child in children {
            self.update_subtree(child, world, world_scale, depth + 1);
        }
    }

    /// Evaluate an animation stack at `time` seconds: returns a copy of
    /// the scene with animated node local transforms (and visibility)
    /// applied and world transforms recomputed. The original evaluates
    /// in place into a new scene; same contract here.
    pub fn evaluate(&self, stack: Option<usize>, time: f64) -> Scene {
        let mut scene = self.clone();
        let stack_index = stack.or(if scene.anim_stacks.is_empty() { None } else { Some(0) });
        if let Some(stack_index) = stack_index {
            if let Some(stack) = self.anim_stacks.get(stack_index).cloned() {
                for layer_index in stack.layers {
                    let Some(layer) = self.anim_layers.get(layer_index) else { continue };
                    let weight = if layer.weight == 0.0 { 1.0 } else { layer.weight / 100.0 };
                    for &value_index in &layer.anim_values {
                        let Some(value) = self.anim_values.get(value_index) else { continue };
                        scene.apply_anim_value(self, value, time, weight);
                    }
                }
            }
        }
        scene.update_world_transforms();
        scene
    }

    fn apply_anim_value(&mut self, source: &Scene, value: &AnimValue, time: f64, weight: f64) {
        let Some(target) = value.target_element else { return };
        // Only node transform/visibility animation is applied; other
        // animated properties remain available via the curves.
        let Some(node_index) = self
            .nodes
            .iter()
            .position(|n| n.element == target)
        else {
            return;
        };
        let sample = |component: &str, default: f64| -> f64 {
            match value.curve_for(component) {
                Some(curve) => source
                    .anim_curves
                    .get(curve)
                    .map(|c| c.evaluate(time, default))
                    .unwrap_or(default),
                None => {
                    // Default value stored on the curve node (`d|X` props).
                    value.props.get_f64(component, default)
                }
            }
        };
        let blend = |old: f64, new: f64| old + (new - old) * weight;
        let node = &mut self.nodes[node_index];
        match value.target_prop.as_str() {
            "Lcl Translation" => {
                let t = node.local_transform.translation;
                node.local_transform.translation = Vec3::new(
                    blend(t.x, sample("d|X", t.x)),
                    blend(t.y, sample("d|Y", t.y)),
                    blend(t.z, sample("d|Z", t.z)),
                );
            }
            "Lcl Rotation" => {
                let e = node.euler_rotation;
                node.euler_rotation = Vec3::new(
                    blend(e.x, sample("d|X", e.x)),
                    blend(e.y, sample("d|Y", e.y)),
                    blend(e.z, sample("d|Z", e.z)),
                );
                node.local_transform.rotation =
                    Quat::from_euler_degrees(node.euler_rotation, node.rotation_order);
            }
            "Lcl Scaling" => {
                let s = node.local_transform.scale;
                node.local_transform.scale = Vec3::new(
                    blend(s.x, sample("d|X", s.x)),
                    blend(s.y, sample("d|Y", s.y)),
                    blend(s.z, sample("d|Z", s.z)),
                );
            }
            "Visibility" => {
                node.visible = sample("d|Visibility", if node.visible { 1.0 } else { 0.0 }) > 0.5;
            }
            _ => {}
        }
    }
}

// -------------------------------------------------- scene interpretation

fn classify(class: &str, subclass: &str) -> ElementType {
    match (class, subclass) {
        ("Model", _) => ElementType::Node,
        ("Geometry", "Mesh") => ElementType::Mesh,
        ("Geometry", "Shape") => ElementType::BlendShape,
        ("Geometry", s) if s.contains("NurbsCurve") => ElementType::NurbsCurve,
        ("Geometry", s) if s.contains("NurbsSurface") => ElementType::NurbsSurface,
        ("Geometry", "Line") => ElementType::LineCurve,
        ("NodeAttribute", "Light") => ElementType::Light,
        ("NodeAttribute", "Camera") => ElementType::Camera,
        ("NodeAttribute", "LimbNode") | ("NodeAttribute", "Limb") => ElementType::Bone,
        ("NodeAttribute", "Null") => ElementType::Empty,
        ("NodeAttribute", "Marker") => ElementType::Marker,
        ("NodeAttribute", "LODGroup") => ElementType::LodGroup,
        ("Deformer", "Skin") => ElementType::SkinDeformer,
        ("Deformer", "Cluster") => ElementType::SkinCluster,
        ("Deformer", "BlendShape") => ElementType::BlendDeformer,
        ("Deformer", "BlendShapeChannel") => ElementType::BlendChannel,
        ("Material", _) => ElementType::Material,
        ("Texture", _) => ElementType::Texture,
        ("Video", _) => ElementType::Video,
        ("AnimationStack", _) => ElementType::AnimStack,
        ("AnimationLayer", _) => ElementType::AnimLayer,
        ("AnimationCurveNode", _) => ElementType::AnimValue,
        ("AnimationCurve", _) => ElementType::AnimCurve,
        ("DisplayLayer", _) => ElementType::DisplayLayer,
        ("SelectionSet", _) => ElementType::SelectionSet,
        ("SelectionNode", _) => ElementType::SelectionNode,
        ("Character", _) => ElementType::Character,
        ("Constraint", _) => ElementType::Constraint,
        ("AudioLayer", _) => ElementType::AudioLayer,
        ("AudioClip", _) => ElementType::AudioClip,
        ("Pose", _) => ElementType::Pose,
        ("MetadataObject", _) | ("ObjectMetaData", _) => ElementType::MetadataObject,
        ("CacheFile", _) => ElementType::CacheFile,
        ("Shader", _) | ("Implementation", _) => ElementType::Shader,
        _ => ElementType::Unknown,
    }
}

fn vec3_array(node: Option<&DomNode>) -> Vec<Vec3> {
    let Some(node) = node else { return Vec::new() };
    node.numeric_array()
        .chunks_exact(3)
        .map(|c| Vec3::new(c[0], c[1], c[2]))
        .collect()
}
fn vec2_array(node: Option<&DomNode>) -> Vec<Vec2> {
    let Some(node) = node else { return Vec::new() };
    node.numeric_array()
        .chunks_exact(2)
        .map(|c| Vec2::new(c[0], c[1]))
        .collect()
}
fn vec4_array(node: Option<&DomNode>) -> Vec<Vec4> {
    let Some(node) = node else { return Vec::new() };
    node.numeric_array()
        .chunks_exact(4)
        .map(|c| Vec4::new(c[0], c[1], c[2], c[3]))
        .collect()
}

fn layer_mapping(node: &DomNode) -> (MappingMode, ReferenceMode, String) {
    let mapping = node
        .child("MappingInformationType")
        .and_then(|n| n.value_str(0))
        .map(MappingMode::from_str)
        .unwrap_or(MappingMode::None);
    let reference = node
        .child("ReferenceInformationType")
        .and_then(|n| n.value_str(0))
        .map(ReferenceMode::from_str)
        .unwrap_or(ReferenceMode::Direct);
    let name = node
        .child("Name")
        .and_then(|n| n.value_str(0))
        .unwrap_or("")
        .to_string();
    (mapping, reference, name)
}

fn parse_mesh(element: usize, name: String, node: &DomNode) -> Mesh {
    let mut mesh = Mesh { element, name, ..Default::default() };
    mesh.positions = vec3_array(node.child("Vertices"));
    let pvi = node
        .child("PolygonVertexIndex")
        .map(|n| n.integer_array())
        .unwrap_or_default();
    mesh.polygon_vertex_index = pvi.iter().map(|&v| v as i32).collect();
    // Decode polygons: negative index ~i terminates a polygon.
    let mut face_begin = 0u32;
    for &raw in &mesh.polygon_vertex_index {
        let (index, last) = if raw < 0 { (!raw, true) } else { (raw, false) };
        if index >= 0 && (index as usize) < mesh.positions.len() {
            mesh.corner_indices.push(index as u32);
        } else {
            mesh.corner_indices.push(0);
        }
        if last {
            let count = mesh.corner_indices.len() as u32 - face_begin;
            if count >= 3 {
                mesh.faces.push(Face { index_begin: face_begin, num_indices: count });
                for i in 1..count - 1 {
                    mesh.triangles.push([face_begin, face_begin + i, face_begin + i + 1]);
                }
            }
            face_begin = mesh.corner_indices.len() as u32;
        }
    }
    if face_begin < mesh.corner_indices.len() as u32 {
        // Unterminated final polygon (some exporters): keep if usable.
        let count = mesh.corner_indices.len() as u32 - face_begin;
        if count >= 3 {
            mesh.faces.push(Face { index_begin: face_begin, num_indices: count });
            for i in 1..count - 1 {
                mesh.triangles.push([face_begin, face_begin + i, face_begin + i + 1]);
            }
        }
    }
    for layer in node.children_named("LayerElementNormal") {
        let (mapping, reference, name) = layer_mapping(layer);
        let indices = if reference == ReferenceMode::Direct {
            Vec::new()
        } else {
            layer.child("NormalsIndex").map(|n| n.integer_array()).unwrap_or_default()
        };
        mesh.normal_layers.push(Vec3Layer {
            name,
            mapping,
            values: vec3_array(layer.child("Normals")),
            indices,
        });
    }
    for layer in node.children_named("LayerElementUV") {
        let (mapping, reference, name) = layer_mapping(layer);
        let indices = if reference == ReferenceMode::Direct {
            Vec::new()
        } else {
            layer.child("UVIndex").map(|n| n.integer_array()).unwrap_or_default()
        };
        mesh.uv_layers.push(Vec2Layer {
            name,
            mapping,
            values: vec2_array(layer.child("UV")),
            indices,
        });
    }
    for layer in node.children_named("LayerElementColor") {
        let (mapping, reference, name) = layer_mapping(layer);
        let indices = if reference == ReferenceMode::Direct {
            Vec::new()
        } else {
            layer.child("ColorIndex").map(|n| n.integer_array()).unwrap_or_default()
        };
        mesh.color_layers.push(Vec4Layer {
            name,
            mapping,
            values: vec4_array(layer.child("Colors")),
            indices,
        });
    }
    if let Some(layer) = node.child("LayerElementMaterial") {
        let (mapping, _, _) = layer_mapping(layer);
        let mats = layer.child("Materials").map(|n| n.integer_array()).unwrap_or_default();
        mesh.face_materials = match mapping {
            MappingMode::AllSame => {
                vec![mats.first().copied().unwrap_or(-1).max(0) as u32; mesh.faces.len()]
            }
            MappingMode::ByPolygon => mesh
                .faces
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    mats.get(i).copied().unwrap_or(-1).max(0) as u32
                })
                .collect(),
            _ => vec![0; mesh.faces.len()],
        };
        if mats.is_empty() {
            mesh.face_materials = vec![UFBX_NO_INDEX; mesh.faces.len()];
        }
    } else {
        mesh.face_materials = vec![UFBX_NO_INDEX; mesh.faces.len()];
    }
    if !mesh.positions.is_empty() {
        let mut min = mesh.positions[0];
        let mut max = mesh.positions[0];
        for p in &mesh.positions {
            min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
            max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
        }
        mesh.bbox_min = min;
        mesh.bbox_max = max;
    }
    mesh
}

fn parse_node_transform(node: &mut Node, props: &Props) {
    node.local_transform.translation = props.get_vec3("Lcl Translation", Vec3::ZERO);
    node.euler_rotation = props.get_vec3("Lcl Rotation", Vec3::ZERO);
    node.local_transform.scale = props.get_vec3("Lcl Scaling", Vec3::ONE);
    node.rotation_order = RotationOrder::from_i64(props.get_i64("RotationOrder", 0));
    node.pre_rotation = props.get_vec3("PreRotation", Vec3::ZERO);
    node.post_rotation = props.get_vec3("PostRotation", Vec3::ZERO);
    node.rotation_pivot = props.get_vec3("RotationPivot", Vec3::ZERO);
    node.scaling_pivot = props.get_vec3("ScalingPivot", Vec3::ZERO);
    node.rotation_offset = props.get_vec3("RotationOffset", Vec3::ZERO);
    node.scaling_offset = props.get_vec3("ScalingOffset", Vec3::ZERO);
    node.inherit_mode = match props.get_i64("InheritType", 0) {
        1 => InheritMode::IgnoreParentScale,
        2 => InheritMode::ComponentwiseScale,
        _ => InheritMode::Normal,
    };
    node.visible = props.get_bool("Visibility", true)
        && props.get_f64("Visibility", 1.0) > 0.0;
    node.local_transform.rotation =
        Quat::from_euler_degrees(node.euler_rotation, node.rotation_order);
}

fn parse_anim_curve(element: usize, name: String, node: &DomNode) -> AnimCurve {
    let times = node.child("KeyTime").map(|n| n.integer_array()).unwrap_or_default();
    let values = node
        .child("KeyValueFloat")
        .map(|n| n.numeric_array())
        .unwrap_or_default();
    let flags = node.child("KeyAttrFlags").map(|n| n.integer_array()).unwrap_or_default();
    let attr = node
        .child("KeyAttrDataFloat")
        .map(|n| n.numeric_array())
        .unwrap_or_default();
    let ref_counts = node
        .child("KeyAttrRefCount")
        .map(|n| n.integer_array())
        .unwrap_or_default();
    // KeyAttrDataFloat holds 4 floats per *attribute set*; consecutive
    // keys may share a set via KeyAttrRefCount.
    let mut attr_index = 0usize;
    let mut attr_remaining = ref_counts.first().copied().unwrap_or(0);
    let mut ref_index = 0usize;
    let count = times.len().min(values.len());
    let mut keyframes: Vec<Keyframe> = Vec::with_capacity(count);
    for i in 0..count {
        if attr_remaining <= 0 && !ref_counts.is_empty() {
            if i > 0 {
                attr_index += 1;
                ref_index += 1;
            }
            attr_remaining = ref_counts.get(ref_index).copied().unwrap_or(1);
        }
        attr_remaining -= 1;
        let flag = flags.get(attr_index).copied().unwrap_or(0x8) as u32;
        let a = |j: usize| attr.get(attr_index * 4 + j).copied().unwrap_or(0.0);
        let interpolation = if flag & 0x2 != 0 {
            Interpolation::ConstantNext
        } else if flag & 0x8 != 0 {
            Interpolation::Cubic
        } else {
            Interpolation::Linear
        };
        // attr[0] = right slope, attr[1] = next key's left slope
        // (user tangents); auto tangents are solved below.
        keyframes.push(Keyframe {
            time: fbx_time_to_seconds(times[i]),
            value: values[i],
            interpolation,
            left_tangent: Tangent { dx: 1.0, dy: 0.0 },
            right_tangent: Tangent { dx: 1.0, dy: a(0) },
        });
        if i > 0 {
            // Previous key's attr[1] was this key's left slope; it was
            // stored when the previous attribute set was read. Re-read
            // it via the previous attr index approximation: user
            // tangent files repeat sets per key, so use current a(1)
            // only when it belongs to the previous key. The simple,
            // common case (one set per key) is handled by remembering
            // it in the loop below through `pending_left`.
            let _ = a(1);
        }
    }
    // Second pass: tangents. User tangents (0x400) keep file slopes;
    // auto/TCB tangents get a Catmull-Rom style slope (the original
    // solves the full auto-tangent equations; see STATUS).
    let n = keyframes.len();
    for i in 0..n {
        let flag = flags.get(i.min(flags.len().saturating_sub(1))).copied().unwrap_or(0x8) as u32;
        let user = flag & 0x400 != 0 && keyframes[i].interpolation == Interpolation::Cubic;
        if !user {
            let slope = if n < 2 {
                0.0
            } else if i == 0 {
                let (a, b) = (keyframes[0], keyframes[1]);
                if (b.time - a.time).abs() > 1e-12 {
                    (b.value - a.value) / (b.time - a.time)
                } else {
                    0.0
                }
            } else if i + 1 == n {
                let (a, b) = (keyframes[n - 2], keyframes[n - 1]);
                if (b.time - a.time).abs() > 1e-12 {
                    (b.value - a.value) / (b.time - a.time)
                } else {
                    0.0
                }
            } else {
                let (a, b) = (keyframes[i - 1], keyframes[i + 1]);
                if (b.time - a.time).abs() > 1e-12 {
                    (b.value - a.value) / (b.time - a.time)
                } else {
                    0.0
                }
            };
            keyframes[i].left_tangent = Tangent { dx: 1.0, dy: slope };
            keyframes[i].right_tangent = Tangent { dx: 1.0, dy: slope };
        } else if i > 0 {
            // Left slope of key i is attr[1] of key i-1's set.
            let prev_attr = attr.get((i - 1) * 4 + 1).copied().unwrap_or(0.0);
            keyframes[i].left_tangent = Tangent { dx: 1.0, dy: prev_attr };
        }
    }
    let extrapolation = |name: &str| -> ExtrapolationMode {
        let Some(child) = node.child(name) else { return ExtrapolationMode::Constant };
        match child.child("Type").and_then(|t| t.value_i64(0)).unwrap_or(0) {
            1 => ExtrapolationMode::Repetition,
            2 => ExtrapolationMode::Mirror,
            3 => ExtrapolationMode::Slope,
            _ => ExtrapolationMode::Constant,
        }
    };
    let mut curve = AnimCurve {
        element,
        name,
        keyframes,
        pre_extrapolation: extrapolation("PreExtrapolation"),
        post_extrapolation: extrapolation("PostExtrapolation"),
        ..Default::default()
    };
    curve.finish();
    curve
}

/// Interpret a parsed DOM as a scene (`ufbx_load_memory` core).
pub fn scene_from_dom(doc: &DomDocument) -> Result<Scene> {
    let root = &doc.root;
    let mut scene = Scene {
        format: Some(doc.format),
        ..Default::default()
    };
    scene.metadata.version = doc.version;
    scene.metadata.unit_meters = 0.01;
    scene.metadata.frame_rate = 24.0;

    if let Some(header) = root.child("FBXHeaderExtension") {
        if let Some(v) = header.child("FBXVersion").and_then(|n| n.value_i64(0)) {
            scene.metadata.version = v as u32;
        }
        scene.metadata.creator = header
            .child("Creator")
            .and_then(|n| n.value_str(0))
            .unwrap_or("")
            .to_string();
        if let Some(scene_info) = header.child("SceneInfo") {
            let props = element_props(scene_info);
            scene.metadata.original_filename =
                props.get_str("Original|FileName", "").to_string();
            scene.metadata.exporter = props.get_str("LastSaved|ApplicationName", "").to_string();
            scene.metadata.exporter_version =
                props.get_str("LastSaved|ApplicationVersion", "").to_string();
        }
    }
    if let Some(creator) = root.child("Creator").and_then(|n| n.value_str(0)) {
        if scene.metadata.creator.is_empty() {
            scene.metadata.creator = creator.to_string();
        }
    }
    if let Some(global) = root.child("GlobalSettings") {
        let props = element_props(global);
        let axis = |name: &str, sign: &str, default: CoordinateAxis| {
            match props.find(name) {
                Some(_) => CoordinateAxis::from_axis_sign(
                    props.get_i64(name, 0),
                    props.get_i64(sign, 1),
                ),
                None => default,
            }
        };
        scene.metadata.axes = CoordinateAxes {
            right: axis("CoordAxis", "CoordAxisSign", CoordinateAxis::PositiveX),
            up: axis("UpAxis", "UpAxisSign", CoordinateAxis::PositiveY),
            front: axis("FrontAxis", "FrontAxisSign", CoordinateAxis::PositiveZ),
        };
        // UnitScaleFactor is in centimetres.
        scene.metadata.unit_meters = props.get_f64("UnitScaleFactor", 1.0) * 0.01;
        scene.metadata.ambient_color = props.get_vec3("AmbientColor", Vec3::ZERO);
        scene.metadata.time_mode = props.get_i64("TimeMode", 0);
        scene.metadata.frame_rate = match scene.metadata.time_mode {
            1 => 120.0,
            2 => 100.0,
            3 => 60.0,
            4 => 50.0,
            5 => 48.0,
            6 => 30.0,
            7 => 30.0, // drop-frame
            8 => 29.97,
            9 => 25.0,
            10 => 24.0,
            11 => 1000.0,
            12 => 24.0,
            13 => 96.0,
            14 => 72.0,
            15 => 59.94,
            16 => props.get_f64("CustomFrameRate", 24.0),
            _ => 24.0,
        };
        scene.metadata.props = props;
    }

    // ---- elements -------------------------------------------------
    let objects = root.child("Objects");
    let mut dom_of_element: Vec<Option<usize>> = Vec::new(); // index into objects.children
    if let Some(objects) = objects {
        for (dom_index, obj) in objects.children.iter().enumerate() {
            let id = obj.value_i64(0).unwrap_or(0);
            let raw_name = obj.value_str(1).unwrap_or("");
            let (name, name_class) = split_fbx_name(raw_name);
            let class = if obj.name.is_empty() { name_class.clone() } else { obj.name.clone() };
            let subclass = obj.value_str(2).unwrap_or("").to_string();
            let element_type = classify(&class, &subclass);
            scene.elements.push(Element {
                id,
                name,
                class,
                subclass,
                element_type,
                props: element_props(obj),
                typed_index: None,
            });
            dom_of_element.push(Some(dom_index));
        }
    }
    let id_to_element: HashMap<i64, usize> = scene
        .elements
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id, i))
        .collect();

    // ---- typed collections ---------------------------------------
    for element in 0..scene.elements.len() {
        let (etype, name, subclass) = {
            let e = &scene.elements[element];
            (e.element_type, e.name.clone(), e.subclass.clone())
        };
        let Some(obj) = objects.and_then(|objects| {
            dom_of_element
                .get(element)
                .copied()
                .flatten()
                .and_then(|dom_index| objects.children.get(dom_index))
        }) else {
            continue;
        };
        let props = scene.elements[element].props.clone();
        let typed_index = match etype {
            ElementType::Node => {
                let mut node = Node::new(element, name);
                parse_node_transform(&mut node, &props);
                scene.nodes.push(node);
                Some(scene.nodes.len() - 1)
            }
            ElementType::Mesh => {
                scene.meshes.push(parse_mesh(element, name, obj));
                Some(scene.meshes.len() - 1)
            }
            ElementType::Material => {
                let mut mat = Material {
                    element,
                    name,
                    shading_model: obj
                        .child("ShadingModel")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or("")
                        .to_string(),
                    diffuse_color: props.get_vec4("DiffuseColor", Vec4::new(0.8, 0.8, 0.8, 1.0)),
                    diffuse_factor: props.get_f64("DiffuseFactor", 1.0),
                    specular_color: props.get_vec4("SpecularColor", Vec4::new(0.2, 0.2, 0.2, 1.0)),
                    specular_factor: props.get_f64("SpecularFactor", 1.0),
                    shininess: props.get_f64("ShininessExponent", props.get_f64("Shininess", 20.0)),
                    emissive_color: props.get_vec4("EmissiveColor", Vec4::ZERO),
                    emissive_factor: props.get_f64("EmissiveFactor", 1.0),
                    ambient_color: props.get_vec4("AmbientColor", Vec4::ZERO),
                    ambient_factor: props.get_f64("AmbientFactor", 1.0),
                    transparent_color: props.get_vec4("TransparentColor", Vec4::ZERO),
                    transparency_factor: props.get_f64("TransparencyFactor", 0.0),
                    opacity: props.get_f64("Opacity", 1.0),
                    roughness: props.get_f64("Roughness", 0.5),
                    metallic: props.get_f64("Metallic", 0.0),
                    textures: Vec::new(),
                    props,
                };
                // Maya/Stingray PBR spellings.
                if let Some(p) = mat.props.find("Maya|baseColor") {
                    mat.diffuse_color = p.as_vec4();
                }
                if let Some(p) = mat.props.find("Maya|roughness") {
                    mat.roughness = p.as_f64();
                }
                if let Some(p) = mat.props.find("Maya|metalness") {
                    mat.metallic = p.as_f64();
                }
                scene.materials.push(mat);
                Some(scene.materials.len() - 1)
            }
            ElementType::Texture => {
                scene.textures.push(Texture {
                    element,
                    name,
                    filename: obj
                        .child("FileName")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or_else(|| props.get_str("FileName", ""))
                        .to_string(),
                    relative_filename: obj
                        .child("RelativeFilename")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or("")
                        .to_string(),
                    uv_set: props.get_str("UVSet", "").to_string(),
                    translation: props.get_vec3("Translation", Vec3::ZERO),
                    rotation: props.get_vec3("Rotation", Vec3::ZERO),
                    scaling: props.get_vec3("Scaling", Vec3::ONE),
                    wrap_u: props.get_str("WrapModeU", "").to_string(),
                    wrap_v: props.get_str("WrapModeV", "").to_string(),
                    video: None,
                    props,
                });
                Some(scene.textures.len() - 1)
            }
            ElementType::Video => {
                let content = match obj.child("Content").and_then(|n| n.values.first()) {
                    Some(DomValue::Blob(b)) => b.clone(),
                    Some(DomValue::Str(s)) => s.as_bytes().to_vec(),
                    _ => Vec::new(),
                };
                scene.videos.push(Video {
                    element,
                    name,
                    filename: obj
                        .child("Filename")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or("")
                        .to_string(),
                    relative_filename: obj
                        .child("RelativeFilename")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or("")
                        .to_string(),
                    content,
                });
                Some(scene.videos.len() - 1)
            }
            ElementType::Light => {
                scene.lights.push(Light {
                    element,
                    name,
                    light_type: match props.get_i64("LightType", 0) {
                        1 => LightType::Directional,
                        2 => LightType::Spot,
                        3 => LightType::Area,
                        4 => LightType::Volume,
                        _ => LightType::Point,
                    },
                    color: props.get_vec3("Color", Vec3::ONE),
                    intensity: props.get_f64("Intensity", 100.0),
                    inner_angle: props.get_f64("InnerAngle", 0.0),
                    outer_angle: props.get_f64("OuterAngle", 45.0),
                    cast_shadows: props.get_bool("CastShadows", false),
                    props,
                });
                Some(scene.lights.len() - 1)
            }
            ElementType::Camera => {
                scene.cameras.push(Camera {
                    element,
                    name,
                    projection: if props.get_i64("CameraProjectionType", 0) == 1 {
                        ProjectionMode::Orthographic
                    } else {
                        ProjectionMode::Perspective
                    },
                    field_of_view_x: props.get_f64("FieldOfViewX", 0.0),
                    field_of_view_y: props.get_f64("FieldOfViewY", props.get_f64("FieldOfView", 45.0)),
                    near_plane: props.get_f64("NearPlane", 0.1),
                    far_plane: props.get_f64("FarPlane", 1000.0),
                    aspect_width: props.get_f64("AspectWidth", 0.0),
                    aspect_height: props.get_f64("AspectHeight", 0.0),
                    focal_length: props.get_f64("FocalLength", 0.0),
                    props,
                });
                Some(scene.cameras.len() - 1)
            }
            ElementType::SkinDeformer => {
                scene.skin_deformers.push(SkinDeformer {
                    element,
                    name,
                    clusters: Vec::new(),
                    skinning_method: obj
                        .child("SkinningType")
                        .and_then(|n| n.value_str(0))
                        .unwrap_or("")
                        .to_string(),
                });
                Some(scene.skin_deformers.len() - 1)
            }
            ElementType::SkinCluster => {
                let matrix_of = |child: &str| -> Matrix {
                    obj.child(child)
                        .map(|n| Matrix::from_row_major16(&n.numeric_array()))
                        .unwrap_or(Matrix::IDENTITY)
                };
                scene.skin_clusters.push(SkinCluster {
                    element,
                    name,
                    bone_element: None,
                    vertex_indices: obj
                        .child("Indexes")
                        .map(|n| n.integer_array().iter().map(|&v| v as i32).collect())
                        .unwrap_or_default(),
                    weights: obj.child("Weights").map(|n| n.numeric_array()).unwrap_or_default(),
                    transform: matrix_of("Transform"),
                    transform_link: matrix_of("TransformLink"),
                });
                Some(scene.skin_clusters.len() - 1)
            }
            ElementType::BlendDeformer => {
                scene.blend_deformers.push(BlendDeformer { element, name, channels: Vec::new() });
                Some(scene.blend_deformers.len() - 1)
            }
            ElementType::BlendChannel => {
                scene.blend_channels.push(BlendChannel {
                    element,
                    name,
                    deform_percent: props.get_f64("DeformPercent", 0.0),
                    shapes: Vec::new(),
                    full_weights: obj
                        .child("FullWeights")
                        .map(|n| n.numeric_array())
                        .unwrap_or_default(),
                });
                Some(scene.blend_channels.len() - 1)
            }
            ElementType::BlendShape => {
                scene.blend_shapes.push(BlendShape {
                    element,
                    name,
                    vertex_indices: obj
                        .child("Indexes")
                        .map(|n| n.integer_array().iter().map(|&v| v as i32).collect())
                        .unwrap_or_default(),
                    position_offsets: vec3_array(obj.child("Vertices")),
                    normal_offsets: vec3_array(obj.child("Normals")),
                });
                Some(scene.blend_shapes.len() - 1)
            }
            ElementType::AnimStack => {
                let begin = props
                    .find("LocalStart")
                    .map(|p| fbx_time_to_seconds(p.as_i64()))
                    .unwrap_or(0.0);
                let end = props
                    .find("LocalStop")
                    .map(|p| fbx_time_to_seconds(p.as_i64()))
                    .unwrap_or(0.0);
                scene.anim_stacks.push(AnimStack {
                    element,
                    name,
                    layers: Vec::new(),
                    time_begin: begin,
                    time_end: end,
                });
                Some(scene.anim_stacks.len() - 1)
            }
            ElementType::AnimLayer => {
                scene.anim_layers.push(AnimLayer {
                    element,
                    name,
                    weight: props.get_f64("Weight", 100.0),
                    anim_values: Vec::new(),
                });
                Some(scene.anim_layers.len() - 1)
            }
            ElementType::AnimValue => {
                scene.anim_values.push(AnimValue {
                    element,
                    name,
                    target_element: None,
                    target_prop: String::new(),
                    curves: Vec::new(),
                    props,
                });
                Some(scene.anim_values.len() - 1)
            }
            ElementType::AnimCurve => {
                scene.anim_curves.push(parse_anim_curve(element, name, obj));
                Some(scene.anim_curves.len() - 1)
            }
            _ => {
                let _ = subclass;
                None
            }
        };
        scene.elements[element].typed_index = typed_index;
    }

    // ---- connections ----------------------------------------------
    if let Some(connections) = root.child("Connections") {
        for c in connections.children_named("C") {
            let kind = c.value_str(0).unwrap_or("OO").to_string();
            let (Some(src), Some(dst)) = (c.value_i64(1), c.value_i64(2)) else {
                continue;
            };
            let dst_prop = c.value_str(3).unwrap_or("").to_string();
            scene.connections.push(Connection { kind, src, dst, dst_prop });
        }
    }

    // Synthetic root node (FBX id 0), as in the original.
    let root_element = scene.elements.len();
    scene.elements.push(Element {
        id: 0,
        name: "RootNode".to_string(),
        class: "Model".to_string(),
        subclass: "Root".to_string(),
        element_type: ElementType::Node,
        props: Props::default(),
        typed_index: Some(scene.nodes.len()),
    });
    let mut root_node = Node::new(root_element, "RootNode".to_string());
    root_node.is_root = true;
    scene.nodes.push(root_node);
    scene.root_node = Some(scene.nodes.len() - 1);
    let root_index = scene.nodes.len() - 1;

    let node_index_of_element = |scene: &Scene, element: usize| -> Option<usize> {
        if scene.elements[element].element_type == ElementType::Node {
            scene.elements[element].typed_index
        } else {
            None
        }
    };

    for connection in scene.connections.clone() {
        let src_element = id_to_element.get(&connection.src).copied();
        let dst_element = if connection.dst == 0 {
            Some(root_element)
        } else {
            id_to_element.get(&connection.dst).copied()
        };
        let (Some(src), Some(dst)) = (src_element, dst_element) else {
            if connection.dst != 0 {
                scene.warnings.push(format!(
                    "connection {} {} -> {} references a missing object",
                    connection.kind, connection.src, connection.dst
                ));
            }
            continue;
        };
        let src_type = scene.elements[src].element_type;
        let dst_type = scene.elements[dst].element_type;
        if src_type == ElementType::AnimValue && dst_type != ElementType::AnimLayer {
            // Curve node -> animated object property (often a Model,
            // so this must precede the generic attrib-to-node arm).
            if let Some(value) = scene.elements[src].typed_index {
                scene.anim_values[value].target_element = Some(dst);
                scene.anim_values[value].target_prop = connection.dst_prop.clone();
            }
            continue;
        }
        match (src_type, dst_type) {
            (ElementType::Node, ElementType::Node) => {
                if let (Some(child), Some(parent)) =
                    (node_index_of_element(&scene, src), node_index_of_element(&scene, dst))
                {
                    if child != parent {
                        scene.nodes[child].parent = Some(parent);
                        if !scene.nodes[parent].children.contains(&child) {
                            scene.nodes[parent].children.push(child);
                        }
                    }
                }
            }
            (_, ElementType::Node) => {
                if let Some(node) = node_index_of_element(&scene, dst) {
                    scene.nodes[node].attribs.push(src);
                    match src_type {
                        ElementType::Mesh => {
                            if let Some(mesh) = scene.elements[src].typed_index {
                                scene.nodes[node].mesh = Some(mesh);
                            }
                        }
                        ElementType::Light => {
                            scene.nodes[node].light = scene.elements[src].typed_index;
                        }
                        ElementType::Camera => {
                            scene.nodes[node].camera = scene.elements[src].typed_index;
                        }
                        ElementType::Material => {
                            if let Some(material) = scene.elements[src].typed_index {
                                scene.nodes[node].materials.push(material);
                            }
                        }
                        _ => {}
                    }
                }
            }
            (ElementType::Material, ElementType::Mesh) => {
                if let (Some(material), Some(mesh)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.meshes[mesh].materials.push(material);
                }
            }
            (ElementType::Texture, ElementType::Material) => {
                if let (Some(texture), Some(material)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.materials[material]
                        .textures
                        .push((connection.dst_prop.clone(), texture));
                }
            }
            (ElementType::Video, ElementType::Texture) => {
                if let (Some(video), Some(texture)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.textures[texture].video = Some(video);
                }
            }
            (ElementType::SkinDeformer, ElementType::Mesh) => {
                if let (Some(deformer), Some(mesh)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.meshes[mesh].skin_deformers.push(deformer);
                }
            }
            (ElementType::BlendDeformer, ElementType::Mesh) => {
                if let (Some(deformer), Some(mesh)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.meshes[mesh].blend_deformers.push(deformer);
                }
            }
            (ElementType::SkinCluster, ElementType::SkinDeformer) => {
                if let (Some(cluster), Some(deformer)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.skin_deformers[deformer].clusters.push(cluster);
                }
            }
            (ElementType::Node, ElementType::SkinCluster) => {
                if let Some(cluster) = scene.elements[dst].typed_index {
                    scene.skin_clusters[cluster].bone_element = Some(src);
                }
            }
            (ElementType::BlendChannel, ElementType::BlendDeformer) => {
                if let (Some(channel), Some(deformer)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.blend_deformers[deformer].channels.push(channel);
                }
            }
            (ElementType::BlendShape, ElementType::BlendChannel) => {
                if let (Some(shape), Some(channel)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.blend_channels[channel].shapes.push(shape);
                }
            }
            (ElementType::AnimLayer, ElementType::AnimStack) => {
                if let (Some(layer), Some(stack)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.anim_stacks[stack].layers.push(layer);
                }
            }
            (ElementType::AnimValue, ElementType::AnimLayer) => {
                if let (Some(value), Some(layer)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.anim_layers[layer].anim_values.push(value);
                }
            }
            (ElementType::AnimCurve, ElementType::AnimValue) => {
                if let (Some(curve), Some(value)) =
                    (scene.elements[src].typed_index, scene.elements[dst].typed_index)
                {
                    scene.anim_values[value]
                        .curves
                        .push((connection.dst_prop.clone(), curve));
                }
            }
            (ElementType::AnimValue, _) => {
                // Curve node -> animated object property.
                if let Some(value) = scene.elements[src].typed_index {
                    scene.anim_values[value].target_element = Some(dst);
                    scene.anim_values[value].target_prop = connection.dst_prop.clone();
                }
            }
            _ => {}
        }
    }

    // Orphan nodes hang off the root; mesh materials fall back to the
    // owning node's materials.
    for i in 0..scene.nodes.len() {
        if i != root_index && scene.nodes[i].parent.is_none() {
            scene.nodes[i].parent = Some(root_index);
            scene.nodes[root_index].children.push(i);
        }
    }
    for node in scene.nodes.clone() {
        if let Some(mesh) = node.mesh {
            if scene.meshes[mesh].materials.is_empty() {
                scene.meshes[mesh].materials = node.materials.clone();
            }
        }
    }
    // Anim stack time range from curves when props were absent.
    for stack in scene.anim_stacks.iter_mut() {
        if stack.time_end <= stack.time_begin {
            let mut begin = f64::INFINITY;
            let mut end = f64::NEG_INFINITY;
            for layer in &stack.layers {
                if let Some(layer) = scene.anim_layers.get(*layer) {
                    for value in &layer.anim_values {
                        if let Some(value) = scene.anim_values.get(*value) {
                            for (_, curve) in &value.curves {
                                if let Some(curve) = scene.anim_curves.get(*curve) {
                                    begin = begin.min(curve.min_time);
                                    end = end.max(curve.max_time);
                                }
                            }
                        }
                    }
                }
            }
            if begin.is_finite() {
                stack.time_begin = begin;
                stack.time_end = end;
            }
        }
    }

    scene.update_world_transforms();
    Ok(scene)
}

/// Load a scene from memory: binary FBX, ASCII FBX, or `.obj`
/// (`ufbx_load_memory`).
pub fn load_memory(data: &[u8]) -> Result<Scene> {
    if data.starts_with(BINARY_MAGIC) {
        let doc = parse_binary_fbx(data)?;
        scene_from_dom(&doc)
    } else {
        let head = &data[..data.len().min(8192)];
        let head_text = String::from_utf8_lossy(head);
        let looks_fbx = head_text.contains("FBX")
            || head_text.contains("Objects:")
            || head_text.contains("GlobalSettings:");
        if looks_fbx {
            let doc = parse_ascii_fbx(data)?;
            scene_from_dom(&doc)
        } else {
            load_obj_scene(data)
        }
    }
}

fn load_obj_scene(data: &[u8]) -> Result<Scene> {
    let obj_meshes = parse_obj(data)?;
    let mut scene = Scene { format: Some(FileFormat::Obj), ..Default::default() };
    scene.metadata.unit_meters = 1.0;
    // Root element/node.
    scene.elements.push(Element {
        id: 0,
        name: "RootNode".to_string(),
        class: "Model".to_string(),
        subclass: "Root".to_string(),
        element_type: ElementType::Node,
        props: Props::default(),
        typed_index: Some(0),
    });
    let mut root = Node::new(0, "RootNode".to_string());
    root.is_root = true;
    scene.nodes.push(root);
    scene.root_node = Some(0);

    for obj in obj_meshes {
        let material_index = if obj.material.is_empty() {
            None
        } else if let Some(existing) = scene.find_material(&obj.material) {
            Some(existing)
        } else {
            let element = scene.elements.len();
            scene.elements.push(Element {
                id: element as i64,
                name: obj.material.clone(),
                class: "Material".to_string(),
                subclass: String::new(),
                element_type: ElementType::Material,
                props: Props::default(),
                typed_index: Some(scene.materials.len()),
            });
            scene.materials.push(Material {
                element,
                name: obj.material.clone(),
                diffuse_color: Vec4::new(0.8, 0.8, 0.8, 1.0),
                opacity: 1.0,
                ..Default::default()
            });
            Some(scene.materials.len() - 1)
        };
        // Expand corners: one corner per triangle vertex, sharing the
        // position pool; uv/normal layers are per-corner direct.
        let mut mesh = Mesh {
            element: scene.elements.len() + 1,
            name: obj.name.clone(),
            positions: obj.positions.clone(),
            ..Default::default()
        };
        let mut uv_values: Vec<Vec2> = Vec::new();
        let mut normal_values: Vec<Vec3> = Vec::new();
        for tri in &obj.triangles {
            let begin = mesh.corner_indices.len() as u32;
            for &(p, t, n) in tri {
                mesh.corner_indices.push(if p == UFBX_NO_INDEX { 0 } else { p });
                mesh.polygon_vertex_index.push(p as i32);
                uv_values.push(
                    obj.uvs.get(t as usize).copied().unwrap_or(Vec2::ZERO),
                );
                normal_values.push(
                    obj.normals.get(n as usize).copied().unwrap_or(Vec3::ZERO),
                );
            }
            if let Some(last) = mesh.polygon_vertex_index.last_mut() {
                *last = !*last;
            }
            mesh.faces.push(Face { index_begin: begin, num_indices: 3 });
            mesh.triangles.push([begin, begin + 1, begin + 2]);
            mesh.face_materials.push(if material_index.is_some() { 0 } else { UFBX_NO_INDEX });
        }
        if !obj.uvs.is_empty() {
            mesh.uv_layers.push(Vec2Layer {
                name: String::new(),
                mapping: MappingMode::ByPolygonVertex,
                values: uv_values,
                indices: Vec::new(),
            });
        }
        if !obj.normals.is_empty() {
            mesh.normal_layers.push(Vec3Layer {
                name: String::new(),
                mapping: MappingMode::ByPolygonVertex,
                values: normal_values,
                indices: Vec::new(),
            });
        }
        if let Some(material) = material_index {
            mesh.materials.push(material);
        }
        if !mesh.positions.is_empty() {
            let mut min = mesh.positions[0];
            let mut max = mesh.positions[0];
            for p in &mesh.positions {
                min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
                max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
            }
            mesh.bbox_min = min;
            mesh.bbox_max = max;
        }
        let mesh_index = scene.meshes.len();
        let node_element = scene.elements.len();
        scene.elements.push(Element {
            id: node_element as i64,
            name: obj.name.clone(),
            class: "Model".to_string(),
            subclass: "Mesh".to_string(),
            element_type: ElementType::Node,
            props: Props::default(),
            typed_index: Some(scene.nodes.len()),
        });
        let mesh_element = scene.elements.len();
        mesh.element = mesh_element;
        scene.elements.push(Element {
            id: mesh_element as i64,
            name: obj.name.clone(),
            class: "Geometry".to_string(),
            subclass: "Mesh".to_string(),
            element_type: ElementType::Mesh,
            props: Props::default(),
            typed_index: Some(mesh_index),
        });
        scene.meshes.push(mesh);
        let mut node = Node::new(node_element, obj.name.clone());
        node.parent = Some(0);
        node.mesh = Some(mesh_index);
        node.attribs.push(mesh_element);
        if let Some(material) = material_index {
            node.materials.push(material);
        }
        scene.nodes[0].children.push(scene.nodes.len());
        scene.nodes.push(node);
    }
    scene.update_world_transforms();
    Ok(scene)
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn math_quat_euler_roundtrip() {
        for order in [
            RotationOrder::Xyz,
            RotationOrder::Xzy,
            RotationOrder::Yzx,
            RotationOrder::Yxz,
            RotationOrder::Zxy,
            RotationOrder::Zyx,
        ] {
            let euler = Vec3::new(20.0, -35.0, 50.0);
            let q = Quat::from_euler_degrees(euler, order);
            let back = q.to_euler_degrees(order);
            let q2 = Quat::from_euler_degrees(back, order);
            assert!(q.dot(q2).abs() > 0.999_999, "{order:?}: {euler:?} -> {back:?}");
        }
        let z90 = Quat::from_euler_degrees(Vec3::new(0.0, 0.0, 90.0), RotationOrder::Xyz);
        let rotated = z90.rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx(rotated.x, 0.0) && approx(rotated.y, 1.0));
    }

    #[test]
    fn math_matrix_inverse_and_transform() {
        let t = Transform {
            translation: Vec3::new(1.0, 2.0, 3.0),
            rotation: Quat::from_euler_degrees(Vec3::new(10.0, 20.0, 30.0), RotationOrder::Xyz),
            scale: Vec3::new(2.0, 3.0, 4.0),
        };
        let m = t.to_matrix();
        let p = Vec3::new(0.5, -1.0, 2.0);
        let roundtrip = m.inverse().transform_point(m.transform_point(p));
        assert!(roundtrip.sub(p).length() < 1e-9);
        let back = m.to_transform();
        assert!(back.translation.sub(t.translation).length() < 1e-9);
        assert!(back.scale.sub(t.scale).length() < 1e-9);
        assert!(back.rotation.dot(t.rotation).abs() > 0.999_999);
    }

    #[test]
    fn parse_numbers() {
        assert_eq!(parse_int64(b"-123x"), Some((-123, 4)));
        assert_eq!(parse_uint32_radix(b"ff", 16), Some((255, 2)));
        let (v, used) = parse_double(b"-1.5e2,").unwrap();
        assert!(approx(v, -150.0) && used == 6);
        assert_eq!(parse_double(b"inf").unwrap().0, f64::INFINITY);
        assert!(parse_double(b"nan").unwrap().0.is_nan());
        assert_eq!(scan_ignorecase("ByPolygonVertex", "bypolygon"), Some("Vertex"));
    }

    #[test]
    fn inflate_stored_and_zlib() {
        // zlib stream wrapping a stored deflate block: "hello hello".
        let payload = b"hello hello";
        let mut stream = vec![0x78u8, 0x01, 0x01];
        stream.extend_from_slice(&(payload.len() as u16).to_le_bytes());
        stream.extend_from_slice(&(!(payload.len() as u16)).to_le_bytes());
        stream.extend_from_slice(payload);
        stream.extend_from_slice(&adler32(payload).to_be_bytes());
        assert_eq!(zlib_decompress(&stream, Some(payload.len())).unwrap(), payload);
        // Fixed-Huffman block encoding a single literal 'A' + end:
        // bits LSB-first: BFINAL=1, BTYPE=01, code for 'A' (0x91 in
        // 8-bit fixed code, written MSB-first), end block 256 (7 bits 0).
        // Constructed bit by bit:
        let mut bits: Vec<bool> = vec![true, true, false]; // final, type 01 (LSB first)
        let code_a: u32 = 0b0011_0000 + 65; // fixed lit codes 0-143: 00110000 + sym
        for i in (0..8).rev() {
            bits.push((code_a >> i) & 1 == 1);
        }
        for _ in 0..7 {
            bits.push(false); // end-of-block 256: 0000000
        }
        let mut bytes = vec![0u8; bits.len().div_ceil(8)];
        for (i, bit) in bits.iter().enumerate() {
            if *bit {
                bytes[i / 8] |= 1 << (i % 8);
            }
        }
        assert_eq!(inflate(&bytes, Some(1)).unwrap(), b"A");
    }

    const ASCII_FBX: &str = r#"; FBX 7.4.0 project file
FBXHeaderExtension:  {
    FBXVersion: 7400
    Creator: "test"
}
GlobalSettings:  {
    Properties70:  {
        P: "UpAxis", "int", "Integer", "",1
        P: "UpAxisSign", "int", "Integer", "",1
        P: "UnitScaleFactor", "double", "Number", "",1
    }
}
Objects:  {
    Geometry: 100, "Geometry::Tri", "Mesh" {
        Vertices: *9 {
            a: 0,0,0,1,0,0,0,1,0
        }
        PolygonVertexIndex: *3 {
            a: 0,1,-3
        }
        LayerElementNormal: 0 {
            MappingInformationType: "ByPolygonVertex"
            ReferenceInformationType: "Direct"
            Normals: *9 {
                a: 0,0,1,0,0,1,0,0,1
            }
        }
        LayerElementUV: 0 {
            MappingInformationType: "ByPolygonVertex"
            ReferenceInformationType: "IndexToDirect"
            Name: "UVMap"
            UV: *6 {
                a: 0,0,1,0,0,1
            }
            UVIndex: *3 {
                a: 0,1,2
            }
        }
    }
    Model: 200, "Model::TriNode", "Mesh" {
        Properties70:  {
            P: "Lcl Translation", "Lcl Translation", "", "A",10,20,30
            P: "Lcl Rotation", "Lcl Rotation", "", "A",0,0,90
            P: "Lcl Scaling", "Lcl Scaling", "", "A",1,1,1
        }
    }
    Material: 300, "Material::Mat", "" {
        ShadingModel: "phong"
        Properties70:  {
            P: "DiffuseColor", "Color", "", "A",1,0,0
        }
    }
    AnimationStack: 400, "AnimStack::Take 001", "" {
        Properties70:  {
            P: "LocalStart", "KTime", "Time", "",0
            P: "LocalStop", "KTime", "Time", "",46186158000
        }
    }
    AnimationLayer: 500, "AnimLayer::Base", "" {
    }
    AnimationCurveNode: 600, "AnimCurveNode::T", "" {
        Properties70:  {
            P: "d|X", "Number", "", "A",10
            P: "d|Y", "Number", "", "A",20
            P: "d|Z", "Number", "", "A",30
        }
    }
    AnimationCurve: 700, "AnimCurve::", "" {
        KeyTime: *2 {
            a: 0,46186158000
        }
        KeyValueFloat: *2 {
            a: 10,20
        }
        KeyAttrFlags: *2 {
            a: 4,4
        }
        KeyAttrDataFloat: *8 {
            a: 0,0,0,0,0,0,0,0
        }
    }
}
Connections:  {
    C: "OO",100,200
    C: "OO",300,200
    C: "OO",200,0
    C: "OO",500,400
    C: "OO",600,500
    C: "OP",700,600, "d|X"
    C: "OP",600,200, "Lcl Translation"
}
"#;

    #[test]
    fn ascii_scene_end_to_end() {
        let scene = load_memory(ASCII_FBX.as_bytes()).unwrap();
        assert_eq!(scene.metadata.version, 7400);
        assert_eq!(scene.meshes.len(), 1);
        assert_eq!(scene.meshes[0].positions.len(), 3);
        assert_eq!(scene.meshes[0].faces.len(), 1);
        assert_eq!(scene.meshes[0].triangles.len(), 1);
        assert_eq!(scene.meshes[0].normal_at(0, 0), Some(Vec3::new(0.0, 0.0, 1.0)));
        assert_eq!(scene.meshes[0].uv_at(0, 1), Some(Vec2::new(1.0, 0.0)));
        assert_eq!(scene.materials.len(), 1);
        assert_eq!(scene.materials[0].diffuse_color, Vec4::new(1.0, 0.0, 0.0, 1.0));
        let node = scene.find_node("TriNode").unwrap();
        assert_eq!(scene.nodes[node].mesh, Some(0));
        assert_eq!(scene.nodes[node].parent, scene.root_node);
        assert!(approx(scene.nodes[node].world_transform.translation.x, 10.0));
        // Animation: x goes 10 -> 20 over one second.
        assert_eq!(scene.anim_stacks.len(), 1);
        assert!(approx(scene.anim_stacks[0].time_end, 1.0));
        let evaluated = scene.evaluate(Some(0), 0.5);
        let enode = evaluated.find_node("TriNode").unwrap();
        assert!(approx(evaluated.nodes[enode].local_transform.translation.x, 15.0));
        assert!(approx(evaluated.nodes[enode].local_transform.translation.y, 20.0));
    }

    // Minimal binary FBX writer for the parser test (7400, 32-bit).
    fn bin_node(name: &str, props: &[u8], num_props: u32, children: &[u8], base: usize) -> Vec<u8> {
        let header_len = 13 + name.len();
        let sentinel = if children.is_empty() { 0 } else { 13 };
        let total = header_len + props.len() + children.len() + sentinel;
        let mut out = Vec::new();
        out.extend_from_slice(&((base + total) as u32).to_le_bytes());
        out.extend_from_slice(&num_props.to_le_bytes());
        out.extend_from_slice(&(props.len() as u32).to_le_bytes());
        out.push(name.len() as u8);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(props);
        out.extend_from_slice(children);
        if !children.is_empty() {
            out.extend_from_slice(&[0u8; 13]);
        }
        out
    }
    fn bin_string(s: &str) -> Vec<u8> {
        let mut out = vec![b'S'];
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
        out
    }
    fn bin_i64(v: i64) -> Vec<u8> {
        let mut out = vec![b'L'];
        out.extend_from_slice(&v.to_le_bytes());
        out
    }
    fn bin_f64_array(values: &[f64]) -> Vec<u8> {
        let mut out = vec![b'd'];
        out.extend_from_slice(&(values.len() as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // raw
        out.extend_from_slice(&((values.len() * 8) as u32).to_le_bytes());
        for v in values {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
    fn bin_i32_array(values: &[i32]) -> Vec<u8> {
        let mut out = vec![b'i'];
        out.extend_from_slice(&(values.len() as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&((values.len() * 4) as u32).to_le_bytes());
        for v in values {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }

    #[test]
    fn binary_scene_end_to_end() {
        // Geometry (id 100) + Model (id 200) + Connections.
        // Children are built with placeholder bases, then rebuilt with
        // correct absolute offsets in two passes via a closure.
        let build = |objects_base: usize| -> Vec<u8> {
            let mut cursor = objects_base + 13 + "Objects".len();
            let vertices = bin_node(
                "Vertices",
                &bin_f64_array(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                1,
                &[],
                cursor,
            );
            // Geometry children start after its header+props; compute
            // by building geometry once to measure, then rebuilding.
            let geo_props = [
                bin_i64(100),
                bin_string("Tri\u{0}\u{1}Geometry"),
                bin_string("Mesh"),
            ]
            .concat();
            let geo_header = 13 + "Geometry".len() + geo_props.len();
            let vertices = bin_node(
                "Vertices",
                &bin_f64_array(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                1,
                &[],
                cursor + geo_header,
            );
            let pvi = bin_node(
                "PolygonVertexIndex",
                &bin_i32_array(&[0, 1, -3]),
                1,
                &[],
                cursor + geo_header + vertices.len(),
            );
            let geometry = bin_node(
                "Geometry",
                &geo_props,
                3,
                &[vertices, pvi].concat(),
                cursor,
            );
            cursor += geometry.len();
            let model_props = [
                bin_i64(200),
                bin_string("TriNode\u{0}\u{1}Model"),
                bin_string("Mesh"),
            ]
            .concat();
            let model = bin_node("Model", &model_props, 3, &[], cursor);
            let children = [geometry, model].concat();
            bin_node("Objects", &[], 0, &children, objects_base)
        };
        let header_len = BINARY_MAGIC.len() + 4;
        let objects = build(header_len);
        let connections_base = header_len + objects.len();
        let conn = |src: i64, dst: i64, base: usize| {
            let props = [bin_string("OO"), bin_i64(src), bin_i64(dst)].concat();
            bin_node("C", &props, 3, &[], base)
        };
        let c1 = conn(100, 200, connections_base + 13 + "Connections".len());
        let c2 = conn(200, 0, connections_base + 13 + "Connections".len() + c1.len());
        let connections = bin_node("Connections", &[], 0, &[c1, c2].concat(), connections_base);
        let mut data = BINARY_MAGIC.to_vec();
        data.extend_from_slice(&7400u32.to_le_bytes());
        data.extend_from_slice(&objects);
        data.extend_from_slice(&connections);
        data.extend_from_slice(&[0u8; 13]); // top-level sentinel

        let scene = load_memory(&data).unwrap();
        assert_eq!(scene.metadata.version, 7400);
        assert_eq!(scene.meshes.len(), 1);
        assert_eq!(scene.meshes[0].positions.len(), 3);
        assert_eq!(scene.meshes[0].faces.len(), 1);
        let node = scene.find_node("TriNode").unwrap();
        assert_eq!(scene.nodes[node].mesh, Some(0));
        assert_eq!(scene.nodes[node].parent, scene.root_node);
    }

    #[test]
    fn curve_evaluation_modes() {
        let mut curve = AnimCurve {
            keyframes: vec![
                Keyframe {
                    time: 0.0,
                    value: 0.0,
                    interpolation: Interpolation::Linear,
                    left_tangent: Tangent::default(),
                    right_tangent: Tangent::default(),
                },
                Keyframe {
                    time: 2.0,
                    value: 10.0,
                    interpolation: Interpolation::ConstantNext,
                    left_tangent: Tangent::default(),
                    right_tangent: Tangent::default(),
                },
                Keyframe {
                    time: 4.0,
                    value: 20.0,
                    interpolation: Interpolation::Linear,
                    left_tangent: Tangent::default(),
                    right_tangent: Tangent::default(),
                },
            ],
            ..Default::default()
        };
        curve.finish();
        assert!(approx(curve.evaluate(1.0, -1.0), 5.0));
        assert!(approx(curve.evaluate(3.0, -1.0), 10.0)); // constant-next
        assert!(approx(curve.evaluate(-5.0, -1.0), 0.0)); // constant extrapolation
        curve.post_extrapolation = ExtrapolationMode::Repetition;
        assert!(approx(curve.evaluate(5.0, -1.0), 2.5));
    }

    #[test]
    fn obj_scene() {
        let obj = "o Tri\nv 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 0 1\nusemtl Mat\nf 1/1 2/2 3/3\n";
        let scene = load_memory(obj.as_bytes()).unwrap();
        assert_eq!(scene.format, Some(FileFormat::Obj));
        assert_eq!(scene.meshes.len(), 1);
        assert_eq!(scene.meshes[0].triangles.len(), 1);
        assert_eq!(scene.materials.len(), 1);
        assert_eq!(scene.meshes[0].uv_at(0, 2), Some(Vec2::new(0.0, 1.0)));
    }

    #[test]
    fn rejects_garbage() {
        assert!(load_memory(b"not a scene at all").is_err());
        assert!(parse_binary_fbx(b"Kaydara FBX Binary  \x00\x1a\x00").is_err());
    }
}
