//! FitCurve.h: Schneider curve-fitting declarations over Point2 stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/FitCurve.h";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point2 { pub coordinates: [f64; 2] }
pub type Vector2 = Point2;
impl Point2 {
    pub fn new(x: f64, y: f64) -> Self { Self { coordinates: [x, y] } }
    pub fn x(&self) -> f64 { self.coordinates[0] }
    pub fn y(&self) -> f64 { self.coordinates[1] }
    pub fn add(self, o: Point2) -> Point2 { Point2::new(self.x() + o.x(), self.y() + o.y()) }
    pub fn sub(self, o: Point2) -> Point2 { Point2::new(self.x() - o.x(), self.y() - o.y()) }
    pub fn scale(self, s: f64) -> Point2 { Point2::new(self.x() * s, self.y() * s) }
    pub fn dot(self, o: Point2) -> f64 { self.x() * o.x() + self.y() * o.y() }
    pub fn squared_length(self) -> f64 { self.dot(self) }
    pub fn length(self) -> f64 { self.squared_length().sqrt() }
    pub fn normalize(self) -> Point2 { let l = self.length();
        if l == 0.0 { self } else { self.scale(1.0 / l) } }
    pub fn negate(self) -> Point2 { self.scale(-1.0) }
    pub fn distance(self, o: Point2) -> f64 { self.sub(o).length() }
}
/// Wrapper stand-in: fitted control points accumulate in `vertices`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FitCurveWrapper { pub vertices: Vec<Vector2> }
impl FitCurveWrapper {
    pub fn new() -> Self { Self::default() }
    /// DrawBezierCurve: append the n+1 control points of one segment.
    pub fn draw_bezier_curve(&mut self, n: usize, curve: &[Vector2]) {
        for i in 0..=n { if let Some(p) = curve.get(i) { self.vertices.push(*p); } } }
    pub fn clear(&mut self) { self.vertices.clear(); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let a = Point2::new(3.0, 4.0);
        assert_eq!(a.length(), 5.0); assert_eq!(a.squared_length(), 25.0);
        assert_eq!(a.dot(Point2::new(1.0, 0.0)), 3.0);
        assert!((a.normalize().length() - 1.0).abs() < 1e-12);
        assert_eq!(Point2::default().coordinates, [0.0, 0.0]);
        let mut w = FitCurveWrapper::new();
        w.draw_bezier_curve(3, &[a, a, a, a]); assert_eq!(w.vertices.len(), 4); } }
