//! Rust port of `source/blender/python/mathutils/mathutils_Matrix.hh`.
//!
//! Declaration of the `mathutils.Matrix` object type: a small dense matrix
//! (at most 4x4) stored column-major, its row/column/translation callback
//! indices, argument-parsing helpers and factory functions.

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Matrix.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

/// Python type names (`tp_name`).
pub const TYPE_NAME: &str = "Matrix";
pub const ACCESS_TYPE_NAME: &str = "MatrixAccess";

/// `MATRIX_MAX_DIM`: matrices are at most 4x4.
pub const MATRIX_MAX_DIM: usize = 4;

/// Flat index of `(row, col)` in column-major storage with `row_num` rows:
/// port of `MATRIX_ITEM_INDEX_NUMROW`.
pub const fn matrix_item_index_numrow(row_num: usize, row: usize, col: usize) -> usize {
    row_num * col + row
}

/// Where a `MatrixObject`'s elements live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Owned,
    Wrapped,
    Callback { cb_type: u8, cb_subtype: u8 },
}

/// Port of `MatrixObject`: `matrix` holds `row_num * col_num` elements in
/// column-major order, so `matrix[row][col]` in Python terms is
/// `matrix[col * row_num + row]` here.
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixObject {
    pub matrix: Vec<f32>,
    pub col_num: u16,
    pub row_num: u16,
    pub storage: StorageKind,
    pub frozen: bool,
}

impl MatrixObject {
    fn build(matrix: Vec<f32>, col_num: u16, row_num: u16, storage: StorageKind) -> Self {
        debug_assert_eq!(matrix.len(), col_num as usize * row_num as usize);
        debug_assert!(col_num as usize <= MATRIX_MAX_DIM && row_num as usize <= MATRIX_MAX_DIM);
        Self { matrix, col_num, row_num, storage, frozen: false }
    }

    /// `Matrix_CreatePyObject`: copy of the given column-major elements.
    pub fn create(matrix: Vec<f32>, col_num: u16, row_num: u16) -> Self {
        Self::build(matrix, col_num, row_num, StorageKind::Owned)
    }

    /// `Matrix_CreatePyObject_wrap`: view over Blender-owned elements.
    pub fn create_wrap(matrix: Vec<f32>, col_num: u16, row_num: u16) -> Self {
        Self::build(matrix, col_num, row_num, StorageKind::Wrapped)
    }

    /// `Matrix_CreatePyObject_cb`: callback-backed view, zero-filled
    /// until synced from the owner.
    pub fn create_cb(col_num: u16, row_num: u16, cb_type: u8, cb_subtype: u8) -> Self {
        let len = col_num as usize * row_num as usize;
        Self::build(vec![0.0; len], col_num, row_num, StorageKind::Callback { cb_type, cb_subtype })
    }

    /// `Matrix_CreatePyObject_alloc`: takes ownership of an already
    /// initialised buffer without copying.
    pub fn create_alloc(matrix: Vec<f32>, col_num: u16, row_num: u16) -> Self {
        Self::build(matrix, col_num, row_num, StorageKind::Owned)
    }

    pub fn check(candidate_type_name: &str) -> bool {
        candidate_type_name == TYPE_NAME
    }

    pub fn check_exact(candidate_type_name: &str) -> bool {
        candidate_type_name == TYPE_NAME
    }

    pub fn is_wrapped(&self) -> bool {
        self.storage != StorageKind::Owned
    }

    /// `MATRIX_ITEM`: element at `(row, col)`; panics out of range in
    /// debug and release alike (upstream asserts in debug builds only).
    pub fn item(&self, row: usize, col: usize) -> f32 {
        assert!(row < self.row_num as usize && col < self.col_num as usize);
        self.matrix[matrix_item_index_numrow(self.row_num as usize, row, col)]
    }

    /// `MATRIX_COL_PTR`: the column slice starting at `(0, col)`.
    pub fn col_ptr(&self, col: usize) -> &[f32] {
        let start = matrix_item_index_numrow(self.row_num as usize, 0, col);
        &self.matrix[start..start + self.row_num as usize]
    }

    /// `matrix_as_3x3`: the upper-left 3x3 as row-major `[[f32; 3]; 3]`
    /// (identity-padded when the matrix is smaller, truncated when 4x4).
    pub fn as_3x3(&self) -> [[f32; 3]; 3] {
        let mut out = [[0.0f32; 3]; 3];
        for (r, row) in out.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = if r < self.row_num as usize && c < self.col_num as usize {
                    self.item(r, c)
                } else if r == c {
                    1.0
                } else {
                    0.0
                };
            }
        }
        out
    }
}

/// Callback-index globals upstream (`mathutils_matrix_*_cb_index`): the
/// subtype codes distinguishing row, column and translation views of a
/// wrapped matrix. Row is the default view.
pub mod callback_index {
    pub const ROW: u8 = 0;
    pub const COL: u8 = 1;
    pub const TRANSLATION: u8 = 2;
}

/// Which matrix view a callback-backed vector accesses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixView {
    Row,
    Col,
    Translation,
}

impl MatrixView {
    pub fn cb_index(self) -> u8 {
        match self {
            Self::Row => callback_index::ROW,
            Self::Col => callback_index::COL,
            Self::Translation => callback_index::TRANSLATION,
        }
    }
}

/// Result of the `Matrix_Parse*` argument converters: either a parsed
/// matrix of the requested shape or a type error message.
pub type ParseResult = Result<MatrixObject, String>;

fn parse_exact(candidate: &MatrixObject, dim: u16, label: &str) -> ParseResult {
    if candidate.col_num == dim && candidate.row_num == dim {
        Ok(candidate.clone())
    } else {
        Err(format!(
            "expected a {label} matrix, got {}x{}",
            candidate.row_num, candidate.col_num
        ))
    }
}

/// `Matrix_ParseAny`: any mathutils matrix passes through.
pub fn matrix_parse_any(candidate: &MatrixObject) -> ParseResult {
    Ok(candidate.clone())
}

/// `Matrix_Parse2x2` / `3x3` / `4x4`: exact-shape converters.
pub fn matrix_parse_2x2(candidate: &MatrixObject) -> ParseResult {
    parse_exact(candidate, 2, "2x2")
}
pub fn matrix_parse_3x3(candidate: &MatrixObject) -> ParseResult {
    parse_exact(candidate, 3, "3x3")
}
pub fn matrix_parse_4x4(candidate: &MatrixObject) -> ParseResult {
    parse_exact(candidate, 4, "4x4")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_major_indexing() {
        // Rows: [1 2] / [3 4], stored column-major as [1, 3, 2, 4].
        let m = MatrixObject::create(vec![1.0, 3.0, 2.0, 4.0], 2, 2);
        assert_eq!(m.item(0, 1), 2.0);
        assert_eq!(m.item(1, 0), 3.0);
        assert_eq!(m.col_ptr(1), &[2.0, 4.0]);
        assert_eq!(matrix_item_index_numrow(4, 2, 3), 14);
    }

    #[test]
    fn parse_shape_checks() {
        let m = MatrixObject::create(vec![0.0; 9], 3, 3);
        assert!(matrix_parse_3x3(&m).is_ok());
        assert!(matrix_parse_4x4(&m).is_err());
        assert!(matrix_parse_any(&m).is_ok());
    }

    #[test]
    fn as_3x3_pads_identity() {
        let m = MatrixObject::create(vec![2.0, 0.0, 0.0, 3.0], 2, 2);
        assert_eq!(m.as_3x3(), [[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]]);
    }
}
