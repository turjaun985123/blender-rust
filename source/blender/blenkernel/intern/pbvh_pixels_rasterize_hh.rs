// Watertight triangle rasterization in image-pixel space.
// Edge functions use canonically ordered endpoints, so neighbours
// sharing an edge evaluate it identically and a pixel centre on the
// shared edge is claimed by exactly one triangle.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_pixels_rasterize.hh";
pub const ORIGINAL_LINES: usize = 85;
pub const STATUS: &str = "written";

pub type Float2 = [f32; 2];
pub type Int2 = [i32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds2i { pub min: Int2, pub max: Int2 }
impl Bounds2i {
    pub fn is_empty(&self) -> bool { self.min[0] >= self.max[0] || self.min[1] >= self.max[1] }
    pub fn width(&self) -> i32 { (self.max[0] - self.min[0]).max(0) }
    pub fn height(&self) -> i32 { (self.max[1] - self.min[1]).max(0) }
}

#[derive(Clone, Copy, Debug)]
struct Edge { coefficients: [f32; 3], positive_side: bool }

#[derive(Clone, Copy, Debug)]
pub struct TriRasterizer { edges: [Edge; 3], pub bounds: Bounds2i }

fn cross2(a: Float2, b: Float2) -> f32 { a[0] * b[1] - a[1] * b[0] }

impl TriRasterizer {
    pub fn new(uv0: Float2, uv1: Float2, uv2: Float2, image_size: Int2) -> Self {
        let size = [image_size[0] as f32, image_size[1] as f32];
        let p = [[uv0[0]*size[0], uv0[1]*size[1]],
                 [uv1[0]*size[0], uv1[1]*size[1]],
                 [uv2[0]*size[0], uv2[1]*size[1]]];
        let finite = p.iter().all(|v| v[0].is_finite() && v[1].is_finite());
        let bounds = if finite {
            let mut lo = p[0]; let mut hi = p[0];
            for v in &p[1..] {
                lo = [lo[0].min(v[0]), lo[1].min(v[1])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1])];
            }
            Bounds2i {
                min: [(lo[0].floor() as i32).clamp(0, image_size[0]),
                      (lo[1].floor() as i32).clamp(0, image_size[1])],
                max: [(hi[0].ceil() as i32).clamp(0, image_size[0]),
                      (hi[1].ceil() as i32).clamp(0, image_size[1])],
            }
        } else { Bounds2i { min: [1, 1], max: [0, 0] } };
        let mut edges = [Edge { coefficients: [0.0; 3], positive_side: false }; 3];
        for i in 0..3 {
            let (mut a, mut b) = (p[i], p[(i + 1) % 3]);
            let c = p[(i + 2) % 3];
            if b[0] < a[0] || (b[0] == a[0] && b[1] < a[1]) { std::mem::swap(&mut a, &mut b); }
            let d = [b[0] - a[0], b[1] - a[1]];
            edges[i] = Edge {
                coefficients: [-d[1], d[0], cross2(a, d)],
                positive_side: cross2(d, [c[0] - a[0], c[1] - a[1]]) > 0.0,
            };
        }
        Self { edges, bounds }
    }

    /// Centre of pixel `(x, y)` inside? `>= 0` on both orientations
    /// is what makes shared edges watertight.
    pub fn inside(&self, x: i32, y: i32) -> bool {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        self.edges.iter().all(|e| {
            let v = e.coefficients[0]*px + e.coefficients[1]*py + e.coefficients[2];
            (v >= 0.0) == e.positive_side
        })
    }
    pub fn for_each_pixel(&self, mut f: impl FnMut(i32, i32)) {
        for y in self.bounds.min[1]..self.bounds.max[1] {
            for x in self.bounds.min[0]..self.bounds.max[0] {
                if self.inside(x, y) { f(x, y); }
            }
        }
    }
    pub fn covered_count(&self) -> usize {
        let mut n = 0; self.for_each_pixel(|_, _| n += 1); n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_image_triangle() {
        let r = TriRasterizer::new([0.0,0.0],[1.0,0.0],[0.0,1.0],[4,4]);
        assert_eq!(r.bounds, Bounds2i{min:[0,0],max:[4,4]});
        assert!(r.inside(0,0) && !r.inside(3,3));
        // Upstream watertight rule: positive side uses >=, negative
        // side uses <. The hypotenuse is a negative-side edge, so
        // pixel centres exactly on it (x + y == 3) are excluded --
        // 6 pixels, not the 10 a closed triangle would cover.
        assert!(r.inside(2,0) && !r.inside(3,0));
        assert_eq!(r.covered_count(), 6);
    }
    #[test]
    fn shared_edge_watertight() {
        let a = TriRasterizer::new([0.0,0.0],[1.0,0.0],[1.0,1.0],[8,8]);
        let b = TriRasterizer::new([0.0,0.0],[1.0,1.0],[0.0,1.0],[8,8]);
        for y in 0..8 { for x in 0..8 { assert_ne!(a.inside(x,y), b.inside(x,y)); } }
        assert_eq!(a.covered_count() + b.covered_count(), 64);
    }
    #[test]
    fn non_finite_empty_and_clamp() {
        let r = TriRasterizer::new([f32::NAN,0.0],[1.0,0.0],[0.0,1.0],[4,4]);
        assert!(r.bounds.is_empty() && r.covered_count() == 0);
        let r = TriRasterizer::new([-1.0,-1.0],[2.0,-1.0],[-1.0,2.0],[4,4]);
        assert_eq!(r.bounds, Bounds2i{min:[0,0],max:[4,4]});
    }
}
