//! Implementation: join geometry sets.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/join_geometries.cc";
pub const ORIGINAL_LINES: u32 = 282;
pub const STATUS: &str = "written-partial: attribute merging reduced to radius/positions; instance references concatenated";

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
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>,
    pub pointcloud:Option<PointCloud>, pub instance_count:usize }
pub fn join_meshes(meshes:&[Mesh])->Mesh{ let mut out=Mesh::default();
    for m in meshes { let base=out.positions.len();
        out.positions.extend(&m.positions);
        out.edges.extend(m.edges.iter().map(|e| [e[0]+base,e[1]+base]));
        out.faces.extend(m.faces.iter()
            .map(|f| f.iter().map(|v| v+base).collect())); } out }
pub fn join_curves(all:&[Curves])->Curves{ let mut out=Curves::default();
    out.offsets.push(0);
    for c in all { out.positions.extend(&c.positions);
        out.radius.extend(&c.radius);
        for ci in 0..c.curves_num() {
            out.offsets.push(out.offsets.last().unwrap()+(c.offsets[ci+1]-c.offsets[ci]));
            out.cyclic.push(c.cyclic[ci]); } } out }
pub fn join_pointclouds(all:&[PointCloud])->PointCloud{
    let mut out=PointCloud::default();
    for pc in all { out.positions.extend(&pc.positions); } out }
pub fn join_geometries(sets:&[GeometrySet])->GeometrySet{
    let meshes:Vec<Mesh>=sets.iter().filter_map(|s| s.mesh.clone()).collect();
    let curves:Vec<Curves>=sets.iter().filter_map(|s| s.curves.clone()).collect();
    let pcs:Vec<PointCloud>=sets.iter().filter_map(|s| s.pointcloud.clone()).collect();
    GeometrySet{
        mesh:if meshes.is_empty() {None} else {Some(join_meshes(&meshes))},
        curves:if curves.is_empty() {None} else {Some(join_curves(&curves))},
        pointcloud:if pcs.is_empty() {None} else {Some(join_pointclouds(&pcs))},
        instance_count:sets.iter().map(|s| s.instance_count).sum() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn joins_all() {
        let a=GeometrySet{curves:Some(Curves::new(vec![vec![[0.;3],[1.,0.,0.]]])),
            instance_count:2,..Default::default()};
        let b=GeometrySet{curves:Some(Curves::new(vec![vec![[0.,1.,0.],[1.,1.,0.]]])),
            instance_count:3,..Default::default()};
        let j=join_geometries(&[a,b]);
        assert_eq!(j.curves.unwrap().curves_num(),2);
        assert_eq!(j.instance_count,5); }
}
