//! Boolean operations on meshes (voxel SDF approximation of exact solvers).
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_boolean.hh";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: exact MeshArr/Manifold solvers substituted with voxel-SDF boolean approximation";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum Solver { MeshArr=0, Float=1, Manifold=2 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum Operation { Intersect=0, Union=1, Difference=2 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum BooleanErrorType {
    NoError=0, NonManifold=1, ResultTooBig=2, SolverNotAvailable=3, UnknownError=4 }
#[derive(Clone,Debug,Default)] pub struct BooleanError { pub error_type:BooleanErrorType, pub non_manifold_mesh_indices:Vec<i32> }
impl Default for BooleanErrorType { fn default()->Self{ Self::NoError } }
#[derive(Clone,Copy,Debug)] pub struct BooleanOpParameters { pub boolean_mode:Operation,
    pub no_self_intersections:bool, pub no_nested_components:bool, pub watertight:bool }
impl Default for BooleanOpParameters { fn default()->Self{ Self{boolean_mode:Operation::Union,
    no_self_intersections:true,no_nested_components:true,watertight:true} } }
pub fn is_manifold(mesh:&Mesh) -> bool {
    use std::collections::HashMap; let mut count:HashMap<(usize,usize),usize>=HashMap::new();
    for f in &mesh.faces { for i in 0..f.len() { let (a,b)=(f[i],f[(i+1)%f.len()]);
        *count.entry((a.min(b),a.max(b))).or_insert(0)+=1; } }
    !count.is_empty() && count.values().all(|&c| c==2)
}
fn point_in_mesh(p:Vec3, mesh:&Mesh) -> bool { // ray cast +X, Moller-Trumbore
    let mut hits=0;
    for f in &mesh.faces { for i in 1..f.len().saturating_sub(1) {
        let (a,b,c)=(mesh.positions[f[0]],mesh.positions[f[i]],mesh.positions[f[i+1]]);
        let e1=sub(b,a); let e2=sub(c,a); let dir=[1.0,0.0,0.0];
        let pv=cross(dir,e2); let det=dot(e1,pv); if det.abs()<1e-12 { continue; }
        let tv=sub(p,a); let u=dot(tv,pv)/det; if !(0.0..=1.0).contains(&u) { continue; }
        let qv=cross(tv,e1); let v=dot(dir,qv)/det;
        if v>=0.0 && u+v<=1.0 && dot(e2,qv)/det>1e-9 { hits+=1; } } }
    hits%2==1
}
/// Voxel boolean: sample occupancy on a grid over combined bounds and emit
/// boundary quads (marching-cubes-lite). Resolution trades accuracy/speed.
pub fn mesh_boolean(meshes:&[Mesh], op:Operation, resolution:usize, error:&mut BooleanError) -> Option<Mesh> {
    if meshes.len()<2 { error.error_type=BooleanErrorType::UnknownError; return None; }
    for (i,m) in meshes.iter().enumerate() { if !is_manifold(m) {
        error.error_type=BooleanErrorType::NonManifold; error.non_manifold_mesh_indices.push(i as i32); } }
    let (mut lo,mut hi)=([f32::MAX;3],[f32::MIN;3]);
    for m in meshes { for p in &m.positions { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } } }
    let res=resolution.clamp(4,96); let size=[hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]];
    let cell=[size[0]/res as f32,size[1]/res as f32,size[2]/res as f32];
    let inside=|p:Vec3| { let first=point_in_mesh(p,&meshes[0]);
        meshes[1..].iter().fold(first,|acc,m| { let inn=point_in_mesh(p,m);
            match op { Operation::Union=>acc||inn, Operation::Intersect=>acc&&inn, Operation::Difference=>acc&&!inn } }) };
    let mut occ=vec![false;res*res*res];
    for z in 0..res { for y in 0..res { for x in 0..res {
        let p=[lo[0]+(x as f32+0.5)*cell[0],lo[1]+(y as f32+0.5)*cell[1],lo[2]+(z as f32+0.5)*cell[2]];
        occ[x+res*(y+res*z)]=inside(p); } } }
    let mut out=Mesh::default();
    let get=|x:i32,y:i32,z:i32| -> bool { if x<0||y<0||z<0||x>=res as i32||y>=res as i32||z>=res as i32 { false }
        else { occ[x as usize+res*(y as usize+res*z as usize)] } };
    for z in 0..res as i32 { for y in 0..res as i32 { for x in 0..res as i32 {
        if !get(x,y,z) { continue; }
        // Emit a cube face toward each empty neighbour.
        let c=[lo[0]+x as f32*cell[0],lo[1]+y as f32*cell[1],lo[2]+z as f32*cell[2]];
        let dirs:[([i32;3],[[f32;3];4]);6]=[
            ([1,0,0],[[1.,0.,0.],[1.,1.,0.],[1.,1.,1.],[1.,0.,1.]]),
            ([-1,0,0],[[0.,0.,1.],[0.,1.,1.],[0.,1.,0.],[0.,0.,0.]]),
            ([0,1,0],[[0.,1.,0.],[0.,1.,1.],[1.,1.,1.],[1.,1.,0.]]),
            ([0,-1,0],[[0.,0.,1.],[0.,0.,0.],[1.,0.,0.],[1.,0.,1.]]),
            ([0,0,1],[[0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]]),
            ([0,0,-1],[[0.,1.,0.],[1.,1.,0.],[1.,0.,0.],[0.,0.,0.]])];
        for (d,corners) in dirs { if !get(x+d[0],y+d[1],z+d[2]) { let base=out.positions.len();
            for cn in corners { out.positions.push([c[0]+cn[0]*cell[0],c[1]+cn[1]*cell[1],c[2]+cn[2]*cell[2]]); }
            out.faces.push(vec![base,base+1,base+2,base+3]); } }
    } } }
    Some(out)
}
#[cfg(test)] mod tests { use super::*;
    fn cube(o:f32,s:f32)->Mesh{ let v=[[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]];
        Mesh{positions:v.iter().map(|p| [p[0]*s+o,p[1]*s+o,p[2]*s+o]).collect(),edges:vec![],
        faces:vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]]} }
    #[test] fn union_nonempty() { let mut e=BooleanError::default();
        let out=mesh_boolean(&[cube(0.,1.),cube(0.5,1.)],Operation::Union,12,&mut e).unwrap();
        assert!(!out.faces.is_empty()); assert_eq!(e.error_type,BooleanErrorType::NoError); }
}
