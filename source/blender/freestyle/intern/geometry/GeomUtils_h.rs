//! GeomUtils.h: declarations + distPointSegment template over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GeomUtils.h";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written";
pub const M_EPSILON: f64 = 0.00000001;
pub const FUNCTIONS: &[&str] = &["distPointSegment","intersect2dSeg2dSeg","intersect2dLine2dLine",
  "intersect2dSeg2dSegParametric","intersect2dSeg2dArea","include2dSeg2dArea","overlapTriangleBox",
  "intersectRayTriangle","intersectRayPlane","intersectRayBBox","includePointTriangle",
  "transformVertex","transformVertices","rotateVector","fromWorldToImage","fromWorldToCamera",
  "fromCameraToRetina","fromRetinaToImage","fromImageToRetina","fromRetinaToCamera","fromCameraToWorld"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IntersectionTest { DontIntersect = 0, DoIntersect = 1, Colinear = 2, Coincident = 3 }
impl IntersectionTest {
    pub fn name(&self) -> &'static str { match self {
        Self::DontIntersect => "DONT_INTERSECT", Self::DoIntersect => "DO_INTERSECT",
        Self::Colinear => "COLINEAR", Self::Coincident => "COINCIDENT" } }
}
fn sub<const N: usize>(a: [f64; N], b: [f64; N]) -> [f64; N] {
    let mut r = [0.0; N]; for i in 0..N { r[i] = a[i] - b[i]; } r }
fn dot<const N: usize>(a: [f64; N], b: [f64; N]) -> f64 { (0..N).map(|i| a[i] * b[i]).sum() }
/// Distance from point P to segment AB (templated upstream).
pub fn dist_point_segment<const N: usize>(p: [f64; N], a: [f64; N], b: [f64; N]) -> f64 {
    let ab = sub(b, a); let ap = sub(p, a); let bp = sub(p, b);
    let c1 = dot(ab, ap);
    if c1 <= 0.0 { return dot(ap, ap).sqrt(); }
    let c2 = dot(ab, ab);
    if c2 <= c1 { return dot(bp, bp).sqrt(); }
    let t = c1 / c2;
    let mut pb = [0.0; N]; for i in 0..N { pb[i] = a[i] + t * ab[i]; }
    let d = sub(p, pb); dot(d, d).sqrt() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(FUNCTIONS.len(), 21);
        assert_eq!(IntersectionTest::Colinear as i32, 2);
        assert_eq!(dist_point_segment([0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]), 1.0);
        assert_eq!(dist_point_segment([-2.0, 0.0], [-1.0, 0.0], [1.0, 0.0]), 1.0);
        assert_eq!(dist_point_segment([2.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0]), 1.0); } }
