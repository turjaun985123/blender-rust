//! Convert mesh edges / face boundaries to curves.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_to_curve.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: attribute transfer omitted";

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

pub fn create_curve_from_vert_indices(positions:&[Vec3], vert_indices:&[usize],
    curve_offsets:&[usize], cyclic_curves:&[bool]) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..curve_offsets.len().saturating_sub(1) {
        for &vi in &vert_indices[curve_offsets[ci]..curve_offsets[ci+1]] {
            out.positions.push(positions[vi]); out.radius.push(0.01); }
        out.offsets.push(out.positions.len());
        out.cyclic.push(cyclic_curves.get(ci).copied().unwrap_or(false)); }
    out
}
/// Chain selected edges into polylines (greedy walk, branch = new curve).
pub fn mesh_edges_to_curves_convert(mesh:&Mesh, selection:&[bool]) -> Curves {
    let mut adj:std::collections::HashMap<usize,Vec<usize>>=std::collections::HashMap::new();
    let mut edges:Vec<[usize;2]>=Vec::new();
    for (i,e) in mesh.edges.iter().enumerate() { if selection.get(i).copied().unwrap_or(true) {
        adj.entry(e[0]).or_default().push(edges.len()); adj.entry(e[1]).or_default().push(edges.len());
        edges.push(*e); } }
    let mut used=vec![false;edges.len()]; let mut out=Curves::default(); out.offsets.push(0);
    for start in 0..edges.len() { if used[start] { continue; }
        used[start]=true; let mut chain=vec![edges[start][0],edges[start][1]];
        loop { let mut grew=false;
            for at_front in [false,true] { let tip=if at_front {chain[0]} else {*chain.last().unwrap()};
                if let Some(list)=adj.get(&tip) { for &ei in list { if !used[ei] {
                    used[ei]=true; let other=if edges[ei][0]==tip {edges[ei][1]} else {edges[ei][0]};
                    if at_front { chain.insert(0,other); } else { chain.push(other); }
                    grew=true; break; } } }
                if grew { break; } }
            if !grew { break; } }
        let cyclic=chain.len()>2 && chain.first()==chain.last();
        if cyclic { chain.pop(); }
        for v in &chain { out.positions.push(mesh.positions[*v]); out.radius.push(0.01); }
        out.offsets.push(out.positions.len()); out.cyclic.push(cyclic); }
    out
}
pub fn mesh_faces_to_curves_convert(mesh:&Mesh, selection:&[bool]) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for (i,f) in mesh.faces.iter().enumerate() { if !selection.get(i).copied().unwrap_or(true) { continue; }
        for v in f { out.positions.push(mesh.positions[*v]); out.radius.push(0.01); }
        out.offsets.push(out.positions.len()); out.cyclic.push(true); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn chains_edges() { let m=Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.]],
        edges:vec![[0,1],[1,2]],faces:vec![]};
        let c=mesh_edges_to_curves_convert(&m,&[true,true]);
        assert_eq!(c.curves_num(),1); assert_eq!(c.points_num(),3); }
}
