//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bitmap_draw_2d.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bitmap_draw_2d.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! 2D rasterisation callbacks (line/triangle/polygon spans).
//! Omission: exact upstream edge rules live in `bitmap_draw_2d.cc`;
//! standard Bresenham/scanline rules are used here.

/// Plot a line from `p1` to `p2` inclusive; callback returning `false` stops.
pub fn bli_bitmap_draw_2d_line_v2v2i(p1: [i32; 2], p2: [i32; 2],
                                     mut callback: impl FnMut(i32, i32) -> bool) {
    let (mut x, mut y) = (p1[0], p1[1]);
    let (dx, dy) = ((p2[0] - p1[0]).abs(), -(p2[1] - p1[1]).abs());
    let (sx, sy) = (if p1[0] < p2[0] { 1 } else { -1 },
                    if p1[1] < p2[1] { 1 } else { -1 });
    let mut err = dx + dy;
    loop {
        if !callback(x, y) { return; }
        if x == p2[0] && y == p2[1] { return; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}
fn scanline_spans(verts: &[[i32; 2]], ymin: i32, ymax: i32,
                  mut callback: impl FnMut(i32, i32, i32)) {
    // Even-odd scanline fill; spans are [x, x_end) with x_end > x.
    for y in ymin..=ymax {
        let mut nodes: Vec<i32> = Vec::new();
        for i in 0..verts.len() {
            let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
            if (a[1] <= y && b[1] > y) || (b[1] <= y && a[1] > y) {
                let t = (y - a[1]) as f64 / (b[1] - a[1]) as f64;
                nodes.push((a[0] as f64 + t * (b[0] - a[0]) as f64).round() as i32);
            }
        }
        nodes.sort();
        for pair in nodes.chunks_exact(2) {
            if pair[1] > pair[0] { callback(pair[0], pair[1], y); }
        }
    }
}
/// Filled triangle (unclipped); callback gets `(x, x_end, y)` spans.
pub fn bli_bitmap_draw_2d_tri_v2i(p1: [i32; 2], p2: [i32; 2], p3: [i32; 2],
                                  callback: impl FnMut(i32, i32, i32)) {
    let ymin = p1[1].min(p2[1]).min(p3[1]);
    let ymax = p1[1].max(p2[1]).max(p3[1]);
    scanline_spans(&[p1, p2, p3], ymin, ymax, callback);
}
/// Filled polygon with self-intersection support, clipped to the bounds.
pub fn bli_bitmap_draw_2d_poly_v2i_n(xmin: i32, ymin: i32, xmax: i32, ymax: i32,
                                     verts: &[[i32; 2]],
                                     mut callback: impl FnMut(i32, i32, i32)) {
    if verts.len() < 3 { return; }
    scanline_spans(verts, ymin, ymax, |x, x_end, y| {
        let (x, x_end) = (x.max(xmin), x_end.min(xmax + 1));
        if x_end > x { callback(x, x_end, y); }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn line_and_poly() {
        let mut pts = Vec::new();
        bli_bitmap_draw_2d_line_v2v2i([0, 0], [2, 1], |x, y| { pts.push((x, y)); true });
        assert_eq!(pts.first(), Some(&(0, 0)));
        assert_eq!(pts.last(), Some(&(2, 1)));
        let mut spans = Vec::new();
        bli_bitmap_draw_2d_poly_v2i_n(0, 0, 9, 9, &[[0, 0], [4, 0], [4, 2], [0, 2]],
                                      |x, e, y| spans.push((x, e, y)));
        assert!(spans.iter().all(|(x, e, _)| e > x));
        assert!(!spans.is_empty());
    }
}
