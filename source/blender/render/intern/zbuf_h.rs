//! Conversion of `source/blender/render/intern/zbuf.h`: `ZSpan`, the
//! scan-conversion state for rasterizing strand triangles and conservative
//! wireframes into a local rectangle (local coords, so clipping is a range
//! check), plus alloc/free and the barycentric helper.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/zbuf.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct ZSpan {
    pub rectx: i32,
    pub recty: i32,
    pub miny1: i32,
    pub maxy1: i32,
    pub miny2: i32,
    pub maxy2: i32,
    /// Which triangle vertex (0..3) bounds each chain; upstream keeps
    /// vertex pointers for this, indices serve the same purpose.
    pub min_vertex1: Option<usize>,
    pub max_vertex1: Option<usize>,
    pub min_vertex2: Option<usize>,
    pub max_vertex2: Option<usize>,
    pub span1: Vec<f32>,
    pub span2: Vec<f32>,
}

impl ZSpan {
    pub fn new(rectx: i32, recty: i32) -> Self {
        let mut z = Self::default();
        zbuf_alloc_span(&mut z, rectx, recty);
        z
    }
    pub fn is_allocated(&self) -> bool {
        !self.span1.is_empty() && self.span1.len() == self.span2.len()
    }
    pub fn clips(&self, x: i32, y: i32) -> bool {
        x < 0 || y < 0 || x >= self.rectx || y >= self.recty
    }
}

pub fn zbuf_alloc_span(zspan: &mut ZSpan, rectx: i32, recty: i32) {
    zspan.rectx = rectx.max(0);
    zspan.recty = recty.max(0);
    zspan.span1 = vec![0.0; zspan.recty as usize];
    zspan.span2 = vec![0.0; zspan.recty as usize];
    zspan.miny1 = zspan.recty;
    zspan.maxy1 = -1;
    zspan.miny2 = zspan.recty;
    zspan.maxy2 = -1;
}

pub fn zbuf_free_span(zspan: &mut ZSpan) {
    zspan.span1.clear(); zspan.span1.shrink_to_fit();
    zspan.span2.clear(); zspan.span2.shrink_to_fit();
    zspan.miny1 = 0; zspan.maxy1 = -1;
    zspan.miny2 = 0; zspan.maxy2 = -1;
    zspan.min_vertex1 = None; zspan.max_vertex1 = None;
    zspan.min_vertex2 = None; zspan.max_vertex2 = None;
}

/// Rasterization callback: pixel x, y, barycentric u, v (weights of
/// vertices 2 and 3; vertex 1 weight is `1 - u - v`).
pub type ZSpanFunc<'a> = &'a mut dyn FnMut(i32, i32, f32, f32);

pub fn barycentric(v: &[[f32; 2]; 3], p: [f32; 2]) -> Option<(f32, f32, f32)> {
    let denom = (v[1][1] - v[2][1]) * (v[0][0] - v[2][0])
        + (v[2][0] - v[1][0]) * (v[0][1] - v[2][1]);
    if denom.abs() < f32::EPSILON { return None; }
    let w0 = ((v[1][1] - v[2][1]) * (p[0] - v[2][0])
        + (v[2][0] - v[1][0]) * (p[1] - v[2][1])) / denom;
    let w1 = ((v[2][1] - v[0][1]) * (p[0] - v[2][0])
        + (v[0][0] - v[2][0]) * (p[1] - v[2][1])) / denom;
    Some((w0, w1, 1.0 - w0 - w1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_and_free() {
        let mut z = ZSpan::new(64, 32);
        assert!(z.is_allocated() && z.span1.len() == 32);
        assert!(z.clips(64, 0) && !z.clips(63, 31));
        zbuf_free_span(&mut z);
        assert!(!z.is_allocated());
    }
    #[test]
    fn barycentric_centroid_and_degenerate() {
        let v = [[0.0, 0.0], [3.0, 0.0], [0.0, 3.0]];
        let (a, b, c) = barycentric(&v, [1.0, 1.0]).unwrap();
        assert!((a - 1.0 / 3.0).abs() < 1e-6 && (b - c).abs() < 1e-6);
        assert!(barycentric(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]], [0.0, 0.0]).is_none());
    }
}
