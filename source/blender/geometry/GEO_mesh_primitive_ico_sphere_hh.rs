//! Ico-sphere mesh primitive.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_primitive_ico_sphere.hh";
pub const ORIGINAL_LINES: u32 = 22;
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

pub fn create_ico_sphere_mesh(radius:f32, subdivisions:usize) -> Mesh {
    let t=(1.0+5.0f32.sqrt())/2.0;
    let mut pos:Vec<Vec3>=[[-1.,t,0.],[1.,t,0.],[-1.,-t,0.],[1.,-t,0.],[0.,-1.,t],[0.,1.,t],
        [0.,-1.,-t],[0.,1.,-t],[t,0.,-1.],[t,0.,1.],[-t,0.,-1.],[-t,0.,1.]]
        .iter().map(|p| scale(normalize(*p),radius)).collect();
    let mut faces:Vec<Vec<usize>>=vec![vec![0,11,5],vec![0,5,1],vec![0,1,7],vec![0,7,10],vec![0,10,11],
        vec![1,5,9],vec![5,11,4],vec![11,10,2],vec![10,7,6],vec![7,1,8],vec![3,9,4],vec![3,4,2],
        vec![3,2,6],vec![3,6,8],vec![3,8,9],vec![4,9,5],vec![2,4,11],vec![6,2,10],vec![8,6,7],vec![9,8,1]];
    for _ in 0..subdivisions { let mut cache=std::collections::HashMap::new(); let mut new_faces=Vec::new();
        for f in &faces { let mut mids=[0;3];
            for (k,(a,b)) in [(f[0],f[1]),(f[1],f[2]),(f[2],f[0])].into_iter().enumerate() {
                let key=(a.min(b),a.max(b));
                mids[k]=*cache.entry(key).or_insert_with(|| {
                    pos.push(scale(normalize(lerp(pos[a],pos[b],0.5)),radius)); pos.len()-1 }); }
            new_faces.extend([vec![f[0],mids[0],mids[2]],vec![f[1],mids[1],mids[0]],
                vec![f[2],mids[2],mids[1]],vec![mids[0],mids[1],mids[2]]]); }
        faces=new_faces; }
    let mut edges:Vec<[usize;2]>=faces.iter().flat_map(|f| (0..3).map(move |i| {
        let (a,b)=(f[i],f[(i+1)%3]); [a.min(b),a.max(b)] })).collect();
    edges.sort(); edges.dedup();
    Mesh{positions:pos,edges,faces}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn counts() { let m=create_ico_sphere_mesh(1.,1);
        assert_eq!(m.faces.len(),80); assert!(m.positions.iter().all(|p| (length(*p)-1.).abs()<1e-5)); }
}
