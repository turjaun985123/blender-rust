//! Rust port of upstream Blender file `source/blender/blenlib/intern/lasso_2d.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/lasso_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Lasso selection geometry over integer screen coordinates: bounding
//! box, point-in-polygon, and edge-vs-lasso intersection. The upstream
//! helpers `isect_point_poly_v2_int`/`isect_seg_seg_v2_int` are
//! implemented here (even-odd rule; segment intersection including
//! collinear overlap).

/// Integer rectangle (`rcti` subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

/// Bounding box of the lasso points (`BLI_lasso_boundbox`).
/// Panics on empty input, like upstream's unchecked `mcoords[0]`.
pub fn bli_lasso_boundbox(mcoords: &[[i32; 2]]) -> Rcti {
    let mut rect = Rcti {
        xmin: mcoords[0][0],
        xmax: mcoords[0][0],
        ymin: mcoords[0][1],
        ymax: mcoords[0][1],
    };
    for p in &mcoords[1..] {
        if p[0] < rect.xmin {
            rect.xmin = p[0];
        } else if p[0] > rect.xmax {
            rect.xmax = p[0];
        }
        if p[1] < rect.ymin {
            rect.ymin = p[1];
        } else if p[1] > rect.ymax {
            rect.ymax = p[1];
        }
    }
    rect
}

/// Even-odd point-in-polygon for integer coordinates.
fn isect_point_poly_v2_int(pt: [i32; 2], poly: &[[i32; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n == 0 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0] as i64, poly[i][1] as i64);
        let (xj, yj) = (poly[j][0] as i64, poly[j][1] as i64);
        let (x, y) = (pt[0] as i64, pt[1] as i64);
        // Edge straddles the horizontal ray at y?
        if (yi > y) != (yj > y) {
            // x_intersect = xi + (y - yi) * (xj - xi) / (yj - yi); compare
            // without floating point, minding the denominator sign.
            let num = (y - yi) * (xj - xi);
            let den = yj - yi;
            let lhs = (x - xi) * den;
            let crosses = if den > 0 { lhs < num } else { lhs > num };
            if crosses {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

fn orient(a: [i32; 2], b: [i32; 2], c: [i32; 2]) -> i64 {
    (b[0] as i64 - a[0] as i64) * (c[1] as i64 - a[1] as i64)
        - (b[1] as i64 - a[1] as i64) * (c[0] as i64 - a[0] as i64)
}
fn on_segment(a: [i32; 2], p: [i32; 2], b: [i32; 2]) -> bool {
    p[0] >= a[0].min(b[0]) && p[0] <= a[0].max(b[0])
        && p[1] >= a[1].min(b[1]) && p[1] <= a[1].max(b[1])
}

/// Segment-segment intersection (`isect_seg_seg_v2_int` > 0 form),
/// including endpoint touching and collinear overlap.
fn isect_seg_seg_v2_int(p1: [i32; 2], p2: [i32; 2], p3: [i32; 2], p4: [i32; 2]) -> bool {
    let d1 = orient(p3, p4, p1);
    let d2 = orient(p3, p4, p2);
    let d3 = orient(p1, p2, p3);
    let d4 = orient(p1, p2, p4);
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0))
        && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0))
    {
        return true;
    }
    (d1 == 0 && on_segment(p3, p1, p4))
        || (d2 == 0 && on_segment(p3, p2, p4))
        || (d3 == 0 && on_segment(p1, p3, p2))
        || (d4 == 0 && on_segment(p1, p4, p2))
}

/// Is the point inside the lasso (`BLI_lasso_is_point_inside`)?
/// `error_value` marks invalid coordinates.
pub fn bli_lasso_is_point_inside(
    mcoords: &[[i32; 2]],
    sx: i32,
    sy: i32,
    error_value: i32,
) -> bool {
    if sx == error_value || mcoords.is_empty() {
        return false;
    }
    isect_point_poly_v2_int([sx, sy], mcoords)
}

/// Is the edge inside or crossing the lasso (`BLI_lasso_is_edge_inside`)?
pub fn bli_lasso_is_edge_inside(
    mcoords: &[[i32; 2]],
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    error_value: i32,
) -> bool {
    if x0 == error_value || x1 == error_value || mcoords.is_empty() {
        return false;
    }
    let (v1, v2) = ([x0, y0], [x1, y1]);
    if bli_lasso_is_point_inside(mcoords, v1[0], v1[1], error_value) {
        return true;
    }
    if bli_lasso_is_point_inside(mcoords, v2[0], v2[1], error_value) {
        return true;
    }
    // No endpoint inside: check crossing of each lasso edge (closing
    // edge first, as upstream).
    if isect_seg_seg_v2_int(mcoords[0], *mcoords.last().unwrap(), v1, v2) {
        return true;
    }
    for i in 0..mcoords.len() - 1 {
        if isect_seg_seg_v2_int(mcoords[i], mcoords[i + 1], v1, v2) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    const SQUARE: [[i32; 2]; 4] = [[0, 0], [10, 0], [10, 10], [0, 10]];
    #[test]
    fn boundbox_and_point() {
        assert_eq!(
            bli_lasso_boundbox(&SQUARE),
            Rcti { xmin: 0, xmax: 10, ymin: 0, ymax: 10 }
        );
        assert!(bli_lasso_is_point_inside(&SQUARE, 5, 5, -1));
        assert!(!bli_lasso_is_point_inside(&SQUARE, 15, 5, -1));
        assert!(!bli_lasso_is_point_inside(&SQUARE, -1, 5, -1)); // error value
        assert!(!bli_lasso_is_point_inside(&[], 5, 5, -1));
    }
    #[test]
    fn edge_crossing() {
        // Both endpoints outside, segment crosses the square.
        assert!(bli_lasso_is_edge_inside(&SQUARE, -5, 5, 15, 5, -999));
        // Fully outside.
        assert!(!bli_lasso_is_edge_inside(&SQUARE, -5, -5, -1, -1, -999));
        // One endpoint inside.
        assert!(bli_lasso_is_edge_inside(&SQUARE, 5, 5, 50, 50, -999));
    }
}
