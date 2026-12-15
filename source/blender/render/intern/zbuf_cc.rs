//! Conversion of `source/blender/render/intern/zbuf.cc`: scan-conversion
//! of triangles into a local rect. `zbuf_add_to_span` walks an edge and
//! records, per scanline, the x where the edge crosses it, split into two
//! chains so a triangle fill can pair left/right extents. The conservative
//! wireframe variant reports every pixel a thickened edge touches, which
//! strand rendering needs so thin geometry never falls between samples.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/zbuf.cc";
pub const ORIGINAL_LINES: u32 = 346;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct ZSpan {
    pub rectx: i32,
    pub recty: i32,
    pub miny1: i32,
    pub maxy1: i32,
    pub miny2: i32,
    pub maxy2: i32,
    pub min_vertex1: Option<usize>,
    pub max_vertex1: Option<usize>,
    pub min_vertex2: Option<usize>,
    pub max_vertex2: Option<usize>,
    pub span1: Vec<f32>,
    pub span2: Vec<f32>,
}

pub fn zbuf_alloc_span(zspan: &mut ZSpan, rectx: i32, recty: i32) {
    zspan.rectx = rectx.max(0);
    zspan.recty = recty.max(0);
    zspan.span1 = vec![0.0; zspan.recty as usize];
    zspan.span2 = vec![0.0; zspan.recty as usize];
    zbuf_init_span(zspan);
}

pub fn zbuf_free_span(zspan: &mut ZSpan) {
    zspan.span1.clear();
    zspan.span2.clear();
    zspan.miny1 = 0; zspan.maxy1 = -1;
    zspan.miny2 = 0; zspan.maxy2 = -1;
}

fn zbuf_init_span(zspan: &mut ZSpan) {
    zspan.miny1 = zspan.recty;
    zspan.maxy1 = -1;
    zspan.miny2 = zspan.recty;
    zspan.maxy2 = -1;
    zspan.min_vertex1 = None;
    zspan.max_vertex1 = None;
    zspan.min_vertex2 = None;
    zspan.max_vertex2 = None;
    for v in zspan.span1.iter_mut().chain(zspan.span2.iter_mut()) { *v = 0.0; }
}

/// Record edge `v1 -> v2` (with vertex indices `i1`, `i2`) into whichever
/// span chain it belongs to. The first edge seen defines chain 1 by its
/// endpoints; later edges sharing the chain-1 min/max vertex extend it,
/// everything else goes to chain 2. Horizontal edges contribute nothing.
fn zbuf_add_to_span(zspan: &mut ZSpan, v1: [f32; 2], v2: [f32; 2], i1: usize, i2: usize) {
    let (mut lo, mut hi, mut ilo, mut ihi) = (v1, v2, i1, i2);
    if lo[1] > hi[1] {
        std::mem::swap(&mut lo, &mut hi);
        std::mem::swap(&mut ilo, &mut ihi);
    }
    let y_start = (lo[1].ceil() as i32).max(0);
    let y_end = (hi[1].ceil() as i32).min(zspan.recty);
    if y_start >= y_end { return; }
    let dx_dy = (hi[0] - lo[0]) / (hi[1] - lo[1]);

    let use_first = match (zspan.min_vertex1, zspan.max_vertex1) {
        (None, _) => true,
        (Some(mn), Some(mx)) => ilo == mn || ihi == mx || ilo == mx || ihi == mn,
        _ => false,
    };
    // An edge joining the two chain-1 extremes is the opposite chain.
    let use_first = use_first
        && !(zspan.min_vertex1 == Some(ilo) && zspan.max_vertex1 == Some(ihi)
             && zspan.miny2 <= zspan.maxy2);

    let (span, miny, maxy) = if use_first {
        if zspan.min_vertex1.is_none() {
            zspan.min_vertex1 = Some(ilo);
            zspan.max_vertex1 = Some(ihi);
        }
        (&mut zspan.span1, &mut zspan.miny1, &mut zspan.maxy1)
    } else {
        if zspan.min_vertex2.is_none() {
            zspan.min_vertex2 = Some(ilo);
            zspan.max_vertex2 = Some(ihi);
        }
        (&mut zspan.span2, &mut zspan.miny2, &mut zspan.maxy2)
    };
    for y in y_start..y_end {
        let yc = y as f32 + 0.5;
        span[y as usize] = lo[0] + (yc - lo[1]) * dx_dy;
    }
    *miny = (*miny).min(y_start);
    *maxy = (*maxy).max(y_end - 1);
}

fn barycentric(v: &[[f32; 2]; 3], p: [f32; 2]) -> Option<(f32, f32)> {
    let denom = (v[1][1] - v[2][1]) * (v[0][0] - v[2][0])
        + (v[2][0] - v[1][0]) * (v[0][1] - v[2][1]);
    if denom.abs() < f32::EPSILON { return None; }
    let w1 = ((v[2][1] - v[0][1]) * (p[0] - v[2][0])
        + (v[0][0] - v[2][0]) * (p[1] - v[2][1])) / denom;
    let w2 = ((v[0][1] - v[1][1]) * (p[0] - v[2][0])
        + (v[1][0] - v[0][0]) * (p[1] - v[2][1])) / denom;
    Some((w1, w2))
}

/// Fill a triangle, calling `func(x, y, u, v)` per covered pixel centre.
pub fn zspan_rasterize_triangle(
    zspan: &mut ZSpan,
    v1: [f32; 2], v2: [f32; 2], v3: [f32; 2],
    func: &mut dyn FnMut(i32, i32, f32, f32),
) {
    if zspan.span1.len() != zspan.recty as usize {
        zbuf_alloc_span(zspan, zspan.rectx, zspan.recty);
    }
    zbuf_init_span(zspan);
    let v = [v1, v2, v3];
    zbuf_add_to_span(zspan, v1, v2, 0, 1);
    zbuf_add_to_span(zspan, v2, v3, 1, 2);
    zbuf_add_to_span(zspan, v3, v1, 2, 0);

    let y0 = zspan.miny1.min(zspan.miny2).max(0);
    let y1 = zspan.maxy1.max(zspan.maxy2).min(zspan.recty - 1);
    for y in y0..=y1 {
        // Pair the two chain extents; a scanline touched by only one
        // chain (at a vertex) still emits that single x.
        let in1 = y >= zspan.miny1 && y <= zspan.maxy1;
        let in2 = y >= zspan.miny2 && y <= zspan.maxy2;
        let (xa, xb) = match (in1, in2) {
            (true, true) => (zspan.span1[y as usize], zspan.span2[y as usize]),
            (true, false) => (zspan.span1[y as usize], zspan.span1[y as usize]),
            (false, true) => (zspan.span2[y as usize], zspan.span2[y as usize]),
            (false, false) => continue,
        };
        let (left, right) = if xa <= xb { (xa, xb) } else { (xb, xa) };
        let x_start = (left.ceil() as i32).max(0);
        let x_end = (right.ceil() as i32).min(zspan.rectx);
        for x in x_start..x_end {
            if let Some((u, w)) = barycentric(&v, [x as f32 + 0.5, y as f32 + 0.5]) {
                func(x, y, u, w);
            }
        }
    }
}

/// Conservative line: every pixel whose square the segment intersects,
/// approximated by dense sampling plus the 4-neighbourhood of each hit,
/// deduplicated through a small visited set per call.
fn zspan_rasterize_conservative_line(
    zspan: &ZSpan,
    v: &[[f32; 2]; 3],
    a: [f32; 2], b: [f32; 2],
    seen: &mut std::collections::HashSet<(i32, i32)>,
    func: &mut dyn FnMut(i32, i32, f32, f32),
) {
    let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let steps = (length * 4.0).ceil() as i32 + 1;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let px = a[0] + (b[0] - a[0]) * t;
        let py = a[1] + (b[1] - a[1]) * t;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let x = px.floor() as i32 + dx;
                let y = py.floor() as i32 + dy;
                if x < 0 || y < 0 || x >= zspan.rectx || y >= zspan.recty { continue; }
                // Keep only pixels the segment actually passes near:
                // centre within half a pixel diagonal of the sample line.
                let cx = x as f32 + 0.5;
                let cy = y as f32 + 0.5;
                let ab = [b[0] - a[0], b[1] - a[1]];
                let len2 = ab[0] * ab[0] + ab[1] * ab[1];
                let tt = if len2 > 0.0 {
                    (((cx - a[0]) * ab[0] + (cy - a[1]) * ab[1]) / len2).clamp(0.0, 1.0)
                } else { 0.0 };
                let qx = a[0] + ab[0] * tt;
                let qy = a[1] + ab[1] * tt;
                if (cx - qx).powi(2) + (cy - qy).powi(2) > 0.5 { continue; }
                if seen.insert((x, y)) {
                    let (u, w) = barycentric(v, [cx, cy]).unwrap_or((0.0, 0.0));
                    func(x, y, u, w);
                }
            }
        }
    }
}

/// Conservative wireframe: all three edges, each pixel reported once.
pub fn zspan_rasterize_conservative_wireframe(
    zspan: &mut ZSpan,
    v1: [f32; 2], v2: [f32; 2], v3: [f32; 2],
    func: &mut dyn FnMut(i32, i32, f32, f32),
) {
    let v = [v1, v2, v3];
    let mut seen = std::collections::HashSet::new();
    zspan_rasterize_conservative_line(zspan, &v, v1, v2, &mut seen, func);
    zspan_rasterize_conservative_line(zspan, &v, v2, v3, &mut seen, func);
    zspan_rasterize_conservative_line(zspan, &v, v3, v1, &mut seen, func);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_fill_area_and_barycentrics() {
        let mut z = ZSpan::default();
        zbuf_alloc_span(&mut z, 16, 16);
        let mut pixels = Vec::new();
        zspan_rasterize_triangle(&mut z, [1.0, 1.0], [13.0, 1.0], [1.0, 13.0],
            &mut |x, y, u, w| pixels.push((x, y, u, w)));
        // Right triangle legs 12: area 72, pixel-centre count near that.
        assert!(pixels.len() > 55 && pixels.len() < 90, "{}", pixels.len());
        for (_, _, u, w) in &pixels {
            assert!(*u >= -0.1 && *w >= -0.1 && u + w <= 1.1);
        }
        assert!(pixels.iter().all(|(x, y, _, _)| *x >= 0 && *x < 16 && *y >= 0 && *y < 16));
    }

    #[test]
    fn triangle_clipped_to_rect() {
        let mut z = ZSpan::default();
        zbuf_alloc_span(&mut z, 8, 8);
        let mut count = 0;
        zspan_rasterize_triangle(&mut z, [-10.0, -10.0], [20.0, -10.0], [-10.0, 20.0],
            &mut |x, y, _, _| {
                assert!((0..8).contains(&x) && (0..8).contains(&y));
                count += 1;
            });
        assert!(count > 0 && count <= 64);
    }

    #[test]
    fn wireframe_covers_edges_once() {
        let mut z = ZSpan::default();
        zbuf_alloc_span(&mut z, 32, 32);
        let mut seen = std::collections::HashSet::new();
        zspan_rasterize_conservative_wireframe(&mut z, [2.0, 2.0], [29.0, 2.0], [2.0, 29.0],
            &mut |x, y, _, _| assert!(seen.insert((x, y))));
        assert!(seen.len() > 60);
        assert!(seen.contains(&(15, 2))); // on the horizontal edge
        zbuf_free_span(&mut z);
        assert!(z.span1.is_empty());
    }
}
