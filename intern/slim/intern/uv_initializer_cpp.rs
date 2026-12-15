//! Fixed-convex-border UV initialization: Tutte (uniform weights),
//! harmonic (cotangent weights from opposite angles) and mean-value
//! coordinates (tan-half-angle weights over edge length), after the
//! classic libigl-style formulation. Boundary vertices are the first
//! `bnd.len()` vertices; interior UVs solve one linear system per
//! coordinate. Eigen sparse matrices become dense matrices and
//! `SparseLU` becomes Gaussian elimination with partial pivoting —
//! same assembled system, same solution.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/uv_initializer.cpp";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Tutte,
    Harmonic,
    Mvc,
}

fn compute_angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dot: f64 = (0..3).map(|i| a[i] * b[i]).sum();
    let norm = |p: [f64; 3]| (0..3).map(|i| p[i] * p[i]).sum::<f64>().sqrt();
    (dot / (norm(a) * norm(b))).acos()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Corner angles of every face: `[angle at corner0, corner1, corner2]`.
fn face_angles(f: &[[usize; 3]], v: &[[f64; 3]]) -> Vec<[f64; 3]> {
    f.iter()
        .map(|&[i1, i2, i3]| {
            [
                compute_angle(sub(v[i2], v[i1]), sub(v[i3], v[i1])),
                compute_angle(sub(v[i3], v[i2]), sub(v[i1], v[i2])),
                compute_angle(sub(v[i1], v[i3]), sub(v[i2], v[i3])),
            ]
        })
        .collect()
}

/// Dense #V×2#V angle table (Eigen sparse stand-in; duplicate
/// entries accumulate, as `setFromTriplets` sums them). For edge
/// (i, j) the two slots `2j`, `2j+1` in row `i` hold the angles of
/// the (up to) two faces adjacent to that directed edge — opposite
/// angles for harmonic weights, the angle at `i` itself for MVC.
fn vertex_to_angles(f: &[[usize; 3]], v: &[[f64; 3]], opposite: bool) -> Vec<Vec<f64>> {
    let n = v.len();
    let mut table = vec![vec![0.0; 2 * n]; n];
    for (face, angles) in f.iter().zip(face_angles(f, v)) {
        let [i1, i2, i3] = *face;
        let [a1, a2, a3] = angles;
        // (row, column, value) exactly as upstream emits them.
        let entries = if opposite {
            [
                (i1, 2 * i2, a3),
                (i1, 2 * i3 + 1, a2),
                (i2, 2 * i1 + 1, a3),
                (i2, 2 * i3, a1),
                (i3, 2 * i1, a2),
                (i3, 2 * i2 + 1, a1),
            ]
        } else {
            [
                (i1, 2 * i2, a1),
                (i1, 2 * i3 + 1, a1),
                (i2, 2 * i1 + 1, a2),
                (i2, 2 * i3, a2),
                (i3, 2 * i1, a3),
                (i3, 2 * i2 + 1, a3),
            ]
        };
        for (r, c, value) in entries {
            table[r][c] += value;
        }
    }
    table
}

/// Solves `a·x = b` by Gaussian elimination with partial pivoting
/// (the dense stand-in for Eigen `SparseLU`).
fn solve_dense(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .zip(b)
        .map(|(row, &rhs)| row.iter().copied().chain([rhs]).collect())
        .collect();
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&r1, &r2| m[r1][col].abs().total_cmp(&m[r2][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        let diag = m[col][col];
        for row in col + 1..n {
            let factor = m[row][col] / diag;
            if factor != 0.0 {
                for k in col..=n {
                    m[row][k] -= factor * m[col][k];
                }
            }
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let rest: f64 = (row + 1..n).map(|k| m[row][k] * x[k]).sum();
        x[row] = (m[row][n] - rest) / m[row][row];
    }
    x
}

/// Assembles and solves the fixed-border system. `uv` must already
/// have #V rows; boundary rows come from `bnd_uv`, interior rows
/// from the solve. Directed edges `e` list each interior edge in
/// both directions (boundary edges once), with lengths `el`.
pub fn convex_border_parameterization(
    f: &[[usize; 3]],
    v: &[[f64; 3]],
    e: &[[usize; 2]],
    el: &[f64],
    bnd: &[usize],
    bnd_uv: &[[f64; 2]],
    uv: &mut [[f64; 2]],
    method: Method,
) {
    let verts_num = uv.len();
    let angles = match method {
        Method::Harmonic => vertex_to_angles(f, v, true),
        Method::Mvc => vertex_to_angles(f, v, false),
        Method::Tutte => vec![vec![0.0; 2 * verts_num]; verts_num],
    };
    let n_knowns = bnd.len();
    let n_unknowns = verts_num - n_knowns;

    // aint: interior-interior block; abnd: interior-boundary block.
    let mut aint = vec![vec![0.0; n_unknowns]; n_unknowns];
    let mut abnd = vec![vec![0.0; n_knowns]; n_unknowns];

    for (e_idx, &[first_vertex, second_vertex]) in e.iter().enumerate() {
        if first_vertex < n_knowns {
            continue; // boundary vertex: known, no equation
        }
        let rowindex = first_vertex - n_knowns;
        let angle1 = angles[first_vertex][2 * second_vertex];
        let angle2 = angles[first_vertex][2 * second_vertex + 1];
        let edge_weight = match method {
            Method::Harmonic => 1.0 / angle1.tan() + 1.0 / angle2.tan(),
            Method::Mvc => ((angle1 / 2.0).tan() + (angle2 / 2.0).tan()) / el[e_idx],
            Method::Tutte => 1.0,
        };
        aint[rowindex][rowindex] += edge_weight;
        if second_vertex >= n_knowns {
            aint[rowindex][second_vertex - n_knowns] -= edge_weight;
        } else {
            abnd[rowindex][second_vertex] += edge_weight;
        }
    }

    // Normalize each equation by its diagonal.
    for i in 0..n_unknowns {
        let factor = aint[i][i];
        for value in aint[i].iter_mut().chain(abnd[i].iter_mut()) {
            *value /= factor;
        }
    }

    for coord in 0..2 {
        let z: Vec<f64> = (0..n_knowns).map(|zi| bnd_uv[bnd[zi]][coord]).collect();
        let rhs: Vec<f64> = abnd
            .iter()
            .map(|row| row.iter().zip(&z).map(|(w, p)| w * p).sum())
            .collect();
        let interior = solve_dense(&aint, &rhs);
        for (i, p) in uv.iter_mut().enumerate() {
            p[coord] = if i < n_knowns { bnd_uv[i][coord] } else { interior[i - n_knowns] };
        }
    }
}

/// Mean-value-coordinates initialization.
pub fn mvc(
    f: &[[usize; 3]],
    v: &[[f64; 3]],
    e: &[[usize; 2]],
    el: &[f64],
    bnd: &[usize],
    bnd_uv: &[[f64; 2]],
    uv: &mut [[f64; 2]],
) {
    convex_border_parameterization(f, v, e, el, bnd, bnd_uv, uv, Method::Mvc);
}

/// Harmonic (cotangent) initialization.
pub fn harmonic(
    f: &[[usize; 3]],
    v: &[[f64; 3]],
    e: &[[usize; 2]],
    el: &[f64],
    bnd: &[usize],
    bnd_uv: &[[f64; 2]],
    uv: &mut [[f64; 2]],
) {
    convex_border_parameterization(f, v, e, el, bnd, bnd_uv, uv, Method::Harmonic);
}

/// Tutte (uniform-weight) initialization.
pub fn tutte(
    f: &[[usize; 3]],
    v: &[[f64; 3]],
    e: &[[usize; 2]],
    el: &[f64],
    bnd: &[usize],
    bnd_uv: &[[f64; 2]],
    uv: &mut [[f64; 2]],
) {
    convex_border_parameterization(f, v, e, el, bnd, bnd_uv, uv, Method::Tutte);
}

/// Places the rows evenly on the circle of radius 0.5 centered at
/// (0.5, 0.5), starting at angle 0.
pub fn map_vertices_to_convex_border(vertex_positions: &mut [[f64; 2]]) {
    let pi = 1.0f64.atan() * 4.0;
    let angle = 2.0 * pi / vertex_positions.len() as f64;
    for (i, p) in vertex_positions.iter_mut().enumerate() {
        p[0] = (angle * i as f64).cos() * 0.5 + 0.5;
        p[1] = (angle * i as f64).sin() * 0.5 + 0.5;
    }
}

/// Indices of faces whose signed area in `uv` is negative (the
/// homogeneous-coordinate determinant upstream computes).
pub fn get_flips(f: &[[usize; 3]], uv: &[[f64; 2]]) -> Vec<usize> {
    let mut flip_idx = Vec::new();
    for (i, &[i1, i2, i3]) in f.iter().enumerate() {
        let (p1, p2, p3) = (uv[i1], uv[i2], uv[i3]);
        let det = p1[0] * (p2[1] - p3[1]) + p2[0] * (p3[1] - p1[1]) + p3[0] * (p1[1] - p2[1]);
        debug_assert!(!det.is_nan());
        if det < 0.0 {
            flip_idx.push(i);
        }
    }
    flip_idx
}

/// Number of flipped triangles.
pub fn count_flips(f: &[[usize; 3]], uv: &[[f64; 2]]) -> usize {
    get_flips(f, uv).len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn border_is_unit_circle() {
        let mut border = vec![[0.0, 0.0]; 4];
        map_vertices_to_convex_border(&mut border);
        assert_eq!(border[0], [1.0, 0.5]);
        assert!((border[1][0] - 0.5).abs() < 1e-12 && (border[1][1] - 1.0).abs() < 1e-12);
        assert!((border[2][0] - 0.0).abs() < 1e-12 && (border[2][1] - 0.5).abs() < 1e-12);
    }
    #[test]
    fn flips_counted() {
        let uv = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert_eq!(count_flips(&[[0, 1, 2]], &uv), 0);
        assert_eq!(count_flips(&[[0, 2, 1]], &uv), 1);
    }
    #[test]
    fn tutte_center_of_square() {
        // Square boundary (vertices 0..4) plus center vertex 4;
        // uniform weights put the center at the boundary centroid.
        let v = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.5, 0.5, 0.0],
        ];
        let f = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        // Directed edges: boundary once, spokes both ways.
        let e = [
            [0, 1], [1, 2], [2, 3], [3, 0],
            [0, 4], [4, 0], [1, 4], [4, 1], [2, 4], [4, 2], [3, 4], [4, 3],
        ];
        let el = vec![1.0; e.len()];
        let bnd = [0, 1, 2, 3];
        let bnd_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        for method in [Method::Tutte, Method::Harmonic, Method::Mvc] {
            let mut uv = vec![[0.0, 0.0]; 5];
            convex_border_parameterization(&f, &v, &e, &el, &bnd, &bnd_uv, &mut uv, method);
            assert!((uv[4][0] - 0.5).abs() < 1e-9, "{method:?} x: {}", uv[4][0]);
            assert!((uv[4][1] - 0.5).abs() < 1e-9, "{method:?} y: {}", uv[4][1]);
            assert_eq!(uv[2], [1.0, 1.0]);
        }
    }
}
