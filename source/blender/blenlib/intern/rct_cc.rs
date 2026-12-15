//! Rust port of upstream Blender file `source/blender/blenlib/intern/rct.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Rectangle (rcti/rctf) operations: intersection, union, init/sanitize,
//! transform, translate/resize/pad/scale, clamp, compare, conversion,
//! rotation expansion and segment clamping. The int/float pairs share one
//! generic implementation; float-only functions are on Rect<f32>.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/rct.cc";
pub const ORIGINAL_LINES: u32 = 1221;
pub const STATUS: &str = "written";

use std::ops::{Add, Div, Mul, Sub};

pub trait RectNum:
    Copy + PartialOrd + Add<Output = Self> + Sub<Output = Self>
    + Mul<Output = Self> + Div<Output = Self>
{
    const ZERO: Self;
    const TWO: Self;
    fn min(self, other: Self) -> Self { if self < other { self } else { other } }
    fn max(self, other: Self) -> Self { if self > other { self } else { other } }
    fn midpoint(self, other: Self) -> Self;
    fn half(self) -> Self;
    fn to_f32(self) -> f32;
    fn from_f32(v: f32) -> Self;
}
impl RectNum for i32 {
    const ZERO: Self = 0;
    const TWO: Self = 2;
    fn midpoint(self, other: Self) -> Self { (self + other) / 2 }
    fn half(self) -> Self { self / 2 }
    fn to_f32(self) -> f32 { self as f32 }
    fn from_f32(v: f32) -> Self { v as i32 }
}
impl RectNum for f32 {
    const ZERO: Self = 0.0;
    const TWO: Self = 2.0;
    fn midpoint(self, other: Self) -> Self { (self + other) / 2.0 }
    fn half(self) -> Self { self * 0.5 }
    fn to_f32(self) -> f32 { self }
    fn from_f32(v: f32) -> Self { v }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect<T> {
    pub xmin: T,
    pub xmax: T,
    pub ymin: T,
    pub ymax: T,
}
pub type Rcti = Rect<i32>;
pub type Rctf = Rect<f32>;

impl<T: RectNum> Rect<T> {
    /// Init + sanitize (swap inverted axes).
    pub fn new(xmin: T, xmax: T, ymin: T, ymax: T) -> Self {
        let mut rect = Self { xmin, xmax, ymin, ymax };
        rect.sanitize();
        rect
    }
    pub fn from_pt_radius(xy: [T; 2], size: T) -> Self {
        Self { xmin: xy[0] - size, xmax: xy[0] + size,
               ymin: xy[1] - size, ymax: xy[1] + size }
    }
    pub fn is_empty(&self) -> bool {
        self.xmax <= self.xmin || self.ymax <= self.ymin
    }
    pub fn is_valid(&self) -> bool {
        self.xmin <= self.xmax && self.ymin <= self.ymax
    }
    pub fn sanitize(&mut self) {
        if self.xmin > self.xmax { std::mem::swap(&mut self.xmin, &mut self.xmax); }
        if self.ymin > self.ymax { std::mem::swap(&mut self.ymin, &mut self.ymax); }
        debug_assert!(self.is_valid());
    }
    pub fn size_x(&self) -> T { self.xmax - self.xmin }
    pub fn size_y(&self) -> T { self.ymax - self.ymin }
    pub fn cent_x(&self) -> T { self.xmin.midpoint(self.xmax) }
    pub fn cent_y(&self) -> T { self.ymin.midpoint(self.ymax) }
    pub fn isect_x(&self, x: T) -> bool { x >= self.xmin && x <= self.xmax }
    pub fn isect_y(&self, y: T) -> bool { y >= self.ymin && y <= self.ymax }
    pub fn isect_pt(&self, x: T, y: T) -> bool { self.isect_x(x) && self.isect_y(y) }
    pub fn isect_pt_v(&self, xy: [T; 2]) -> bool { self.isect_pt(xy[0], xy[1]) }
    /// Distance from x to the rect's x-range (0 inside).
    pub fn length_x(&self, x: T) -> T {
        if x < self.xmin { self.xmin - x }
        else if x > self.xmax { x - self.xmax }
        else { T::ZERO }
    }
    pub fn length_y(&self, y: T) -> T {
        if y < self.ymin { self.ymin - y }
        else if y > self.ymax { y - self.ymax }
        else { T::ZERO }
    }
    /// True when `other` is fully inside self.
    pub fn inside(&self, other: &Rect<T>) -> bool {
        self.xmin <= other.xmin && self.xmax >= other.xmax
            && self.ymin <= other.ymin && self.ymax >= other.ymax
    }
    pub fn isect_segment(&self, s1: [T; 2], s2: [T; 2]) -> bool {
        if (s1[0] < self.xmin && s2[0] < self.xmin)
            || (s1[0] > self.xmax && s2[0] > self.xmax)
            || (s1[1] < self.ymin && s2[1] < self.ymin)
            || (s1[1] > self.ymax && s2[1] > self.ymax)
        {
            return false;
        }
        if self.isect_pt_v(s1) || self.isect_pt_v(s2) {
            return true;
        }
        // Both outside: test against the two diagonals (corner cases count
        // as intersections, including co-linear).
        let seg = |a: [T; 2], b: [T; 2], c: [T; 2], d: [T; 2]| {
            let (a, b, c, d) = (a.map(|v| v.to_f32() as f64), b.map(|v| v.to_f32() as f64),
                                c.map(|v| v.to_f32() as f64), d.map(|v| v.to_f32() as f64));
            let div = (b[0] - a[0]) * (d[1] - c[1]) - (b[1] - a[1]) * (d[0] - c[0]);
            if div == 0.0 { return true; }
            let lambda = ((a[1] - c[1]) * (d[0] - c[0])
                - (a[0] - c[0]) * (d[1] - c[1])) / div;
            let mu = ((a[1] - c[1]) * (b[0] - a[0])
                - (a[0] - c[0]) * (b[1] - a[1])) / div;
            (0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu)
        };
        seg(s1, s2, [self.xmin, self.ymin], [self.xmax, self.ymax])
            || seg(s1, s2, [self.xmin, self.ymax], [self.xmax, self.ymin])
    }
    pub fn isect_circle(&self, xy: [f32; 2], radius: f32) -> bool {
        let dx = if xy[0] >= self.xmin.to_f32() && xy[0] <= self.xmax.to_f32() {
            0.0
        } else if xy[0] < self.xmin.to_f32() {
            self.xmin.to_f32() - xy[0]
        } else {
            xy[0] - self.xmax.to_f32()
        };
        let dy = if xy[1] >= self.ymin.to_f32() && xy[1] <= self.ymax.to_f32() {
            0.0
        } else if xy[1] < self.ymin.to_f32() {
            self.ymin.to_f32() - xy[1]
        } else {
            xy[1] - self.ymax.to_f32()
        };
        dx * dx + dy * dy <= radius * radius
    }
    pub fn union(&mut self, other: &Rect<T>) {
        self.xmin = self.xmin.min(other.xmin);
        self.xmax = self.xmax.max(other.xmax);
        self.ymin = self.ymin.min(other.ymin);
        self.ymax = self.ymax.max(other.ymax);
    }
    pub fn union_x(&mut self, x: T) {
        self.xmin = self.xmin.min(x);
        self.xmax = self.xmax.max(x);
    }
    pub fn union_y(&mut self, y: T) {
        self.ymin = self.ymin.min(y);
        self.ymax = self.ymax.max(y);
    }
    /// Expand to include a point (do_minmax_v).
    pub fn do_minmax_v(&mut self, xy: [T; 2]) {
        self.union_x(xy[0]);
        self.union_y(xy[1]);
    }
    pub fn do_minmax_rect(&mut self, other: &Rect<T>) { self.union(other); }
    pub fn translate(&mut self, x: T, y: T) {
        self.xmin = self.xmin + x;
        self.xmax = self.xmax + x;
        self.ymin = self.ymin + y;
        self.ymax = self.ymax + y;
    }
    pub fn mul(&mut self, factor: T) {
        self.xmin = self.xmin * factor;
        self.xmax = self.xmax * factor;
        self.ymin = self.ymin * factor;
        self.ymax = self.ymax * factor;
    }
    pub fn recenter(&mut self, x: T, y: T) {
        let (dx, dy) = (x - self.cent_x(), y - self.cent_y());
        self.translate(dx, dy);
    }
    pub fn resize_x(&mut self, x: T) {
        self.xmin = self.cent_x() - x.half();
        self.xmax = self.xmin + x;
    }
    pub fn resize_y(&mut self, y: T) {
        self.ymin = self.cent_y() - y.half();
        self.ymax = self.ymin + y;
    }
    pub fn resize(&mut self, x: T, y: T) {
        self.resize_x(x);
        self.resize_y(y);
    }
    pub fn pad(&mut self, pad_x: T, pad_y: T) {
        self.xmin = self.xmin - pad_x;
        self.xmax = self.xmax + pad_x;
        self.ymin = self.ymin - pad_y;
        self.ymax = self.ymax + pad_y;
    }
    pub fn scale(&mut self, scale: f32) {
        let (cx, cy) = (self.cent_x(), self.cent_y());
        let half_x = T::from_f32(self.size_x().to_f32() * (scale * 0.5));
        let half_y = T::from_f32(self.size_y().to_f32() * (scale * 0.5));
        self.xmin = cx - half_x;
        self.xmax = cx + half_x;
        self.ymin = cy - half_y;
        self.ymax = cy + half_y;
    }
    /// Clamp a point into the rect; returns whether it changed.
    pub fn clamp_pt_v(&self, xy: &mut [T; 2]) -> bool {
        let mut changed = false;
        if xy[0] < self.xmin { xy[0] = self.xmin; changed = true; }
        if xy[0] > self.xmax { xy[0] = self.xmax; changed = true; }
        if xy[1] < self.ymin { xy[1] = self.ymin; changed = true; }
        if xy[1] > self.ymax { xy[1] = self.ymax; changed = true; }
        changed
    }
    /// Move self inside `bounds` (size preserved); returns (changed, offset).
    pub fn clamp(&mut self, bounds: &Rect<T>) -> (bool, [T; 2]) {
        let mut changed = false;
        let mut offset = [T::ZERO, T::ZERO];
        if self.xmax > bounds.xmax {
            let ofs = bounds.xmax - self.xmax;
            self.xmin = self.xmin + ofs;
            self.xmax = self.xmax + ofs;
            offset[0] = offset[0] + ofs;
            changed = true;
        }
        if self.xmin < bounds.xmin {
            let ofs = bounds.xmin - self.xmin;
            self.xmin = self.xmin + ofs;
            self.xmax = self.xmax + ofs;
            offset[0] = offset[0] + ofs;
            changed = true;
        }
        if self.ymin < bounds.ymin {
            let ofs = bounds.ymin - self.ymin;
            self.ymin = self.ymin + ofs;
            self.ymax = self.ymax + ofs;
            offset[1] = offset[1] + ofs;
            changed = true;
        }
        if self.ymax > bounds.ymax {
            let ofs = bounds.ymax - self.ymax;
            self.ymin = self.ymin + ofs;
            self.ymax = self.ymax + ofs;
            offset[1] = offset[1] + ofs;
            changed = true;
        }
        (changed, offset)
    }
    /// Intersection rect, or None (upstream also zeroes dest on failure).
    pub fn isect(&self, other: &Rect<T>) -> Option<Rect<T>> {
        let rect = Rect {
            xmin: self.xmin.max(other.xmin),
            xmax: self.xmax.min(other.xmax),
            ymin: self.ymin.max(other.ymin),
            ymax: self.ymax.min(other.ymax),
        };
        if rect.xmax >= rect.xmin && rect.ymax >= rect.ymin {
            Some(rect)
        } else {
            None
        }
    }
    pub fn isect_rect_x(&self, other: &Rect<T>) -> Option<[T; 2]> {
        let (lo, hi) = (self.xmin.max(other.xmin), self.xmax.min(other.xmax));
        if hi >= lo { Some([lo, hi]) } else { None }
    }
    pub fn isect_rect_y(&self, other: &Rect<T>) -> Option<[T; 2]> {
        let (lo, hi) = (self.ymin.max(other.ymin), self.ymax.min(other.ymax));
        if hi >= lo { Some([lo, hi]) } else { None }
    }
}

impl Rcti {
    pub fn init_minmax() -> Self {
        Self { xmin: i32::MAX, xmax: i32::MIN, ymin: i32::MAX, ymax: i32::MIN }
    }
    pub fn compare(&self, other: &Rcti) -> bool { self == other }
    /// Round origin and size (BLI_rcti_rctf_copy).
    pub fn from_rctf(src: &Rctf) -> Self {
        let xmin = (src.xmin + 0.5).floor() as i32;
        let ymin = (src.ymin + 0.5).floor() as i32;
        Self {
            xmin,
            xmax: xmin + (src.size_x() + 0.5).floor() as i32,
            ymin,
            ymax: ymin + (src.size_y() + 0.5).floor() as i32,
        }
    }
    pub fn from_rctf_floor(src: &Rctf) -> Self {
        Self {
            xmin: src.xmin.floor() as i32,
            xmax: src.xmax.floor() as i32,
            ymin: src.ymin.floor() as i32,
            ymax: src.ymax.floor() as i32,
        }
    }
    pub fn from_rctf_round(src: &Rctf) -> Self {
        Self {
            xmin: (src.xmin + 0.5).floor() as i32,
            xmax: (src.xmax + 0.5).floor() as i32,
            ymin: (src.ymin + 0.5).floor() as i32,
            ymax: (src.ymax + 0.5).floor() as i32,
        }
    }
    pub fn print(&self, label: &str) {
        println!("{label}: xmin {}, xmax {}, ymin {}, ymax {} ({}x{})",
                 self.xmin, self.xmax, self.ymin, self.ymax,
                 self.size_x(), self.size_y());
    }
}

impl Rctf {
    pub fn init_minmax() -> Self {
        Self { xmin: f32::MAX, xmax: -f32::MAX, ymin: f32::MAX, ymax: -f32::MAX }
    }
    pub fn compare(&self, other: &Rctf, limit: f32) -> bool {
        (self.xmin - other.xmin).abs() <= limit
            && (self.xmax - other.xmax).abs() <= limit
            && (self.ymin - other.ymin).abs() <= limit
            && (self.ymax - other.ymax).abs() <= limit
    }
    pub fn from_rcti(src: &Rcti) -> Self {
        Self {
            xmin: src.xmin as f32,
            xmax: src.xmax as f32,
            ymin: src.ymin as f32,
            ymax: src.ymax as f32,
        }
    }
    pub fn print(&self, label: &str) {
        println!("{label}: xmin {:.8}, xmax {:.8}, ymin {:.8}, ymax {:.8} ({:.12}x{:.12})",
                 self.xmin, self.xmax, self.ymin, self.ymax,
                 self.size_x(), self.size_y());
    }
    /// Map a point from `src` rect coordinates into `dst` (self).
    pub fn transform_pt_v(&self, src: &Rctf, xy_src: [f32; 2]) -> [f32; 2] {
        [
            self.xmin + self.size_x() * ((xy_src[0] - src.xmin) / src.size_x()),
            self.ymin + self.size_y() * ((xy_src[1] - src.ymin) / src.size_y()),
        ]
    }
    /// Column-major 4x4 mapping dst (self) space to src, pivot at min corner,
    /// with the 2D axes placed at rows/cols x and y.
    pub fn transform_calc_m4_pivot_min_ex(&self, src: &Rctf, x: usize, y: usize)
        -> [[f32; 4]; 4] {
        debug_assert!(x < 3 && y < 3);
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        m[x][x] = src.size_x() / self.size_x();
        m[y][y] = src.size_y() / self.size_y();
        m[3][x] = (src.xmin - self.xmin) * m[x][x];
        m[3][y] = (src.ymin - self.ymin) * m[y][y];
        m
    }
    pub fn transform_calc_m4_pivot_min(&self, src: &Rctf) -> [[f32; 4]; 4] {
        self.transform_calc_m4_pivot_min_ex(src, 0, 1)
    }
    pub fn transform_calc_m3_pivot_min(&self, src: &Rctf) -> [[f32; 3]; 3] {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 { m[i][i] = 1.0; }
        m[0][0] = src.size_x() / self.size_x();
        m[1][1] = src.size_y() / self.size_y();
        m[2][0] = (src.xmin - self.xmin) * m[0][0];
        m[2][1] = (src.ymin - self.ymin) * m[1][1];
        m
    }
    /// Pad in Y so padding/size ratio matches screen-space ratio.
    pub fn pad_y(&mut self, boundary_size: f32, pad_min: f32, pad_max: f32) {
        debug_assert!(pad_max >= 0.0 && pad_min >= 0.0 && boundary_size > 0.0);
        let total_pad = pad_max + pad_min;
        if total_pad == 0.0 {
            return;
        }
        let local_pad = self.size_y() / (boundary_size - total_pad);
        self.ymax += local_pad * pad_max;
        self.ymin -= local_pad * pad_min;
    }
    pub fn interp(a: &Rctf, b: &Rctf, fac: f32) -> Rctf {
        let ifac = 1.0 - fac;
        Rctf {
            xmin: a.xmin * ifac + b.xmin * fac,
            xmax: a.xmax * ifac + b.xmax * fac,
            ymin: a.ymin * ifac + b.ymin * fac,
            ymax: a.ymax * ifac + b.ymax * fac,
        }
    }
    /// Smallest rect containing self rotated by `angle` about its centre.
    pub fn rotate_expand(&self, angle: f32) -> Rctf {
        let (sin_a, cos_a) = angle.sin_cos();
        let cent = [self.cent_x(), self.cent_y()];
        let corner = [self.xmax - cent[0], self.ymax - cent[1]];
        let rotate = |v: [f32; 2]| [cos_a * v[0] + sin_a * v[1],
                                    sin_a * v[0] - cos_a * v[1]];
        let r1 = rotate(corner);
        let r2 = rotate([corner[0], -corner[1]]);
        let max = [r1[0].abs().max(r2[0].abs()), r1[1].abs().max(r2[1].abs())];
        Rctf {
            xmin: cent[0] - max[0],
            xmax: cent[0] + max[0],
            ymin: cent[1] - max[1],
            ymax: cent[1] + max[1],
        }
    }
    pub fn rotate_expand_around(&self, pivot: [f32; 2], angle: f32) -> Rctf {
        let cent = [self.cent_x() - pivot[0], self.cent_y() - pivot[1]];
        let (sin_a, cos_a) = angle.sin_cos();
        let cent_rot = [cent[0] * cos_a - cent[1] * sin_a,
                        cent[0] * sin_a + cent[1] * cos_a];
        let mut dst = self.rotate_expand(angle);
        dst.translate(cent_rot[0] - cent[0], cent_rot[1] - cent[1]);
        dst
    }
    /// Clamp segment endpoints to the rect; false if it misses entirely.
    /// Mirrors upstream's edge-intersection walk.
    pub fn clamp_segment(&self, s1: &mut [f32; 2], s2: &mut [f32; 2]) -> bool {
        fn seg_isect_point(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2])
            -> Option<[f32; 2]> {
            let div = (b[0] - a[0]) * (d[1] - c[1]) - (b[1] - a[1]) * (d[0] - c[0]);
            if div == 0.0 {
                return None;
            }
            let lambda = ((a[1] - c[1]) * (d[0] - c[0])
                - (a[0] - c[0]) * (d[1] - c[1])) / div;
            let mu = ((a[1] - c[1]) * (b[0] - a[0])
                - (a[0] - c[0]) * (b[1] - a[1])) / div;
            if (0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu) {
                Some([a[0] + lambda * (b[0] - a[0]), a[1] + lambda * (b[1] - a[1])])
            } else {
                None
            }
        }
        let p1_inside = self.isect_pt_v(*s1);
        let p2_inside = self.isect_pt_v(*s2);
        if p1_inside && p2_inside {
            return true;
        }
        let lines = [
            [[self.xmin, self.ymax], [self.xmax, self.ymax]],
            [[self.xmin, self.ymin], [self.xmax, self.ymin]],
            [[self.xmin, self.ymin], [self.xmin, self.ymax]],
            [[self.xmax, self.ymin], [self.xmax, self.ymax]],
        ];
        if p1_inside {
            for line in lines {
                if let Some(p) = seg_isect_point(*s1, *s2, line[0], line[1]) {
                    *s2 = p;
                }
            }
            return true;
        }
        if p2_inside {
            for line in lines {
                if let Some(p) = seg_isect_point(*s1, *s2, line[0], line[1]) {
                    *s1 = p;
                }
            }
            return true;
        }
        for line in lines {
            match seg_isect_point(*s1, *s2, line[0], line[1]) {
                Some(p) => *s1 = p,
                None => return false,
            }
        }
        for line in lines {
            match seg_isect_point(*s2, *s1, line[0], line[1]) {
                Some(p) => *s2 = p,
                None => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let mut r = Rcti::new(10, 0, 5, -5);
        assert_eq!(r, Rcti { xmin: 0, xmax: 10, ymin: -5, ymax: 5 });
        assert!(!r.is_empty());
        assert!(r.isect_pt(10, 5));
        assert_eq!(r.length_x(13), 3);
        assert_eq!(r.cent_x(), 5);
        r.pad(1, 2);
        assert_eq!(r, Rcti { xmin: -1, xmax: 11, ymin: -7, ymax: 7 });
        let other = Rcti::new(5, 20, 0, 3);
        assert_eq!(r.isect(&other), Some(Rcti { xmin: 5, xmax: 11, ymin: 0, ymax: 3 }));
        assert!(r.isect_segment([-5, 0], [20, 0]));
        assert!(!r.isect_segment([-5, 20], [20, 20]));
        assert!(r.isect_circle([13.0, 0.0], 2.0));
    }
    #[test]
    fn float_ops() {
        let a = Rctf::new(0.0, 2.0, 0.0, 2.0);
        let b = Rctf::new(2.0, 4.0, 2.0, 4.0);
        assert_eq!(Rctf::interp(&a, &b, 0.5), Rctf::new(1.0, 3.0, 1.0, 3.0));
        assert_eq!(a.transform_pt_v(&b, [3.0, 3.0]), [1.0, 1.0]);
        let rotated = a.rotate_expand(std::f32::consts::FRAC_PI_2);
        assert!(rotated.compare(&a, 1e-5));
        let mut s1 = [-1.0, 1.0];
        let mut s2 = [1.0, 1.0];
        assert!(a.clamp_segment(&mut s1, &mut s2));
        assert_eq!(s1, [0.0, 1.0]);
        assert_eq!(Rcti::from_rctf(&Rctf::new(0.4, 2.6, 0.0, 1.0)),
                   Rcti { xmin: 0, xmax: 2, ymin: 0, ymax: 1 });
    }
}
