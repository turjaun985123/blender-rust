//! Per-face (squared) edge lengths of a triangle mesh, after libigl.
//! Column `k` of the output is the length of the edge opposite corner
//! `k` (edges [1,2], [2,0], [0,1]). Upstream runs the face loop with
//! `blender::threading::parallel_for` (grain 1000); here it is a plain
//! sequential loop over the same arithmetic.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/edge_lengths.cpp";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

fn squared_norm<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    (0..D).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

/// Squared edge lengths for #V×dim positions (dim generic; upstream
/// template) and #F×3 triangles.
pub fn squared_edge_lengths<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> Vec<[f64; 3]> {
    f.iter()
        .map(|&[i0, i1, i2]| {
            [
                squared_norm(&v[i1], &v[i2]),
                squared_norm(&v[i2], &v[i0]),
                squared_norm(&v[i0], &v[i1]),
            ]
        })
        .collect()
}

/// Edge lengths: element-wise square root of `squared_edge_lengths`.
pub fn edge_lengths<const D: usize>(v: &[[f64; D]], f: &[[usize; 3]]) -> Vec<[f64; 3]> {
    squared_edge_lengths(v, f)
        .into_iter()
        .map(|row| row.map(f64::sqrt))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_triangle() {
        // Legs 3 (edge [2,0]) and 4 (edge [0,1]), hypotenuse 5 ([1,2]).
        let v = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
        let f = [[0, 1, 2]];
        assert_eq!(squared_edge_lengths(&v, &f), vec![[25.0, 9.0, 16.0]]);
        assert_eq!(edge_lengths(&v, &f), vec![[5.0, 3.0, 4.0]]);
    }
    #[test]
    fn works_in_2d() {
        let v = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert_eq!(squared_edge_lengths(&v, &[[0, 1, 2]]), vec![[2.0, 1.0, 1.0]]);
    }
}
