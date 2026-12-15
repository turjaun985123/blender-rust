// Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_wrapper.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: BMesh/subdivision wrapper backends; wrapper counts, coords and normals over the modelled mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_wrapper.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 54;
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
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum WrapperKind { MData, BMesh, Subdivision }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshWrapper { pub mesh:Mesh, pub kind:WrapperKind, pub positions_dirty:bool }
impl Default for WrapperKind { fn default()->Self{ Self::MData } }
impl MeshWrapper {
    pub fn from_editmesh(mesh:Mesh)->Self{ Self{ mesh, kind:WrapperKind::BMesh,
        positions_dirty:false } }
    pub fn ensure_mdata(&mut self){ self.kind=WrapperKind::MData; }
    pub fn ensure_subdivision(&mut self)->&Mesh{ self.kind=WrapperKind::Subdivision; &self.mesh }
    pub fn vert_len(&self)->usize{ self.mesh.verts_num() }
    pub fn edge_len(&self)->usize{ self.mesh.edges_num() }
    pub fn loop_len(&self)->usize{ self.mesh.corners_num() }
    pub fn face_len(&self)->usize{ self.mesh.faces_num() }
    pub fn vert_coords(&self)->&[[f32;3]]{ &self.mesh.positions }
    pub fn face_normals(&self)->Vec<[f32;3]>{ (0..self.mesh.faces_num()).map(|f|{
        let v=self.mesh.face_verts(f);
        if v.len()<3{ return [0.0,0.0,1.0]; }
        let a=self.mesh.positions[v[0] as usize]; let b=self.mesh.positions[v[1] as usize];
        let c=self.mesh.positions[v[2] as usize];
        let u:[f32;3]=std::array::from_fn(|i|b[i]-a[i]); let w:[f32;3]=std::array::from_fn(|i|c[i]-a[i]);
        let cr=[u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0]];
        let l=(cr[0]*cr[0]+cr[1]*cr[1]+cr[2]*cr[2]).sqrt();
        if l>0.0{ std::array::from_fn(|i|cr[i]/l) } else { [0.0,0.0,1.0] } }).collect() }
    pub fn tag_positions_changed(&mut self){ self.positions_dirty=true; }
    pub fn vert_coords_copy(&self)->Vec<[f32;3]>{ self.mesh.positions.clone() }
    pub fn vert_coords_copy_with_mat4(&self,mat:&[[f32;4];4])->Vec<[f32;3]>{
        self.mesh.positions.iter().map(|p|std::array::from_fn(|i|
            mat[i][0]*p[0]+mat[i][1]*p[1]+mat[i][2]*p[2]+mat[i][3])).collect() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn wrapper(){ let mut w=MeshWrapper::from_editmesh(Mesh{
        positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
        edges:vec![[0,1],[1,2],[2,0]], corner_verts:vec![0,1,2],
        face_offsets:vec![0,3] });
        assert_eq!((w.vert_len(),w.edge_len(),w.loop_len(),w.face_len()),(3,3,3,1));
        assert_eq!(w.face_normals(),vec![[0.0,0.0,1.0]]);
        w.ensure_mdata(); assert_eq!(w.kind,WrapperKind::MData); } }
