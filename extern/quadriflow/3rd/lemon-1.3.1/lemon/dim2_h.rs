//! 2D points and boxes — Rust port of LEMON 1.3.1 `lemon/dim2.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/dim2.h";
pub const ORIGINAL_LINES: u32 = 726;
pub const STATUS: &str = "written-partial: Point<T>/Box<T> scalar template and stream operators specialized to f64; XMap/YMap/NormSquareMap ported over point vectors";

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// Port of `lemon::dim2::Point<T>` specialized to `f64`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point { pub x: f64, pub y: f64 }
impl Point {
    pub fn new(x: f64, y: f64) -> Self { Self { x, y } }
    pub fn size(&self) -> usize { 2 }
    pub fn norm_square(&self) -> f64 { self.x * self.x + self.y * self.y }
    pub fn norm(&self) -> f64 { self.norm_square().sqrt() }
    /// Dot product (LEMON `operator*` between points).
    pub fn dot(&self, u: Point) -> f64 { self.x * u.x + self.y * u.y }
    pub fn cross(&self, u: Point) -> f64 { self.x * u.y - self.y * u.x }
}
impl std::ops::Index<usize> for Point {
    type Output = f64;
    fn index(&self, idx: usize) -> &f64 { if idx == 0 { &self.x } else { &self.y } }
}
impl Add for Point { type Output = Point;
    fn add(self, u: Point) -> Point { Point::new(self.x + u.x, self.y + u.y) } }
impl Sub for Point { type Output = Point;
    fn sub(self, u: Point) -> Point { Point::new(self.x - u.x, self.y - u.y) } }
impl Neg for Point { type Output = Point;
    fn neg(self) -> Point { Point::new(-self.x, -self.y) } }
impl Mul<f64> for Point { type Output = Point;
    fn mul(self, u: f64) -> Point { Point::new(self.x * u, self.y * u) } }
impl Div<f64> for Point { type Output = Point;
    fn div(self, u: f64) -> Point { Point::new(self.x / u, self.y / u) } }
impl AddAssign for Point { fn add_assign(&mut self, u: Point) { *self = *self + u; } }
impl SubAssign for Point { fn sub_assign(&mut self, u: Point) { *self = *self - u; } }
impl MulAssign<f64> for Point { fn mul_assign(&mut self, u: f64) { *self = *self * u; } }
impl DivAssign<f64> for Point { fn div_assign(&mut self, u: f64) { *self = *self / u; } }

pub fn make_point(x: f64, y: f64) -> Point { Point::new(x, y) }
pub fn rot90(z: Point) -> Point { Point::new(-z.y, z.x) }
pub fn rot180(z: Point) -> Point { Point::new(-z.x, -z.y) }
pub fn rot270(z: Point) -> Point { Point::new(z.y, -z.x) }

/// Port of `lemon::dim2::Box<T>`: axis-aligned bounding box; an empty box
/// has bottom-left above/right of top-right (LEMON's convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box2 { bottom_left: Point, top_right: Point }
impl Default for Box2 { fn default() -> Self { Self::empty_box() } }
impl Box2 {
    pub fn empty_box() -> Self {
        Self { bottom_left: Point::new(f64::MAX, f64::MAX),
               top_right: Point::new(f64::MIN, f64::MIN) }
    }
    pub fn new(bottom_left: Point, top_right: Point) -> Self { Self { bottom_left, top_right } }
    pub fn from_point(p: Point) -> Self { Self::new(p, p) }
    pub fn empty(&self) -> bool {
        self.bottom_left.x > self.top_right.x || self.bottom_left.y > self.top_right.y
    }
    pub fn clear(&mut self) { *self = Self::empty_box(); }
    pub fn bottom_left(&self) -> Point { self.bottom_left }
    pub fn top_right(&self) -> Point { self.top_right }
    pub fn bottom_right(&self) -> Point { Point::new(self.top_right.x, self.bottom_left.y) }
    pub fn top_left(&self) -> Point { Point::new(self.bottom_left.x, self.top_right.y) }
    pub fn set_bottom_left(&mut self, p: Point) { self.bottom_left = p; }
    pub fn set_top_right(&mut self, p: Point) { self.top_right = p; }
    pub fn set_bottom_right(&mut self, p: Point) {
        self.top_right.x = p.x; self.bottom_left.y = p.y;
    }
    pub fn set_top_left(&mut self, p: Point) {
        self.bottom_left.x = p.x; self.top_right.y = p.y;
    }
    pub fn bottom(&self) -> f64 { self.bottom_left.y }
    pub fn top(&self) -> f64 { self.top_right.y }
    pub fn left(&self) -> f64 { self.bottom_left.x }
    pub fn right(&self) -> f64 { self.top_right.x }
    pub fn set_bottom(&mut self, t: f64) { self.bottom_left.y = t; }
    pub fn set_top(&mut self, t: f64) { self.top_right.y = t; }
    pub fn set_left(&mut self, t: f64) { self.bottom_left.x = t; }
    pub fn set_right(&mut self, t: f64) { self.top_right.x = t; }
    pub fn width(&self) -> f64 { if self.empty() { 0.0 } else { self.right() - self.left() } }
    pub fn height(&self) -> f64 { if self.empty() { 0.0 } else { self.top() - self.bottom() } }
    pub fn inside(&self, u: Point) -> bool {
        !self.empty() && u.x >= self.left() && u.x <= self.right()
            && u.y >= self.bottom() && u.y <= self.top()
    }
    pub fn add_point(&mut self, u: Point) -> &mut Self {
        if u.x < self.bottom_left.x { self.bottom_left.x = u.x; }
        if u.y < self.bottom_left.y { self.bottom_left.y = u.y; }
        if u.x > self.top_right.x { self.top_right.x = u.x; }
        if u.y > self.top_right.y { self.top_right.y = u.y; }
        self
    }
    pub fn add_box(&mut self, u: Box2) -> &mut Self {
        if !u.empty() { self.add_point(u.bottom_left); self.add_point(u.top_right); }
        self
    }
}

/// Coordinate views over a point map (`Vec<Point>`), porting
/// `XMap`/`ConstXMap`/`YMap`/`ConstYMap`/`NormSquareMap`.
pub struct XMap<'a> { pub map: &'a mut Vec<Point> }
impl XMap<'_> {
    pub fn get(&self, k: usize) -> f64 { self.map[k].x }
    pub fn set(&mut self, k: usize, v: f64) { self.map[k].x = v; }
}
pub struct ConstXMap<'a> { pub map: &'a Vec<Point> }
impl ConstXMap<'_> { pub fn get(&self, k: usize) -> f64 { self.map[k].x } }
pub struct YMap<'a> { pub map: &'a mut Vec<Point> }
impl YMap<'_> {
    pub fn get(&self, k: usize) -> f64 { self.map[k].y }
    pub fn set(&mut self, k: usize, v: f64) { self.map[k].y = v; }
}
pub struct ConstYMap<'a> { pub map: &'a Vec<Point> }
impl ConstYMap<'_> { pub fn get(&self, k: usize) -> f64 { self.map[k].y } }
pub struct NormSquareMap<'a> { pub map: &'a Vec<Point> }
impl NormSquareMap<'_> { pub fn get(&self, k: usize) -> f64 { self.map[k].norm_square() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn point_algebra() {
        let p = make_point(3.0, 4.0);
        assert_eq!(p.norm(), 5.0); assert_eq!(p.dot(make_point(1.0, 0.0)), 3.0);
        assert_eq!(rot90(p), make_point(-4.0, 3.0));
        assert_eq!(rot180(p), -p); assert_eq!(rot270(p), make_point(4.0, -3.0));
        assert_eq!((p * 2.0 - p), p);
    }
    #[test] fn box_grows() {
        let mut b = Box2::empty_box(); assert!(b.empty());
        b.add_point(make_point(1.0, 2.0)); b.add_point(make_point(-1.0, 5.0));
        assert_eq!((b.width(), b.height()), (2.0, 3.0));
        assert!(b.inside(make_point(0.0, 3.0))); assert!(!b.inside(make_point(2.0, 3.0)));
        let mut pts = vec![make_point(1.0, 2.0)];
        XMap { map: &mut pts }.set(0, 7.0);
        assert_eq!(NormSquareMap { map: &pts }.get(0), 53.0);
    }
}
