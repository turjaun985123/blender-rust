//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_runtime.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: edit-mesh wrapper, BVH/batch caches and depsgraph eval; runtime cache state modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_runtime.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;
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

#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshRuntime { pub corner_tris:Vec<[u32;3]>, pub has_bmesh_wrapper:bool,
    pub cache_dirty:bool, pub mapped_vert_coords:Vec<[f32;3]> }
impl MeshRuntime {
    /// `BKE_mesh_runtime_corner_tris_len`
    pub fn corner_tris_len(&self,mesh:&Mesh)->usize{
        if !self.corner_tris.is_empty(){ return self.corner_tris.len(); }
        (0..mesh.faces_num()).map(|f|mesh.face_corners(f).len().saturating_sub(2)).sum() }
    pub fn ensure_corner_tris(&mut self,mesh:&Mesh)->&[[u32;3]]{
        if self.corner_tris.is_empty(){ for f in 0..mesh.faces_num(){
            let r=mesh.face_corners(f);
            for i in 1..r.len().saturating_sub(1){
                self.corner_tris.push([r.start as u32,(r.start+i) as u32,(r.start+i+1) as u32]); } } }
        &self.corner_tris }
    /// `BKE_mesh_runtime_bmesh_wrapper_data_ensure`
    pub fn bmesh_wrapper_data_ensure(&mut self){ self.has_bmesh_wrapper=true; }
    /// `BKE_mesh_runtime_clear_geometry`
    pub fn clear_geometry(&mut self){ self.corner_tris.clear(); self.mapped_vert_coords.clear(); }
    /// `BKE_mesh_runtime_clear_cache`
    pub fn clear_cache(&mut self){ self.clear_geometry(); self.cache_dirty=false; }
    pub fn tag_dirty(&mut self){ self.cache_dirty=true; }
}
/// `mesh_get_mapped_verts_coords`: evaluated positions, falling back
/// to original positions when no mapping exists.
pub fn get_mapped_verts_coords(mesh:&Mesh,runtime:&MeshRuntime)->Vec<[f32;3]>{
    if runtime.mapped_vert_coords.len()==mesh.positions.len(){
        runtime.mapped_vert_coords.clone() } else { mesh.positions.clone() } }
/// Whether the edit-mesh modifier path is enabled for evaluation.
pub fn editbmesh_modifier_is_enabled(has_edit_mesh:bool,has_prev_mesh:bool)->bool{
    has_edit_mesh||has_prev_mesh }
#[cfg(test)] mod tests { use super::*;
    #[test] fn runtime_cache(){ let m=Mesh{ positions:vec![[0.0;3];4],
        corner_verts:vec![0,1,2,3], face_offsets:vec![0,4], ..Default::default() };
        let mut rt=MeshRuntime::default();
        assert_eq!(rt.corner_tris_len(&m),2);
        assert_eq!(rt.ensure_corner_tris(&m).len(),2);
        rt.clear_cache(); assert!(rt.corner_tris.is_empty()); } }
