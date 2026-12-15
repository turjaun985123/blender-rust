//! normal_cycle.h: NormalCycle curvature tensor accumulation (OGF).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/normal_cycle.h";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:OGF:NormalCycle";
pub type Vec3r = [f64; 3];
pub fn ogf_swap<T>(x: &mut T, y: &mut T) { std::mem::swap(x, y); }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalCycle { pub axis: [Vec3r; 3], pub eigen_value: [f64; 3],
    pub m: [f64; 6], pub i: [usize; 3] }
impl Default for NormalCycle {
    fn default() -> Self { Self { axis: [[0.0; 3]; 3], eigen_value: [0.0; 3],
        m: [0.0; 6], i: [0, 1, 2] } } }
impl NormalCycle {
    pub fn new() -> Self { Self::default() }
    pub fn begin(&mut self) { self.m = [0.0; 6]; }
    /// Edge must be pre-clipped by the neighborhood upstream.
    pub fn accumulate_dihedral_angle(&mut self, edge: Vec3r, angle: f64, neigh_area: f64) {
        let norm = (edge[0]*edge[0] + edge[1]*edge[1] + edge[2]*edge[2]).sqrt();
        let s = angle * neigh_area / norm;
        self.m[0] += s * edge[0] * edge[0];
        self.m[1] += s * edge[0] * edge[1];
        self.m[2] += s * edge[1] * edge[1];
        self.m[3] += s * edge[0] * edge[2];
        self.m[4] += s * edge[1] * edge[2];
        self.m[5] += s * edge[2] * edge[2]; }
    pub fn eigen_vector(&self, i: usize) -> Vec3r { self.axis[self.i[i]] }
    pub fn eigen_value_at(&self, i: usize) -> f64 { self.eigen_value[self.i[i]] }
    pub fn n_vec(&self) -> Vec3r { self.eigen_vector(2) }
    pub fn kmax_vec(&self) -> Vec3r { self.eigen_vector(1) }
    pub fn kmin_vec(&self) -> Vec3r { self.eigen_vector(0) }
    pub fn n(&self) -> f64 { self.eigen_value_at(2) }
    pub fn kmax(&self) -> f64 { self.eigen_value_at(1) }
    pub fn kmin(&self) -> f64 { self.eigen_value_at(0) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut nc = NormalCycle::new(); nc.begin();
        nc.accumulate_dihedral_angle([1.0, 0.0, 0.0], 2.0, 1.0);
        assert_eq!(nc.m, [2.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        nc.accumulate_dihedral_angle([0.0, 2.0, 0.0], 1.0, 1.0);
        assert_eq!(nc.m[2], 2.0);
        let (mut a, mut b) = (1, 2); ogf_swap(&mut a, &mut b);
        assert_eq!((a, b), (2, 1)); } }
