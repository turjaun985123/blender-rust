//! Bezier.h: cubic Bezier segment/curve declarations over Vec2d stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Bezier.h";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";
pub const DEFAULT_ERROR: f64 = 4.0;
pub const MEM_TAGS: &[&str] = &["Freestyle:BezierCurveSegment", "Freestyle:BezierCurve"];
pub type Vec2d = [f64; 2];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezierCurveSegment { pub control_polygon: Vec<Vec2d>, pub vertices: Vec<Vec2d> }
impl BezierCurveSegment {
    pub fn new() -> Self { Self::default() }
    pub fn size(&self) -> usize { self.control_polygon.len() }
    pub fn vertices(&self) -> &[Vec2d] { &self.vertices }
    pub fn add_control_point(&mut self, p: Vec2d) {
        self.control_polygon.push(p); if self.control_polygon.len() == 4 { self.build(); } }
    /// 13 samples (nvertices=12) of the cubic, as in Bezier.cpp.
    pub fn build(&mut self) {
        if self.control_polygon.len() != 4 { return; }
        let p = &self.control_polygon;
        let mut c = [[0.0f64; 4]; 2];
        for a in 0..2 { c[a] = [-p[0][a] + 3.0 * p[1][a] - 3.0 * p[2][a] + p[3][a],
            3.0 * p[0][a] - 6.0 * p[1][a] + 3.0 * p[2][a],
            -3.0 * p[0][a] + 3.0 * p[1][a], p[0][a]]; }
        self.vertices.clear();
        for i in 0..=12 { let t = i as f64 / 12.0;
            self.vertices.push([c[0][3] + t * (c[0][2] + t * (c[0][1] + t * c[0][0])),
                                c[1][3] + t * (c[1][2] + t * (c[1][1] + t * c[1][0]))]); } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezierCurve { pub control_polygon: Vec<Vec2d>,
    pub segments: Vec<BezierCurveSegment>, pub current_segment: BezierCurveSegment }
impl BezierCurve {
    pub fn new() -> Self { Self::default() }
    pub fn control_polygon(&self) -> &[Vec2d] { &self.control_polygon }
    pub fn segments(&self) -> &[BezierCurveSegment] { &self.segments }
    pub fn add_control_point(&mut self, p: Vec2d) {
        self.control_polygon.push(p);
        self.current_segment.add_control_point(p);
        if self.current_segment.size() == 4 {
            let done = std::mem::take(&mut self.current_segment);
            self.segments.push(done);
            self.current_segment.add_control_point(p); } }
    /// Points constructor minus the FitCurve pass: every 4th fitted point
    /// (i%4==0, i>0) is the shared joint and is skipped upstream.
    pub fn from_fitted_points(points: &[Vec2d]) -> Self {
        let mut curve = Self::new();
        for (i, p) in points.iter().enumerate() {
            if i == 0 || i % 4 != 0 { curve.add_control_point(*p); } }
        curve }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut s = BezierCurveSegment::new();
        for p in [[0.0,0.0],[0.0,1.0],[1.0,1.0],[1.0,0.0]] { s.add_control_point(p); }
        assert_eq!(s.vertices().len(), 13);
        assert_eq!(s.vertices()[0], [0.0, 0.0]); assert_eq!(s.vertices()[12], [1.0, 0.0]);
        assert!((s.vertices()[6][0] - 0.5).abs() < 1e-12);
        assert!((s.vertices()[6][1] - 0.75).abs() < 1e-12);
        let c = BezierCurve::from_fitted_points(&[[0.0,0.0],[0.0,1.0],[1.0,1.0],[1.0,0.0],
            [1.0,0.0],[2.0,1.0],[3.0,1.0],[3.0,0.0]]);
        assert_eq!(c.segments().len(), 2); assert_eq!(DEFAULT_ERROR, 4.0); } }
