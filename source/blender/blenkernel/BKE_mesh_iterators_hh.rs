// Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_iterators.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: mapped (modifier-evaluated) element iteration; vert/edge/face-center iteration with normals modelled.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_iterators.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// Minimal mesh topology model shared by this header's operations.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<[f32;3]>, pub edges:Vec<[u32;2]>,
    pub corner_verts:Vec<u32>, pub face_offsets:Vec<u32> }
impl Mesh {
    pub fn verts_num(&self)->usize{ self.positions.len() }
    pub fn edges_num(&self)->usize{ self.edges.len() }
    pub fn corners_num(&self)->usize{ self.corner_verts.len() }
    pub fn faces_num(&self)->usize{ self.face_offsets.len().saturating_sub(1) }
    pub fn face_corners(&self,face:usize)->std::ops::Range<usize>{
        self.face_offsets[face] as usize..self.face_offsets[face+1] as usize }
    pub fn face_verts(&self,face:usize)->Vec<u32>{
        self.face_corners(face).map(|c|self.corner_verts[c]).collect() }
    pub fn clear_geometry(&mut self){ *self=Self::default(); }
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MeshForeachFlag(pub u32);
impl MeshForeachFlag { pub const NOP:Self=Self(0); pub const USE_NORMAL:Self=Self(1<<0);
    pub fn use_normal(self)->bool{ self.0&1!=0 } }
pub fn foreach_mapped_vert(mesh:&Mesh,flag:MeshForeachFlag,
    mut f:impl FnMut(usize,[f32;3],[f32;3])){
    let normals=if flag.use_normal(){ vert_normals(mesh) } else { Vec::new() };
    for (i,p) in mesh.positions.iter().enumerate(){
        f(i,*p,normals.get(i).copied().unwrap_or([0.0;3])); } }
pub fn foreach_mapped_edge(mesh:&Mesh,mut f:impl FnMut(usize,[f32;3],[f32;3])){
    for (i,e) in mesh.edges.iter().enumerate(){
        f(i,mesh.positions[e[0] as usize],mesh.positions[e[1] as usize]); } }
pub fn foreach_mapped_face_center(mesh:&Mesh,flag:MeshForeachFlag,
    mut f:impl FnMut(usize,[f32;3],[f32;3])){
    for face in 0..mesh.faces_num(){ let v=mesh.face_verts(face);
        let mut c=[0.0;3]; for vert in &v{ for i in 0..3{ c[i]+=mesh.positions[*vert as usize][i]; } }
        if !v.is_empty(){ for i in 0..3{ c[i]/=v.len() as f32; } }
        let n=if flag.use_normal()&&v.len()>=3{
            let a=mesh.positions[v[0] as usize]; let b=mesh.positions[v[1] as usize];
            let d=mesh.positions[v[2] as usize];
            let u:[f32;3]=std::array::from_fn(|i|b[i]-a[i]); let w:[f32;3]=std::array::from_fn(|i|d[i]-a[i]);
            let cr=[u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0]];
            let l=(cr[0]*cr[0]+cr[1]*cr[1]+cr[2]*cr[2]).sqrt();
            if l>0.0{ std::array::from_fn(|i|cr[i]/l) } else { [0.0;3] } } else { [0.0;3] };
        f(face,c,n); } }
/// Coordinates of mapped verts (`BKE_mesh_foreach_mapped_vert_coords_get`).
pub fn foreach_mapped_vert_coords_get(mesh:&Mesh)->Vec<[f32;3]>{ mesh.positions.clone() }
fn vert_normals(mesh:&Mesh)->Vec<[f32;3]>{ let mut n=vec![[0.0;3];mesh.positions.len()];
    for face in 0..mesh.faces_num(){ let v=mesh.face_verts(face); if v.len()<3{ continue; }
        let a=mesh.positions[v[0] as usize]; let b=mesh.positions[v[1] as usize];
        let d=mesh.positions[v[2] as usize];
        let u:[f32;3]=std::array::from_fn(|i|b[i]-a[i]); let w:[f32;3]=std::array::from_fn(|i|d[i]-a[i]);
        let cr=[u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0]];
        for vert in v{ for i in 0..3{ n[vert as usize][i]+=cr[i]; } } }
    n.iter().map(|v|{ let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
        if l>0.0{ std::array::from_fn(|i|v[i]/l) } else { [0.0;3] } }).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn iterate(){ let m=Mesh{ positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
        edges:vec![[0,1],[1,2],[2,0]], corner_verts:vec![0,1,2], face_offsets:vec![0,3] };
        let mut count=0; foreach_mapped_vert(&m,MeshForeachFlag::USE_NORMAL,|_,_,n|{
            count+=1; assert_eq!(n,[0.0,0.0,1.0]); });
        assert_eq!(count,3);
        let mut centers=Vec::new();
        foreach_mapped_face_center(&m,MeshForeachFlag::NOP,|_,c,_|centers.push(c));
        assert_eq!(centers.len(),1); } }
