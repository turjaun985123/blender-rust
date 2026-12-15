//! Convert selections between mesh domains.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_selection.hh";
pub const ORIGINAL_LINES: u32 = 55;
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

pub fn vert_selection_from_edge(edges:&[[usize;2]], edge_mask:&[bool], verts_num:usize) -> Vec<bool> {
    let mut out=vec![false;verts_num];
    for (i,e) in edges.iter().enumerate() { if edge_mask.get(i).copied().unwrap_or(false) {
        out[e[0]]=true; out[e[1]]=true; } } out }
pub fn vert_selection_from_face(faces:&[Vec<usize>], face_mask:&[bool], verts_num:usize) -> Vec<bool> {
    let mut out=vec![false;verts_num];
    for (i,f) in faces.iter().enumerate() { if face_mask.get(i).copied().unwrap_or(false) {
        for v in f { out[*v]=true; } } } out }
pub fn edge_selection_from_face(mesh:&Mesh, face_mask:&[bool]) -> Vec<bool> {
    let mut out=vec![false;mesh.edges.len()];
    let lookup:std::collections::HashMap<(usize,usize),usize>=mesh.edges.iter().enumerate()
        .map(|(i,e)| ((e[0].min(e[1]),e[0].max(e[1])),i)).collect();
    for (i,f) in mesh.faces.iter().enumerate() { if face_mask.get(i).copied().unwrap_or(false) {
        for k in 0..f.len() { let (a,b)=(f[k],f[(k+1)%f.len()]);
            if let Some(&ei)=lookup.get(&(a.min(b),a.max(b))) { out[ei]=true; } } } } out }
pub fn edge_selection_from_vert(edges:&[[usize;2]], vert_selection:&[bool]) -> Vec<bool> {
    edges.iter().map(|e| vert_selection.get(e[0]).copied().unwrap_or(false)
        && vert_selection.get(e[1]).copied().unwrap_or(false)).collect() }
pub fn face_selection_from_vert(faces:&[Vec<usize>], vert_selection:&[bool]) -> Vec<bool> {
    faces.iter().map(|f| f.iter().all(|v| vert_selection.get(*v).copied().unwrap_or(false))).collect() }
pub fn face_selection_from_edge(mesh:&Mesh, edge_mask:&[bool]) -> Vec<bool> {
    let selected:std::collections::HashSet<(usize,usize)>=mesh.edges.iter().enumerate()
        .filter(|(i,_)| edge_mask.get(*i).copied().unwrap_or(false))
        .map(|(_,e)| (e[0].min(e[1]),e[0].max(e[1]))).collect();
    mesh.faces.iter().map(|f| (0..f.len()).all(|k| { let (a,b)=(f[k],f[(k+1)%f.len()]);
        selected.contains(&(a.min(b),a.max(b))) })).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn conversions() { let m=Mesh{positions:vec![[0.;3];4],edges:vec![[0,1],[1,2],[2,3],[3,0]],
        faces:vec![vec![0,1,2,3]]};
        assert_eq!(vert_selection_from_edge(&m.edges,&[true,false,false,false],4),vec![true,true,false,false]);
        assert_eq!(face_selection_from_edge(&m,&[true,true,true,true]),vec![true]); }
}
