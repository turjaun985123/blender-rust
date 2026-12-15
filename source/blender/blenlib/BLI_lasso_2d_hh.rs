//! Rust port of upstream Blender file `source/blender/blenlib/BLI_lasso_2d.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Lasso selection geometry over integer 2D coordinates: bounding box,
//! point-in-polygon, and edge-inside tests. Declared operations are
//! implemented here (upstream defines them in `intern/lasso_2d.cc`, using
//! its integer point/segment intersection helpers, reimplemented below).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_lasso_2d.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Integer 2D coordinate (upstream `int2`).
pub type Int2 = [i32; 2];

/// Integer rectangle (upstream `rcti`, forward-declared in the header).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

/// Bounding box of the lasso coordinates (`BLI_lasso_boundbox`).
/// Upstream requires a non-empty span; empty input yields `None` here
/// instead of reading past the end.
pub fn bli_lasso_boundbox(mcoords: &[Int2]) -> Option<Rcti> {
    let first = *mcoords.first()?;
    let mut rect = Rcti { xmin: first[0], xmax: first[0], ymin: first[1], ymax: first[1] };
    for &[x, y] in &mcoords[1..] {
        rect.xmin = rect.xmin.min(x);
        rect.xmax = rect.xmax.max(x);
        rect.ymin = rect.ymin.min(y);
        rect.ymax = rect.ymax.max(y);
    }
    Some(rect)
}

/// Even-odd point-in-polygon test over integer coordinates
/// (upstream `isect_point_poly_v2_int`): cast a ray in +x and count
/// edge crossings, using exact integer arithmetic (i64 cross products).
fn isect_point_poly_v2_int(pt: Int2, poly: &[Int2]) -> bool {
    let (px, py) = (pt[0] as i64, pt[1] as i64);
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let (ax, ay) = (a[0] as i64, a[1] as i64);
        let (bx, by) = (b[0] as i64, b[1] as i64);
        // Edge straddles the horizontal line y = py (half-open in y).
        if (ay > py) != (by > py) {
            // Crossing x-coordinate > px ?  Compare without dividing:
            // x_cross = ax + (py-ay)*(bx-ax)/(by-ay).
            let dy = by - ay;
            let lhs = (px - ax) * dy;
            let rhs = (py - ay) * (bx - ax);
            if (dy > 0 && lhs < rhs) || (dy < 0 && lhs > rhs) {
                inside = !inside;
            }
        }
    }
    inside
}

/// Whether point `(sx, sy)` is inside the lasso (`BLI_lasso_is_point_inside`).
/// `error_value` is a sentinel x-coordinate meaning "no valid point".
pub fn bli_lasso_is_point_inside(mcoords: &[Int2], sx: i32, sy: i32, error_value: i32) -> bool {
    if sx == error_value || mcoords.is_empty() {
        return false;
    }
    isect_point_poly_v2_int([sx, sy], mcoords)
}

/// Signed area x2 of triangle a-b-c (orientation test, exact in i64).
fn orient(a: Int2, b: Int2, c: Int2) -> i64 {
    (b[0] as i64 - a[0] as i64) * (c[1] as i64 - a[1] as i64)
        - (b[1] as i64 - a[1] as i64) * (c[0] as i64 - a[0] as i64)
}

/// Whether segments p1-p2 and p3-p4 intersect, touching included
/// (upstream `isect_seg_seg_v2_int(...) > 0`).
fn isect_seg_seg_v2_int(p1: Int2, p2: Int2, p3: Int2, p4: Int2) -> bool {
    let d1 = orient(p3, p4, p1);
    let d2 = orient(p3, p4, p2);
    let d3 = orient(p1, p2, p3);
    let d4 = orient(p1, p2, p4);
    let on_segment = |a: Int2, b: Int2, c: Int2| {
        // b collinear with a-c: inside the bounding box?
        b[0] >= a[0].min(c[0]) && b[0] <= a[0].max(c[0])
            && b[1] >= a[1].min(c[1]) && b[1] <= a[1].max(c[1])
    };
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

/// Whether the edge `(x0,y0)-(x1,y1)` touches the lasso
/// (`BLI_lasso_is_edge_inside`): either endpoint inside, or the edge
/// crosses any lasso edge (including the closing edge). Assumes the
/// caller already did a bounding-box check, as upstream.
pub fn bli_lasso_is_edge_inside(
    mcoords: &[Int2],
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    error_value: i32,
) -> bool {
    if x0 == error_value || x1 == error_value || mcoords.is_empty() {
        return false;
    }
    if bli_lasso_is_point_inside(mcoords, x0, y0, error_value)
        || bli_lasso_is_point_inside(mcoords, x1, y1, error_value)
    {
        return true;
    }
    let (v1, v2) = ([x0, y0], [x1, y1]);
    let n = mcoords.len();
    (0..n).any(|i| isect_seg_seg_v2_int(mcoords[i], mcoords[(i + 1) % n], v1, v2))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SQUARE: [Int2; 4] = [[0, 0], [10, 0], [10, 10], [0, 10]];
    #[test]
    fn boundbox_point_and_edge() {
        assert_eq!(
            bli_lasso_boundbox(&SQUARE),
            Some(Rcti { xmin: 0, xmax: 10, ymin: 0, ymax: 10 })
        );
        assert_eq!(bli_lasso_boundbox(&[]), None);
        assert!(bli_lasso_is_point_inside(&SQUARE, 5, 5, -1));
        assert!(!bli_lasso_is_point_inside(&SQUARE, 15, 5, -1));
        assert!(!bli_lasso_is_point_inside(&SQUARE, -1, 5, -1)); // sentinel
        assert!(!bli_lasso_is_point_inside(&[], 5, 5, -1));
        // Endpoint inside.
        assert!(bli_lasso_is_edge_inside(&SQUARE, 5, 5, 20, 20, -1));
        // Both outside but crossing the square.
        assert!(bli_lasso_is_edge_inside(&SQUARE, -5, 5, 15, 5, -1));
        // Fully outside, no crossing.
        assert!(!bli_lasso_is_edge_inside(&SQUARE, 20, 20, 30, 20, -1));
        assert!(!bli_lasso_is_edge_inside(&SQUARE, -1, 5, 5, 5, -1));
    }
}
