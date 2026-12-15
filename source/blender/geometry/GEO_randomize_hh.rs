//! Debug randomization of element order (seeded shuffle).
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_randomize.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub type Vec2 = [f32; 2]; pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l=length(a); if l>1e-12 { scale(a,1.0/l) } else { [0.0,0.0,1.0] } }
pub fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b,a), t)) }
/// Stand-in curves: flat points plus per-curve offsets (len = curves+1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<usize>, pub cyclic: Vec<bool>, pub radius: Vec<f32> }
impl Curves {
    pub fn new(curves: Vec<Vec<Vec3>>) -> Self { let mut c=Curves::default(); c.offsets.push(0);
        for pts in curves { c.radius.extend(std::iter::repeat(0.01).take(pts.len())); c.positions.extend(pts); c.offsets.push(c.positions.len()); c.cyclic.push(false); } c }
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn range(&self, i: usize) -> std::ops::Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn curve(&self, i: usize) -> &[Vec3] { &self.positions[self.range(i)] }
}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<Vec3>, pub edges:Vec<[usize;2]>, pub faces:Vec<Vec<usize>> }
impl Mesh { pub fn verts_num(&self)->usize{self.positions.len()} pub fn edges_num(&self)->usize{self.edges.len()} pub fn faces_num(&self)->usize{self.faces.len()} }

/// Small deterministic RNG (xorshift64*) so shuffles are reproducible.
pub struct Rng(pub u64);
impl Rng { pub fn next_u64(&mut self)->u64{ let mut x=self.0; x^=x>>12; x^=x<<25; x^=x>>27;
        self.0=x; x.wrapping_mul(0x2545F4914F6CDD1D) }
    pub fn below(&mut self,n:usize)->usize{ (self.next_u64()%(n.max(1) as u64)) as usize } }
pub fn shuffled_indices(n:usize, seed:u64) -> Vec<usize> {
    let mut idx:Vec<usize>=(0..n).collect(); let mut rng=Rng(seed.max(1));
    for i in (1..n).rev() { let j=rng.below(i+1); idx.swap(i,j); } idx }
pub fn use_debug_randomization(env_value:Option<&str>) -> bool {
    matches!(env_value,Some("1")|Some("true")) }
pub fn debug_randomize_vert_order(mesh:&mut Mesh, seed:u64) {
    let order=shuffled_indices(mesh.positions.len(),seed);
    let mut new_by_old=vec![0;order.len()];
    let mut positions=vec![[0.0;3];order.len()];
    for (new,old) in order.into_iter().enumerate() { new_by_old[old]=new; positions[new]=mesh.positions[old]; }
    mesh.positions=positions;
    for e in &mut mesh.edges { *e=[new_by_old[e[0]],new_by_old[e[1]]]; }
    for f in &mut mesh.faces { for v in f.iter_mut() { *v=new_by_old[*v]; } }
}
pub fn debug_randomize_edge_order(mesh:&mut Mesh, seed:u64) {
    let order=shuffled_indices(mesh.edges.len(),seed);
    mesh.edges=order.into_iter().map(|i| mesh.edges[i]).collect(); }
pub fn debug_randomize_face_order(mesh:&mut Mesh, seed:u64) {
    let order=shuffled_indices(mesh.faces.len(),seed);
    mesh.faces=order.into_iter().map(|i| mesh.faces[i].clone()).collect(); }
pub fn debug_randomize_mesh_order(mesh:&mut Mesh, seed:u64) {
    debug_randomize_vert_order(mesh,seed);
    debug_randomize_edge_order(mesh,seed.wrapping_add(1));
    debug_randomize_face_order(mesh,seed.wrapping_add(2)); }
pub fn debug_randomize_point_order(positions:&mut Vec<Vec3>, seed:u64) {
    let order=shuffled_indices(positions.len(),seed);
    *positions=order.into_iter().map(|i| positions[i]).collect(); }
pub fn debug_randomize_curve_order(curves:&mut Curves, seed:u64) {
    let order=shuffled_indices(curves.curves_num(),seed);
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in order { out.positions.extend_from_slice(curves.curve(ci));
        out.radius.extend_from_slice(&curves.radius[curves.range(ci)]);
        out.offsets.push(out.positions.len()); out.cyclic.push(curves.cyclic[ci]); }
    *curves=out; }
#[cfg(test)] mod tests { use super::*;
    #[test] fn shuffle_is_permutation() { let mut v=shuffled_indices(20,42); v.sort();
        assert_eq!(v,(0..20).collect::<Vec<_>>()); }
}
