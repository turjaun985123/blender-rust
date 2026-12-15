//! Declaration of the cotangent stiffness matrix (discrete Laplacian)
//! construction for a triangle mesh, after libigl. The definition is
//! included from `cotmatrix.cpp` (see `cotmatrix_cpp.rs`).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/cotmatrix.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

/// One sparse-matrix entry `(row, column, value)`, the stand-in for an
/// Eigen triplet; assembling a matrix sums duplicate coordinates.
pub type Triplet = (usize, usize, f64);

/// Sparse matrix in triplet form with explicit dimensions, standing in
/// for `Eigen::SparseMatrix<Scalar>`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparseMatrix {
    pub rows: usize,
    pub cols: usize,
    pub triplets: Vec<Triplet>,
}

impl SparseMatrix {
    /// Dense expansion (duplicates summed), for inspection/tests.
    pub fn to_dense(&self) -> Vec<Vec<f64>> {
        let mut dense = vec![vec![0.0; self.cols]; self.rows];
        for &(r, c, value) in &self.triplets {
            dense[r][c] += value;
        }
        dense
    }
}

/// Builds the #V×#V cotangent matrix `L` for mesh positions `v`
/// (#V×dim) and triangle indices `f` (#F×3).
///
/// Sign convention (upstream note): diagonal entries are **minus** the
/// sum of the off-diagonal entries in their row, so `L` is negative
/// semi-definite and `-L` is positive semi-definite.
pub trait Cotmatrix {
    fn cotmatrix(v: &[[f64; 3]], f: &[[usize; 3]]) -> SparseMatrix;
}
