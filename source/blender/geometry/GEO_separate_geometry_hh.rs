//! Separate selected geometry, deleting by domain/mode.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_separate_geometry.hh";
pub const ORIGINAL_LINES: u32 = 32;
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

#[derive(Clone,Debug,Default,PartialEq)] pub struct PointCloud { pub positions:Vec<Vec3> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>, pub pointcloud:Option<PointCloud> }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrDomain { Point, Edge, Face, Curve }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeleteMode { All, EdgeFace, OnlyFace }
/// Keep only selected elements; returns error flag if domain unsupported.
pub fn separate_geometry(geometry:&mut GeometrySet, domain:AttrDomain, mode:DeleteMode,
    selection:&[bool]) -> bool {
    let mut is_error=false;
    if let Some(mesh)=&mut geometry.mesh {
        match domain {
            AttrDomain::Face=>{ mesh.faces=mesh.faces.iter().enumerate()
                .filter(|(i,_)| selection.get(*i).copied().unwrap_or(false))
                .map(|(_,f)| f.clone()).collect();
                if mode==DeleteMode::All { compact_mesh(mesh); } }
            AttrDomain::Edge=>{ mesh.edges=mesh.edges.iter().enumerate()
                .filter(|(i,_)| selection.get(*i).copied().unwrap_or(false))
                .map(|(_,e)| *e).collect();
                if mode!=DeleteMode::OnlyFace { mesh.faces.clear(); } }
            AttrDomain::Point=>{ let keep:Vec<bool>=selection.to_vec();
                mesh.faces.retain(|f| f.iter().all(|v| keep.get(*v).copied().unwrap_or(false)));
                mesh.edges.retain(|e| keep.get(e[0]).copied().unwrap_or(false)
                    && keep.get(e[1]).copied().unwrap_or(false));
                compact_mesh(mesh); }
            AttrDomain::Curve=>is_error=true,
        } }
    if let Some(curves)=&geometry.curves {
        if domain==AttrDomain::Curve || domain==AttrDomain::Point {
            let mut out=Curves::default(); out.offsets.push(0);
            for ci in 0..curves.curves_num() {
                let keep=if domain==AttrDomain::Curve { selection.get(ci).copied().unwrap_or(false) }
                    else { curves.range(ci).any(|i| selection.get(i).copied().unwrap_or(false)) };
                if keep { out.positions.extend_from_slice(curves.curve(ci));
                    out.radius.extend_from_slice(&curves.radius[curves.range(ci)]);
                    out.offsets.push(out.positions.len()); out.cyclic.push(curves.cyclic[ci]); } }
            geometry.curves=Some(out);
        } }
    if let Some(pc)=&mut geometry.pointcloud {
        if domain==AttrDomain::Point { pc.positions=pc.positions.iter().enumerate()
            .filter(|(i,_)| selection.get(*i).copied().unwrap_or(false))
            .map(|(_,p)| *p).collect(); } }
    is_error
}
fn compact_mesh(mesh:&mut Mesh) {
    let used:std::collections::HashSet<usize>=mesh.faces.iter().flatten().copied()
        .chain(mesh.edges.iter().flatten().copied()).collect();
    let mut remap=vec![usize::MAX;mesh.positions.len()]; let mut pos=Vec::new();
    for (i,p) in mesh.positions.iter().enumerate() { if used.contains(&i) {
        remap[i]=pos.len(); pos.push(*p); } }
    for e in &mut mesh.edges { *e=[remap[e[0]],remap[e[1]]]; }
    for f in &mut mesh.faces { for v in f.iter_mut() { *v=remap[*v]; } }
    mesh.positions=pos;
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn separates_faces() { let mut g=GeometrySet{mesh:Some(Mesh{
        positions:vec![[0.;3],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.]],
        edges:vec![],faces:vec![vec![0,1,2,3],vec![1,4,2]]}),..Default::default()};
        assert!(!separate_geometry(&mut g,AttrDomain::Face,DeleteMode::All,&[false,true]));
        assert_eq!(g.mesh.unwrap().faces.len(),1); }
}
