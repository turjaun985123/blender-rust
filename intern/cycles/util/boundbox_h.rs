//! Rust port of upstream Blender file `intern/cycles/util/boundbox.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/boundbox.h";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written";

//! 3D and 2D axis-aligned bounding boxes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    fn map(self, f: impl Fn(f32) -> f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Float3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self;
    fn mul(self, s: f32) -> Self { self.map(|v| v * s) } }
/// Component min with NaN in `a` ignored, matching upstream argument order.
pub fn fmin3(a: Float3, b: Float3) -> Float3 {
    Float3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}
pub fn fmax3(a: Float3, b: Float3) -> Float3 {
    Float3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}
/// 3x4 transform stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32;4], pub y: [f32;4], pub z: [f32;4] }
pub fn transform_point(t: &Transform, p: Float3) -> Float3 {
    let dot = |r: [f32;4]| r[0]*p.x + r[1]*p.y + r[2]*p.z + r[3];
    Float3::new(dot(t.x), dot(t.y), dot(t.z))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn from_point(pt: Float3) -> Self { Self { min: pt, max: pt } }
    pub fn new(min: Float3, max: Float3) -> Self { Self { min, max } }
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(-f32::MAX, -f32::MAX, -f32::MAX) }
    }
    pub fn grow(&mut self, pt: Float3) {
        self.min = fmin3(pt, self.min);
        self.max = fmax3(pt, self.max);
    }
    pub fn grow_border(&mut self, pt: Float3, border: f32) {
        let s = Float3::new(border, border, border);
        self.min = fmin3(pt - s, self.min);
        self.max = fmax3(pt + s, self.max);
    }
    pub fn grow_box(&mut self, b: &BoundBox) {
        self.min = fmin3(b.min, self.min);
        self.max = fmax3(b.max, self.max);
    }
    pub fn grow_safe(&mut self, pt: Float3) { if pt.is_finite() { self.grow(pt); } }
    pub fn grow_safe_border(&mut self, pt: Float3, border: f32) {
        if pt.is_finite() && border.is_finite() { self.grow_border(pt, border); }
    }
    pub fn grow_safe_box(&mut self, b: &BoundBox) {
        if b.min.is_finite() { self.min = fmin3(b.min, self.min); }
        if b.max.is_finite() { self.max = fmax3(b.max, self.max); }
    }
    pub fn intersect(&mut self, b: &BoundBox) {
        self.min = fmax3(self.min, b.min);
        self.max = fmin3(self.max, b.max);
    }
    pub fn safe_area(&self) -> f32 {
        if !(self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z) {
            return 0.0;
        }
        self.area()
    }
    pub fn area(&self) -> f32 { self.half_area() * 2.0 }
    pub fn half_area(&self) -> f32 {
        let d = self.max - self.min;
        d.x * d.z + d.y * d.z + d.x * d.y
    }
    pub fn center(&self) -> Float3 { (self.min + self.max) * 0.5 }
    pub fn center2(&self) -> Float3 { self.min + self.max }
    pub fn size(&self) -> Float3 { self.max - self.min }
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z
            && self.min.is_finite() && self.max.is_finite()
    }
    pub fn transformed(&self, tfm: &Transform) -> BoundBox {
        let mut result = BoundBox::empty();
        if !self.valid() { return result; }
        for i in 0..8 {
            let p = Float3::new(
                if i & 1 != 0 { self.min.x } else { self.max.x },
                if i & 2 != 0 { self.min.y } else { self.max.y },
                if i & 4 != 0 { self.min.z } else { self.max.z });
            result.grow(transform_point(tfm, p));
        }
        result
    }
    pub fn intersects(&self, other: &BoundBox) -> bool {
        let cd = self.center() - other.center();
        let ts = (self.size() + other.size()) * 0.5;
        cd.x.abs() <= ts.x && cd.y.abs() <= ts.y && cd.z.abs() <= ts.z
    }
}
pub fn merge_point(b: &BoundBox, pt: Float3) -> BoundBox {
    BoundBox::new(fmin3(b.min, pt), fmax3(b.max, pt))
}
pub fn merge(a: &BoundBox, b: &BoundBox) -> BoundBox {
    BoundBox::new(fmin3(a.min, b.min), fmax3(a.max, b.max))
}
pub fn merge4(a: &BoundBox, b: &BoundBox, c: &BoundBox, d: &BoundBox) -> BoundBox {
    merge(&merge(a, b), &merge(c, d))
}
pub fn intersect(a: &BoundBox, b: &BoundBox) -> BoundBox {
    BoundBox::new(fmax3(a.min, b.min), fmin3(a.max, b.max))
}
pub fn intersect3(a: &BoundBox, b: &BoundBox, c: &BoundBox) -> BoundBox {
    intersect(a, &intersect(b, c))
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundBox2D { pub left: f32, pub right: f32, pub bottom: f32, pub top: f32 }
impl BoundBox2D {
    pub fn from_radius(r: Float2) -> Self {
        Self { left: -r.x, right: r.x, bottom: -r.y, top: r.y }
    }
    pub fn full() -> Self { Self { left: 0.0, right: 1.0, bottom: 0.0, top: 1.0 } }
    pub fn width(&self) -> f32 { self.right - self.left }
    pub fn height(&self) -> f32 { self.top - self.bottom }
    pub fn is_empty(&self) -> bool { self.width() == 0.0 && self.height() == 0.0 }
    pub fn subset(&self, o: &BoundBox2D) -> BoundBox2D {
        BoundBox2D {
            left: self.left + o.left * self.width(),
            right: self.left + o.right * self.width(),
            bottom: self.bottom + o.bottom * self.height(),
            top: self.bottom + o.top * self.height(),
        }
    }
    pub fn make_relative_to(&self, o: &BoundBox2D) -> BoundBox2D {
        BoundBox2D {
            left: (self.left - o.left) / o.width(),
            right: (self.right - o.left) / o.width(),
            bottom: (self.bottom - o.bottom) / o.height(),
            top: (self.top - o.bottom) / o.height(),
        }
    }
    pub fn clamp(&self, mn: f32, mx: f32) -> BoundBox2D {
        BoundBox2D { left: self.left.clamp(mn, mx), right: self.right.clamp(mn, mx),
                      bottom: self.bottom.clamp(mn, mx), top: self.top.clamp(mn, mx) }
    }
    pub fn offset(&self, o: Float2) -> BoundBox2D {
        BoundBox2D { left: self.left + o.x, right: self.right + o.x,
                     bottom: self.bottom + o.y, top: self.top + o.y }
    }
}
impl std::ops::Mul<f32> for BoundBox2D {
    type Output = Self;
    fn mul(self, f: f32) -> Self {
        Self { left: self.left*f, right: self.right*f, bottom: self.bottom*f, top: self.top*f }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn grow_and_area() {
        let mut b = BoundBox::empty();
        assert!(!b.valid() && b.safe_area() == 0.0);
        b.grow(Float3::new(0.0, 0.0, 0.0));
        b.grow(Float3::new(1.0, 2.0, 3.0));
        assert_eq!(b.center(), Float3::new(0.5, 1.0, 1.5));
        assert_eq!(b.area(), 22.0);
        b.grow_safe(Float3::new(f32::NAN, 0.0, 0.0));
        assert_eq!(b.max.x, 1.0);
        let full = BoundBox2D::full();
        assert_eq!(full.subset(&BoundBox2D{left:0.5,right:1.0,bottom:0.0,top:0.5}).left, 0.5);
    }
}
