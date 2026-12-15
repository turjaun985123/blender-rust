//! Bezier.cpp: segment sampling (12 steps) and curve assembly logic.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Bezier.cpp";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";
pub const N_VERTICES: usize = 12;
pub type Vec2d = [f64; 2];
/// Cubic coefficients [t^3, t^2, t, const] per axis from 4 control points.
pub fn cubic_coefficients(p: &[Vec2d; 4]) -> [[f64; 4]; 2] {
    let mut c = [[0.0; 4]; 2];
    for a in 0..2 { c[a] = [-p[0][a] + 3.0 * p[1][a] - 3.0 * p[2][a] + p[3][a],
        3.0 * p[0][a] - 6.0 * p[1][a] + 3.0 * p[2][a],
        -3.0 * p[0][a] + 3.0 * p[1][a], p[0][a]]; }
    c }
pub fn eval_cubic(c: &[[f64; 4]; 2], t: f64) -> Vec2d {
    [c[0][3] + t * (c[0][2] + t * (c[0][1] + t * c[0][0])),
     c[1][3] + t * (c[1][2] + t * (c[1][1] + t * c[1][0]))] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezierCurveSegment { pub control_polygon: Vec<Vec2d>, pub vertices: Vec<Vec2d> }
impl BezierCurveSegment {
    pub fn add_control_point(&mut self, p: Vec2d) {
        self.control_polygon.push(p); if self.control_polygon.len() == 4 { self.build(); } }
    pub fn build(&mut self) {
        if self.control_polygon.len() != 4 { return; }
        let p: [Vec2d; 4] = [self.control_polygon[0], self.control_polygon[1],
                              self.control_polygon[2], self.control_polygon[3]];
        let c = cubic_coefficients(&p);
        self.vertices = (0..=N_VERTICES).map(|i| eval_cubic(&c, i as f64 / N_VERTICES as f64)).collect(); }
    pub fn size(&self) -> usize { self.control_polygon.len() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezierCurve { pub control_polygon: Vec<Vec2d>,
    pub segments: Vec<BezierCurveSegment>, pub current: BezierCurveSegment }
impl BezierCurve {
    pub fn new() -> Self { Self::default() }
    pub fn add_control_point(&mut self, p: Vec2d) {
        self.control_polygon.push(p); self.current.add_control_point(p);
        if self.current.size() == 4 {
            self.segments.push(std::mem::take(&mut self.current));
            self.current.add_control_point(p); } }
    /// Fitted-points constructor: skip shared joints (i>0, i%4==0).
    pub fn from_fitted_points(points: &[Vec2d]) -> Self { let mut c = Self::new();
        for (i, p) in points.iter().enumerate() {
            if i == 0 || i % 4 != 0 { c.add_control_point(*p); } } c }
    pub fn all_vertices(&self) -> Vec<Vec2d> {
        self.segments.iter().flat_map(|s| s.vertices.iter().copied()).collect() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let p = [[0.0,0.0],[1.0,2.0],[3.0,2.0],[4.0,0.0]];
        let c = cubic_coefficients(&p);
        assert_eq!(eval_cubic(&c, 0.0), [0.0, 0.0]); assert_eq!(eval_cubic(&c, 1.0), [4.0, 0.0]);
        assert_eq!(eval_cubic(&c, 0.5), [2.0, 1.5]);
        let mut s = BezierCurveSegment::default();
        s.add_control_point(p[0]); s.build(); assert!(s.vertices.is_empty());
        for q in &p[1..] { s.add_control_point(*q); }
        assert_eq!(s.vertices.len(), 13); assert_eq!(s.vertices[6], [2.0, 1.5]); } }
