//! Cuboid mesh primitive.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_primitive_cuboid.hh";
pub const ORIGINAL_LINES: u32 = 28;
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

pub fn create_cuboid_mesh(size:Vec3, subdivisions:[usize;3]) -> Mesh {
    let (sx,sy,sz)=(subdivisions[0].max(1),subdivisions[1].max(1),subdivisions[2].max(1));
    // Build via 6 grids; duplicate seam verts are merged by exact position.
    let mut positions:Vec<Vec3>=Vec::new(); let mut faces=Vec::new();
    let mut index=std::collections::HashMap::new();
    let mut vert=|p:Vec3,positions:&mut Vec<Vec3>,index:&mut std::collections::HashMap<[u32;3],usize>| {
        let key=[p[0].to_bits(),p[1].to_bits(),p[2].to_bits()];
        *index.entry(key).or_insert_with(|| { positions.push(p); positions.len()-1 }) };
    // (fixed axis, fixed value, u axis, v axis, flip)
    let sides:[(usize,f32,usize,usize,bool);6]=[(2,-0.5,0,1,true),(2,0.5,0,1,false),
        (1,-0.5,0,2,false),(1,0.5,0,2,true),(0,-0.5,1,2,true),(0,0.5,1,2,false)];
    let subs=[sx,sy,sz];
    for (axis,val,ua,va,flip) in sides {
        let mut grid=Vec::new();
        for j in 0..=subs[va] { let mut row=Vec::new();
            for i in 0..=subs[ua] { let mut p=[0.0;3]; p[axis]=val*size[axis];
                p[ua]=(i as f32/subs[ua] as f32-0.5)*size[ua];
                p[va]=(j as f32/subs[va] as f32-0.5)*size[va];
                row.push(vert(p,&mut positions,&mut index)); } grid.push(row); }
        for j in 0..subs[va] { for i in 0..subs[ua] {
            let quad=vec![grid[j][i],grid[j][i+1],grid[j+1][i+1],grid[j+1][i]];
            faces.push(if flip { quad.into_iter().rev().collect() } else { quad }); } }
    }
    let mut edges:Vec<[usize;2]>=faces.iter().flat_map(|f| (0..f.len()).map(move |i| {
        let (a,b)=(f[i],f[(i+1)%f.len()]); [a.min(b),a.max(b)] })).collect();
    edges.sort(); edges.dedup();
    Mesh{positions,edges,faces}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn unit_cube() { let m=create_cuboid_mesh([2.,2.,2.],[1,1,1]);
        assert_eq!(m.positions.len(),8); assert_eq!(m.faces.len(),6); assert_eq!(m.edges.len(),12); }
    #[test] fn subdivided() { let m=create_cuboid_mesh([1.,1.,1.],[2,1,1]); assert_eq!(m.faces.len(),10); }
}
