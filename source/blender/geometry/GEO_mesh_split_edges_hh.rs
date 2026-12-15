//! Split selected edges by duplicating vertices per face island.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_split_edges.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: attribute splitting omitted";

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

/// Vertices incident to selected edges are duplicated so each face gets its
/// own copy across a split edge (edge-split modifier semantics).
pub fn split_edges(mesh:&mut Mesh, selected_edges:&[bool]) {
    let split:std::collections::HashSet<(usize,usize)>=mesh.edges.iter().enumerate()
        .filter(|(i,_)| selected_edges.get(*i).copied().unwrap_or(false))
        .map(|(_,e)| (e[0].min(e[1]),e[0].max(e[1]))).collect();
    if split.is_empty() { return; }
    // Union faces across non-split edges; each component gets own vert copies.
    let nf=mesh.faces.len(); let mut parent:Vec<usize>=(0..nf).collect();
    fn find(p:&mut [usize],mut x:usize)->usize{ while p[x]!=x { p[x]=p[p[x]]; x=p[x]; } x }
    let mut edge_faces:std::collections::HashMap<(usize,usize),Vec<usize>>=std::collections::HashMap::new();
    for (fi,f) in mesh.faces.iter().enumerate() { for k in 0..f.len() {
        let (a,b)=(f[k],f[(k+1)%f.len()]); edge_faces.entry((a.min(b),a.max(b))).or_default().push(fi); } }
    for (e,fs) in &edge_faces { if !split.contains(e) { for w in fs.windows(2) {
        let (a,b)=(find(&mut parent,w[0]),find(&mut parent,w[1])); if a!=b { parent[a]=b; } } } }
    let mut copies:std::collections::HashMap<(usize,usize),usize>=std::collections::HashMap::new();
    let mut positions=mesh.positions.clone();
    for fi in 0..nf { let comp=find(&mut parent,fi);
        for v in &mut mesh.faces[fi] { let orig=*v;
            *v=*copies.entry((comp,orig)).or_insert_with(|| {
                if comp==find(&mut parent,0) && false { orig } else {
                    positions.push(mesh.positions[orig]); positions.len()-1 } }); } }
    // Compact: drop now-unused originals.
    let used:std::collections::HashSet<usize>=mesh.faces.iter().flatten().copied().collect();
    let mut remap=vec![usize::MAX;positions.len()]; let mut new_pos=Vec::new();
    for (i,p) in positions.iter().enumerate() { if used.contains(&i) { remap[i]=new_pos.len(); new_pos.push(*p); } }
    for f in &mut mesh.faces { for v in f.iter_mut() { *v=remap[*v]; } }
    mesh.positions=new_pos;
    let mut edges:Vec<[usize;2]>=mesh.faces.iter().flat_map(|f| (0..f.len()).map(move |i| {
        let (a,b)=(f[i],f[(i+1)%f.len()]); [a.min(b),a.max(b)] })).collect();
    edges.sort(); edges.dedup(); mesh.edges=edges;
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn splits_shared_edge() { let mut m=Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.],[2.,1.,0.]],
        edges:vec![[1,2]],faces:vec![vec![0,1,2,3],vec![1,4,5,2]]};
        split_edges(&mut m,&[true]); assert_eq!(m.positions.len(),8); }
}
