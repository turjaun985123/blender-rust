//! Per-vertex curvature data and the estimators that fill it.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/Curvature.h";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written";
pub type Vec3 = [f64; 3];
/// Principal / radial curvature at one vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvatureInfo {
    pub k1: f64, pub k2: f64, pub e1: Vec3, pub e2: Vec3,
    pub kr: f64, pub dkr: f64, pub er: Vec3,
}
impl CurvatureInfo {
    pub fn new() -> Self { Self::default() }
    /// Linear interpolation between two samples at parameter `t`.
    pub fn interpolate(a: &Self, b: &Self, t: f64) -> Self {
        let l = |x: f64, y: f64| x + t * (y - x);
        let lv = |x: Vec3, y: Vec3| [l(x[0], y[0]), l(x[1], y[1]), l(x[2], y[2])];
        Self { k1: l(a.k1, b.k1), k2: l(a.k2, b.k2), e1: lv(a.e1, b.e1), e2: lv(a.e2, b.e2),
            kr: l(a.kr, b.kr), dkr: l(a.dkr, b.dkr), er: lv(a.er, b.er) }
    }
    pub fn mean(&self) -> f64 { 0.5 * (self.k1 + self.k2) }
    pub fn gaussian(&self) -> f64 { self.k1 * self.k2 }
}
/// Curvature samples owned by one face (one per corner upstream).
#[derive(Clone, Debug, Default)]
pub struct FaceCurvatureInfo { pub vec_curvature_info: Vec<CurvatureInfo> }
/// Neighbourhood description consumed by the estimators (stand-in vertex).
#[derive(Clone, Debug, Default)]
pub struct VertexNeighbourhood {
    pub position: Vec3,
    /// (neighbour position, opposite-angle cotangents of the two incident
    /// triangles, triangle area share) per incident edge.
    pub ring: Vec<(Vec3, f64, f64, f64)>,
    /// Incident face corner angles and the mixed Voronoi area.
    pub corner_angles: Vec<f64>,
    pub mixed_area: f64,
}
/// Accumulated normal-cycle tensor (symmetric 3x3 stored by rows).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NormalCycle { pub tensor: [[f64; 3]; 3], pub area: f64 }
impl NormalCycle {
    pub fn add_outer(&mut self, v: Vec3, weight: f64) {
        for i in 0..3 { for j in 0..3 { self.tensor[i][j] += weight * v[i] * v[j]; } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interpolation_midpoint() {
        let a = CurvatureInfo { k1: 0.0, k2: 2.0, e1: [0.0; 3], ..Default::default() };
        let b = CurvatureInfo { k1: 4.0, k2: 6.0, e1: [2.0, 0.0, 0.0], ..Default::default() };
        let m = CurvatureInfo::interpolate(&a, &b, 0.5);
        assert_eq!((m.k1, m.k2, m.e1), (2.0, 4.0, [1.0, 0.0, 0.0]));
        assert_eq!((m.mean(), m.gaussian()), (3.0, 8.0));
    }
}
