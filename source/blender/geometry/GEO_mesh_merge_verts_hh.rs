//! Merge vertices by distance or by explicit merge ids.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_merge_verts.hh";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: attribute mixing reduced to position averaging";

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

/// Union-find clustering of selected verts within `merge_distance`.
pub fn merge_clusters(positions:&[Vec3], selection:&[bool], merge_distance:f32) -> Vec<usize> {
    let n=positions.len(); let mut parent:Vec<usize>=(0..n).collect();
    fn find(p:&mut [usize], mut x:usize)->usize{ while p[x]!=x { p[x]=p[p[x]]; x=p[x]; } x }
    // Spatial hash to avoid O(n^2) on large meshes.
    let cell=merge_distance.max(1e-9);
    let mut grid:std::collections::HashMap<[i32;3],Vec<usize>>=std::collections::HashMap::new();
    for i in 0..n { if !selection.get(i).copied().unwrap_or(true) { continue; }
        let c=[(positions[i][0]/cell).floor() as i32,(positions[i][1]/cell).floor() as i32,(positions[i][2]/cell).floor() as i32];
        for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
            if let Some(bucket)=grid.get(&[c[0]+dx,c[1]+dy,c[2]+dz]) {
                for &j in bucket { if length(sub(positions[i],positions[j]))<=merge_distance {
                    let (a,b)=(find(&mut parent,i),find(&mut parent,j)); if a!=b { parent[a]=b; } } } }
        } } }
        grid.entry(c).or_default().push(i); }
    (0..n).map(|i| find(&mut parent,i)).collect()
}
pub fn mesh_merge_verts_by_target(mesh:&Mesh, vert_src_to_target:&[usize], do_mix_data:bool) -> Mesh {
    let mut map=vec![usize::MAX;mesh.positions.len()]; let mut positions:Vec<Vec3>=Vec::new();
    let mut counts:Vec<f32>=Vec::new();
    for (i,p) in mesh.positions.iter().enumerate() { let target=vert_src_to_target.get(i).copied().unwrap_or(i);
        if map[target]==usize::MAX { map[target]=positions.len(); positions.push(mesh.positions[target]); counts.push(0.0); }
        let idx=map[target]; map[i]=idx;
        if do_mix_data { positions[idx]=add(positions[idx],*p); counts[idx]+=1.0; } }
    if do_mix_data { for (p,c) in positions.iter_mut().zip(&counts) { if *c>0.0 { *p=scale(*p,1.0/(c+1.0)); } } }
    // Note: target counted once in base plus once in mix; (c+1) corrects.
    let mut edges:Vec<[usize;2]>=mesh.edges.iter().map(|e| [map[e[0]],map[e[1]]])
        .filter(|e| e[0]!=e[1]).collect(); edges.sort(); edges.dedup();
    let faces:Vec<Vec<usize>>=mesh.faces.iter().map(|f| {
            let mut nf:Vec<usize>=Vec::new();
            for v in f { let nv=map[*v]; if nf.last()!=Some(&nv) { nf.push(nv); } }
            if nf.len()>1 && nf.first()==nf.last() { nf.pop(); } nf })
        .filter(|f| f.len()>=3).collect();
    Mesh{positions,edges,faces}
}
pub fn mesh_merge_by_distance_all(mesh:&Mesh, selection:&[bool], merge_distance:f32) -> Option<Mesh> {
    if merge_distance<0.0 { return None; }
    let targets=merge_clusters(&mesh.positions,selection,merge_distance);
    Some(mesh_merge_verts_by_target(mesh,&targets,true))
}
/// Connected variant: only merge verts joined by an edge (or loose edges).
pub fn mesh_merge_by_distance_connected(mesh:&Mesh, selection:&[bool], merge_distance:f32, only_loose_edges:bool) -> Option<Mesh> {
    let n=mesh.positions.len(); let mut parent:Vec<usize>=(0..n).collect();
    fn find(p:&mut [usize], mut x:usize)->usize{ while p[x]!=x { p[x]=p[p[x]]; x=p[x]; } x }
    let face_edges:std::collections::HashSet<(usize,usize)>=mesh.faces.iter()
        .flat_map(|f| (0..f.len()).map(move |i| { let (a,b)=(f[i],f[(i+1)%f.len()]); (a.min(b),a.max(b)) })).collect();
    for e in &mesh.edges { let key=(e[0].min(e[1]),e[0].max(e[1]));
        if only_loose_edges && face_edges.contains(&key) { continue; }
        if selection.get(e[0]).copied().unwrap_or(true) && selection.get(e[1]).copied().unwrap_or(true)
            && length(sub(mesh.positions[e[0]],mesh.positions[e[1]]))<=merge_distance {
            let (a,b)=(find(&mut parent,e[0]),find(&mut parent,e[1])); if a!=b { parent[a]=b; } } }
    let targets:Vec<usize>=(0..n).map(|i| find(&mut parent,i)).collect();
    Some(mesh_merge_verts_by_target(mesh,&targets,true))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn merges_close() { let m=Mesh{positions:vec![[0.,0.,0.],[0.001,0.,0.],[1.,0.,0.]],
        edges:vec![[0,2],[1,2]],faces:vec![]};
        let out=mesh_merge_by_distance_all(&m,&[true;3],0.01).unwrap(); assert_eq!(out.positions.len(),2); }
}
