//! Rust port of `source/blender/python/mathutils/mathutils_Matrix.cc`.
//!
//! The `mathutils.Matrix` type: small dense matrices (2..=4 in each
//! dimension, possibly rectangular) stored column-major, with arithmetic,
//! determinant/inverse/adjugate, decomposition, rotation conversions,
//! row/column/translation views and the classmethod constructors
//! (`Identity`, `Rotation`, `Scale`, `Shear`, `Diagonal`, `Translation`,
//! `OrthoProjection`, `LocRotScale`). Pure Rust math; the Python API
//! surface is in the descriptor tables. No CPython FFI.

use std::ops::{Add, Mul, Sub};

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Matrix.cc";
pub const ORIGINAL_LINES: u32 = 4347;
pub const STATUS: &str = "written-partial: CPython type/buffer protocol and MatrixAccess object modelled as views, no FFI";

pub const TYPE_NAME: &str = "Matrix";
pub const ACCESS_TYPE_NAME: &str = "MatrixAccess";
pub const TYPE_DOC: &str =
    "Matrix(rows=((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)), /)";
pub const MATRIX_MAX_DIM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenError;
impl std::fmt::Display for FrozenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Matrix is frozen (cannot be modified)")
    }
}
impl std::error::Error for FrozenError {}

/// Local stand-in quaternion `(w, x, y, z)` for rotation conversions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat(pub [f32; 4]);

impl Quat {
    pub fn identity() -> Self {
        Quat([1.0, 0.0, 0.0, 0.0])
    }
    pub fn axis_angle(axis: [f32; 3], angle: f32) -> Self {
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if len == 0.0 {
            return Self::identity();
        }
        let s = (angle * 0.5).sin() / len;
        Quat([(angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s])
    }
    pub fn normalized(self) -> Self {
        let len = self.0.iter().map(|c| c * c).sum::<f32>().sqrt();
        if len == 0.0 {
            Self::identity()
        } else {
            Quat(self.0.map(|c| c / len))
        }
    }
    pub fn to_mat3(self) -> [[f32; 3]; 3] {
        let [w, x, y, z] = self.normalized().0;
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
            [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
            [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
        ]
    }
    pub fn from_mat3(m: &[[f32; 3]; 3]) -> Self {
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

/// Euler orders, duplicated locally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EulerOrder {
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}

impl EulerOrder {
    pub const DEFAULT: Self = Self::Xyz;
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

/// A small dense matrix, column-major storage:
/// element `(row, col)` is `data[col * row_num + row]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub data: Vec<f32>,
    pub row_num: usize,
    pub col_num: usize,
    pub frozen: bool,
    pub wrapped: bool,
}

impl Default for Matrix {
    /// `Matrix()` is the 4x4 identity.
    fn default() -> Self {
        Self::identity_size(4)
    }
}

impl Matrix {
    /// Build from row sequences, as the Python constructor takes them.
    /// Each dimension must be in `2..=4` and rows must agree in length.
    pub fn from_rows(rows: &[&[f32]]) -> Result<Self, String> {
        let row_num = rows.len();
        if !(2..=MATRIX_MAX_DIM).contains(&row_num) {
            return Err(format!("Matrix(): row count {row_num} out of range [2, 4]"));
        }
        let col_num = rows[0].len();
        if !(2..=MATRIX_MAX_DIM).contains(&col_num) || rows.iter().any(|r| r.len() != col_num) {
            return Err("Matrix(): rows must have equal length in [2, 4]".to_string());
        }
        let mut data = vec![0.0; row_num * col_num];
        for (r, row) in rows.iter().enumerate() {
            for (c, value) in row.iter().enumerate() {
                data[c * row_num + r] = *value;
            }
        }
        Ok(Self { data, row_num, col_num, frozen: false, wrapped: false })
    }

    /// Build from column-major elements (the internal layout).
    pub fn from_column_major(data: Vec<f32>, row_num: usize, col_num: usize) -> Self {
        debug_assert_eq!(data.len(), row_num * col_num);
        Self { data, row_num, col_num, frozen: false, wrapped: false }
    }

    pub fn wrap(data: Vec<f32>, row_num: usize, col_num: usize) -> Self {
        Self { data, row_num, col_num, frozen: false, wrapped: true }
    }

    pub fn identity_size(size: usize) -> Self {
        let mut data = vec![0.0; size * size];
        for i in 0..size {
            data[i * size + i] = 1.0;
        }
        Self::from_column_major(data, size, size)
    }

    pub fn zero_size(row_num: usize, col_num: usize) -> Self {
        Self::from_column_major(vec![0.0; row_num * col_num], row_num, col_num)
    }

    pub fn get(&self, row: usize, col: usize) -> f32 {
        self.data[col * self.row_num + row]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f32) {
        self.data[col * self.row_num + row] = value;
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
    pub fn freeze(&mut self) -> &Self {
        self.frozen = true;
        self
    }
    pub fn copy(&self) -> Self {
        Self { frozen: false, wrapped: false, ..self.clone() }
    }

    /// Sequence length is the row count; `m[i]` is row `i` as a vector.
    pub fn len(&self) -> usize {
        self.row_num
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn row(&self, row: usize) -> Vec<f32> {
        (0..self.col_num).map(|c| self.get(row, c)).collect()
    }
    pub fn col(&self, col: usize) -> Vec<f32> {
        self.data[col * self.row_num..(col + 1) * self.row_num].to_vec()
    }
    pub fn set_row(&mut self, row: usize, values: &[f32]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        for (c, value) in values.iter().take(self.col_num).enumerate() {
            self.set(row, c, *value);
        }
        Ok(())
    }
    pub fn set_col(&mut self, col: usize, values: &[f32]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        for (r, value) in values.iter().take(self.row_num).enumerate() {
            self.set(r, col, *value);
        }
        Ok(())
    }

    /// Rows view (`m.row`) and columns view (`m.col`): the upstream
    /// `MatrixAccess` object, modelled as a borrowed view descriptor.
    pub fn row_access(&self) -> MatrixAccess<'_> {
        MatrixAccess { matrix: self, kind: AccessKind::Row }
    }
    pub fn col_access(&self) -> MatrixAccess<'_> {
        MatrixAccess { matrix: self, kind: AccessKind::Col }
    }

    fn same_shape(&self, other: &Matrix) -> Result<(), String> {
        if self.row_num == other.row_num && self.col_num == other.col_num {
            Ok(())
        } else {
            Err(format!(
                "Matrix(): incompatible sizes {}x{} and {}x{}",
                self.row_num, self.col_num, other.row_num, other.col_num
            ))
        }
    }

    pub fn add(&self, other: &Matrix) -> Result<Matrix, String> {
        self.same_shape(other)?;
        Ok(Self::from_column_major(
            self.data.iter().zip(&other.data).map(|(a, b)| a + b).collect(),
            self.row_num,
            self.col_num,
        ))
    }
    pub fn sub(&self, other: &Matrix) -> Result<Matrix, String> {
        self.same_shape(other)?;
        Ok(Self::from_column_major(
            self.data.iter().zip(&other.data).map(|(a, b)| a - b).collect(),
            self.row_num,
            self.col_num,
        ))
    }
    pub fn mul_scalar(&self, factor: f32) -> Matrix {
        Self::from_column_major(
            self.data.iter().map(|v| v * factor).collect(),
            self.row_num,
            self.col_num,
        )
    }

    /// Matrix multiplication `self @ other`.
    pub fn matmul(&self, other: &Matrix) -> Result<Matrix, String> {
        if self.col_num != other.row_num {
            return Err(format!(
                "Matrix multiplication: incompatible sizes {}x{} and {}x{}",
                self.row_num, self.col_num, other.row_num, other.col_num
            ));
        }
        let mut out = Self::zero_size(self.row_num, other.col_num);
        for c in 0..other.col_num {
            for r in 0..self.row_num {
                let sum: f32 = (0..self.col_num).map(|k| self.get(r, k) * other.get(k, c)).sum();
                out.set(r, c, sum);
            }
        }
        Ok(out)
    }

    /// `self @ vec`; a 4x4 matrix treats a 3-vector as a point
    /// (implicit `w = 1`), as upstream.
    pub fn mul_vector(&self, vec: &[f32]) -> Result<Vec<f32>, String> {
        let implicit_w = self.col_num == 4 && vec.len() == 3;
        if vec.len() != self.col_num && !implicit_w {
            return Err(format!(
                "Matrix @ Vector: expected {} components, got {}",
                self.col_num,
                vec.len()
            ));
        }
        let mut out = vec![0.0; self.row_num];
        for (r, cell) in out.iter_mut().enumerate() {
            let mut sum: f32 =
                (0..vec.len()).map(|c| self.get(r, c) * vec[c]).sum();
            if implicit_w {
                sum += self.get(r, 3);
            }
            *cell = sum;
        }
        if implicit_w && self.row_num == 4 {
            out.truncate(3);
        }
        Ok(out)
    }

    pub fn iadd(&mut self, other: &Matrix) -> Result<(), String> {
        self.check_mutable().map_err(|e| e.to_string())?;
        self.data = self.add(other)?.data;
        Ok(())
    }
    pub fn imul_scalar(&mut self, factor: f32) -> Result<(), FrozenError> {
        self.check_mutable()?;
        for value in &mut self.data {
            *value *= factor;
        }
        Ok(())
    }
    pub fn imatmul(&mut self, other: &Matrix) -> Result<(), String> {
        self.check_mutable().map_err(|e| e.to_string())?;
        let result = self.matmul(other)?;
        self.data = result.data;
        self.row_num = result.row_num;
        self.col_num = result.col_num;
        Ok(())
    }

    // -- Shape conversion ------------------------------------------------

    /// Resize to `size x size`, identity-padding new diagonal entries
    /// (`to_2x2` / `to_3x3` / `to_4x4`).
    pub fn to_square(&self, size: usize) -> Matrix {
        let mut out = Self::identity_size(size);
        for c in 0..size.min(self.col_num) {
            for r in 0..size.min(self.row_num) {
                out.set(r, c, self.get(r, c));
            }
        }
        out
    }
    pub fn to_2x2(&self) -> Matrix {
        self.to_square(2)
    }
    pub fn to_3x3(&self) -> Matrix {
        self.to_square(3)
    }
    pub fn to_4x4(&self) -> Matrix {
        self.to_square(4)
    }
    /// `resize_4x4()`: in-place version of `to_4x4`.
    pub fn resize_4x4(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let resized = self.to_4x4();
        self.data = resized.data;
        self.row_num = 4;
        self.col_num = 4;
        Ok(())
    }

    /// Upper-left 3x3 as row-major array (identity-padded).
    pub fn as_mat3(&self) -> [[f32; 3]; 3] {
        let m = self.to_3x3();
        [
            [m.get(0, 0), m.get(0, 1), m.get(0, 2)],
            [m.get(1, 0), m.get(1, 1), m.get(1, 2)],
            [m.get(2, 0), m.get(2, 1), m.get(2, 2)],
        ]
    }

    pub fn from_mat3(m: &[[f32; 3]; 3]) -> Matrix {
        let mut out = Self::zero_size(3, 3);
        for r in 0..3 {
            for c in 0..3 {
                out.set(r, c, m[r][c]);
            }
        }
        out
    }

    // -- Determinant / inverse / adjugate --------------------------------

    fn require_square(&self, what: &str) -> Result<usize, String> {
        if self.row_num == self.col_num {
            Ok(self.row_num)
        } else {
            Err(format!("Matrix.{what}(): expected a square matrix"))
        }
    }

    pub fn determinant(&self) -> Result<f32, String> {
        let n = self.require_square("determinant")?;
        // Gaussian elimination with partial pivoting.
        let mut a: Vec<Vec<f32>> = (0..n).map(|r| self.row(r)).collect();
        let mut det = 1.0f32;
        for col in 0..n {
            let pivot = (col..n)
                .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
                .unwrap();
            if a[pivot][col] == 0.0 {
                return Ok(0.0);
            }
            if pivot != col {
                a.swap(pivot, col);
                det = -det;
            }
            det *= a[col][col];
            for row in (col + 1)..n {
                let factor = a[row][col] / a[col][col];
                for k in col..n {
                    a[row][k] -= factor * a[col][k];
                }
            }
        }
        Ok(det)
    }

    /// Adjugate (transpose of the cofactor matrix); for 2x2..4x4.
    pub fn adjugated(&self) -> Result<Matrix, String> {
        let n = self.require_square("adjugate")?;
        let mut out = Self::zero_size(n, n);
        for r in 0..n {
            for c in 0..n {
                // Cofactor of (c, r) lands at (r, c) after transposition.
                let minor: Vec<Vec<f32>> = (0..n)
                    .filter(|&rr| rr != c)
                    .map(|rr| (0..n).filter(|&cc| cc != r).map(|cc| self.get(rr, cc)).collect())
                    .collect();
                let sign = if (r + c) % 2 == 0 { 1.0 } else { -1.0 };
                out.set(r, c, sign * small_det(&minor));
            }
        }
        Ok(out)
    }

    pub fn adjugate(&mut self) -> Result<(), String> {
        self.check_mutable().map_err(|e| e.to_string())?;
        self.data = self.adjugated()?.data;
        Ok(())
    }

    /// Inverse; `Err` when degenerate (upstream raises `ValueError`
    /// unless a fallback matrix was passed to `inverted(fallback)`).
    pub fn inverted(&self) -> Result<Matrix, String> {
        let det = self.determinant()?;
        if det == 0.0 {
            return Err("Matrix.invert(): matrix is degenerate".to_string());
        }
        Ok(self.adjugated()?.mul_scalar(1.0 / det))
    }

    pub fn inverted_with_fallback(&self, fallback: &Matrix) -> Matrix {
        self.inverted().unwrap_or_else(|_| fallback.copy())
    }

    pub fn invert(&mut self) -> Result<(), String> {
        self.check_mutable().map_err(|e| e.to_string())?;
        self.data = self.inverted()?.data;
        Ok(())
    }

    /// `inverted_safe()`: inverse that never fails; a (near-)zero
    /// determinant is clamped so the result stays finite.
    pub fn inverted_safe(&self) -> Result<Matrix, String> {
        let det = self.determinant()?;
        let safe_det = if det.abs() < 1e-8 {
            if det < 0.0 { -1e-8 } else { 1e-8 }
        } else {
            det
        };
        Ok(self.adjugated()?.mul_scalar(1.0 / safe_det))
    }

    pub fn invert_safe(&mut self) -> Result<(), String> {
        self.check_mutable().map_err(|e| e.to_string())?;
        self.data = self.inverted_safe()?.data;
        Ok(())
    }

    // -- Transpose / normalize / identity / zero --------------------------

    pub fn transposed(&self) -> Matrix {
        let mut out = Self::zero_size(self.col_num, self.row_num);
        for c in 0..self.col_num {
            for r in 0..self.row_num {
                out.set(c, r, self.get(r, c));
            }
        }
        out
    }
    pub fn transpose(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let t = self.transposed();
        self.data = t.data;
        self.row_num = t.row_num;
        self.col_num = t.col_num;
        Ok(())
    }

    /// Normalise the basis columns; for 4x4 the translation column is
    /// left untouched, as upstream notes.
    pub fn normalized(&self) -> Matrix {
        let mut out = self.copy();
        let cols = if self.col_num == 4 && self.row_num == 4 { 3 } else { self.col_num };
        let rows = if self.row_num == 4 { 3 } else { self.row_num };
        for c in 0..cols {
            let len = (0..rows).map(|r| out.get(r, c).powi(2)).sum::<f32>().sqrt();
            if len > 0.0 {
                for r in 0..rows {
                    let value = out.get(r, c) / len;
                    out.set(r, c, value);
                }
            }
        }
        out
    }
    pub fn normalize(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.data = self.normalized().data;
        Ok(())
    }

    pub fn zero(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        self.data.iter_mut().for_each(|v| *v = 0.0);
        Ok(())
    }
    pub fn identity(&mut self) -> Result<(), FrozenError> {
        self.check_mutable()?;
        for c in 0..self.col_num {
            for r in 0..self.row_num {
                self.set(r, c, if r == c { 1.0 } else { 0.0 });
            }
        }
        Ok(())
    }

    // -- Properties --------------------------------------------------------

    pub fn is_identity(&self) -> bool {
        (0..self.row_num).all(|r| {
            (0..self.col_num).all(|c| self.get(r, c) == if r == c { 1.0 } else { 0.0 })
        })
    }

    /// True when the determinant is negative (mirrored basis).
    pub fn is_negative(&self) -> bool {
        self.determinant().map(|d| d < 0.0).unwrap_or(false)
    }

    fn basis_columns(&self) -> Vec<Vec<f32>> {
        let cols = if self.col_num == 4 { 3 } else { self.col_num };
        let rows = if self.row_num == 4 { 3 } else { self.row_num };
        (0..cols).map(|c| (0..rows).map(|r| self.get(r, c)).collect()).collect()
    }

    /// Columns are unit length and mutually perpendicular.
    pub fn is_orthogonal(&self) -> bool {
        let cols = self.basis_columns();
        cols.iter().all(|col| {
            (col.iter().map(|v| v * v).sum::<f32>().sqrt() - 1.0).abs() < 1e-5
        }) && self.is_orthogonal_axis_vectors()
    }

    /// Columns are mutually perpendicular (any length).
    pub fn is_orthogonal_axis_vectors(&self) -> bool {
        let cols = self.basis_columns();
        for i in 0..cols.len() {
            for j in (i + 1)..cols.len() {
                let dot: f32 = cols[i].iter().zip(&cols[j]).map(|(a, b)| a * b).sum();
                if dot.abs() > 1e-5 {
                    return false;
                }
            }
        }
        true
    }

    /// Median of the basis column lengths.
    pub fn median_scale(&self) -> f32 {
        let mut lengths: Vec<f32> = self
            .basis_columns()
            .iter()
            .map(|col| col.iter().map(|v| v * v).sum::<f32>().sqrt())
            .collect();
        lengths.sort_by(|a, b| a.partial_cmp(b).unwrap());
        match lengths.len() {
            0 => 0.0,
            1 => lengths[0],
            2 => (lengths[0] + lengths[1]) * 0.5,
            _ => lengths[lengths.len() / 2],
        }
    }

    pub fn translation(&self) -> Vec<f32> {
        if self.col_num == 4 {
            self.col(3)[..3.min(self.row_num)].to_vec()
        } else {
            vec![0.0; 3]
        }
    }
    pub fn set_translation(&mut self, values: &[f32]) -> Result<(), FrozenError> {
        self.check_mutable()?;
        if self.col_num == 4 {
            for (r, value) in values.iter().take(3.min(self.row_num)).enumerate() {
                self.set(r, 3, *value);
            }
        }
        Ok(())
    }
    pub fn to_translation(&self) -> Vec<f32> {
        self.translation()
    }

    /// Basis column lengths (scale factors).
    pub fn to_scale(&self) -> Vec<f32> {
        self.basis_columns()
            .iter()
            .map(|col| col.iter().map(|v| v * v).sum::<f32>().sqrt())
            .collect()
    }

    /// `(location, rotation, scale)` decomposition. A negative
    /// determinant flips the scale signs so the rotation stays proper.
    pub fn decompose(&self) -> ([f32; 3], Quat, [f32; 3]) {
        let loc_vec = self.translation();
        let mut loc = [0.0f32; 3];
        loc[..loc_vec.len().min(3)].copy_from_slice(&loc_vec[..loc_vec.len().min(3)]);
        let scale_vec = self.to_scale();
        let mut scale = [1.0f32; 3];
        scale[..scale_vec.len().min(3)].copy_from_slice(&scale_vec[..scale_vec.len().min(3)]);
        if self.is_negative() {
            scale = scale.map(|s| -s);
        }
        let mut rot = self.normalized().as_mat3();
        if self.is_negative() {
            for row in &mut rot {
                for cell in row.iter_mut() {
                    *cell = -*cell;
                }
            }
        }
        (loc, Quat::from_mat3(&rot), scale)
    }

    pub fn to_quaternion(&self) -> Quat {
        self.decompose().1
    }

    pub fn to_euler(&self, order: EulerOrder, compatible: Option<[f32; 3]>) -> [f32; 3] {
        let (_, quat, _) = self.decompose();
        let m = quat.to_mat3();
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
            let mut alternate = eul;
            alternate[i] += std::f32::consts::PI;
            alternate[j] = std::f32::consts::PI - alternate[j];
            alternate[k] += std::f32::consts::PI;
            let shift = |mut e: [f32; 3]| {
                for axis in 0..3 {
                    let diff = e[axis] - reference[axis];
                    e[axis] -= (diff / (2.0 * std::f32::consts::PI)).round()
                        * 2.0
                        * std::f32::consts::PI;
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

    /// `lerp(other, factor)`: component-wise interpolation.
    pub fn lerp(&self, other: &Matrix, factor: f32) -> Result<Matrix, String> {
        self.same_shape(other)?;
        Ok(Self::from_column_major(
            self.data
                .iter()
                .zip(&other.data)
                .map(|(a, b)| a + (b - a) * factor)
                .collect(),
            self.row_num,
            self.col_num,
        ))
    }

    /// `rotate(other)`: pre-multiply the rotation part by `other`
    /// (quaternion form; euler/matrix forms convert to this upstream).
    pub fn rotate(&mut self, other: Quat) -> Result<(), FrozenError> {
        self.check_mutable()?;
        let rot = Self::from_mat3(&other.to_mat3());
        let basis = Self::from_mat3(&self.as_mat3());
        let combined = rot.matmul(&basis).expect("3x3 matmul");
        for c in 0..3.min(self.col_num) {
            for r in 0..3.min(self.row_num) {
                self.set(r, c, combined.get(r, c));
            }
        }
        Ok(())
    }

    pub fn hash(&self) -> Option<u64> {
        if !self.frozen {
            return None;
        }
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for value in &self.data {
            for byte in value.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        Some(hash)
    }

    pub fn rich_compare(&self, other: &Matrix, op: CompareOp) -> Option<bool> {
        match op {
            CompareOp::Eq => Some(
                self.row_num == other.row_num
                    && self.col_num == other.col_num
                    && self.data == other.data,
            ),
            CompareOp::Ne => Some(
                self.row_num != other.row_num
                    || self.col_num != other.col_num
                    || self.data != other.data,
            ),
            _ => None,
        }
    }

    pub fn repr(&self) -> String {
        let rows: Vec<String> = (0..self.row_num)
            .map(|r| {
                let cells: Vec<String> = self.row(r).iter().map(|v| format!("{v:?}")).collect();
                format!("({})", cells.join(", "))
            })
            .collect();
        format!("Matrix(({}))", rows.join(", "))
    }
}

impl std::fmt::Display for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "<Matrix {}x{}>", self.row_num, self.col_num)?;
        for r in 0..self.row_num {
            let cells: Vec<String> =
                self.row(r).iter().map(|v| format!("{v:8.4}")).collect();
            writeln!(f, "            ({})", cells.join(", "))?;
        }
        Ok(())
    }
}

fn small_det(m: &[Vec<f32>]) -> f32 {
    match m.len() {
        0 => 1.0,
        1 => m[0][0],
        2 => m[0][0] * m[1][1] - m[0][1] * m[1][0],
        _ => {
            // 3x3 by first-row expansion.
            m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
                - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
        }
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

/// Which view a `MatrixAccess` exposes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessKind {
    Row,
    Col,
}

/// Model of the `MatrixAccess` object behind `matrix.row` / `matrix.col`:
/// a sequence of row (or column) vectors.
#[derive(Clone, Copy, Debug)]
pub struct MatrixAccess<'a> {
    pub matrix: &'a Matrix,
    pub kind: AccessKind,
}

impl MatrixAccess<'_> {
    pub fn len(&self) -> usize {
        match self.kind {
            AccessKind::Row => self.matrix.row_num,
            AccessKind::Col => self.matrix.col_num,
        }
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn item(&self, index: i32) -> Option<Vec<f32>> {
        let len = self.len() as i32;
        let index = if index < 0 { index + len } else { index };
        let index = usize::try_from(index).ok().filter(|i| *i < self.len())?;
        Some(match self.kind {
            AccessKind::Row => self.matrix.row(index),
            AccessKind::Col => self.matrix.col(index),
        })
    }
    pub fn slice(&self, start: i32, stop: i32) -> Vec<Vec<f32>> {
        let len = self.len() as i32;
        let norm = |i: i32| (if i < 0 { i + len } else { i }).clamp(0, len) as usize;
        (norm(start)..norm(stop)).filter_map(|i| self.item(i as i32)).collect()
    }
}

impl Matrix {
    pub fn set_access_item(
        &mut self,
        kind: AccessKind,
        index: usize,
        values: &[f32],
    ) -> Result<(), FrozenError> {
        match kind {
            AccessKind::Row => self.set_row(index, values),
            AccessKind::Col => self.set_col(index, values),
        }
    }
}

// Callback views: row/column/translation vectors backed by a wrapped
// matrix, identified by subtype index (row is the default).

pub mod callback_index {
    pub const ROW: u8 = 0;
    pub const COL: u8 = 1;
    pub const TRANSLATION: u8 = 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixView {
    Row(usize),
    Col(usize),
    Translation,
}

impl MatrixView {
    pub fn cb_index(&self) -> u8 {
        match self {
            Self::Row(_) => callback_index::ROW,
            Self::Col(_) => callback_index::COL,
            Self::Translation => callback_index::TRANSLATION,
        }
    }
    /// `mathutils_matrix_*_get_index`: component `index` of the view.
    pub fn get_index(&self, matrix: &Matrix, index: usize) -> Option<f32> {
        match *self {
            Self::Row(row) => {
                (index < matrix.col_num).then(|| matrix.get(row, index))
            }
            Self::Col(col) => {
                (index < matrix.row_num).then(|| matrix.get(index, col))
            }
            Self::Translation => {
                (index < 3 && matrix.col_num == 4).then(|| matrix.get(index, 3))
            }
        }
    }
    /// `mathutils_matrix_*_set_index`.
    pub fn set_index(
        &self,
        matrix: &mut Matrix,
        index: usize,
        value: f32,
    ) -> Result<bool, FrozenError> {
        matrix.check_mutable()?;
        let target = match *self {
            Self::Row(row) if index < matrix.col_num => Some((row, index)),
            Self::Col(col) if index < matrix.row_num => Some((index, col)),
            Self::Translation if index < 3 && matrix.col_num == 4 => Some((index, 3)),
            _ => None,
        };
        match target {
            Some((r, c)) => {
                matrix.set(r, c, value);
                Ok(true)
            }
            None => Ok(false),
        }
    }
    /// `mathutils_matrix_*_check`: whether the view fits the matrix.
    pub fn check(&self, matrix: &Matrix) -> bool {
        match *self {
            Self::Row(row) => row < matrix.row_num,
            Self::Col(col) => col < matrix.col_num,
            Self::Translation => matrix.col_num == 4 && matrix.row_num >= 3,
        }
    }
}

// Argument-parsing converters (`Matrix_Parse*`).

pub fn matrix_parse_any(candidate: &Matrix) -> Result<Matrix, String> {
    Ok(candidate.copy())
}
fn parse_exact(candidate: &Matrix, dim: usize) -> Result<Matrix, String> {
    if candidate.row_num == dim && candidate.col_num == dim {
        Ok(candidate.copy())
    } else {
        Err(format!(
            "expected a {dim}x{dim} matrix, got {}x{}",
            candidate.row_num, candidate.col_num
        ))
    }
}
pub fn matrix_parse_2x2(candidate: &Matrix) -> Result<Matrix, String> {
    parse_exact(candidate, 2)
}
pub fn matrix_parse_3x3(candidate: &Matrix) -> Result<Matrix, String> {
    parse_exact(candidate, 3)
}
pub fn matrix_parse_4x4(candidate: &Matrix) -> Result<Matrix, String> {
    parse_exact(candidate, 4)
}

// -- Classmethod constructors --------------------------------------------

fn check_size(size: usize) -> Result<(), String> {
    if (2..=4).contains(&size) {
        Ok(())
    } else {
        Err(format!("Matrix: size {size} out of range [2, 4]"))
    }
}

fn axis_unit(axis: char) -> Option<[f32; 3]> {
    match axis {
        'X' => Some([1.0, 0.0, 0.0]),
        'Y' => Some([0.0, 1.0, 0.0]),
        'Z' => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

/// Embed a 3x3 basis into a `size x size` matrix (identity elsewhere).
fn embed_basis(basis: &[[f32; 3]; 3], size: usize) -> Matrix {
    let mut out = Matrix::identity_size(size);
    for c in 0..3.min(size) {
        for r in 0..3.min(size) {
            out.set(r, c, basis[r][c]);
        }
    }
    out
}

impl Matrix {
    /// `Matrix.Identity(size=4)`.
    pub fn class_identity(size: usize) -> Result<Matrix, String> {
        check_size(size)?;
        Ok(Self::identity_size(size))
    }

    /// `Matrix.Rotation(angle, size, axis=None)`: axis is a unit axis
    /// char or an arbitrary vector; size 2 rotates in the XY plane.
    pub fn class_rotation(angle: f32, size: usize, axis: Option<[f32; 3]>) -> Result<Matrix, String> {
        check_size(size)?;
        if size == 2 {
            let (s, c) = angle.sin_cos();
            return Self::from_rows(&[&[c, -s], &[s, c]]);
        }
        let axis = axis.ok_or("Matrix.Rotation(): axis required for size > 2")?;
        Ok(embed_basis(&Quat::axis_angle(axis, angle).to_mat3(), size))
    }

    pub fn class_rotation_axis(angle: f32, size: usize, axis: char) -> Result<Matrix, String> {
        let unit = axis_unit(axis)
            .ok_or_else(|| "Matrix.Rotation(): axis must be 'X', 'Y' or 'Z'".to_string())?;
        Self::class_rotation(angle, size, Some(unit))
    }

    /// `Matrix.Scale(factor, size, axis=None)`: uniform scale, or scale
    /// along a direction (`I + (factor-1) * n n^T`).
    pub fn class_scale(factor: f32, size: usize, axis: Option<[f32; 3]>) -> Result<Matrix, String> {
        check_size(size)?;
        let mut out = Self::identity_size(size);
        match axis {
            None => {
                for i in 0..size {
                    // 4x4 keeps the homogeneous corner at 1.
                    if !(size == 4 && i == 3) {
                        out.set(i, i, factor);
                    }
                }
            }
            Some(axis) => {
                let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
                if len == 0.0 {
                    return Err("Matrix.Scale(): axis must be non-zero".to_string());
                }
                let n = axis.map(|c| c / len);
                for c in 0..3.min(size) {
                    for r in 0..3.min(size) {
                        let delta = if r == c { 1.0 } else { 0.0 };
                        out.set(r, c, delta + (factor - 1.0) * n[r] * n[c]);
                    }
                }
            }
        }
        Ok(out)
    }

    /// `Matrix.Shear(plane, size, factor)`: for size >= 3 the plane
    /// names the two sheared axes and `factor` is a pair applied along
    /// the remaining axis; for size 2 the plane is a single axis.
    pub fn class_shear(plane: &str, size: usize, factor: &[f32]) -> Result<Matrix, String> {
        check_size(size)?;
        let mut out = Self::identity_size(size);
        let axes: Vec<usize> = plane
            .chars()
            .map(|ch| match ch {
                'X' => Ok(0),
                'Y' => Ok(1),
                'Z' => Ok(2),
                _ => Err(format!("Matrix.Shear(): invalid plane '{plane}'")),
            })
            .collect::<Result<_, _>>()?;
        if size == 2 {
            if axes.len() != 1 || factor.len() != 1 {
                return Err("Matrix.Shear(): 2D shear takes one axis and one factor".into());
            }
            out.set(axes[0], 1 - axes[0], factor[0]);
        } else {
            if axes.len() != 2 || factor.len() != 2 {
                return Err("Matrix.Shear(): plane/factor must be pairs".into());
            }
            let other = 3 - axes[0] - axes[1];
            out.set(axes[0], other, factor[0]);
            out.set(axes[1], other, factor[1]);
        }
        Ok(out)
    }

    /// `Matrix.Diagonal(vector)`: diagonal matrix of the vector's size.
    pub fn class_diagonal(vector: &[f32]) -> Result<Matrix, String> {
        check_size(vector.len())?;
        let mut out = Self::zero_size(vector.len(), vector.len());
        for (i, value) in vector.iter().enumerate() {
            out.set(i, i, *value);
        }
        Ok(out)
    }

    /// `Matrix.Translation(vector)`: identity with the vector in the
    /// last column; size is `len(vector) + 1`.
    pub fn class_translation(vector: &[f32]) -> Result<Matrix, String> {
        let size = vector.len() + 1;
        check_size(size)?;
        let mut out = Self::identity_size(size);
        for (r, value) in vector.iter().enumerate() {
            out.set(r, size - 1, *value);
        }
        Ok(out)
    }

    /// `Matrix.OrthoProjection(axis, size)`: project onto the plane
    /// named by `axis` (`'XY'`, `'XZ'`, `'YZ'`), or perpendicular to an
    /// arbitrary axis vector (`I - n n^T`).
    pub fn class_ortho_projection_plane(plane: &str, size: usize) -> Result<Matrix, String> {
        check_size(size)?;
        let mut out = Self::identity_size(size);
        // The dropped axis is the one not named (for size 2, the named
        // single axis itself is dropped).
        let dropped = if size == 2 {
            match plane {
                "X" => 0,
                "Y" => 1,
                _ => return Err(format!("Matrix.OrthoProjection(): invalid axis '{plane}'")),
            }
        } else {
            match plane {
                "XY" => 2,
                "XZ" => 1,
                "YZ" => 0,
                _ => return Err(format!("Matrix.OrthoProjection(): invalid axis '{plane}'")),
            }
        };
        if dropped < size {
            out.set(dropped, dropped, 0.0);
        }
        Ok(out)
    }

    pub fn class_ortho_projection_axis(axis: [f32; 3], size: usize) -> Result<Matrix, String> {
        check_size(size)?;
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if len == 0.0 {
            return Err("Matrix.OrthoProjection(): axis must be non-zero".into());
        }
        let n = axis.map(|c| c / len);
        let mut basis = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                basis[r][c] = (if r == c { 1.0 } else { 0.0 }) - n[r] * n[c];
            }
        }
        Ok(embed_basis(&basis, size))
    }

    /// `Matrix.LocRotScale(location, rotation, scale)`: compose a 4x4
    /// from optional parts (rotation as quaternion here; euler/matrix
    /// forms convert upstream).
    pub fn class_loc_rot_scale(
        location: Option<[f32; 3]>,
        rotation: Option<Quat>,
        scale: Option<[f32; 3]>,
    ) -> Matrix {
        let mut out = Self::identity_size(4);
        let basis = rotation.map(|q| q.to_mat3()).unwrap_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let scale = scale.unwrap_or([1.0; 3]);
        for c in 0..3 {
            for r in 0..3 {
                out.set(r, c, basis[r][c] * scale[c]);
            }
        }
        if let Some(location) = location {
            for r in 0..3 {
                out.set(r, 3, location[r]);
            }
        }
        out
    }
}

// Operator traits mirroring the Python number protocol (fallible shapes
// are reported through the inherent methods above).

impl Add for Matrix {
    type Output = Result<Matrix, String>;
    fn add(self, rhs: Matrix) -> Self::Output {
        Matrix::add(&self, &rhs)
    }
}
impl Sub for Matrix {
    type Output = Result<Matrix, String>;
    fn sub(self, rhs: Matrix) -> Self::Output {
        Matrix::sub(&self, &rhs)
    }
}
impl Mul<f32> for Matrix {
    type Output = Matrix;
    fn mul(self, rhs: f32) -> Matrix {
        self.mul_scalar(rhs)
    }
}
impl Mul<Matrix> for Matrix {
    type Output = Result<Matrix, String>;
    fn mul(self, rhs: Matrix) -> Self::Output {
        self.matmul(&rhs)
    }
}

/// Buffer-protocol view: `row_num * col_num` contiguous `f32` in
/// column-major order, writable unless frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferInfo {
    pub item_count: usize,
    pub item_size: usize,
    pub readonly: bool,
}

impl Matrix {
    pub fn buffer_info(&self) -> BufferInfo {
        BufferInfo {
            item_count: self.row_num * self.col_num,
            item_size: 4,
            readonly: self.frozen,
        }
    }
}

// -- Python API descriptor tables ---------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSetDef {
    pub name: &'static str,
    pub writable: bool,
}

/// `Matrix_getseters`, in declaration order.
pub const GETSETTERS: &[GetSetDef] = &[
    GetSetDef { name: "median_scale", writable: false },
    GetSetDef { name: "translation", writable: true },
    GetSetDef { name: "row", writable: false },
    GetSetDef { name: "col", writable: false },
    GetSetDef { name: "is_identity", writable: false },
    GetSetDef { name: "is_negative", writable: false },
    GetSetDef { name: "is_orthogonal", writable: false },
    GetSetDef { name: "is_orthogonal_axis_vectors", writable: false },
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

/// `Matrix_methods`, in declaration order (instance methods, then the
/// classmethod constructors).
pub const METHODS: &[MethodDef] = &[
    MethodDef { name: "determinant", flags: "METH_NOARGS" },
    MethodDef { name: "decompose", flags: "METH_NOARGS" },
    MethodDef { name: "zero", flags: "METH_NOARGS" },
    MethodDef { name: "identity", flags: "METH_NOARGS" },
    MethodDef { name: "transpose", flags: "METH_NOARGS" },
    MethodDef { name: "transposed", flags: "METH_NOARGS" },
    MethodDef { name: "normalize", flags: "METH_NOARGS" },
    MethodDef { name: "normalized", flags: "METH_NOARGS" },
    MethodDef { name: "invert", flags: "METH_VARARGS" },
    MethodDef { name: "inverted", flags: "METH_VARARGS" },
    MethodDef { name: "invert_safe", flags: "METH_NOARGS" },
    MethodDef { name: "inverted_safe", flags: "METH_NOARGS" },
    MethodDef { name: "adjugate", flags: "METH_NOARGS" },
    MethodDef { name: "adjugated", flags: "METH_NOARGS" },
    MethodDef { name: "to_2x2", flags: "METH_NOARGS" },
    MethodDef { name: "to_3x3", flags: "METH_NOARGS" },
    MethodDef { name: "to_4x4", flags: "METH_NOARGS" },
    MethodDef { name: "resize_4x4", flags: "METH_NOARGS" },
    MethodDef { name: "rotate", flags: "METH_O" },
    MethodDef { name: "to_euler", flags: "METH_VARARGS" },
    MethodDef { name: "to_quaternion", flags: "METH_NOARGS" },
    MethodDef { name: "to_scale", flags: "METH_NOARGS" },
    MethodDef { name: "to_translation", flags: "METH_NOARGS" },
    MethodDef { name: "lerp", flags: "METH_VARARGS" },
    MethodDef { name: "copy", flags: "METH_NOARGS" },
    MethodDef { name: "__copy__", flags: "METH_NOARGS" },
    MethodDef { name: "__deepcopy__", flags: "METH_VARARGS" },
    MethodDef { name: "freeze", flags: "METH_NOARGS" },
    MethodDef { name: "Identity", flags: "METH_VARARGS | METH_CLASS" },
    MethodDef { name: "Rotation", flags: "METH_VARARGS | METH_CLASS" },
    MethodDef { name: "Scale", flags: "METH_VARARGS | METH_CLASS" },
    MethodDef { name: "Shear", flags: "METH_VARARGS | METH_CLASS" },
    MethodDef { name: "Diagonal", flags: "METH_O | METH_CLASS" },
    MethodDef { name: "Translation", flags: "METH_O | METH_CLASS" },
    MethodDef { name: "OrthoProjection", flags: "METH_VARARGS | METH_CLASS" },
    MethodDef { name: "LocRotScale", flags: "METH_VARARGS | METH_CLASS" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn rows_and_column_major_storage() {
        let m = Matrix::from_rows(&[&[1.0, 2.0], &[3.0, 4.0]]).unwrap();
        assert_eq!(m.data, vec![1.0, 3.0, 2.0, 4.0]);
        assert_eq!(m.row(1), vec![3.0, 4.0]);
        assert_eq!(m.col(0), vec![1.0, 3.0]);
        assert!(close(m.determinant().unwrap(), -2.0));
    }

    #[test]
    fn inverse_and_adjugate() {
        let m = Matrix::class_loc_rot_scale(
            Some([1.0, 2.0, 3.0]),
            Some(Quat::axis_angle([0.0, 0.0, 1.0], 0.7)),
            Some([2.0, 3.0, 4.0]),
        );
        let inv = m.inverted().unwrap();
        let product = m.matmul(&inv).unwrap();
        assert!(product.is_identity() || product.data.iter().zip(Matrix::identity_size(4).data).all(|(a, b)| close(*a, b)));
        // adjugate * m = det * I
        let det = m.determinant().unwrap();
        let adj_product = m.adjugated().unwrap().matmul(&m).unwrap();
        assert!(close(adj_product.get(0, 0), det) && close(adj_product.get(0, 1), 0.0));
        assert!(Matrix::zero_size(3, 3).inverted().is_err());
        assert!(Matrix::zero_size(3, 3).inverted_safe().is_ok());
    }

    #[test]
    fn decompose_round_trip() {
        let m = Matrix::class_loc_rot_scale(
            Some([1.0, -2.0, 0.5]),
            Some(Quat::axis_angle([1.0, 1.0, 0.0], 1.0)),
            Some([2.0, 2.0, 2.0]),
        );
        let (loc, quat, scale) = m.decompose();
        assert_eq!(loc, [1.0, -2.0, 0.5]);
        assert!(scale.iter().all(|s| close(*s, 2.0)));
        let rebuilt = Matrix::class_loc_rot_scale(Some(loc), Some(quat), Some(scale));
        assert!(rebuilt.data.iter().zip(&m.data).all(|(a, b)| close(*a, *b)));
    }

    #[test]
    fn constructors() {
        let rot = Matrix::class_rotation_axis(PI / 2.0, 4, 'Z').unwrap();
        let v = rot.mul_vector(&[1.0, 0.0, 0.0]).unwrap();
        assert!(close(v[0], 0.0) && close(v[1], 1.0));
        let trans = Matrix::class_translation(&[1.0, 2.0, 3.0]).unwrap();
        assert_eq!(trans.translation(), vec![1.0, 2.0, 3.0]);
        assert_eq!(trans.mul_vector(&[0.0, 0.0, 0.0]).unwrap(), vec![1.0, 2.0, 3.0]);
        let diag = Matrix::class_diagonal(&[2.0, 3.0]).unwrap();
        assert!(close(diag.determinant().unwrap(), 6.0));
        let shear = Matrix::class_shear("XY", 4, &[1.0, 0.0]).unwrap();
        assert_eq!(shear.mul_vector(&[0.0, 0.0, 1.0]).unwrap(), vec![1.0, 0.0, 1.0]);
        let proj = Matrix::class_ortho_projection_plane("XY", 4).unwrap();
        assert_eq!(proj.mul_vector(&[1.0, 2.0, 3.0]).unwrap(), vec![1.0, 2.0, 0.0]);
        let scale = Matrix::class_scale(2.0, 4, None).unwrap();
        assert_eq!(scale.get(3, 3), 1.0);
        assert_eq!(scale.to_scale(), vec![2.0, 2.0, 2.0]);
    }

    #[test]
    fn properties_and_views() {
        let m = Matrix::identity_size(4);
        assert!(m.is_identity() && m.is_orthogonal() && !m.is_negative());
        assert!(close(m.median_scale(), 1.0));
        assert_eq!(m.row_access().item(0).unwrap(), vec![1.0, 0.0, 0.0, 0.0]);
        assert_eq!(m.col_access().len(), 4);
        let mirrored = Matrix::class_diagonal(&[-1.0, 1.0, 1.0, 1.0]).unwrap();
        assert!(mirrored.is_negative());
    }

    #[test]
    fn euler_conversion() {
        let m = Matrix::class_rotation_axis(0.5, 3, 'X').unwrap();
        let eul = m.to_euler(EulerOrder::Xyz, None);
        assert!(close(eul[0], 0.5) && close(eul[1], 0.0) && close(eul[2], 0.0));
    }
}
