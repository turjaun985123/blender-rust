//! Twice the area of each triangle, after libigl: signed projected
//! area for 2D meshes, magnitude of the cross product for 3D meshes,
//! and Kahan's numerically stable Heron formula when only intrinsic
//! edge lengths are given. Upstream parallelizes with
//! `blender::threading::parallel_for`; the arithmetic here is the
//! same, run sequentially.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/doublearea.cpp";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written";

/// Sorts each length-3 row (or, with `dim == 1`, each column of a
/// 3×n matrix) ascending or descending with the fixed 3-element
/// sorting network upstream uses, returning sorted values and the
/// permutation indices. Rows are the only shape the callers need;
/// `dim == 1` is kept for parity with the upstream helper.
pub fn doublearea_sort3_rows(
    x: &[[f64; 3]],
    ascending: bool,
) -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let mut y = x.to_vec();
    let mut ix: Vec<[usize; 3]> = vec![[0, 1, 2]; x.len()];
    for (row, idx) in y.iter_mut().zip(ix.iter_mut()) {
        sort3(&mut row[0], &mut row[1], &mut row[2], &mut idx[0], &mut idx[1], &mut idx[2], ascending);
    }
    (y, ix)
}

fn sort3(
    a: &mut f64,
    b: &mut f64,
    c: &mut f64,
    ai: &mut usize,
    bi: &mut usize,
    ci: &mut usize,
    ascending: bool,
) {
    // The upstream network: compare (a,b), then (b,c) and, only if
    // that swapped, (a,b) again. Correct for 3 elements either way.
    let out_of_order = |x: f64, y: f64| if ascending { x > y } else { x < y };
    if out_of_order(*a, *b) {
        std::mem::swap(a, b);
        std::mem::swap(ai, bi);
    }
    if out_of_order(*b, *c) {
        std::mem::swap(b, c);
        std::mem::swap(bi, ci);
        if out_of_order(*a, *b) {
            std::mem::swap(a, b);
            std::mem::swap(ai, bi);
        }
    }
}

/// Signed double area of one 2D triangle: determinant of the edge
/// vectors from corner 2, i.e. `r × s` with `r = p0 - p2`,
/// `s = p1 - p2` (upstream `proj_doublearea(0, 1, f)`).
fn proj_doublearea(p: &[[f64; 2]; 3]) -> f64 {
    let rx = p[0][0] - p[2][0];
    let sx = p[1][0] - p[2][0];
    let ry = p[0][1] - p[2][1];
    let sy = p[1][1] - p[2][1];
    rx * sy - ry * sx
}

/// Double areas for a 2D mesh (signed: negative for flipped faces).
pub fn doublearea_2d(v: &[[f64; 2]], f: &[[usize; 3]]) -> Vec<f64> {
    f.iter()
        .map(|&[i0, i1, i2]| proj_doublearea(&[v[i0], v[i1], v[i2]]))
        .collect()
}

/// Double areas for a 3D mesh: square root of the sum of squared
/// projected double areas on the three coordinate planes, which is
/// the magnitude of the cross product (always non-negative).
pub fn doublearea_3d(v: &[[f64; 3]], f: &[[usize; 3]]) -> Vec<f64> {
    f.iter()
        .map(|&[i0, i1, i2]| {
            let mut sum = 0.0;
            for d in 0..3 {
                let e = (d + 1) % 3;
                let p = [
                    [v[i0][d], v[i0][e]],
                    [v[i1][d], v[i1][e]],
                    [v[i2][d], v[i2][e]],
                ];
                let projected = proj_doublearea(&p);
                sum += projected * projected;
            }
            sum.sqrt()
        })
        .collect()
}

/// Generic-dimension fallback upstream uses for dim ∉ {2, 3}: derive
/// edge lengths, then apply the intrinsic formula.
pub fn doublearea_generic<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> Vec<f64> {
    let lengths: Vec<[f64; 3]> = f
        .iter()
        .map(|&[i0, i1, i2]| {
            let len = |a: usize, b: usize| {
                (0..D).map(|k| (v[a][k] - v[b][k]).powi(2)).sum::<f64>().sqrt()
            };
            [len(i1, i2), len(i2, i0), len(i0, i1)]
        })
        .collect();
    doublearea_from_lengths(&lengths)
}

/// Double areas from intrinsic edge lengths `l` (#F×3, columns are
/// edges [1,2], [2,0], [0,1]) via Kahan's Heron formula on
/// descending-sorted sides, as in Shewchuk's robustness notes.
pub fn doublearea_from_lengths(l: &[[f64; 3]]) -> Vec<f64> {
    let (sorted, _) = doublearea_sort3_rows(l, false);
    sorted
        .iter()
        .map(|&[a, b, c]| {
            // a >= b >= c; upstream asserts c - (a - b) != 0 and the
            // result is not NaN (degenerate needle triangles).
            debug_assert!(c - (a - b) != 0.0, "FAILED KAHAN'S ASSERTION");
            let arg = (a + (b + c)) * (c - (a - b)) * (c + (a - b)) * (a + (b - c));
            let dbl = 2.0 * 0.25 * arg.sqrt();
            debug_assert!(!dbl.is_nan(), "DOUBLEAREA() PRODUCED NaN");
            dbl
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_2d() {
        let v = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert_eq!(doublearea_2d(&v, &[[0, 1, 2]]), vec![1.0]);
        assert_eq!(doublearea_2d(&v, &[[0, 2, 1]]), vec![-1.0]);
    }
    #[test]
    fn magnitude_3d() {
        let v = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
        assert_eq!(doublearea_3d(&v, &[[0, 1, 2]]), vec![12.0]);
        // Same triangle lifted into a tilted plane keeps its area.
        let w = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 0.0, 4.0]];
        assert_eq!(doublearea_3d(&w, &[[0, 1, 2]]), vec![12.0]);
    }
    #[test]
    fn from_lengths_345() {
        assert_eq!(doublearea_from_lengths(&[[5.0, 3.0, 4.0]]), vec![12.0]);
        assert_eq!(doublearea_from_lengths(&[[3.0, 4.0, 5.0]]), vec![12.0]);
    }
    #[test]
    fn sort3_permutations() {
        let (y, ix) = doublearea_sort3_rows(&[[2.0, 3.0, 1.0], [3.0, 1.0, 2.0]], true);
        assert_eq!(y, vec![[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]);
        assert_eq!(ix, vec![[2, 0, 1], [1, 2, 0]]);
        let (y, _) = doublearea_sort3_rows(&[[2.0, 3.0, 1.0]], false);
        assert_eq!(y, vec![[3.0, 2.0, 1.0]]);
    }
}
