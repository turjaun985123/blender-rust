//! Grid mesh primitive.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_primitive_grid.hh";
pub const ORIGINAL_LINES: u32 = 25;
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

pub fn create_grid_mesh(size_x:f32, size_y:f32, vertices_x:usize, vertices_y:usize) -> Mesh {
    let (vx,vy)=(vertices_x.max(2),vertices_y.max(2)); let mut m=Mesh::default();
    for y in 0..vy { for x in 0..vx {
        m.positions.push([(x as f32/(vx-1) as f32-0.5)*size_x,(y as f32/(vy-1) as f32-0.5)*size_y,0.0]); } }
    for y in 0..vy-1 { for x in 0..vx-1 { let a=y*vx+x;
        m.faces.push(vec![a,a+1,a+vx+1,a+vx]);
        m.edges.push([a,a+1]); m.edges.push([a,a+vx]); } }
    for x in 0..vx-1 { m.edges.push([(vy-1)*vx+x,(vy-1)*vx+x+1]); }
    for y in 0..vy-1 { m.edges.push([y*vx+vx-1,(y+1)*vx+vx-1]); }
    m
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn grid() { let m=create_grid_mesh(2.,2.,3,3);
        assert_eq!(m.positions.len(),9); assert_eq!(m.faces.len(),4); }
}
