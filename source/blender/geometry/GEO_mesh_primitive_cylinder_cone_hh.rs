//! Cylinder/cone mesh primitive with caps.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_primitive_cylinder_cone.hh";
pub const ORIGINAL_LINES: u32 = 43;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FillType { None, Ngon, TriangleFan }
pub fn create_cylinder_cone_mesh(vertices:usize, radius_top:f32, radius_bottom:f32, depth:f32,
    fill_top:FillType, fill_bottom:FillType) -> Mesh {
    let n=vertices.max(3); let mut m=Mesh::default();
    for i in 0..n { let a=i as f32/n as f32*std::f32::consts::TAU;
        m.positions.push([radius_bottom*a.cos(),radius_bottom*a.sin(),-depth/2.0]); }
    for i in 0..n { let a=i as f32/n as f32*std::f32::consts::TAU;
        m.positions.push([radius_top*a.cos(),radius_top*a.sin(),depth/2.0]); }
    for i in 0..n { let j=(i+1)%n; m.faces.push(vec![i,j,n+j,n+i]); m.edges.push([i,j]); m.edges.push([n+i,n+j]); m.edges.push([i,n+i]); }
    let cap=|m:&mut Mesh, base:usize, z:f32, fill:FillType, flip:bool| {
        match fill { FillType::None=>{},
            FillType::Ngon=>{ let mut f:Vec<usize>=(0..n).map(|i| base+i).collect();
                if flip { f.reverse(); } m.faces.push(f); }
            FillType::TriangleFan=>{ let center=m.positions.len(); m.positions.push([0.,0.,z]);
                for i in 0..n { let j=(i+1)%n;
                    m.faces.push(if flip { vec![center,base+j,base+i] } else { vec![center,base+i,base+j] }); } } } };
    cap(&mut m,0,-depth/2.0,fill_bottom,true);
    cap(&mut m,n,depth/2.0,fill_top,false);
    m
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn cylinder() { let m=create_cylinder_cone_mesh(8,1.,1.,2.,FillType::Ngon,FillType::Ngon);
        assert_eq!(m.positions.len(),16); assert_eq!(m.faces.len(),10); }
    #[test] fn cone_fan() { let m=create_cylinder_cone_mesh(6,0.,1.,1.,FillType::None,FillType::TriangleFan);
        assert_eq!(m.faces.len(),12); }
}
