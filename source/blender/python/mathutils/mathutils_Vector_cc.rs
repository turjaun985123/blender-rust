//! Rust equivalent of `mathutils_Vector.cc` (`mathutils.Vector`): an
//! N-component float vector (2+ components) with the full operator and
//! method surface of the Python type — arithmetic, swizzles, length,
//! normalize/reflect/cross/dot/angle/project/lerp/slerp/rotate, track
//! quaternion, resize family, freeze/hash and matrix multiplication.
//! Wrapped/frozen state mirrors the base-math flags; CPython is a stand-in.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Vector.cc";
pub const ORIGINAL_LINES: u32 = 3801;
pub const STATUS: &str = "written-partial: CPython type-object, GC and buffer-protocol FFI replaced by local stand-ins; rotate() accepts quaternion/axis-angle/Euler values instead of arbitrary Python objects";

use std::cmp::Ordering;
use std::ops::{Add, Div, Index, Mul, Neg, Sub};

pub const BASE_MATH_FLAG_IS_WRAP: u8 = 1 << 0;
pub const BASE_MATH_FLAG_IS_FROZEN: u8 = 1 << 1;
pub const BASE_MATH_FLAG_HAS_BUFFER_VIEW: u8 = 1 << 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VectorError {
    Frozen,
    NotFrozen,
    BufferViewActive,
    Dimension(String),
    Value(String),
    ZeroLength(String),
}
impl std::fmt::Display for VectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frozen => write!(f, "cannot modify a frozen Vector"),
            Self::NotFrozen => write!(f, "Vector must be frozen before hashing"),
            Self::BufferViewActive => write!(f, "operation blocked while a buffer view exists"),
            Self::Dimension(m) | Self::Value(m) | Self::ZeroLength(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for VectorError {}
pub type VectorResult<T> = Result<T, VectorError>;

/// Quaternion (w, x, y, z) returned by `to_track_quat` / `rotation_difference`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion(pub [f32; 4]);
impl Quaternion {
    pub fn identity() -> Self { Self([1.0, 0.0, 0.0, 0.0]) }
    pub fn normalized(self) -> Self {
        let [w, x, y, z] = self.0;
        let n = (w * w + x * x + y * y + z * z).sqrt();
        if n <= f32::EPSILON { Self::identity() } else { Self([w / n, x / n, y / n, z / n]) }
    }
    pub fn conjugate(self) -> Self { Self([self.0[0], -self.0[1], -self.0[2], -self.0[3]]) }
    pub fn mul(self, o: Self) -> Self {
        let [w1, x1, y1, z1] = self.0;
        let [w2, x2, y2, z2] = o.0;
        Self([
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
            w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
            w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        ])
    }
    /// Rotate a 3D vector by this quaternion.
    pub fn rotate_vec3(self, v: [f32; 3]) -> [f32; 3] {
        let q = self.normalized();
        let p = Quaternion([0.0, v[0], v[1], v[2]]);
        let r = q.mul(p).mul(q.conjugate());
        [r.0[1], r.0[2], r.0[3]]
    }
}

/// Rotation inputs for `rotate()`.
#[derive(Debug, Clone, PartialEq)]
pub enum Rotation {
    Quaternion(Quaternion),
    AxisAngle { axis: [f32; 3], angle: f32 },
    Euler { angles: [f32; 3], order: String },
    /// 3x3 column-major matrix.
    Matrix3([[f32; 3]; 3]),
}

/// The Vector type.
#[derive(Debug, Clone, PartialEq)]
pub struct Vector {
    data: Vec<f32>,
    pub flag: u8,
    pub cb_user: Option<u64>,
    pub cb_type: u8,
    pub cb_subtype: u8,
}

impl Vector {
    /// `Vector(seq)` / `Vector()` (defaults to 3 zero components upstream
    /// when constructed empty through the type; here explicit).
    pub fn new(data: Vec<f32>) -> VectorResult<Self> {
        if data.len() < 2 {
            return Err(VectorError::Dimension(
                "Vector must have at least 2 components".into(),
            ));
        }
        Ok(Self { data, flag: 0, cb_user: None, cb_type: 0, cb_subtype: 0 })
    }
    pub fn zeros(dim: usize) -> VectorResult<Self> { Self::new(vec![0.0; dim]) }
    /// `Vector.Fill(size, fill=0.0)`.
    pub fn fill(size: usize, fill: f32) -> VectorResult<Self> { Self::new(vec![fill; size]) }
    /// `Vector.Range(start, stop, step=1)`.
    pub fn range(start: i64, stop: i64, step: i64) -> VectorResult<Self> {
        if step == 0 {
            return Err(VectorError::Value("Range step cannot be zero".into()));
        }
        let mut out = Vec::new();
        let mut i = start;
        if step > 0 {
            while i < stop { out.push(i as f32); i += step; }
        } else {
            while i > stop { out.push(i as f32); i += step; }
        }
        Self::new(out)
    }
    /// `Vector.Linspace(start, stop, num)`.
    pub fn linspace(start: f32, stop: f32, num: usize) -> VectorResult<Self> {
        if num < 2 {
            return Err(VectorError::Value("Linspace num must be at least 2".into()));
        }
        let step = (stop - start) / (num - 1) as f32;
        Self::new((0..num).map(|i| start + step * i as f32).collect())
    }
    /// `Vector.Repeat(vector, size)`.
    pub fn repeat(vector: &Vector, size: usize) -> VectorResult<Self> {
        let mut out = Vec::with_capacity(vector.len() * size);
        for _ in 0..size {
            out.extend_from_slice(&vector.data);
        }
        Self::new(out)
    }

    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn as_slice(&self) -> &[f32] { &self.data }
    pub fn to_tuple(&self) -> Vec<f32> { self.data.clone() }
    pub fn copy(&self) -> Vector {
        Vector { data: self.data.clone(), flag: 0, cb_user: None, cb_type: 0, cb_subtype: 0 }
    }

    pub fn is_wrapped(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_WRAP != 0 }
    pub fn is_frozen(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_FROZEN != 0 }
    pub fn is_valid(&self) -> bool { true }
    pub fn owner(&self) -> Option<u64> { self.cb_user }
    pub fn freeze(&mut self) -> VectorResult<()> {
        if self.flag & BASE_MATH_FLAG_HAS_BUFFER_VIEW != 0 {
            return Err(VectorError::BufferViewActive);
        }
        self.flag |= BASE_MATH_FLAG_IS_FROZEN;
        Ok(())
    }
    fn prepare_write(&self) -> VectorResult<()> {
        if self.is_frozen() { Err(VectorError::Frozen) } else { Ok(()) }
    }
    /// Tuple-compatible hash; only frozen vectors may be hashed.
    pub fn hash(&self) -> VectorResult<i64> {
        if !self.is_frozen() {
            return Err(VectorError::NotFrozen);
        }
        Ok(array_hash(&self.data))
    }
    /// Buffer-protocol stand-in: taking a view blocks freeze/resize.
    pub fn get_buffer(&mut self, writable: bool) -> VectorResult<&[f32]> {
        if writable && self.is_frozen() {
            return Err(VectorError::Frozen);
        }
        self.flag |= BASE_MATH_FLAG_HAS_BUFFER_VIEW;
        Ok(&self.data)
    }
    pub fn release_buffer(&mut self) { self.flag &= !BASE_MATH_FLAG_HAS_BUFFER_VIEW; }

    // -- component access (x/y/z/w, swizzles) ------------------------------
    fn axis_index(name: char) -> Option<usize> {
        match name { 'x' => Some(0), 'y' => Some(1), 'z' => Some(2), 'w' => Some(3), _ => None }
    }
    pub fn axis(&self, name: char) -> VectorResult<f32> {
        let i = Self::axis_index(name)
            .filter(|&i| i < self.len())
            .ok_or_else(|| VectorError::Dimension(format!("Vector has no '{name}'")))?;
        Ok(self.data[i])
    }
    pub fn set_axis(&mut self, name: char, value: f32) -> VectorResult<()> {
        self.prepare_write()?;
        let i = Self::axis_index(name)
            .filter(|&i| i < self.len())
            .ok_or_else(|| VectorError::Dimension(format!("Vector has no '{name}'")))?;
        self.data[i] = value;
        Ok(())
    }
    pub fn x(&self) -> f32 { self.data[0] }
    pub fn y(&self) -> f32 { self.data[1] }
    pub fn z(&self) -> VectorResult<f32> { self.axis('z') }
    pub fn w(&self) -> VectorResult<f32> { self.axis('w') }

    /// Swizzle read, e.g. `v.zyx` (also `length` handled separately).
    pub fn swizzle(&self, names: &str) -> VectorResult<Vector> {
        if names.len() == 1 {
            return Err(VectorError::Value("single-component swizzle is a float".into()));
        }
        let mut out = Vec::with_capacity(names.len());
        for c in names.chars() {
            out.push(self.axis(c)?);
        }
        Vector::new(out)
    }
    /// Swizzle write; repeated components are rejected like upstream.
    pub fn set_swizzle(&mut self, names: &str, value: &Vector) -> VectorResult<()> {
        self.prepare_write()?;
        if names.len() != value.len() {
            return Err(VectorError::Dimension("swizzle length mismatch".into()));
        }
        let mut seen = [false; 4];
        let mut idx = Vec::new();
        for c in names.chars() {
            let i = Self::axis_index(c)
                .filter(|&i| i < self.len())
                .ok_or_else(|| VectorError::Dimension(format!("Vector has no '{c}'")))?;
            if seen[i] {
                return Err(VectorError::Value("repeated component in swizzle assignment".into()));
            }
            seen[i] = true;
            idx.push(i);
        }
        for (i, v) in idx.iter().zip(value.data.iter()) {
            self.data[*i] = *v;
        }
        Ok(())
    }

    pub fn get(&self, index: isize) -> VectorResult<f32> {
        let i = normalize_index(index, self.len())?;
        Ok(self.data[i])
    }
    pub fn set(&mut self, index: isize, value: f32) -> VectorResult<()> {
        self.prepare_write()?;
        let i = normalize_index(index, self.len())?;
        self.data[i] = value;
        Ok(())
    }
    /// Slice assignment `v[a:b] = seq` (step must be 1 or -1 full-cover).
    pub fn set_slice(&mut self, start: isize, stop: isize, values: &[f32]) -> VectorResult<()> {
        self.prepare_write()?;
        let len = self.len() as isize;
        let s = if start < 0 { (len + start).max(0) } else { start.min(len) } as usize;
        let e = if stop < 0 { (len + stop).max(0) } else { stop.min(len) } as usize;
        if e < s || values.len() != e - s {
            return Err(VectorError::Dimension("slice assignment length mismatch".into()));
        }
        self.data[s..e].copy_from_slice(values);
        Ok(())
    }

    // -- magnitude ----------------------------------------------------------
    pub fn length_squared(&self) -> f32 { self.data.iter().map(|v| v * v).sum() }
    pub fn length(&self) -> f32 { self.length_squared().sqrt() }
    pub fn magnitude(&self) -> f32 { self.length() }
    pub fn set_length(&mut self, length: f32) -> VectorResult<()> {
        self.prepare_write()?;
        let cur = self.length();
        if cur <= f32::EPSILON {
            return Err(VectorError::ZeroLength("cannot set length of a zero vector".into()));
        }
        let scale = length / cur;
        for v in &mut self.data {
            *v *= scale;
        }
        Ok(())
    }

    // -- in-place / copying transforms --------------------------------------
    pub fn zero(&mut self) -> VectorResult<()> {
        self.prepare_write()?;
        for v in &mut self.data {
            *v = 0.0;
        }
        Ok(())
    }
    pub fn negate(&mut self) -> VectorResult<()> {
        self.prepare_write()?;
        for v in &mut self.data {
            *v = -*v;
        }
        Ok(())
    }
    pub fn normalize(&mut self) -> VectorResult<()> {
        self.prepare_write()?;
        let l = self.length();
        if l > 0.0 {
            for v in &mut self.data {
                *v /= l;
            }
        }
        Ok(())
    }
    pub fn normalized(&self) -> Vector {
        let mut v = self.copy();
        let _ = v.normalize();
        v
    }
    pub fn resize(&mut self, dim: usize) -> VectorResult<()> {
        self.prepare_write()?;
        if self.is_wrapped() || self.cb_user.is_some() {
            return Err(VectorError::Dimension("cannot resize wrapped Vector".into()));
        }
        if self.flag & BASE_MATH_FLAG_HAS_BUFFER_VIEW != 0 {
            return Err(VectorError::BufferViewActive);
        }
        if dim < 2 {
            return Err(VectorError::Dimension("Vector size must be at least 2".into()));
        }
        self.data.resize(dim, 0.0);
        Ok(())
    }
    pub fn resized(&self, dim: usize) -> VectorResult<Vector> {
        let mut v = self.copy();
        v.resize(dim)?;
        Ok(v)
    }
    pub fn to_2d(&self) -> Vector { self.resized(2).expect("2d") }
    pub fn resize_2d(&mut self) -> VectorResult<()> { self.resize(2) }
    pub fn to_3d(&self) -> Vector { self.resized(3).expect("3d") }
    pub fn resize_3d(&mut self) -> VectorResult<()> { self.resize(3) }
    pub fn to_4d(&self) -> Vector {
        let mut v = self.resized(4).expect("4d");
        if self.len() < 4 {
            v.data[3] = 1.0; // upstream pads w with 1
        }
        v
    }
    pub fn resize_4d(&mut self) -> VectorResult<()> {
        let pad_w = self.len() < 4;
        self.resize(4)?;
        if pad_w {
            self.data[3] = 1.0;
        }
        Ok(())
    }

    fn check_same(&self, other: &Vector) -> VectorResult<()> {
        if self.len() != other.len() {
            return Err(VectorError::Dimension(format!(
                "Vector dimensions differ: {} vs {}",
                self.len(),
                other.len()
            )));
        }
        Ok(())
    }
    fn check_3d(&self, what: &str) -> VectorResult<[f32; 3]> {
        if self.len() != 3 {
            return Err(VectorError::Dimension(format!("{what} requires a 3D Vector")));
        }
        Ok([self.data[0], self.data[1], self.data[2]])
    }

    pub fn dot(&self, other: &Vector) -> VectorResult<f32> {
        self.check_same(other)?;
        Ok(self.data.iter().zip(other.data.iter()).map(|(a, b)| a * b).sum())
    }
    pub fn cross(&self, other: &Vector) -> VectorResult<Vector> {
        if self.len() == 2 && other.len() == 2 {
            // 2D cross returns a scalar upstream; represented as 2D? No:
            // keep the scalar available via cross_2d, error here.
            return Err(VectorError::Dimension(
                "2D cross product is a scalar; use cross_2d".into(),
            ));
        }
        let a = self.check_3d("cross")?;
        let b = other.check_3d("cross")?;
        Vector::new(vec![
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ])
    }
    pub fn cross_2d(&self, other: &Vector) -> VectorResult<f32> {
        if self.len() != 2 || other.len() != 2 {
            return Err(VectorError::Dimension("cross_2d requires 2D vectors".into()));
        }
        Ok(self.data[0] * other.data[1] - self.data[1] * other.data[0])
    }
    /// A vector orthogonal to this one (3D; axis-aligned fallback).
    pub fn orthogonal(&self) -> VectorResult<Vector> {
        let a = self.check_3d("orthogonal")?;
        let axis = if a[0].abs() < a[1].abs() && a[0].abs() < a[2].abs() {
            [1.0, 0.0, 0.0]
        } else if a[1].abs() < a[2].abs() {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };
        Vector::new(vec![
            a[1] * axis[2] - a[2] * axis[1],
            a[2] * axis[0] - a[0] * axis[2],
            a[0] * axis[1] - a[1] * axis[0],
        ])
        .map(|v| v.normalized())
    }
    pub fn reflect(&self, normal: &Vector) -> VectorResult<Vector> {
        self.check_same(normal)?;
        let d = self.dot(normal)?;
        Vector::new(
            self.data.iter().zip(normal.data.iter()).map(|(v, n)| v - 2.0 * d * n).collect(),
        )
    }
    pub fn project(&self, other: &Vector) -> VectorResult<Vector> {
        self.check_same(other)?;
        let denom = other.length_squared();
        if denom <= f32::EPSILON {
            return Err(VectorError::ZeroLength("cannot project onto a zero vector".into()));
        }
        let scale = self.dot(other)? / denom;
        Ok(other.clone() * scale)
    }
    pub fn angle(&self, other: &Vector) -> VectorResult<f32> {
        self.check_same(other)?;
        let denom = self.length() * other.length();
        if denom <= f32::EPSILON {
            return Err(VectorError::ZeroLength("angle with a zero vector".into()));
        }
        Ok((self.dot(other)? / denom).clamp(-1.0, 1.0).acos())
    }
    /// Signed angle around `axis` (3D) or in-plane (2D).
    pub fn angle_signed(&self, other: &Vector, axis: Option<&Vector>) -> VectorResult<f32> {
        let angle = self.angle(other)?;
        let sign = match (self.len(), axis) {
            (2, _) => {
                if self.cross_2d(other)? < 0.0 { -1.0 } else { 1.0 }
            }
            (3, Some(axis)) => {
                let c = self.cross(other)?;
                if c.dot(axis)? < 0.0 { -1.0 } else { 1.0 }
            }
            _ => return Err(VectorError::Dimension("angle_signed needs an axis for 3D".into())),
        };
        Ok(angle * sign)
    }
    pub fn lerp(&self, other: &Vector, factor: f32) -> VectorResult<Vector> {
        self.check_same(other)?;
        Vector::new(
            self.data
                .iter()
                .zip(other.data.iter())
                .map(|(a, b)| a + (b - a) * factor)
                .collect(),
        )
    }
    /// Spherical interpolation (3D); falls back to lerp when near-parallel.
    pub fn slerp(&self, other: &Vector, factor: f32) -> VectorResult<Vector> {
        self.check_same(other)?;
        let angle = self.angle(other)?;
        if angle.abs() < 1e-6 {
            return self.lerp(other, factor);
        }
        let s = angle.sin();
        let a = ((1.0 - factor) * angle).sin() / s;
        let b = (factor * angle).sin() / s;
        // Preserve interpolated magnitude like upstream.
        let mag = self.length() + (other.length() - self.length()) * factor;
        let v = Vector::new(
            self.data.iter().zip(other.data.iter()).map(|(x, y)| a * x + b * y).collect(),
        )?;
        let mut v = v.normalized();
        v.set_length(mag)?;
        Ok(v)
    }
    /// Quaternion rotating this vector onto `other` (3D).
    pub fn rotation_difference(&self, other: &Vector) -> VectorResult<Quaternion> {
        let a = self.check_3d("rotation_difference")?;
        let b = other.check_3d("rotation_difference")?;
        let va = Vector::new(a.to_vec())?.normalized();
        let vb = Vector::new(b.to_vec())?.normalized();
        let d = va.dot(&vb)?.clamp(-1.0, 1.0);
        if d > 1.0 - 1e-6 {
            return Ok(Quaternion::identity());
        }
        if d < -1.0 + 1e-6 {
            let axis = va.orthogonal()?;
            return Ok(Quaternion([0.0, axis.data[0], axis.data[1], axis.data[2]]));
        }
        let c = va.cross(&vb)?;
        Ok(Quaternion([1.0 + d, c.data[0], c.data[1], c.data[2]]).normalized())
    }
    /// Quaternion aligning `track` axis to this vector, `up` roughly up.
    pub fn to_track_quat(&self, track: &str, up: &str) -> VectorResult<Quaternion> {
        let dir = self.check_3d("to_track_quat")?;
        let v = Vector::new(dir.to_vec())?;
        if v.length() <= f32::EPSILON {
            return Err(VectorError::ZeroLength("to_track_quat of a zero vector".into()));
        }
        let axis_of = |s: &str| -> VectorResult<(usize, f32)> {
            let neg = s.starts_with('-');
            let c = s.chars().last().unwrap_or(' ');
            let idx = match c {
                'X' => 0,
                'Y' => 1,
                'Z' => 2,
                _ => return Err(VectorError::Value(format!("invalid axis '{s}'"))),
            };
            Ok((idx, if neg { -1.0 } else { 1.0 }))
        };
        let (track_idx, track_sign) = axis_of(track)?;
        let (up_idx, up_sign) = axis_of(up)?;
        if track_idx == up_idx {
            return Err(VectorError::Value("track and up axes must differ".into()));
        }
        let forward = v.normalized();
        let mut basis = [[0.0f32; 3]; 3];
        basis[track_idx] = [
            forward.data[0] * track_sign,
            forward.data[1] * track_sign,
            forward.data[2] * track_sign,
        ];
        let mut up_hint = [0.0f32; 3];
        up_hint[up_idx] = up_sign;
        let side_idx = 3 - track_idx - up_idx;
        let cross3 = |a: [f32; 3], b: [f32; 3]| {
            [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        };
        // side = up_hint x track (sign chosen for a right-handed basis)
        let mut side = cross3(up_hint, basis[track_idx]);
        if (track_idx + 1) % 3 != up_idx {
            side = [-side[0], -side[1], -side[2]];
        }
        let sl = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
        if sl <= f32::EPSILON {
            // Direction parallel to up hint: pick any orthogonal side.
            let o = forward.orthogonal()?;
            side = [o.data[0], o.data[1], o.data[2]];
        } else {
            side = [side[0] / sl, side[1] / sl, side[2] / sl];
        }
        basis[side_idx] = side;
        basis[up_idx] = cross3(basis[track_idx], side);
        if (track_idx + 1) % 3 != up_idx {
            let u = basis[up_idx];
            basis[up_idx] = [-u[0], -u[1], -u[2]];
        }
        Ok(quat_from_basis(basis))
    }
    pub fn rotate(&mut self, rotation: &Rotation) -> VectorResult<()> {
        self.prepare_write()?;
        let v = self.check_3d("rotate")?;
        let out = match rotation {
            Rotation::Quaternion(q) => q.rotate_vec3(v),
            Rotation::AxisAngle { axis, angle } => {
                let a = Vector::new(axis.to_vec())?.normalized();
                let half = angle / 2.0;
                let s = half.sin();
                Quaternion([half.cos(), a.data[0] * s, a.data[1] * s, a.data[2] * s])
                    .rotate_vec3(v)
            }
            Rotation::Euler { angles, order } => {
                let mut q = Quaternion::identity();
                for c in order.chars() {
                    let (idx, axis) = match c {
                        'X' => (0, [1.0, 0.0, 0.0]),
                        'Y' => (1, [0.0, 1.0, 0.0]),
                        'Z' => (2, [0.0, 0.0, 1.0]),
                        _ => return Err(VectorError::Value(format!("invalid euler order '{order}'"))),
                    };
                    let half = angles[idx] / 2.0;
                    let s = half.sin();
                    q = q.mul(Quaternion([half.cos(), axis[0] * s, axis[1] * s, axis[2] * s]));
                }
                q.rotate_vec3(v)
            }
            Rotation::Matrix3(m) => [
                m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
                m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
                m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
            ],
        };
        self.data = out.to_vec();
        Ok(())
    }

    /// Element-wise apply, returning a copy (`vec__apply_to_copy`).
    pub fn apply_to_copy(&self, f: impl Fn(f32) -> f32) -> Vector {
        Vector {
            data: self.data.iter().map(|v| f(*v)).collect(),
            flag: 0, cb_user: None, cb_type: 0, cb_subtype: 0,
        }
    }
    pub fn abs(&self) -> Vector { self.apply_to_copy(|v| v.abs()) }

    /// Approximate equality within `eps` per component.
    pub fn almost_equal(&self, other: &Vector, eps: f32) -> bool {
        self.len() == other.len()
            && self.data.iter().zip(other.data.iter()).all(|(a, b)| (a - b).abs() <= eps)
    }
}

fn normalize_index(index: isize, len: usize) -> VectorResult<usize> {
    let i = if index < 0 { len as isize + index } else { index };
    if i < 0 || i >= len as isize {
        return Err(VectorError::Dimension("Vector index out of range".into()));
    }
    Ok(i as usize)
}

fn quat_from_basis(m: [[f32; 3]; 3]) -> Quaternion {
    // m[col][row], column-major rotation matrix.
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quaternion([
            0.25 * s,
            (m[1][2] - m[2][1]) / s,
            (m[2][0] - m[0][2]) / s,
            (m[0][1] - m[1][0]) / s,
        ])
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        Quaternion([
            (m[1][2] - m[2][1]) / s,
            0.25 * s,
            (m[1][0] + m[0][1]) / s,
            (m[2][0] + m[0][2]) / s,
        ])
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        Quaternion([
            (m[2][0] - m[0][2]) / s,
            (m[1][0] + m[0][1]) / s,
            0.25 * s,
            (m[2][1] + m[1][2]) / s,
        ])
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        Quaternion([
            (m[0][1] - m[1][0]) / s,
            (m[2][0] + m[0][2]) / s,
            (m[2][1] + m[1][2]) / s,
            0.25 * s,
        ])
    };
    q.normalized()
}

/// Row-vector multiplication `vector @ matrix` (column-major matrix).
pub fn row_vector_multiplication(vec: &Vector, mat_col_major: &[f32], rows: usize, cols: usize)
    -> VectorResult<Vector>
{
    if vec.len() != rows || mat_col_major.len() != rows * cols {
        return Err(VectorError::Dimension("matrix/vector size mismatch".into()));
    }
    let mut out = vec![0.0f32; cols];
    for c in 0..cols {
        for r in 0..rows {
            out[c] += vec.data[r] * mat_col_major[c * rows + r];
        }
    }
    Vector::new(out)
}

/// Column-vector multiplication `matrix @ vector`.
pub fn column_vector_multiplication(vec: &Vector, mat_col_major: &[f32], rows: usize, cols: usize)
    -> VectorResult<Vector>
{
    if vec.len() != cols || mat_col_major.len() != rows * cols {
        return Err(VectorError::Dimension("matrix/vector size mismatch".into()));
    }
    let mut out = vec![0.0f32; rows];
    for c in 0..cols {
        for r in 0..rows {
            out[r] += mat_col_major[c * rows + r] * vec.data[c];
        }
    }
    Vector::new(out)
}

fn array_hash(array: &[f32]) -> i64 {
    let mut x: u64 = 0x345678;
    for v in array {
        x = (x ^ float_hash(*v as f64)).wrapping_mul(1000003);
    }
    x = x.wrapping_add(array.len() as u64 + 97531);
    if x == u64::MAX { x -= 1; }
    x as i64
}
fn float_hash(v: f64) -> u64 {
    if !v.is_finite() {
        return if v.is_nan() { 0 } else if v > 0.0 { 314159 } else { (-314159i64) as u64 };
    }
    let bits = v.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i32 - 1022;
    let mut m = f64::from_bits((bits & !(0x7ffu64 << 52)) | (1022u64 << 52));
    if v == 0.0 {
        return 0;
    }
    let mut sign = 1i64;
    if m < 0.0 {
        sign = -1;
        m = -m;
    }
    const MOD: u64 = (1u64 << 61) - 1;
    let mut x: u64 = 0;
    while m != 0.0 {
        x = ((x << 28) & MOD) | (x >> 33);
        m *= 268435456.0;
        e -= 28;
        let y = m as u64;
        m -= y as f64;
        x = (x + y) % MOD;
    }
    let e_mod = ((e % 61) + 61) % 61;
    x = ((x << e_mod) & MOD) | (x >> ((61 - e_mod) % 61));
    let x = (x % MOD) as i64 * sign;
    if x == -1 { (-2i64) as u64 } else { x as u64 }
}

// -- operators ---------------------------------------------------------------
impl Add for Vector {
    type Output = VectorResult<Vector>;
    fn add(self, rhs: Vector) -> Self::Output {
        self.check_same(&rhs)?;
        Vector::new(self.data.iter().zip(rhs.data.iter()).map(|(a, b)| a + b).collect())
    }
}
impl Sub for Vector {
    type Output = VectorResult<Vector>;
    fn sub(self, rhs: Vector) -> Self::Output {
        self.check_same(&rhs)?;
        Vector::new(self.data.iter().zip(rhs.data.iter()).map(|(a, b)| a - b).collect())
    }
}
impl Mul<f32> for Vector {
    type Output = Vector;
    fn mul(self, rhs: f32) -> Vector { self.apply_to_copy(|v| v * rhs) }
}
impl Div<f32> for Vector {
    type Output = Vector;
    fn div(self, rhs: f32) -> Vector { self.apply_to_copy(|v| v / rhs) }
}
impl Neg for Vector {
    type Output = Vector;
    fn neg(self) -> Vector { self.apply_to_copy(|v| -v) }
}
impl Index<usize> for Vector {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 { &self.data[i] }
}
impl PartialOrd for Vector {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        for (a, b) in self.data.iter().zip(other.data.iter()) {
            match a.partial_cmp(b) {
                Some(Ordering::Equal) | None => continue,
                ord => return ord,
            }
        }
        self.len().partial_cmp(&other.len())
    }
}
impl std::fmt::Display for Vector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let parts: Vec<String> = self.data.iter().map(|v| format!("{v:.4}")).collect();
        write!(f, "Vector ({})", parts.join(", "))
    }
}

/// Method/attribute surface of the Python type, for module registration.
pub const VECTOR_METHODS: &[&str] = &[
    "zero", "negate", "normalize", "normalized", "resize", "resized", "to_2d",
    "resize_2d", "to_3d", "resize_3d", "to_4d", "resize_4d", "to_tuple",
    "to_track_quat", "orthogonal", "reflect", "cross", "dot", "angle",
    "angle_signed", "rotation_difference", "project", "lerp", "slerp",
    "rotate", "freeze", "copy",
];
pub const VECTOR_CLASSMETHODS: &[&str] = &["Fill", "Range", "Linspace", "Repeat"];
pub const VECTOR_ATTRIBUTES: &[&str] = &[
    "x", "y", "z", "w", "length", "length_squared", "magnitude", "is_wrapped",
    "is_frozen", "is_valid", "owner",
];

#[cfg(test)]
mod tests {
    use super::*;
    fn v3(x: f32, y: f32, z: f32) -> Vector { Vector::new(vec![x, y, z]).unwrap() }
    #[test]
    fn constructors() {
        assert_eq!(Vector::fill(3, 2.0).unwrap().to_tuple(), vec![2.0, 2.0, 2.0]);
        assert_eq!(Vector::range(0, 5, 2).unwrap().to_tuple(), vec![0.0, 2.0, 4.0]);
        assert_eq!(Vector::linspace(0.0, 1.0, 3).unwrap().to_tuple(), vec![0.0, 0.5, 1.0]);
        assert_eq!(Vector::repeat(&v3(1.0, 2.0, 3.0), 2).unwrap().len(), 6);
    }
    #[test]
    fn algebra() {
        let a = v3(1.0, 0.0, 0.0);
        let b = v3(0.0, 1.0, 0.0);
        assert_eq!(a.cross(&b).unwrap().to_tuple(), vec![0.0, 0.0, 1.0]);
        assert_eq!(a.dot(&b).unwrap(), 0.0);
        assert!((a.angle(&b).unwrap() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!((a.clone() + b.clone()).unwrap().to_tuple(), vec![1.0, 1.0, 0.0]);
        assert_eq!(v3(3.0, 4.0, 0.0).length(), 5.0);
        assert_eq!(v3(1.0, 2.0, 3.0).swizzle("zyx").unwrap().to_tuple(), vec![3.0, 2.0, 1.0]);
    }
    #[test]
    fn interp_and_rotate() {
        let a = v3(1.0, 0.0, 0.0);
        let b = v3(0.0, 1.0, 0.0);
        let mid = a.slerp(&b, 0.5).unwrap();
        assert!((mid.length() - 1.0).abs() < 1e-5);
        let q = a.rotation_difference(&b).unwrap();
        let r = q.rotate_vec3([1.0, 0.0, 0.0]);
        assert!((r[1] - 1.0).abs() < 1e-5);
        let mut c = a.clone();
        c.rotate(&Rotation::AxisAngle { axis: [0.0, 0.0, 1.0], angle: std::f32::consts::FRAC_PI_2 })
            .unwrap();
        assert!((c.y() - 1.0).abs() < 1e-5);
    }
    #[test]
    fn freeze_hash_and_resize() {
        let mut a = v3(1.0, 2.0, 3.0);
        assert!(a.hash().is_err());
        a.freeze().unwrap();
        assert!(a.hash().is_ok());
        assert!(a.set_axis('x', 9.0).is_err());
        assert_eq!(v3(1.0, 2.0, 3.0).to_4d().to_tuple(), vec![1.0, 2.0, 3.0, 1.0]);
        assert_eq!(v3(1.0, 2.0, 3.0).to_2d().to_tuple(), vec![1.0, 2.0]);
    }
    #[test]
    fn track_quat() {
        let q = v3(0.0, 0.0, 1.0).to_track_quat("-Z", "Y").unwrap();
        let r = q.rotate_vec3([0.0, 0.0, -1.0]);
        assert!((r[2] - 1.0).abs() < 1e-4, "{r:?}");
    }
}
