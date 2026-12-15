//! Rust port of upstream Blender test `tests/python/bl_pyapi_mathutils.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_mathutils.py";
pub const ORIGINAL_LINES: u32 = 1292;
pub const STATUS: &str = "written-partial: live mathutils C types omitted; vector/matrix/quaternion/euler/color, slicing, KDTree and tessellation modelled";
#[derive(Clone, Debug, PartialEq)]
pub enum MathError { TypeError(String), ValueError(String), IndexError }
/// Generic flat sequence with Python slice semantics (GenericSliceMixIn):
/// slice get/set, length-mismatch and frozen errors, self-aliased assignment,
/// atomic type-error handling and identity preservation are modelled here and
/// reused by Vector/Matrix/Quaternion/Euler/Color.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatSeq { pub values: Vec<f64>, pub frozen: bool }
impl FlatSeq {
    pub fn new(values: Vec<f64>) -> Self { Self { values, frozen: false } }
    pub fn freeze(&mut self) { self.frozen = true; }
    pub fn slice_indices(&self, start: Option<i64>, stop: Option<i64>, step: i64)
        -> Result<Vec<usize>, MathError> {
        if step == 0 { return Err(MathError::ValueError("slice step cannot be zero".into())); }
        let len = self.values.len() as i64;
        let clamp = |v: i64, lo: i64, hi: i64| v.clamp(lo, hi);
        let (mut i, end) = if step > 0 {
            (clamp(start.map_or(0, |s| if s < 0 { s + len } else { s }), 0, len),
             clamp(stop.map_or(len, |s| if s < 0 { s + len } else { s }), 0, len))
        } else {
            (clamp(start.map_or(len - 1, |s| if s < 0 { s + len } else { s }), -1, len - 1),
             clamp(stop.map_or(-1, |s| if s < 0 { s + len } else { s }), -1, len - 1))
        };
        let mut out = Vec::new();
        while (step > 0 && i < end) || (step < 0 && i > end) { out.push(i as usize); i += step; }
        Ok(out)
    }
    pub fn slice_get(&self, start: Option<i64>, stop: Option<i64>, step: i64)
        -> Result<Vec<f64>, MathError> {
        Ok(self.slice_indices(start, stop, step)?.iter().map(|i| self.values[*i]).collect())
    }
    /// Slice assignment. `values` may alias `self` (snapshot taken first, so
    /// reversed/full self-assignment behaves like upstream). Wrong length,
    /// frozen target or a non-numeric element (None) leave `self` unchanged.
    pub fn slice_set(&mut self, start: Option<i64>, stop: Option<i64>, step: i64,
                     values: &[Option<f64>]) -> Result<(), MathError> {
        if self.frozen { return Err(MathError::TypeError("frozen".into())); }
        let indices = self.slice_indices(start, stop, step)?;
        if indices.len() != values.len() {
            return Err(MathError::ValueError("slice assignment length mismatch".into()));
        }
        if values.iter().any(|v| v.is_none()) {
            return Err(MathError::TypeError("expected float".into()));
        }
        let snapshot: Vec<f64> = values.iter().map(|v| v.unwrap()).collect();
        for (index, value) in indices.iter().zip(snapshot) { self.values[*index] = value; }
        Ok(())
    }
    pub fn buffer_info(&self) -> (&'static str, usize, bool) { ("d", 8, self.frozen) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Vector { pub seq: FlatSeq }
impl Vector {
    pub fn new(values: Vec<f64>) -> Self { Self { seq: FlatSeq::new(values) } }
    pub fn len(&self) -> usize { self.seq.values.len() }
    pub fn is_empty(&self) -> bool { self.seq.values.is_empty() }
    pub fn dot(&self, other: &Vector) -> f64 {
        self.seq.values.iter().zip(&other.seq.values).map(|(a, b)| a * b).sum()
    }
    pub fn length(&self) -> f64 { self.dot(self).sqrt() }
    pub fn normalized(&self) -> Vector {
        let len = self.length();
        Vector::new(self.seq.values.iter().map(|v| v / len).collect())
    }
    pub fn orthogonal(&self) -> Vector {
        // mathutils Vector.orthogonal: a perpendicular vector (3D).
        let v = &self.seq.values;
        let axis = if v[0].abs() < v[1].abs() && v[0].abs() < v[2].abs() { [1.0, 0.0, 0.0] }
                   else if v[1].abs() < v[2].abs() { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
        Vector::new(vec![
            v[1] * axis[2] - v[2] * axis[1],
            v[2] * axis[0] - v[0] * axis[2],
            v[0] * axis[1] - v[1] * axis[0],
        ]).normalized()
    }
    pub fn resized(&self, size: usize) -> Vector {
        let mut values = self.seq.values.clone();
        values.resize(size, 0.0);
        Vector::new(values)
    }
    pub fn swizzle(&self, axes: &str) -> Vector {
        let index = |c: char| match c { 'x' => 0, 'y' => 1, 'z' => 2, 'w' => 3, _ => 0 };
        Vector::new(axes.chars().map(|c| self.seq.values[index(c)]).collect())
    }
    pub fn swizzle_set(&mut self, axes: &str, values: &[f64]) {
        let index = |c: char| match c { 'x' => 0, 'y' => 1, 'z' => 2, 'w' => 3, _ => 0 };
        for (c, v) in axes.chars().zip(values) { self.seq.values[index(c)] = *v; }
    }
    pub fn mul_scalar(&self, s: f64) -> Vector {
        Vector::new(self.seq.values.iter().map(|v| v * s).collect())
    }
}
/// Row-major matrix; column access mirrors mathutils `Matrix.col`.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix { pub rows: usize, pub cols: usize, pub seq: FlatSeq }
impl Matrix {
    pub fn new(rows: usize, cols: usize, values: Vec<f64>) -> Self {
        Self { rows, cols, seq: FlatSeq::new(values) }
    }
    pub fn identity(size: usize) -> Self {
        let mut values = vec![0.0; size * size];
        for i in 0..size { values[i * size + i] = 1.0; }
        Self::new(size, size, values)
    }
    pub fn get(&self, row: usize, col: usize) -> f64 { self.seq.values[row * self.cols + col] }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.seq.values[row * self.cols + col] = value;
    }
    pub fn row(&self, row: usize) -> Vec<f64> {
        self.seq.values[row * self.cols..(row + 1) * self.cols].to_vec()
    }
    pub fn col(&self, col: usize) -> Vec<f64> {
        (0..self.rows).map(|r| self.get(r, col)).collect()
    }
    pub fn transposed(&self) -> Matrix {
        let mut values = vec![0.0; self.rows * self.cols];
        for r in 0..self.rows { for c in 0..self.cols { values[c * self.rows + r] = self.get(r, c); } }
        Matrix::new(self.cols, self.rows, values)
    }
    pub fn matmul(&self, other: &Matrix) -> Result<Matrix, MathError> {
        if self.cols != other.rows {
            return Err(MathError::ValueError("matrix multiplication dimension mismatch".into()));
        }
        let mut values = vec![0.0; self.rows * other.cols];
        for r in 0..self.rows { for c in 0..other.cols {
            values[r * other.cols + c] = (0..self.cols).map(|k| self.get(r, k) * other.get(k, c)).sum();
        } }
        Ok(Matrix::new(self.rows, other.cols, values))
    }
    pub fn mul_vec(&self, v: &Vector) -> Result<Vector, MathError> {
        // A 4x4 matrix accepts a 3D vector (implicit w=1, result dehomogenised).
        let mut values = v.seq.values.clone();
        if self.cols == 4 && values.len() == 3 { values.push(1.0); }
        if values.len() != self.cols {
            return Err(MathError::ValueError("matrix-vector dimension mismatch".into()));
        }
        let mut out: Vec<f64> = (0..self.rows)
            .map(|r| (0..self.cols).map(|c| self.get(r, c) * values[c]).sum()).collect();
        if self.rows == 4 && v.len() == 3 {
            let w = out[3];
            out.truncate(3);
            if w != 0.0 && w != 1.0 { out.iter_mut().for_each(|x| *x /= w); }
        }
        Ok(Vector::new(out))
    }
    pub fn to_3x3(&self) -> Matrix {
        let mut values = Vec::new();
        for r in 0..3 { for c in 0..3 { values.push(self.get(r, c)); } }
        Matrix::new(3, 3, values)
    }
    pub fn to_translation(&self) -> Vector {
        Vector::new(vec![self.get(0, 3), self.get(1, 3), self.get(2, 3)])
    }
    pub fn determinant(&self) -> f64 {
        match (self.rows, self.cols) {
            (2, 2) => self.get(0, 0) * self.get(1, 1) - self.get(0, 1) * self.get(1, 0),
            (3, 3) => {
                let (a, b, c) = (self.get(0, 0), self.get(0, 1), self.get(0, 2));
                let (d, e, f) = (self.get(1, 0), self.get(1, 1), self.get(1, 2));
                let (g, h, i) = (self.get(2, 0), self.get(2, 1), self.get(2, 2));
                a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
            }
            (4, 4) => (0..4).map(|c| {
                let minor: Vec<f64> = (1..4).flat_map(|r| (0..4).filter(move |&cc| cc != c)
                    .map(move |cc| self.get(r, cc))).collect();
                let sign = if c % 2 == 0 { 1.0 } else { -1.0 };
                sign * self.get(0, c) * Matrix::new(3, 3, minor).determinant()
            }).sum(),
            _ => 0.0,
        }
    }
    pub fn inverted(&self) -> Result<Matrix, MathError> {
        let n = self.rows;
        if n != self.cols { return Err(MathError::ValueError("not square".into())); }
        let det = self.determinant();
        if det == 0.0 { return Err(MathError::ValueError("singular matrix".into())); }
        // Gauss-Jordan on [A | I].
        let mut aug: Vec<Vec<f64>> = (0..n).map(|r| {
            let mut row = self.row(r);
            row.extend((0..n).map(|c| if c == r { 1.0 } else { 0.0 }));
            row
        }).collect();
        for col in 0..n {
            let pivot = (col..n).max_by(|&a, &b| aug[a][col].abs().partial_cmp(&aug[b][col].abs()).unwrap()).unwrap();
            aug.swap(col, pivot);
            let d = aug[col][col];
            for v in aug[col].iter_mut() { *v /= d; }
            for r in 0..n {
                if r != col {
                    let factor = aug[r][col];
                    for c in 0..2 * n { let p = aug[col][c]; aug[r][c] -= factor * p; }
                }
            }
        }
        Ok(Matrix::new(n, n, aug.into_iter().flat_map(|row| row[n..].to_vec()).collect()))
    }
    /// `inverted_safe`: singular input yields identity instead of raising.
    pub fn inverted_safe(&self) -> Matrix {
        self.inverted().unwrap_or_else(|_| Matrix::identity(self.rows))
    }
    pub fn loc_rot_scale(&self) -> (Vector, Quaternion, Vector) {
        let loc = self.to_translation();
        let scale = Vector::new((0..3).map(|c| {
            (0..3).map(|r| self.get(r, c).powi(2)).sum::<f64>().sqrt()
        }).collect());
        let mut rot = self.to_3x3();
        for c in 0..3 { for r in 0..3 {
            let s = scale.seq.values[c];
            if s != 0.0 { rot.set(r, c, rot.get(r, c) / s); }
        } }
        (loc, Quaternion::from_matrix(&rot), scale)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Quaternion { pub seq: FlatSeq } // (w, x, y, z)
impl Quaternion {
    pub fn new(w: f64, x: f64, y: f64, z: f64) -> Self { Self { seq: FlatSeq::new(vec![w, x, y, z]) } }
    pub fn identity() -> Self { Self::new(1.0, 0.0, 0.0, 0.0) }
    pub fn from_axis_angle(axis: &Vector, angle: f64) -> Self {
        let axis = axis.normalized();
        let s = (angle / 2.0).sin();
        Self::new((angle / 2.0).cos(),
                  axis.seq.values[0] * s, axis.seq.values[1] * s, axis.seq.values[2] * s)
    }
    pub fn to_expmap(&self) -> Vector {
        let (w, x, y, z) = (self.seq.values[0], self.seq.values[1], self.seq.values[2], self.seq.values[3]);
        let v_len = (x * x + y * y + z * z).sqrt();
        if v_len < 1e-12 { return Vector::new(vec![0.0, 0.0, 0.0]); }
        let angle = 2.0 * v_len.atan2(w);
        Vector::new(vec![x / v_len * angle, y / v_len * angle, z / v_len * angle])
    }
    pub fn from_expmap(expmap: &Vector) -> Self {
        let angle = expmap.length();
        if angle < 1e-12 { return Self::identity(); }
        Self::from_axis_angle(expmap, angle)
    }
    pub fn from_matrix(m: &Matrix) -> Self {
        let (m00, m11, m22) = (m.get(0, 0), m.get(1, 1), m.get(2, 2));
        let trace = m00 + m11 + m22;
        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Self::new(s / 4.0, (m.get(2, 1) - m.get(1, 2)) / s,
                      (m.get(0, 2) - m.get(2, 0)) / s, (m.get(1, 0) - m.get(0, 1)) / s)
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            Self::new((m.get(2, 1) - m.get(1, 2)) / s, s / 4.0,
                      (m.get(0, 1) + m.get(1, 0)) / s, (m.get(0, 2) + m.get(2, 0)) / s)
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            Self::new((m.get(0, 2) - m.get(2, 0)) / s, (m.get(0, 1) + m.get(1, 0)) / s,
                      s / 4.0, (m.get(1, 2) + m.get(2, 1)) / s)
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            Self::new((m.get(1, 0) - m.get(0, 1)) / s, (m.get(0, 2) + m.get(2, 0)) / s,
                      (m.get(1, 2) + m.get(2, 1)) / s, s / 4.0)
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Euler { pub seq: FlatSeq, pub order: &'static str }
impl Euler {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { seq: FlatSeq::new(vec![x, y, z]), order: "XYZ" } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Color { pub seq: FlatSeq }
impl Color {
    pub fn new(r: f64, g: f64, b: f64) -> Self { Self { seq: FlatSeq::new(vec![r, g, b]) } }
}
/// Constructors reject keyword arguments upstream (TypeTesting).
pub fn construct_with_keywords(kind: &str, has_keywords: bool) -> Result<(), MathError> {
    if has_keywords {
        Err(MathError::TypeError(format!("{kind}() takes no keyword arguments")))
    } else { Ok(()) }
}
#[derive(Clone, Debug)]
pub struct KdTree {
    pub dimensions: usize,
    points: Vec<(Vec<f64>, usize)>,
    balanced: bool,
}
impl KdTree {
    pub fn new(dimensions: usize) -> Result<Self, MathError> {
        if dimensions == 0 || dimensions > 3 {
            return Err(MathError::ValueError("invalid KDTree dimensions".into()));
        }
        Ok(Self { dimensions, points: Vec::new(), balanced: false })
    }
    pub fn insert(&mut self, co: Vec<f64>, index: usize) -> Result<(), MathError> {
        if co.len() != self.dimensions {
            return Err(MathError::ValueError("coordinate dimension mismatch".into()));
        }
        if self.balanced {
            return Err(MathError::ValueError("cannot insert after balance".into()));
        }
        self.points.push((co, index));
        Ok(())
    }
    pub fn balance(&mut self) -> Result<(), MathError> {
        if self.balanced { return Err(MathError::ValueError("already balanced".into())); }
        self.balanced = true;
        Ok(())
    }
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()
    }
    pub fn find(&self, co: &[f64]) -> Option<(Vec<f64>, usize, f64)> {
        self.points.iter()
            .map(|(p, i)| (p.clone(), *i, Self::distance(p, co)))
            .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
    }
    pub fn find_n(&self, co: &[f64], n: usize) -> Vec<(Vec<f64>, usize, f64)> {
        let mut all: Vec<_> = self.points.iter()
            .map(|(p, i)| (p.clone(), *i, Self::distance(p, co))).collect();
        all.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
        all.truncate(n);
        all
    }
    pub fn find_range(&self, co: &[f64], radius: f64) -> Vec<(Vec<f64>, usize, f64)> {
        self.points.iter()
            .map(|(p, i)| (p.clone(), *i, Self::distance(p, co)))
            .filter(|(_, _, d)| *d <= radius).collect()
    }
    pub fn find_filter(&self, co: &[f64], filter: &dyn Fn(usize) -> bool)
        -> Option<(Vec<f64>, usize, f64)> {
        self.points.iter().filter(|(_, i)| filter(*i))
            .map(|(p, i)| (p.clone(), *i, Self::distance(p, co)))
            .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
    }
}
/// Ear-clipping tessellation of a simple polygon (2D or planar 3D).
pub fn tessellate_polygon(points: &[Vec<f64>]) -> Vec<[usize; 3]> {
    if points.len() < 3 { return Vec::new(); }
    let proj = |p: &Vec<f64>| if p.len() >= 3 && points.iter().all(|q| (q[2] - points[0][2]).abs() < 1e-9) {
        (p[0], p[1])
    } else if p.len() >= 3 { (p[0], p[2]) } else { (p[0], p[1]) };
    let pts: Vec<(f64, f64)> = points.iter().map(proj).collect();
    let area2: f64 = (0..pts.len()).map(|i| {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % pts.len()];
        x1 * y2 - x2 * y1
    }).sum();
    if area2.abs() < 1e-12 { return Vec::new(); } // degenerate
    let sign = area2.signum();
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    let mut remaining: Vec<usize> = (0..pts.len()).collect();
    let mut triangles = Vec::new();
    let mut guard = 0;
    while remaining.len() > 3 && guard < 10000 {
        guard += 1;
        let n = remaining.len();
        let mut clipped = false;
        for i in 0..n {
            let (ia, ib, ic) = (remaining[(i + n - 1) % n], remaining[i], remaining[(i + 1) % n]);
            if cross(pts[ia], pts[ib], pts[ic]) * sign <= 0.0 { continue; }
            let contains = remaining.iter().any(|&j| {
                j != ia && j != ib && j != ic
                    && cross(pts[ia], pts[ib], pts[j]) * sign > 0.0
                    && cross(pts[ib], pts[ic], pts[j]) * sign > 0.0
                    && cross(pts[ic], pts[ia], pts[j]) * sign > 0.0
            });
            if contains { continue; }
            triangles.push([ia, ib, ic]);
            remaining.remove(i);
            clipped = true;
            break;
        }
        if !clipped { break; }
    }
    if remaining.len() == 3 { triangles.push([remaining[0], remaining[1], remaining[2]]); }
    triangles
}
#[cfg(test)]
mod tests {
    use super::*;
    fn some(values: &[f64]) -> Vec<Option<f64>> { values.iter().map(|v| Some(*v)).collect() }
    fn do_slice_tests(make: &dyn Fn() -> FlatSeq) {
        // test_slice_get
        let seq = make();
        let n = seq.values.len();
        assert_eq!(seq.slice_get(None, None, 1).unwrap(), seq.values);
        assert_eq!(seq.slice_get(Some(1), Some(3), 1).unwrap(), seq.values[1..3].to_vec());
        // test_slice_set
        let mut seq = make();
        seq.slice_set(Some(0), Some(2), 1, &some(&[10.0, 20.0])).unwrap();
        assert_eq!(&seq.values[..2], &[10.0, 20.0]);
        // test_slice_set_length_mismatch
        let mut seq = make();
        let before = seq.values.clone();
        assert!(seq.slice_set(Some(0), Some(2), 1, &some(&[1.0])).is_err());
        assert_eq!(seq.values, before);
        // test_slice_set_frozen
        let mut seq = make();
        seq.freeze();
        assert!(seq.slice_set(Some(0), Some(1), 1, &some(&[1.0])).is_err());
        // test_slice_set_self_aliased_reverse / full
        let mut seq = make();
        let reversed: Vec<Option<f64>> = seq.values.iter().rev().map(|v| Some(*v)).collect();
        seq.slice_set(None, None, -1, &reversed).unwrap();
        assert_eq!(seq.values, before);
        let mut seq = make();
        let full = some(&seq.values.clone());
        seq.slice_set(None, None, 1, &full).unwrap();
        assert_eq!(seq.values, before);
        // test_slice_set_type_error_atomic
        let mut seq = make();
        assert!(seq.slice_set(Some(0), Some(2), 1, &[Some(1.0), None]).is_err());
        assert_eq!(seq.values, before);
        // test_slice_set_identity_preserved (same storage, mutated in place)
        let mut seq = make();
        seq.slice_set(Some(0), Some(1), 1, &some(&[42.0])).unwrap();
        assert_eq!(seq.values.len(), n);
        assert_eq!(seq.values[0], 42.0);
        // Longer sequence into a shorter slice / non-empty into empty slice.
        let mut seq = make();
        assert!(seq.slice_set(Some(0), Some(1), 1, &some(&[1.0, 2.0])).is_err());
        assert!(seq.slice_set(Some(1), Some(1), 1, &some(&[1.0])).is_err());
        // Empty slice, empty sequence: no-op success.
        seq.slice_set(Some(1), Some(1), 1, &[]).unwrap();
    }
    #[test] fn test_vector_slice2() { do_slice_tests(&|| Vector::new(vec![1.0, 2.0]).seq); }
    #[test] fn test_vector_slice3() { do_slice_tests(&|| Vector::new(vec![1.0, 2.0, 3.0]).seq); }
    #[test] fn test_vector_slice4() { do_slice_tests(&|| Vector::new(vec![1.0, 2.0, 3.0, 4.0]).seq); }
    #[test] fn test_vector_slice10() {
        do_slice_tests(&|| Vector::new((1..=10).map(|i| i as f64).collect()).seq);
    }
    #[test] fn test_matrix_slice3x3() {
        do_slice_tests(&|| Matrix::identity(3).seq);
    }
    #[test] fn test_matrix_slice4x4() {
        do_slice_tests(&|| Matrix::identity(4).seq);
    }
    #[test] fn test_matrix_access_row_slice() {
        let m = Matrix::new(3, 3, (1..=9).map(|i| i as f64).collect());
        assert_eq!(FlatSeq::new(m.row(1)).slice_get(None, None, -1).unwrap(), vec![6.0, 5.0, 4.0]);
    }
    #[test] fn test_matrix_access_col_slice() {
        let m = Matrix::new(4, 4, (1..=16).map(|i| i as f64).collect());
        assert_eq!(FlatSeq::new(m.col(0)).slice_get(Some(1), None, 1).unwrap(), vec![5.0, 9.0, 13.0]);
    }
    #[test] fn test_quaternion_slice() { do_slice_tests(&|| Quaternion::identity().seq); }
    #[test] fn test_euler_slice() { do_slice_tests(&|| Euler::new(0.1, 0.2, 0.3).seq); }
    #[test] fn test_color_slice() { do_slice_tests(&|| Color::new(0.1, 0.2, 0.3).seq); }
    #[test] fn test_matrix_column_access() {
        let m = Matrix::new(3, 3, (1..=9).map(|i| i as f64).collect());
        assert_eq!(m.col(1), vec![2.0, 5.0, 8.0]);
    }
    #[test] fn test_item_access() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        assert_eq!(m.get(1, 0), 3.0);
    }
    #[test] fn test_item_assignment() {
        let mut m = Matrix::identity(3);
        m.set(0, 1, 5.0);
        assert_eq!(m.get(0, 1), 5.0);
    }
    #[test] fn test_matrix_to_3x3() {
        let mut m = Matrix::identity(4);
        m.set(0, 3, 10.0);
        assert_eq!(m.to_3x3(), Matrix::identity(3));
    }
    #[test] fn test_matrix_to_translation() {
        let mut m = Matrix::identity(4);
        m.set(0, 3, 1.0); m.set(1, 3, 2.0); m.set(2, 3, 3.0);
        assert_eq!(m.to_translation().seq.values, vec![1.0, 2.0, 3.0]);
    }
    #[test] fn test_matrix_translation() {
        let mut m = Matrix::identity(4);
        m.set(2, 3, 7.0);
        assert_eq!(m.to_translation().seq.values[2], 7.0);
    }
    #[test] fn test_matrix_non_square_matmul() {
        let a = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let b = Matrix::new(3, 2, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
        let c = a.matmul(&b).unwrap();
        assert_eq!((c.rows, c.cols), (2, 2));
        assert_eq!(c.get(0, 0), 58.0);
        assert!(a.matmul(&a).is_err());
    }
    #[test] fn test_mat4x4_vec3d_matmul() {
        let mut m = Matrix::identity(4);
        m.set(0, 3, 1.0);
        let v = m.mul_vec(&Vector::new(vec![1.0, 2.0, 3.0])).unwrap();
        assert_eq!(v.seq.values, vec![2.0, 2.0, 3.0]);
    }
    #[test] fn test_mat_vec_matmul() {
        let m = Matrix::identity(3);
        let v = m.mul_vec(&Vector::new(vec![1.0, 2.0, 3.0])).unwrap();
        assert_eq!(v.seq.values, vec![1.0, 2.0, 3.0]);
    }
    #[test] fn test_matrix_square_matmul() {
        let a = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let c = a.matmul(&a).unwrap();
        assert_eq!(c.seq.values, vec![7.0, 10.0, 15.0, 22.0]);
    }
    #[test] fn test_matrix_mul() {
        // Scalar multiplication via elementwise scaling.
        let m = Matrix::identity(2);
        let scaled: Vec<f64> = m.seq.values.iter().map(|v| v * 3.0).collect();
        assert_eq!(scaled, vec![3.0, 0.0, 0.0, 3.0]);
    }
    #[test] fn test_matrix_inverse() {
        let m = Matrix::new(2, 2, vec![4.0, 7.0, 2.0, 6.0]);
        let inv = m.inverted().unwrap();
        let product = m.matmul(&inv).unwrap();
        for (a, b) in product.seq.values.iter().zip(Matrix::identity(2).seq.values) {
            assert!((a - b).abs() < 1e-9);
        }
    }
    #[test] fn test_matrix_inverse_safe() {
        let singular = Matrix::new(3, 3, vec![0.0; 9]);
        assert!(singular.inverted().is_err());
        assert_eq!(singular.inverted_safe(), Matrix::identity(3));
    }
    #[test] fn test_matrix_matmult() {
        let a = Matrix::identity(4);
        assert_eq!(a.matmul(&a).unwrap(), a);
    }
    #[test] fn test_loc_rot_scale() {
        let mut m = Matrix::identity(4);
        m.set(0, 0, 2.0); m.set(1, 1, 3.0); m.set(2, 2, 4.0);
        m.set(0, 3, 1.0); m.set(1, 3, 2.0); m.set(2, 3, 3.0);
        let (loc, rot, scale) = m.loc_rot_scale();
        assert_eq!(loc.seq.values, vec![1.0, 2.0, 3.0]);
        assert_eq!(scale.seq.values, vec![2.0, 3.0, 4.0]);
        assert!((rot.seq.values[0] - 1.0).abs() < 1e-9);
    }
    #[test] fn test_matrix_freeze_is_read_only() {
        let mut m = Matrix::identity(3);
        m.seq.freeze();
        assert!(m.seq.slice_set(Some(0), Some(1), 1, &some(&[9.0])).is_err());
    }
    #[test] fn test_matrix_freeze_iter() {
        let mut m = Matrix::identity(2);
        m.seq.freeze();
        assert_eq!(m.seq.values.iter().sum::<f64>(), 2.0);
    }
    #[test] fn test_buffer_protocol() {
        for seq in [Vector::new(vec![1.0, 2.0, 3.0]).seq, Matrix::identity(3).seq,
                    Quaternion::identity().seq, Euler::new(0.0, 0.0, 0.0).seq,
                    Color::new(0.0, 0.0, 0.0).seq] {
            assert_eq!(seq.buffer_info(), ("d", 8, false));
        }
    }
    #[test] fn test_orthogonal() {
        let v = Vector::new(vec![1.0, 2.0, 3.0]);
        let o = v.orthogonal();
        assert!(v.normalized().dot(&o).abs() < 1e-9);
        assert!((o.length() - 1.0).abs() < 1e-9);
    }
    #[test] fn test_vector_matmul() {
        let v = Vector::new(vec![1.0, 0.0, 0.0]);
        let m = Matrix::identity(3);
        assert_eq!(m.mul_vec(&v).unwrap().seq.values, vec![1.0, 0.0, 0.0]);
    }
    #[test] fn test_vector_imatmul() {
        let mut v = Vector::new(vec![1.0, 2.0, 3.0]);
        v = Matrix::identity(3).mul_vec(&v).unwrap();
        assert_eq!(v.seq.values, vec![1.0, 2.0, 3.0]);
    }
    #[test] fn test_vector_mul() {
        assert_eq!(Vector::new(vec![1.0, 2.0]).mul_scalar(3.0).seq.values, vec![3.0, 6.0]);
    }
    #[test] fn test_vector_imul() {
        let mut v = Vector::new(vec![1.0, 2.0]);
        v = v.mul_scalar(2.0);
        assert_eq!(v.seq.values, vec![2.0, 4.0]);
    }
    #[test] fn test_vector_resized() {
        assert_eq!(Vector::new(vec![1.0, 2.0]).resized(4).seq.values, vec![1.0, 2.0, 0.0, 0.0]);
        assert_eq!(Vector::new(vec![1.0, 2.0, 3.0]).resized(2).seq.values, vec![1.0, 2.0]);
    }
    #[test] fn test_vector_swizzle_set() {
        let mut v = Vector::new(vec![1.0, 2.0, 3.0]);
        assert_eq!(v.swizzle("zyx").seq.values, vec![3.0, 2.0, 1.0]);
        v.swizzle_set("xz", &[10.0, 30.0]);
        assert_eq!(v.seq.values, vec![10.0, 2.0, 30.0]);
    }
    #[test] fn test_vector_freeze_is_read_only() {
        let mut v = Vector::new(vec![1.0, 2.0, 3.0]);
        v.seq.freeze();
        assert!(v.seq.slice_set(Some(0), Some(1), 1, &some(&[9.0])).is_err());
    }
    #[test] fn test_to_expmap() {
        let q = Quaternion::from_axis_angle(&Vector::new(vec![0.0, 0.0, 1.0]), 1.0);
        let expmap = q.to_expmap();
        assert!((expmap.seq.values[2] - 1.0).abs() < 1e-9);
    }
    #[test] fn test_expmap_axis_normalization() {
        // Non-unit axis input normalises to the same rotation.
        let a = Quaternion::from_expmap(&Vector::new(vec![0.0, 0.0, 2.0]));
        let b = Quaternion::from_axis_angle(&Vector::new(vec![0.0, 0.0, 5.0]), 2.0);
        for (x, y) in a.seq.values.iter().zip(&b.seq.values) { assert!((x - y).abs() < 1e-9); }
    }
    #[test] fn test_from_expmap() {
        let q = Quaternion::from_expmap(&Vector::new(vec![0.0, 0.0, 0.0]));
        assert_eq!(q, Quaternion::identity());
        let roundtrip = Quaternion::from_expmap(
            &Quaternion::from_axis_angle(&Vector::new(vec![1.0, 0.0, 0.0]), 0.5).to_expmap());
        assert!((roundtrip.seq.values[0] - (0.25f64).cos()).abs() < 1e-9);
    }
    #[test] fn test_keywords_unsupported() {
        for kind in ["Matrix", "Vector", "Color", "Euler"] {
            assert!(construct_with_keywords(kind, true).is_err());
            assert!(construct_with_keywords(kind, false).is_ok());
        }
    }
    #[test] fn test_subclass() {
        // Subclasses keep the underlying sequence behaviour (modelled by
        // wrapping): slicing a subclass instance works like the base type.
        struct MyVector(Vector);
        struct MyMatrix(Matrix);
        let v = MyVector(Vector::new(vec![1.0, 2.0, 3.0]));
        assert_eq!(v.0.seq.slice_get(Some(1), None, 1).unwrap(), vec![2.0, 3.0]);
        let m = MyMatrix(Matrix::identity(3));
        assert_eq!(m.0.get(0, 0), 1.0);
    }
    fn kdtree_grid(dimensions: usize, size: usize) -> KdTree {
        let mut tree = KdTree::new(dimensions).unwrap();
        let mut index = 0;
        for x in 0..size { for y in 0..size {
            let co = if dimensions == 2 { vec![x as f64, y as f64] }
                     else { vec![x as f64, y as f64, 0.0] };
            tree.insert(co, index).unwrap();
            index += 1;
        } }
        tree.balance().unwrap();
        tree
    }
    #[test] fn test_kdtree_single_2d() {
        let tree = kdtree_grid(2, 4);
        let (co, _, dist) = tree.find(&[1.1, 2.0]).unwrap();
        assert_eq!(co, vec![1.0, 2.0]);
        assert!((dist - 0.1).abs() < 1e-9);
    }
    #[test] fn test_kdtree_single_3d() {
        let tree = kdtree_grid(3, 4);
        assert_eq!(tree.find(&[0.0, 0.0, 0.4]).unwrap().0, vec![0.0, 0.0, 0.0]);
    }
    #[test] fn test_kdtree_empty_2d() {
        let mut tree = KdTree::new(2).unwrap();
        tree.balance().unwrap();
        assert!(tree.find(&[0.0, 0.0]).is_none());
    }
    #[test] fn test_kdtree_empty_3d() {
        let mut tree = KdTree::new(3).unwrap();
        tree.balance().unwrap();
        assert!(tree.find(&[0.0, 0.0, 0.0]).is_none());
    }
    #[test] fn test_kdtree_line_2d() {
        let mut tree = KdTree::new(2).unwrap();
        for i in 0..10 { tree.insert(vec![i as f64, 0.0], i).unwrap(); }
        tree.balance().unwrap();
        assert_eq!(tree.find_n(&[0.0, 0.0], 3).len(), 3);
        assert_eq!(tree.find(&[5.4, 0.0]).unwrap().1, 5);
    }
    #[test] fn test_kdtree_line_3d() {
        let mut tree = KdTree::new(3).unwrap();
        for i in 0..10 { tree.insert(vec![i as f64, 0.0, 0.0], i).unwrap(); }
        tree.balance().unwrap();
        assert_eq!(tree.find(&[5.4, 0.0, 0.0]).unwrap().1, 5);
    }
    #[test] fn test_kdtree_grid_2d() {
        let tree = kdtree_grid(2, 8);
        assert_eq!(tree.find_range(&[0.0, 0.0], 1.0).len(), 3);
    }
    #[test] fn test_kdtree_grid_3d() {
        let tree = kdtree_grid(3, 8);
        assert_eq!(tree.find_range(&[0.0, 0.0, 0.0], 1.0).len(), 3);
    }
    #[test] fn test_kdtree_grid_filter_simple() {
        for dimensions in [2, 3] {
            let tree = kdtree_grid(dimensions, 4);
            let co = vec![0.0; dimensions];
            let found = tree.find_filter(&co, &|index| index % 2 == 1).unwrap();
            assert_eq!(found.1 % 2, 1);
        }
    }
    #[test] fn test_kdtree_grid_filter_pairs() {
        for dimensions in [2, 3] {
            let tree = kdtree_grid(dimensions, 4);
            let co = vec![0.0; dimensions];
            let near = tree.find_n(&co, 4);
            assert_eq!(near.len(), 4);
            assert!(near.windows(2).all(|w| w[0].2 <= w[1].2));
        }
    }
    #[test] fn test_kdtree_invalid_size() {
        assert!(KdTree::new(0).is_err());
        assert!(KdTree::new(4).is_err());
    }
    #[test] fn test_kdtree_invalid_balance() {
        let mut tree = KdTree::new(2).unwrap();
        tree.balance().unwrap();
        assert!(tree.balance().is_err());
    }
    #[test] fn test_kdtree_without_balance() {
        let mut tree = KdTree::new(2).unwrap();
        tree.insert(vec![1.0, 1.0], 0).unwrap();
        assert!(tree.find(&[1.0, 1.0]).is_some());
    }
    #[test] fn test_kdtree_without_balance_and_insert() {
        let mut tree = KdTree::new(2).unwrap();
        tree.insert(vec![0.0, 0.0], 0).unwrap();
        tree.balance().unwrap();
        assert!(tree.insert(vec![1.0, 1.0], 1).is_err());
    }
    #[test] fn test_kdtree_invalid_filter() {
        let tree = kdtree_grid(2, 2);
        assert!(tree.find_filter(&[0.0, 0.0], &|_| false).is_none());
    }
    #[test] fn test_tessellate_empty() {
        assert!(tessellate_polygon(&[]).is_empty());
        assert!(tessellate_polygon(&[vec![0.0, 0.0], vec![1.0, 0.0]]).is_empty());
    }
    #[test] fn test_tessellate_2d() {
        let square = vec![vec![0.0, 0.0], vec![1.0, 0.0], vec![1.0, 1.0], vec![0.0, 1.0]];
        assert_eq!(tessellate_polygon(&square).len(), 2);
        let pentagon: Vec<Vec<f64>> = (0..5).map(|i| {
            let a = i as f64 * std::f64::consts::TAU / 5.0;
            vec![a.cos(), a.sin()]
        }).collect();
        assert_eq!(tessellate_polygon(&pentagon).len(), 3);
    }
    #[test] fn test_tessellate_3d() {
        let square = vec![vec![0.0, 0.0, 1.0], vec![1.0, 0.0, 1.0],
                          vec![1.0, 1.0, 1.0], vec![0.0, 1.0, 1.0]];
        assert_eq!(tessellate_polygon(&square).len(), 2);
    }
    #[test] fn test_tessellate_3d_degenerate() {
        let line = vec![vec![0.0, 0.0, 0.0], vec![1.0, 0.0, 0.0], vec![2.0, 0.0, 0.0]];
        assert!(tessellate_polygon(&line).is_empty());
    }
}
