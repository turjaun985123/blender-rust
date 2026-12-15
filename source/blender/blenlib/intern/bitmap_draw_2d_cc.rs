// Rust port of `source/blender/blenlib/intern/bitmap_draw_2d.cc`
// (commit 7d892b4e). Primitive 2D rasterisation into caller callbacks:
// Bresenham line (`BLI_bitmap_draw_2d_line_v2v2i`, callback may stop early),
// filled triangle (`BLI_bitmap_draw_2d_tri_v2i`, scanline spans, 1px
// anti-overlap offsets), filled polygon (`BLI_bitmap_draw_2d_poly_v2i_n`,
// even-odd scanline fill clipped to a bounds rect, span coordinates
// relative to the rect origin). No clipping for line/triangle, as upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/bitmap_draw_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 479;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `BLI_bitmap_draw_2d_line_v2v2i`: Bresenham line; callback returns false
/// to stop drawing early.
pub fn bitmap_draw_2d_line_v2v2i(
    p1: [i32; 2], p2: [i32; 2],
    callback: &mut dyn FnMut(i32, i32) -> bool,
) {
    let (mut x1, mut y1) = (p1[0], p1[1]);
    let (x2, y2) = (p2[0], p2[1]);
    if !callback(x1, y1) { return; }
    let sign_x = if x2 > x1 { 1 } else { -1 };
    let sign_y = if y2 > y1 { 1 } else { -1 };
    let delta_x = (x2 - x1).abs();
    let delta_y = (y2 - y1).abs();
    let (dx_step, dy_step) = (delta_x * 2, delta_y * 2);
    if delta_x >= delta_y {
        let mut error = dy_step - delta_x;
        while x1 != x2 {
            if error >= 0 && (error != 0 || sign_x == 1) {
                y1 += sign_y;
                error -= dx_step;
            }
            x1 += sign_x;
            error += dy_step;
            if !callback(x1, y1) { return; }
        }
    } else {
        let mut error = dx_step - delta_y;
        while y1 != y2 {
            if error >= 0 && (error != 0 || sign_y == 1) {
                x1 += sign_x;
                error -= dy_step;
            }
            y1 += sign_y;
            error += dx_step;
            if !callback(x1, y1) { return; }
        }
    }
}

fn inv_slope(a: [i32; 2], b: [i32; 2]) -> f32 {
    (a[0] - b[0]) as f32 / (a[1] - b[1]) as f32
}
/// Flat-bottom half: apex `p`, scanlines down to `max_y` inclusive.
fn draw_tri_flat_max(
    p: [i32; 2], max_y: i32, slope1: f32, slope2: f32,
    callback: &mut dyn FnMut(i32, i32, i32),
) {
    let (mut cur_x1, mut cur_x2) = (p[0] as f32, p[0] as f32);
    for y in p[1]..=max_y {
        callback(cur_x1 as i32, 1 + cur_x2 as i32, y);
        cur_x1 += slope1;
        cur_x2 += slope2;
    }
}
/// Flat-top half: apex `p`, scanlines up to `min_y` inclusive.
fn draw_tri_flat_min(
    p: [i32; 2], min_y: i32, slope1: f32, slope2: f32,
    callback: &mut dyn FnMut(i32, i32, i32),
) {
    let (mut cur_x1, mut cur_x2) = (p[0] as f32, p[0] as f32);
    let mut y = p[1];
    while y >= min_y {
        callback(cur_x1 as i32, 1 + cur_x2 as i32, y);
        cur_x1 -= slope1;
        cur_x2 -= slope2;
        y -= 1;
    }
}

/// `BLI_bitmap_draw_2d_tri_v2i`: callback(x, x_end, y), x_end exclusive.
pub fn bitmap_draw_2d_tri_v2i(
    p1: [i32; 2], p2: [i32; 2], p3: [i32; 2],
    callback: &mut dyn FnMut(i32, i32, i32),
) {
    let mut pts = [p1, p2, p3];
    pts.sort_by_key(|p| p[1]);
    let [p1, p2, p3] = pts;
    if p2[1] == p3[1] {
        let (mut s1, mut s2) = (inv_slope(p2, p1), inv_slope(p3, p1));
        if s1 > s2 { std::mem::swap(&mut s1, &mut s2); }
        draw_tri_flat_max(p1, p2[1], s1, s2, callback);
    } else if p1[1] == p2[1] {
        let (mut s1, mut s2) = (inv_slope(p3, p1), inv_slope(p3, p2));
        // Upstream orders so slope1 >= slope2 for the upward walk.
        if s1 < s2 { std::mem::swap(&mut s1, &mut s2); }
        draw_tri_flat_min(p3, p2[1] + 1, s1, s2, callback);
    } else {
        let s21 = inv_slope(p2, p1);
        let s31 = inv_slope(p3, p1);
        let s32 = inv_slope(p3, p2);
        let (s1_max, s2_max, s1_min, s2_min) = if s21 < s31 {
            (s21, s31, s32, s31)
        } else {
            (s31, s21, s31, s32)
        };
        draw_tri_flat_max(p1, p2[1], s1_max, s2_max, callback);
        draw_tri_flat_min(p3, p2[1] + 1, s1_min, s2_min, callback);
    }
}

/// `BLI_bitmap_draw_2d_poly_v2i_n`: even-odd filled polygon clipped to
/// `[xmin, xmax) x [ymin, ymax)`; callback spans are relative to
/// `(xmin, ymin)`, x_end exclusive.
pub fn bitmap_draw_2d_poly_v2i_n(
    xmin: i32, ymin: i32, xmax: i32, ymax: i32,
    verts: &[[i32; 2]],
    callback: &mut dyn FnMut(i32, i32, i32),
) {
    if verts.len() < 3 || xmin >= xmax || ymin >= ymax { return; }
    // Non-horizontal edges, normalised so start.y < end.y (upstream span_y).
    let mut edges: Vec<([i32; 2], [i32; 2])> = Vec::new();
    for i in 0..verts.len() {
        let prev = verts[(i + verts.len() - 1) % verts.len()];
        let curr = verts[i];
        if prev[1] == curr[1] { continue; }
        if prev[1].min(curr[1]) >= ymax || prev[1].max(curr[1]) < ymin { continue; }
        edges.push(if prev[1] < curr[1] { (prev, curr) } else { (curr, prev) });
    }
    edges.sort_by(|a, b| a.0[1].cmp(&b.0[1]).then(a.0[0].cmp(&b.0[0])));
    // Active edge indices into `edges`.
    let mut active: Vec<usize> = Vec::new();
    let mut next_edge = 0;
    // Edges starting above ymin that are still active at ymin.
    while next_edge < edges.len() && edges[next_edge].0[1] < ymin {
        if edges[next_edge].1[1] >= ymin {
            active.push(next_edge);
        }
        next_edge += 1;
    }
    for y in ymin..ymax {
        // Intersections of active edges with this scanline (upstream
        // interpolation, truncated toward zero).
        let mut xs: Vec<i32> = active.iter().map(|&ei| {
            let (top, bottom) = edges[ei];
            let dx = (top[0] - bottom[0]) as f64;
            let dy = (top[1] - bottom[1]) as f64;
            let y_px = (y - bottom[1]) as f64;
            (bottom[0] as f64 + (y_px / dy) * dx) as i32
        }).collect();
        xs.sort_unstable();
        for pair in xs.chunks_exact(2) {
            let (mut x_src, mut x_dst) = (pair[0], pair[1]);
            if x_src >= xmax { break; }
            if x_dst > xmin {
                x_src = x_src.max(xmin);
                x_dst = x_dst.min(xmax);
                if x_src < x_dst {
                    callback(x_src - xmin, x_dst - xmin, y - ymin);
                }
            }
        }
        // Retire finished edges, activate edges starting at y.
        active.retain(|&ei| edges[ei].1[1] != y);
        while next_edge < edges.len() && edges[next_edge].0[1] == y {
            active.push(next_edge);
            next_edge += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_points() {
        let mut pts = Vec::new();
        bitmap_draw_2d_line_v2v2i([0, 0], [3, 1], &mut |x, y| { pts.push((x, y)); true });
        assert_eq!(pts.first(), Some(&(0, 0)));
        assert_eq!(pts.last(), Some(&(3, 1)));
        assert_eq!(pts.len(), 4);
        // Early stop.
        let mut n = 0;
        bitmap_draw_2d_line_v2v2i([0, 0], [10, 0], &mut |_, _| { n += 1; n < 3 });
        assert_eq!(n, 3);
    }
    #[test]
    fn triangle_spans() {
        let mut spans = Vec::new();
        bitmap_draw_2d_tri_v2i([0, 0], [4, 0], [0, 4],
                               &mut |x, x_end, y| spans.push((x, x_end, y)));
        assert!(!spans.is_empty());
        assert!(spans.iter().all(|(x, e, _)| e > x));
        let ys: Vec<i32> = spans.iter().map(|s| s.2).collect();
        // Upstream top-flat case calls draw_tri_flat_min(p3, p2[1] + 1)
        // ("avoid overlap" with an adjacent triangle sharing the top
        // edge), so the y=0 scanline is intentionally not drawn.
        assert_eq!(*ys.iter().min().unwrap(), 1);
        assert_eq!(*ys.iter().max().unwrap(), 4);
    }
    #[test]
    fn polygon_square() {
        let mut spans = Vec::new();
        bitmap_draw_2d_poly_v2i_n(0, 0, 10, 10,
                                  &[[1, 1], [5, 1], [5, 5], [1, 5]],
                                  &mut |x, x_end, y| spans.push((x, x_end, y)));
        assert_eq!(spans.len(), 4);
        assert!(spans.iter().all(|s| s.0 == 1 && s.1 == 5));
    }
}
