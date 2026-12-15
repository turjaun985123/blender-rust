//! Rust port of upstream Blender file `source/blender/blenlib/BLI_rect.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_rect.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Axis-aligned rectangles `rcti`/`rctf` and the `BLI_rct*` operations
//! declared in the header, as methods plus free-function wrappers.
//!
//! Omissions/uncertainties: the definitions live in `intern/rect.cc`,
//! which is not part of this batch, so exact boundary conventions are
//! reconstructed from the declarations: point/axis intersection treats
//! max as exclusive (UI convention), segment/circle tests are inclusive,
//! and `pad_y`/`clamp` corner priority may differ in edge cases.
//! `print_rct*` returns a `String` instead of printing.

/// Integer rectangle (`rcti`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
/// Float rectangle (`rctf`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

macro_rules! rect_common {
    ($t:ty, $v:ty, $minmax:expr) => {
        impl $t {
            pub fn new(xmin: $v, xmax: $v, ymin: $v, ymax: $v) -> Self {
                Self { xmin, xmax, ymin, ymax }
            }
            /// Empty = zero or negative width or height.
            pub fn is_empty(&self) -> bool {
                self.xmax - self.xmin <= 0 as $v || self.ymax - self.ymin <= 0 as $v
            }
            pub fn is_valid(&self) -> bool {
                self.xmin <= self.xmax && self.ymin <= self.ymax
            }
            pub fn sanitize(&mut self) {
                if self.xmin > self.xmax {
                    std::mem::swap(&mut self.xmin, &mut self.xmax);
                }
                if self.ymin > self.ymax {
                    std::mem::swap(&mut self.ymin, &mut self.ymax);
                }
            }
            pub fn init_pt_radius(&mut self, xy: [$v; 2], size: $v) {
                *self = Self::new(xy[0] - size, xy[0] + size, xy[1] - size, xy[1] + size);
            }
            /// Inverted rect ready for `do_minmax` accumulation.
            pub fn init_minmax(&mut self) {
                let (lo, hi) = $minmax;
                *self = Self::new(hi, lo, hi, lo);
            }
            pub fn do_minmax_v(&mut self, xy: [$v; 2]) {
                self.xmin = self.xmin.min(xy[0]);
                self.xmax = self.xmax.max(xy[0]);
                self.ymin = self.ymin.min(xy[1]);
                self.ymax = self.ymax.max(xy[1]);
            }
            pub fn size_x(&self) -> $v {
                self.xmax - self.xmin
            }
            pub fn size_y(&self) -> $v {
                self.ymax - self.ymin
            }
            pub fn translate(&mut self, x: $v, y: $v) {
                self.xmin += x;
                self.xmax += x;
                self.ymin += y;
                self.ymax += y;
            }
            pub fn mul(&mut self, factor: $v) {
                self.xmin *= factor;
                self.xmax *= factor;
                self.ymin *= factor;
                self.ymax *= factor;
            }
            pub fn pad(&mut self, pad_x: $v, pad_y: $v) {
                self.xmin -= pad_x;
                self.xmax += pad_x;
                self.ymin -= pad_y;
                self.ymax += pad_y;
            }
            /// True if `other` is inside `self` (inclusive).
            pub fn inside(&self, other: &Self) -> bool {
                other.xmin >= self.xmin
                    && other.xmax <= self.xmax
                    && other.ymin >= self.ymin
                    && other.ymax <= self.ymax
            }
            pub fn union(&mut self, other: &Self) {
                self.xmin = self.xmin.min(other.xmin);
                self.xmax = self.xmax.max(other.xmax);
                self.ymin = self.ymin.min(other.ymin);
                self.ymax = self.ymax.max(other.ymax);
            }
            pub fn isect_x(&self, x: $v) -> bool {
                x >= self.xmin && x < self.xmax
            }
            pub fn isect_y(&self, y: $v) -> bool {
                y >= self.ymin && y < self.ymax
            }
            pub fn isect_pt(&self, x: $v, y: $v) -> bool {
                self.isect_x(x) && self.isect_y(y)
            }
            pub fn isect_pt_v(&self, xy: [$v; 2]) -> bool {
                self.isect_pt(xy[0], xy[1])
            }
            /// Overlap of two rects; `None` when they do not overlap.
            pub fn isect(&self, other: &Self) -> Option<Self> {
                let r = Self::new(
                    self.xmin.max(other.xmin),
                    self.xmax.min(other.xmax),
                    self.ymin.max(other.ymin),
                    self.ymax.min(other.ymax),
                );
                if r.xmin < r.xmax && r.ymin < r.ymax { Some(r) } else { None }
            }
            pub fn isect_rect_x(&self, other: &Self) -> Option<[$v; 2]> {
                let lo = self.xmin.max(other.xmin);
                let hi = self.xmax.min(other.xmax);
                if lo < hi { Some([lo, hi]) } else { None }
            }
            pub fn isect_rect_y(&self, other: &Self) -> Option<[$v; 2]> {
                let lo = self.ymin.max(other.ymin);
                let hi = self.ymax.min(other.ymax);
                if lo < hi { Some([lo, hi]) } else { None }
            }
        }
    };
}
rect_common!(Rcti, i32, (i32::MIN, i32::MAX));
rect_common!(Rctf, f32, (-f32::MAX, f32::MAX));

impl Rcti {
    pub fn cent_x_fl(&self) -> f32 {
        (self.xmin + self.xmax) as f32 / 2.0
    }
    pub fn cent_y_fl(&self) -> f32 {
        (self.ymin + self.ymax) as f32 / 2.0
    }
    pub fn cent_x(&self) -> i32 {
        (self.xmin + self.xmax) / 2
    }
    pub fn cent_y(&self) -> i32 {
        (self.ymin + self.ymax) / 2
    }
    pub fn do_minmax_rcti(&mut self, other: &Rcti) {
        self.union(other);
    }
    pub fn recenter(&mut self, x: i32, y: i32) {
        self.translate(x - self.cent_x(), y - self.cent_y());
    }
    pub fn resize(&mut self, x: i32, y: i32) {
        self.resize_x(x);
        self.resize_y(y);
    }
    pub fn resize_x(&mut self, x: i32) {
        let c = self.cent_x();
        self.xmin = c - x / 2;
        self.xmax = self.xmin + x;
    }
    pub fn resize_y(&mut self, y: i32) {
        let c = self.cent_y();
        self.ymin = c - y / 2;
        self.ymax = self.ymin + y;
    }
    pub fn scale(&mut self, scale: f32) {
        let x = (self.size_x() as f32 * scale).round() as i32;
        let y = (self.size_y() as f32 * scale).round() as i32;
        self.resize(x, y);
    }
    pub fn clamp_pt_v(&self, xy: &mut [i32; 2]) -> bool {
        let old = *xy;
        xy[0] = xy[0].clamp(self.xmin, self.xmax);
        xy[1] = xy[1].clamp(self.ymin, self.ymax);
        *xy != old
    }
    /// Shift inside `bounds`; returns the offset applied.
    pub fn clamp(&mut self, bounds: &Rcti) -> [i32; 2] {
        let dx = if self.xmin < bounds.xmin {
            bounds.xmin - self.xmin
        } else if self.xmax > bounds.xmax {
            bounds.xmax - self.xmax
        } else {
            0
        };
        let dy = if self.ymin < bounds.ymin {
            bounds.ymin - self.ymin
        } else if self.ymax > bounds.ymax {
            bounds.ymax - self.ymax
        } else {
            0
        };
        self.translate(dx, dy);
        [dx, dy]
    }
    pub fn compare(&self, other: &Rcti) -> bool {
        self == other
    }
    pub fn length_x(&self, x: i32) -> i32 {
        if x < self.xmin { self.xmin - x } else if x > self.xmax { x - self.xmax } else { 0 }
    }
    pub fn length_y(&self, y: i32) -> i32 {
        if y < self.ymin { self.ymin - y } else if y > self.ymax { y - self.ymax } else { 0 }
    }
    pub fn isect_segment(&self, s1: [i32; 2], s2: [i32; 2]) -> bool {
        self.to_rctf().isect_segment([s1[0] as f32, s1[1] as f32], [s2[0] as f32, s2[1] as f32])
    }
    pub fn isect_circle(&self, xy: [f32; 2], radius: f32) -> bool {
        self.to_rctf().isect_circle(xy, radius)
    }
    pub fn to_rctf(&self) -> Rctf {
        Rctf::new(self.xmin as f32, self.xmax as f32, self.ymin as f32, self.ymax as f32)
    }
    /// Truncating conversion (`BLI_rcti_rctf_copy`).
    pub fn from_rctf(src: &Rctf) -> Rcti {
        Rcti::new(src.xmin as i32, src.xmax as i32, src.ymin as i32, src.ymax as i32)
    }
    pub fn from_rctf_floor(src: &Rctf) -> Rcti {
        Rcti::new(
            src.xmin.floor() as i32,
            src.xmax.floor() as i32,
            src.ymin.floor() as i32,
            src.ymax.floor() as i32,
        )
    }
    pub fn from_rctf_round(src: &Rctf) -> Rcti {
        Rcti::new(
            src.xmin.round() as i32,
            src.xmax.round() as i32,
            src.ymin.round() as i32,
            src.ymax.round() as i32,
        )
    }
}

impl Rctf {
    pub fn cent_x(&self) -> f32 {
        (self.xmin + self.xmax) / 2.0
    }
    pub fn cent_y(&self) -> f32 {
        (self.ymin + self.ymax) / 2.0
    }
    pub fn recenter(&mut self, x: f32, y: f32) {
        self.translate(x - self.cent_x(), y - self.cent_y());
    }
    pub fn resize(&mut self, x: f32, y: f32) {
        self.resize_x(x);
        self.resize_y(y);
    }
    pub fn resize_x(&mut self, x: f32) {
        let c = self.cent_x();
        self.xmin = c - x / 2.0;
        self.xmax = c + x / 2.0;
    }
    pub fn resize_y(&mut self, y: f32) {
        let c = self.cent_y();
        self.ymin = c - y / 2.0;
        self.ymax = c + y / 2.0;
    }
    pub fn scale(&mut self, scale: f32) {
        self.resize(self.size_x() * scale, self.size_y() * scale);
    }
    /// Grow vertically to at least `boundary_size`, splitting the added
    /// space between min/max in proportion to `pad_min`/`pad_max`.
    pub fn pad_y(&mut self, boundary_size: f32, pad_min: f32, pad_max: f32) {
        let need = boundary_size - self.size_y();
        if need > 0.0 {
            let total = pad_min + pad_max;
            let (a, b) = if total > 0.0 {
                (need * pad_min / total, need * pad_max / total)
            } else {
                (need / 2.0, need / 2.0)
            };
            self.ymin -= a;
            self.ymax += b;
        }
    }
    pub fn interp(&mut self, a: &Rctf, b: &Rctf, fac: f32) {
        let l = |u: f32, v: f32| u + (v - u) * fac;
        *self = Rctf::new(l(a.xmin, b.xmin), l(a.xmax, b.xmax), l(a.ymin, b.ymin), l(a.ymax, b.ymax));
    }
    pub fn clamp_pt_v(&self, xy: &mut [f32; 2]) -> bool {
        let old = *xy;
        xy[0] = xy[0].clamp(self.xmin, self.xmax);
        xy[1] = xy[1].clamp(self.ymin, self.ymax);
        *xy != old
    }
    pub fn clamp(&mut self, bounds: &Rctf) -> [f32; 2] {
        let dx = if self.xmin < bounds.xmin {
            bounds.xmin - self.xmin
        } else if self.xmax > bounds.xmax {
            bounds.xmax - self.xmax
        } else {
            0.0
        };
        let dy = if self.ymin < bounds.ymin {
            bounds.ymin - self.ymin
        } else if self.ymax > bounds.ymax {
            bounds.ymax - self.ymax
        } else {
            0.0
        };
        self.translate(dx, dy);
        [dx, dy]
    }
    pub fn compare(&self, other: &Rctf, limit: f32) -> bool {
        (self.xmin - other.xmin).abs() <= limit
            && (self.xmax - other.xmax).abs() <= limit
            && (self.ymin - other.ymin).abs() <= limit
            && (self.ymax - other.ymax).abs() <= limit
    }
    pub fn length_x(&self, x: f32) -> f32 {
        if x < self.xmin { self.xmin - x } else if x > self.xmax { x - self.xmax } else { 0.0 }
    }
    pub fn length_y(&self, y: f32) -> f32 {
        if y < self.ymin { self.ymin - y } else if y > self.ymax { y - self.ymax } else { 0.0 }
    }
    pub fn union_x(&mut self, x: f32) {
        self.xmin = self.xmin.min(x);
        self.xmax = self.xmax.max(x);
    }
    pub fn union_y(&mut self, y: f32) {
        self.ymin = self.ymin.min(y);
        self.ymax = self.ymax.max(y);
    }
    /// Liang-Barsky segment/rect test (inclusive).
    pub fn isect_segment(&self, s1: [f32; 2], s2: [f32; 2]) -> bool {
        let mut a = s1;
        let mut b = s2;
        self.clamp_segment(&mut a, &mut b)
    }
    /// Clip segment to the rect; false when nothing remains inside.
    pub fn clamp_segment(&self, s1: &mut [f32; 2], s2: &mut [f32; 2]) -> bool {
        let d = [s2[0] - s1[0], s2[1] - s1[1]];
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        // (p, q) pairs for left, right, bottom, top edges.
        let edges = [
            (-d[0], s1[0] - self.xmin),
            (d[0], self.xmax - s1[0]),
            (-d[1], s1[1] - self.ymin),
            (d[1], self.ymax - s1[1]),
        ];
        for (p, q) in edges {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    if t > t1 {
                        return false;
                    }
                    t0 = t0.max(t);
                } else {
                    if t < t0 {
                        return false;
                    }
                    t1 = t1.min(t);
                }
            }
        }
        let orig = *s1;
        *s2 = [orig[0] + d[0] * t1, orig[1] + d[1] * t1];
        *s1 = [orig[0] + d[0] * t0, orig[1] + d[1] * t0];
        true
    }
    pub fn isect_circle(&self, xy: [f32; 2], radius: f32) -> bool {
        let cx = xy[0].clamp(self.xmin, self.xmax);
        let cy = xy[1].clamp(self.ymin, self.ymax);
        (xy[0] - cx).powi(2) + (xy[1] - cy).powi(2) <= radius * radius
    }
    /// Bounds of this rect rotated by `angle` around its center.
    pub fn rotate_expand(&self, angle: f32) -> Rctf {
        self.rotate_expand_around([self.cent_x(), self.cent_y()], angle)
    }
    pub fn rotate_expand_around(&self, pivot: [f32; 2], angle: f32) -> Rctf {
        let (s, c) = angle.sin_cos();
        let mut out = Rctf::default();
        out.init_minmax();
        for corner in [
            [self.xmin, self.ymin],
            [self.xmin, self.ymax],
            [self.xmax, self.ymin],
            [self.xmax, self.ymax],
        ] {
            let d = [corner[0] - pivot[0], corner[1] - pivot[1]];
            out.do_minmax_v([pivot[0] + d[0] * c - d[1] * s, pivot[1] + d[0] * s + d[1] * c]);
        }
        out
    }
    /// Map a point from `src` rect coordinates into `self` (`dst`).
    pub fn transform_pt(&self, src: &Rctf, xy: [f32; 2]) -> [f32; 2] {
        [
            self.xmin + (xy[0] - src.xmin) * self.size_x() / src.size_x(),
            self.ymin + (xy[1] - src.ymin) * self.size_y() / src.size_y(),
        ]
    }
    /// 4x4 (column-major) matrix mapping `src` to `self` on axes `x`,`y`.
    pub fn transform_matrix4(&self, src: &Rctf, x: usize, y: usize) -> [[f32; 4]; 4] {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        m[x][x] = self.size_x() / src.size_x();
        m[y][y] = self.size_y() / src.size_y();
        m[3][x] = self.xmin - src.xmin * m[x][x];
        m[3][y] = self.ymin - src.ymin * m[y][y];
        m
    }
    pub fn transform_matrix3(&self, src: &Rctf) -> [[f32; 3]; 3] {
        let sx = self.size_x() / src.size_x();
        let sy = self.size_y() / src.size_y();
        [[sx, 0.0, 0.0], [0.0, sy, 0.0], [self.xmin - src.xmin * sx, self.ymin - src.ymin * sy, 1.0]]
    }
}

// Free-function wrappers mirroring the header declarations.
pub fn bli_rcti_is_empty(r: &Rcti) -> bool { r.is_empty() }
pub fn bli_rctf_is_empty(r: &Rctf) -> bool { r.is_empty() }
pub fn bli_rctf_init(r: &mut Rctf, xmin: f32, xmax: f32, ymin: f32, ymax: f32) {
    *r = Rctf::new(xmin, xmax, ymin, ymax);
}
pub fn bli_rcti_init(r: &mut Rcti, xmin: i32, xmax: i32, ymin: i32, ymax: i32) {
    *r = Rcti::new(xmin, xmax, ymin, ymax);
}
pub fn bli_rctf_is_valid(r: &Rctf) -> bool { r.is_valid() }
pub fn bli_rcti_is_valid(r: &Rcti) -> bool { r.is_valid() }
pub fn bli_rctf_sanitize(r: &mut Rctf) { r.sanitize() }
pub fn bli_rcti_sanitize(r: &mut Rcti) { r.sanitize() }
pub fn bli_rcti_cent_x_fl(r: &Rcti) -> f32 { r.cent_x_fl() }
pub fn bli_rcti_cent_y_fl(r: &Rcti) -> f32 { r.cent_y_fl() }
pub fn bli_rcti_cent_x(r: &Rcti) -> i32 { r.cent_x() }
pub fn bli_rcti_cent_y(r: &Rcti) -> i32 { r.cent_y() }
pub fn bli_rctf_cent_x(r: &Rctf) -> f32 { r.cent_x() }
pub fn bli_rctf_cent_y(r: &Rctf) -> f32 { r.cent_y() }
pub fn bli_rcti_size_x(r: &Rcti) -> i32 { r.size_x() }
pub fn bli_rcti_size_y(r: &Rcti) -> i32 { r.size_y() }
pub fn bli_rctf_size_x(r: &Rctf) -> f32 { r.size_x() }
pub fn bli_rctf_size_y(r: &Rctf) -> f32 { r.size_y() }
pub fn print_rctf(name: &str, r: &Rctf) -> String {
    format!("{name}: xmin={} xmax={} ymin={} ymax={}", r.xmin, r.xmax, r.ymin, r.ymax)
}
pub fn print_rcti(name: &str, r: &Rcti) -> String {
    format!("{name}: xmin={} xmax={} ymin={} ymax={}", r.xmin, r.xmax, r.ymin, r.ymax)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let mut r = Rcti::new(0, 10, 0, 20);
        assert!(!r.is_empty() && r.is_valid());
        assert_eq!((r.cent_x(), r.cent_y(), r.size_x()), (5, 10, 10));
        assert!(r.isect_pt(9, 19) && !r.isect_pt(10, 19));
        r.pad(1, 2);
        assert_eq!(r, Rcti::new(-1, 11, -2, 22));
        let mut m = Rctf::default();
        m.init_minmax();
        m.do_minmax_v([1.0, 2.0]);
        m.do_minmax_v([-3.0, 5.0]);
        assert_eq!(m, Rctf::new(-3.0, 1.0, 2.0, 5.0));
    }
    #[test]
    fn isect_clamp_segment() {
        let a = Rctf::new(0.0, 10.0, 0.0, 10.0);
        let b = Rctf::new(5.0, 15.0, -5.0, 5.0);
        assert_eq!(a.isect(&b), Some(Rctf::new(5.0, 10.0, 0.0, 5.0)));
        let (mut s1, mut s2) = ([-5.0, 5.0], [15.0, 5.0]);
        assert!(a.clamp_segment(&mut s1, &mut s2));
        assert_eq!((s1, s2), ([0.0, 5.0], [10.0, 5.0]));
        assert!(a.isect_circle([12.0, 5.0], 2.0));
        assert_eq!(a.transform_pt(&Rctf::new(0.0, 1.0, 0.0, 1.0), [0.5, 0.5]), [5.0, 5.0]);
    }
}
