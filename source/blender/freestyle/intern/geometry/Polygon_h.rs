//! Polygon.h: Polygon<Point> + Polygon3r over Vec3r stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Polygon.h";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:Geometry:Polygon";
pub const M_EPSILON: f64 = 0.00000001;
pub type Vec3r = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon<const N: usize> { pub vertices: Vec<[f64; N]>,
    pub min: [f64; N], pub max: [f64; N], pub id: u32,
    pub userdata: Option<u64>, pub userdata2: Option<u64> }
impl<const N: usize> Default for Polygon<N> {
    fn default() -> Self { Self { vertices: Vec::new(), min: [0.0; N], max: [0.0; N],
        id: 0, userdata: None, userdata2: None } } }
impl<const N: usize> Polygon<N> {
    pub fn new() -> Self { Self::default() }
    pub fn from_vertices(vertices: Vec<[f64; N]>) -> Self {
        let mut p = Self { vertices, ..Self::default() }; p.compute_bbox(); p }
    pub fn get_vertices(&self) -> &[[f64; N]] { &self.vertices }
    pub fn get_bbox(&self) -> ([f64; N], [f64; N]) { (self.min, self.max) }
    pub fn get_bbox_center(&self) -> [f64; N] { let mut r = [0.0; N];
        for i in 0..N { r[i] = (self.min[i] + self.max[i]) / 2.0; } r }
    pub fn get_center(&self) -> [f64; N] { let mut r = [0.0; N];
        for v in &self.vertices { for i in 0..N { r[i] += v[i]; } }
        let n = self.vertices.len() as f64;
        if n > 0.0 { for i in 0..N { r[i] /= n; } } r }
    pub fn get_id(&self) -> u32 { self.id }
    pub fn set_vertices(&mut self, vertices: Vec<[f64; N]>) {
        self.vertices = vertices; self.compute_bbox(); }
    pub fn set_id(&mut self, id: u32) { self.id = id; }
    pub fn compute_bbox(&mut self) {
        if self.vertices.is_empty() { return; }
        self.max = self.vertices[0]; self.min = self.vertices[0];
        for v in &self.vertices { for i in 0..N {
            if v[i] > self.max[i] { self.max[i] = v[i]; }
            if v[i] < self.min[i] { self.min[i] = v[i]; } } } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon3r { pub base: Polygon<3>, pub normal: Vec3r }
impl Default for Polygon3r {
    fn default() -> Self { Self { base: Polygon::new(), normal: [0.0; 3] } } }
impl Polygon3r {
    pub fn new() -> Self { Self::default() }
    pub fn from_vertices_normal(vertices: Vec<Vec3r>, normal: Vec3r) -> Self {
        Self { base: Polygon::from_vertices(vertices), normal } }
    pub fn set_normal(&mut self, n: Vec3r) { self.normal = n; }
    pub fn get_normal(&self) -> Vec3r { self.normal }
    /// Moller-Trumbore on the first three vertices; returns (t, u, v).
    pub fn ray_intersect(&self, orig: Vec3r, dir: Vec3r, epsilon: f64)
        -> Option<(f64, f64, f64)> {
        if self.base.vertices.len() < 3 { return None; }
        let (v0, v1, v2) = (self.base.vertices[0], self.base.vertices[1], self.base.vertices[2]);
        let sub = |a: Vec3r, b: Vec3r| [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
        let dot = |a: Vec3r, b: Vec3r| a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
        let cross = |a: Vec3r, b: Vec3r|
            [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
        let e1 = sub(v1, v0); let e2 = sub(v2, v0);
        let pvec = cross(dir, e2); let det = dot(e1, pvec);
        let tvec = sub(orig, v0); let qvec = cross(tvec, e1);
        let (mut u, mut v);
        if det > epsilon { u = dot(tvec, pvec);
            if u < 0.0 || u > det { return None; }
            v = dot(dir, qvec); if v < 0.0 || u + v > det { return None; } }
        else if det < -epsilon { u = dot(tvec, pvec);
            if u > 0.0 || u < det { return None; }
            v = dot(dir, qvec); if v > 0.0 || u + v < det { return None; } }
        else { return None; }
        let inv = 1.0 / det; u *= inv; v *= inv;
        Some((dot(e2, qvec) * inv, u, v)) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut p = Polygon3r::from_vertices_normal(
            vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[0.0,2.0,0.0]], [0.0,0.0,1.0]);
        assert_eq!(p.base.get_bbox(), ([0.0,0.0,0.0], [2.0,2.0,0.0]));
        assert_eq!(p.base.get_bbox_center(), [1.0, 1.0, 0.0]);
        p.set_id(9); assert_eq!(p.base.get_id(), 9);
        let hit = p.ray_intersect([0.5,0.5,1.0],[0.0,0.0,-1.0],M_EPSILON).unwrap();
        assert!((hit.0 - 1.0).abs() < 1e-12);
        assert!(p.ray_intersect([5.0,5.0,1.0],[0.0,0.0,-1.0],M_EPSILON).is_none()); } }
