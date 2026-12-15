//! Cotangent stiffness matrix (discrete Laplacian) of a triangle
//! mesh, after libigl. Entries are half-cotangents of the angles
//! opposite each edge, computed from squared edge lengths and the
//! double area (law of cosines / law of sines); the assembled matrix
//! is negative semi-definite (diagonal = minus row sum of
//! off-diagonals).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/cotmatrix.cpp";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

/// Sparse matrix in triplet form (Eigen `SparseMatrix` stand-in);
/// duplicate coordinates sum on assembly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparseMatrix {
    pub rows: usize,
    pub cols: usize,
    pub triplets: Vec<(usize, usize, f64)>,
}

impl SparseMatrix {
    pub fn to_dense(&self) -> Vec<Vec<f64>> {
        let mut dense = vec![vec![0.0; self.cols]; self.rows];
        for &(r, c, value) in &self.triplets {
            dense[r][c] += value;
        }
        dense
    }
}

fn squared_edge_lengths<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> Vec<[f64; 3]> {
    let sq = |a: usize, b: usize| (0..D).map(|k| (v[a][k] - v[b][k]).powi(2)).sum::<f64>();
    f.iter()
        .map(|&[i0, i1, i2]| [sq(i1, i2), sq(i2, i0), sq(i0, i1)])
        .collect()
}

/// Double area from edge lengths (Kahan's Heron formula on
/// descending-sorted sides), as in `doublearea.cpp`.
fn doublearea_from_lengths(l: &[[f64; 3]]) -> Vec<f64> {
    l.iter()
        .map(|row| {
            let mut s = *row;
            s.sort_by(|a, b| b.total_cmp(a));
            let [a, b, c] = s;
            let arg = (a + (b + c)) * (c - (a - b)) * (c + (a - b)) * (a + (b - c));
            0.5 * arg.sqrt()
        })
        .collect()
}

/// Per-face half-cotangents: entry `c[i][e]` is `½·cot` of the angle
/// opposite edge `e` of face `i`, columns ordered by edges
/// [1,2], [2,0], [0,1]. The `/4` folds the half and the double area.
pub fn cotmatrix_entries<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> Vec<[f64; 3]> {
    let l2 = squared_edge_lengths(v, f);
    let l: Vec<[f64; 3]> = l2.iter().map(|row| row.map(f64::sqrt)).collect();
    let dbl_a = doublearea_from_lengths(&l);
    l2.iter()
        .zip(&dbl_a)
        .map(|(row, &area2)| {
            [
                (row[1] + row[2] - row[0]) / area2 / 4.0,
                (row[2] + row[0] - row[1]) / area2 / 4.0,
                (row[0] + row[1] - row[2]) / area2 / 4.0,
            ]
        })
        .collect()
}

/// Assembles the #V×#V cotangent matrix: for every face edge
/// (source, dest) with weight `w`, adds `+w` at (source, dest) and
/// (dest, source) and `-w` on both diagonal entries.
pub fn cotmatrix<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> SparseMatrix {
    let edges = [[1usize, 2], [2, 0], [0, 1]];
    let c = cotmatrix_entries(v, f);
    // Upstream reserves 10 entries per row for the sparse matrix and
    // 4 triplets per face-edge; same capacity hint here.
    let mut triplets = Vec::with_capacity(f.len() * edges.len() * 4);
    for (i, face) in f.iter().enumerate() {
        for (e, &[a, b]) in edges.iter().enumerate() {
            let (source, dest, w) = (face[a], face[b], c[i][e]);
            triplets.push((source, dest, w));
            triplets.push((dest, source, w));
            triplets.push((source, source, -w));
            triplets.push((dest, dest, -w));
        }
    }
    SparseMatrix { rows: v.len(), cols: v.len(), triplets }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_right_triangle() {
        // Right angle at vertex 0: cot = 0 opposite the hypotenuse;
        // the two 45°-ish angles give half-cotangents 0.5 each here
        // (isosceles right triangle, legs 1).
        let v = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let l = cotmatrix(&v, &[[0, 1, 2]]).to_dense();
        assert_eq!(l[1][2], 0.0);
        assert_eq!(l[2][0], 0.5);
        assert_eq!(l[0][1], 0.5);
        // Diagonal is minus the off-diagonal row sum; rows sum to 0.
        for row in &l {
            assert!(row.iter().sum::<f64>().abs() < 1e-12);
        }
        assert_eq!(l[0][0], -1.0);
    }
}
