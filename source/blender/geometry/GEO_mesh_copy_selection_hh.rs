//! Copy only selected mesh elements (by domain) into a new mesh.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_copy_selection.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: attribute copying omitted";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrDomain { Point, Edge, Face, Corner }
fn remap_verts(src:&Mesh, keep:&[bool]) -> (Vec<Vec3>,Vec<i32>) {
    let mut pos=Vec::new(); let mut map=vec![-1;src.positions.len()];
    for (i,p) in src.positions.iter().enumerate() { if keep.get(i).copied().unwrap_or(false) {
        map[i]=pos.len() as i32; pos.push(*p); } } (pos,map)
}
pub fn mesh_copy_selection(src:&Mesh, selection:&[bool], domain:AttrDomain) -> Option<Mesh> {
    let (keep_v, keep_e, keep_f):(Vec<bool>,Vec<bool>,Vec<bool>)=match domain {
        AttrDomain::Point=>{ let kv=selection.to_vec();
            let ke=src.edges.iter().map(|e| kv[e[0]]&&kv[e[1]]).collect();
            let kf=src.faces.iter().map(|f| f.iter().all(|v| kv[*v])).collect(); (kv,ke,kf) }
        AttrDomain::Edge=>{ let mut kv=vec![false;src.positions.len()];
            for (i,e) in src.edges.iter().enumerate() { if selection.get(i).copied().unwrap_or(false) { kv[e[0]]=true; kv[e[1]]=true; } }
            (kv,selection.to_vec(),vec![false;src.faces.len()]) }
        AttrDomain::Face|AttrDomain::Corner=>{ let mut kv=vec![false;src.positions.len()];
            for (i,f) in src.faces.iter().enumerate() { if selection.get(i).copied().unwrap_or(false) {
                for v in f { kv[*v]=true; } } }
            let ke=src.edges.iter().map(|e| kv[e[0]]&&kv[e[1]]).collect();
            (kv,ke,selection.to_vec()) }
    };
    if keep_v.iter().all(|k| !k) { return None; }
    let (positions,map)=remap_verts(src,&keep_v);
    let edges=src.edges.iter().enumerate().filter(|(i,_)| keep_e.get(*i).copied().unwrap_or(false))
        .map(|(_,e)| [map[e[0]] as usize,map[e[1]] as usize]).collect();
    let faces=src.faces.iter().enumerate().filter(|(i,_)| keep_f.get(*i).copied().unwrap_or(false))
        .map(|(_,f)| f.iter().map(|v| map[*v] as usize).collect()).collect();
    Some(Mesh{positions,edges,faces})
}
/// Keep all vertices, only filter edges/faces by selection.
pub fn mesh_copy_selection_keep_verts(src:&Mesh, selection:&[bool], domain:AttrDomain) -> Option<Mesh> {
    let mut out=src.clone();
    match domain { AttrDomain::Edge=>out.edges=src.edges.iter().enumerate()
            .filter(|(i,_)| selection.get(*i).copied().unwrap_or(false)).map(|(_,e)| *e).collect(),
        AttrDomain::Face|AttrDomain::Corner=>out.faces=src.faces.iter().enumerate()
            .filter(|(i,_)| selection.get(*i).copied().unwrap_or(false)).map(|(_,f)| f.clone()).collect(),
        AttrDomain::Point=>{} }
    Some(out)
}
pub fn mesh_copy_selection_keep_edges(src:&Mesh, selection:&[bool], domain:AttrDomain) -> Option<Mesh> {
    let mut out=mesh_copy_selection_keep_verts(src,selection,domain)?; out.edges=src.edges.clone(); Some(out)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn face_selection() { let m=Mesh{positions:vec![[0.;3],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.]],
        edges:vec![],faces:vec![vec![0,1,2,3],vec![1,4,2]]};
        let out=mesh_copy_selection(&m,&[true,false],AttrDomain::Face).unwrap();
        assert_eq!(out.positions.len(),4); assert_eq!(out.faces.len(),1); }
}
