//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/eigen_utils.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//!
//! Thin wrappers around Eigen types used by the implicit solver and the
//! hair volume grid: 3-vectors/matrices convertible to and from plain
//! Blender `float[3]` / `float[3][3]` arrays, a long vector with
//! per-vertex 3-float block access, and a triplet-based constructor for
//! sparse 3x3-block matrices. Eigen itself is replaced by a small
//! self-contained sparse matrix (CSR built from triplets, duplicates
//! summed, as `setFromTriplets` does). No copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/eigen_utils.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 213;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Solver scalar type (`using Scalar = float` upstream).
pub type Scalar = f32;

/// 3-vector with conversion to/from a plain `[f32; 3]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3(pub [f32; 3]);

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z])
    }
    pub fn zeros() -> Self {
        Self([0.0; 3])
    }
    pub fn dot(self, other: Self) -> f32 {
        self.0.iter().zip(other.0).map(|(a, b)| a * b).sum()
    }
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalized(self) -> Self {
        let n = self.norm();
        if n > 0.0 {
            self * (1.0 / n)
        } else {
            Self::zeros()
        }
    }
    pub fn cross(self, other: Self) -> Self {
        let [a, b] = [self.0, other.0];
        Self([
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ])
    }
}
impl From<[f32; 3]> for Vector3 {
    fn from(v: [f32; 3]) -> Self {
        Self(v)
    }
}
impl From<Vector3> for [f32; 3] {
    fn from(v: Vector3) -> Self {
        v.0
    }
}
impl std::ops::Add for Vector3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self([self.0[0] + rhs.0[0], self.0[1] + rhs.0[1], self.0[2] + rhs.0[2]])
    }
}
impl std::ops::Sub for Vector3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self([self.0[0] - rhs.0[0], self.0[1] - rhs.0[1], self.0[2] - rhs.0[2]])
    }
}
impl std::ops::Mul<f32> for Vector3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self([self.0[0] * s, self.0[1] * s, self.0[2] * s])
    }
}

/// 3x3 matrix, stored row-major as `m[row][col]` internally.
///
/// Conversion to/from Blender's `float[3][3]` follows upstream exactly:
/// the C array is column-major (`v[col][row]`), so
/// `coeff(row, col) = v[col][row]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3 {
    pub m: [[f32; 3]; 3],
}

impl Default for Matrix3 {
    fn default() -> Self {
        Self::zeros()
    }
}

impl Matrix3 {
    pub fn zeros() -> Self {
        Self { m: [[0.0; 3]; 3] }
    }
    pub fn identity() -> Self {
        Self { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }
    pub fn coeff(&self, row: usize, col: usize) -> f32 {
        self.m[row][col]
    }
    /// From a Blender `float[3][3]` (columns are the basis vectors).
    pub fn from_blender_array(v: &[[f32; 3]; 3]) -> Self {
        let mut m = [[0.0; 3]; 3];
        for col in 0..3 {
            for row in 0..3 {
                m[row][col] = v[col][row];
            }
        }
        Self { m }
    }
    /// Back to a Blender `float[3][3]`.
    pub fn to_blender_array(&self) -> [[f32; 3]; 3] {
        let mut v = [[0.0; 3]; 3];
        for col in 0..3 {
            for row in 0..3 {
                v[col][row] = self.m[row][col];
            }
        }
        v
    }
    pub fn transpose(&self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = self.m[c][r];
            }
        }
        Self { m }
    }
    pub fn mul_vec(&self, v: Vector3) -> Vector3 {
        let mut out = [0.0; 3];
        for r in 0..3 {
            out[r] = self.m[r].iter().zip(v.0).map(|(a, b)| a * b).sum();
        }
        Vector3(out)
    }
    pub fn mul_mat(&self, other: &Self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = (0..3).map(|k| self.m[r][k] * other.m[k][c]).sum();
            }
        }
        Self { m }
    }
    pub fn scaled(&self, s: f32) -> Self {
        let mut m = self.m;
        for row in &mut m {
            for v in row.iter_mut() {
                *v *= s;
            }
        }
        Self { m }
    }
    /// Outer product `a b^T`.
    pub fn outer(a: Vector3, b: Vector3) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = a.0[r] * b.0[c];
            }
        }
        Self { m }
    }
}
impl std::ops::Add for Matrix3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let mut m = self.m;
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += rhs.m[r][c];
            }
        }
        Self { m }
    }
}
impl std::ops::Sub for Matrix3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + rhs.scaled(-1.0)
    }
}

/// Long dense vector (`lVector` = `Eigen::VectorXf` upstream).
pub type LVector = Vec<Scalar>;

/// Long vector with 3-float block access per vertex (`lVector3f`), so
/// blenlib-style math can take a vertex slice directly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LVector3f {
    pub data: Vec<f32>,
}

impl LVector3f {
    pub fn zeros(numverts: usize) -> Self {
        Self { data: vec![0.0; 3 * numverts] }
    }
    pub fn numverts(&self) -> usize {
        self.data.len() / 3
    }
    pub fn v3(&self, vertex: usize) -> &[f32; 3] {
        self.data[3 * vertex..3 * vertex + 3].try_into().unwrap()
    }
    pub fn v3_mut(&mut self, vertex: usize) -> &mut [f32; 3] {
        (&mut self.data[3 * vertex..3 * vertex + 3]).try_into().unwrap()
    }
    pub fn set_v3(&mut self, vertex: usize, v: [f32; 3]) {
        *self.v3_mut(vertex) = v;
    }
    pub fn dot(&self, other: &Self) -> f32 {
        self.data.iter().zip(&other.data).map(|(a, b)| a * b).sum()
    }
}

/// One sparse entry (`Eigen::Triplet<Scalar>`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triplet {
    pub row: usize,
    pub col: usize,
    pub value: Scalar,
}
pub type TripletList = Vec<Triplet>;

/// Sparse matrix in CSR form (`lMatrix` = `Eigen::SparseMatrix<float>`,
/// column-major upstream; storage order is an implementation detail
/// here, the algebra is the same).
#[derive(Clone, Debug, Default)]
pub struct LMatrix {
    pub rows: usize,
    pub cols: usize,
    row_ptr: Vec<usize>,
    col_idx: Vec<usize>,
    values: Vec<f32>,
}

impl LMatrix {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self { rows, cols, row_ptr: vec![0; rows + 1], col_idx: Vec::new(), values: Vec::new() }
    }

    /// Build from triplets, summing duplicate entries like Eigen's
    /// `setFromTriplets`.
    pub fn from_triplets(rows: usize, cols: usize, triplets: &[Triplet]) -> Self {
        let mut sorted: Vec<Triplet> = triplets
            .iter()
            .copied()
            .filter(|t| t.row < rows && t.col < cols)
            .collect();
        sorted.sort_by_key(|t| (t.row, t.col));
        let mut row_ptr = vec![0usize; rows + 1];
        let mut col_idx = Vec::new();
        let mut values = Vec::new();
        let mut idx = 0;
        for row in 0..rows {
            while idx < sorted.len() && sorted[idx].row == row {
                let col = sorted[idx].col;
                let mut sum = 0.0f32;
                while idx < sorted.len() && sorted[idx].row == row && sorted[idx].col == col {
                    sum += sorted[idx].value;
                    idx += 1;
                }
                col_idx.push(col);
                values.push(sum);
            }
            row_ptr[row + 1] = col_idx.len();
        }
        Self { rows, cols, row_ptr, col_idx, values }
    }

    pub fn coeff(&self, row: usize, col: usize) -> f32 {
        if row >= self.rows {
            return 0.0;
        }
        for k in self.row_ptr[row]..self.row_ptr[row + 1] {
            if self.col_idx[k] == col {
                return self.values[k];
            }
        }
        0.0
    }

    pub fn diagonal(&self) -> Vec<f32> {
        (0..self.rows.min(self.cols)).map(|i| self.coeff(i, i)).collect()
    }

    pub fn mul_vec(&self, v: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0f32; self.rows];
        for row in 0..self.rows {
            let mut sum = 0.0f32;
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                sum += self.values[k] * v[self.col_idx[k]];
            }
            out[row] = sum;
        }
        out
    }

    /// `self + scale * other` via triplet merge (sizes must match).
    pub fn add_scaled(&self, other: &Self, scale: f32) -> Self {
        assert_eq!((self.rows, self.cols), (other.rows, other.cols));
        let mut trips = self.to_triplets();
        trips.extend(other.to_triplets().iter().map(|t| Triplet {
            value: t.value * scale,
            ..*t
        }));
        Self::from_triplets(self.rows, self.cols, &trips)
    }

    pub fn to_triplets(&self) -> TripletList {
        let mut trips = Vec::with_capacity(self.values.len());
        for row in 0..self.rows {
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                trips.push(Triplet { row, col: self.col_idx[k], value: self.values[k] });
            }
        }
        trips
    }

    pub fn nnz(&self) -> usize {
        self.values.len()
    }
}

/// Triplet accumulator for 3x3-block sparse matrices (`lMatrix3fCtor`).
/// Blocks are addressed by vertex index; `construct` materialises the
/// matrix and clears the accumulator, as upstream.
#[derive(Clone, Debug, Default)]
pub struct LMatrix3fCtor {
    trips: TripletList,
}

impl LMatrix3fCtor {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn reset(&mut self) {
        self.trips.clear();
    }
    /// Reserve room for the diagonal blocks of `numverts` vertices.
    pub fn reserve(&mut self, numverts: usize) {
        self.trips.reserve(numverts * 9);
    }
    pub fn add(&mut self, i: usize, j: usize, m: &Matrix3) {
        self.push_block(i, j, m, 1.0);
    }
    pub fn sub(&mut self, i: usize, j: usize, m: &Matrix3) {
        self.push_block(i, j, m, -1.0);
    }
    fn push_block(&mut self, i: usize, j: usize, m: &Matrix3, sign: f32) {
        for k in 0..3 {
            for l in 0..3 {
                self.trips.push(Triplet {
                    row: 3 * i + k,
                    col: 3 * j + l,
                    value: sign * m.coeff(k, l),
                });
            }
        }
    }
    pub fn construct(&mut self, rows: usize, cols: usize) -> LMatrix {
        let mat = LMatrix::from_triplets(rows, cols, &self.trips);
        self.trips.clear();
        mat
    }
    pub fn pending(&self) -> usize {
        self.trips.len()
    }
}

/// Format a long vector the upstream debug way: one component per line,
/// blank line between vertices (`print_lvector`).
pub fn format_lvector(v: &LVector3f) -> String {
    let mut out = String::new();
    for (i, value) in v.data.iter().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('\n');
        }
        out.push_str(&format!("{value},\n"));
    }
    out
}

/// Format a sparse matrix densely with 3x3 block grouping
/// (`print_lmatrix`); each element uses the `%-8.3f` debug format.
pub fn format_lmatrix(m: &LMatrix) -> String {
    let mut out = String::new();
    for row in 0..m.rows {
        if row > 0 && row % 3 == 0 {
            out.push('\n');
        }
        for col in 0..m.cols {
            if col > 0 && col % 3 == 0 {
                out.push_str("  ");
            }
            out.push_str(&format!("{:<8.3}", m.coeff(row, col)));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blender_array_roundtrip_transposes() {
        // Columns are basis vectors upstream: v[0] is the first column.
        let v = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let m = Matrix3::from_blender_array(&v);
        assert_eq!(m.coeff(1, 0), 2.0);
        assert_eq!(m.coeff(0, 1), 4.0);
        assert_eq!(m.to_blender_array(), v);
    }

    #[test]
    fn ctor_sums_duplicate_blocks() {
        let mut ctor = LMatrix3fCtor::new();
        ctor.reserve(2);
        ctor.add(0, 0, &Matrix3::identity());
        ctor.add(0, 0, &Matrix3::identity());
        ctor.sub(0, 1, &Matrix3::identity());
        let m = ctor.construct(6, 6);
        assert_eq!(ctor.pending(), 0);
        assert_eq!(m.coeff(0, 0), 2.0);
        assert_eq!(m.coeff(1, 4), -1.0);
        let x = m.mul_vec(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        assert_eq!(x[0], 1.0);
    }

    #[test]
    fn lvector_blocks() {
        let mut v = LVector3f::zeros(2);
        v.set_v3(1, [3.0, 4.0, 0.0]);
        assert_eq!(v.v3(1), &[3.0, 4.0, 0.0]);
        assert_eq!(v.dot(&v), 25.0);
        assert!(format_lvector(&v).contains("3,\n"));
    }
}
