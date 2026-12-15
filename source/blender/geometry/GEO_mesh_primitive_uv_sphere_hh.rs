//! UV sphere mesh primitive.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_primitive_uv_sphere.hh";
pub const ORIGINAL_LINES: u32 = 38;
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

pub fn create_uv_sphere_mesh(radius:f32, segments:usize, rings:usize) -> Mesh {
    let (seg,rings)=(segments.max(3),rings.max(2)); let mut m=Mesh::default();
    m.positions.push([0.,0.,radius]); // top pole 0
    for r in 1..rings { let phi=r as f32/rings as f32*std::f32::consts::PI;
        for s in 0..seg { let theta=s as f32/seg as f32*std::f32::consts::TAU;
            m.positions.push([radius*phi.sin()*theta.cos(),radius*phi.sin()*theta.sin(),radius*phi.cos()]); } }
    let bottom=m.positions.len(); m.positions.push([0.,0.,-radius]);
    let ring_start=|r:usize| 1+(r-1)*seg;
    for s in 0..seg { let j=(s+1)%seg; m.faces.push(vec![0,ring_start(1)+j,ring_start(1)+s]); }
    for r in 1..rings-1 { for s in 0..seg { let j=(s+1)%seg;
        m.faces.push(vec![ring_start(r)+s,ring_start(r)+j,ring_start(r+1)+j,ring_start(r+1)+s]); } }
    let last=ring_start(rings-1);
    for s in 0..seg { let j=(s+1)%seg; m.faces.push(vec![bottom,last+s,last+j]); }
    let mut edges:Vec<[usize;2]>=m.faces.iter().flat_map(|f| (0..f.len()).map(move |i| {
        let (a,b)=(f[i],f[(i+1)%f.len()]); [a.min(b),a.max(b)] })).collect();
    edges.sort(); edges.dedup(); m.edges=edges; m
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn sphere() { let m=create_uv_sphere_mesh(1.,8,4);
        assert_eq!(m.positions.len(),2+3*8); assert!(m.positions.iter().all(|p| (length(*p)-1.).abs()<1e-5)); }
}
