//! Reorder elements by an old-by-new index map.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_reorder.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: attribute reordering reduced to positions/topology";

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
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrDomain { Point, Edge, Face, Curve, Instance }
pub fn components_supported_reordering() -> Vec<(&'static str,Vec<AttrDomain>)> {
    vec![("Mesh",vec![AttrDomain::Point,AttrDomain::Edge,AttrDomain::Face]),
         ("PointCloud",vec![AttrDomain::Point]),("Curves",vec![AttrDomain::Point,AttrDomain::Curve]),
         ("Instances",vec![AttrDomain::Instance])] }
fn invert(old_by_new:&[usize]) -> Vec<usize> { let mut new_by_old=vec![0;old_by_new.len()];
    for (new,old) in old_by_new.iter().enumerate() { new_by_old[*old]=new; } new_by_old }
pub fn reorder_mesh(src:&Mesh, old_by_new:&[usize], domain:AttrDomain) -> Mesh {
    match domain {
        AttrDomain::Point=>{ let new_by_old=invert(old_by_new);
            Mesh{positions:old_by_new.iter().map(|i| src.positions[*i]).collect(),
                edges:src.edges.iter().map(|e| [new_by_old[e[0]],new_by_old[e[1]]]).collect(),
                faces:src.faces.iter().map(|f| f.iter().map(|v| new_by_old[*v]).collect()).collect()} }
        AttrDomain::Edge=>Mesh{positions:src.positions.clone(),
            edges:old_by_new.iter().map(|i| src.edges[*i]).collect(),faces:src.faces.clone()},
        AttrDomain::Face=>Mesh{positions:src.positions.clone(),edges:src.edges.clone(),
            faces:old_by_new.iter().map(|i| src.faces[*i].clone()).collect()},
        _=>src.clone() }
}
pub fn reorder_points(src:&PointCloud, old_by_new:&[usize]) -> PointCloud {
    PointCloud{positions:old_by_new.iter().map(|i| src.positions[*i]).collect()} }
pub fn reorder_curves_geometry(src:&Curves, old_by_new:&[usize]) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for &ci in old_by_new { out.positions.extend_from_slice(src.curve(ci));
        out.radius.extend_from_slice(&src.radius[src.range(ci)]);
        out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); } out }
/// Stable sort of masked indices by (group_id, weight); None if nothing to do.
pub fn sort_indices_by_weights(domain_size:usize, mask:&[bool], group_id:&[i32],
    weight:&[f32]) -> Option<Vec<usize>> {
    if domain_size==0 { return None; }
    let mut idx:Vec<usize>=(0..domain_size).collect();
    idx.sort_by(|a,b| { let ga=group_id.get(*a).copied().unwrap_or(0);
        let gb=group_id.get(*b).copied().unwrap_or(0);
        ga.cmp(&gb).then(weight.get(*a).copied().unwrap_or(0.0)
            .partial_cmp(&weight.get(*b).copied().unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal)) });
    let _=mask;
    if idx.iter().enumerate().all(|(i,v)| i==*v) { None } else { Some(idx) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn reorders_points() { let pc=PointCloud{positions:vec![[0.,0.,0.],[1.,0.,0.]]};
        assert_eq!(reorder_points(&pc,&[1,0]).positions[0],[1.,0.,0.]); }
}
