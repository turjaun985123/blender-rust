//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_topology_state.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_topology_state.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Snapshot of the arrays defining mesh topology (`MeshTopologyState`).
/// Comparing snapshots detects topology changes without comparing
/// positions or attributes.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct MeshTopologyState { pub edge_verts:Vec<[i32;2]>, pub corner_verts:Vec<i32>,
    pub corner_edges:Vec<i32>, pub face_offset_indices:Vec<i32> }
impl MeshTopologyState {
    pub fn new(edge_verts:Vec<[i32;2]>,corner_verts:Vec<i32>,
        corner_edges:Vec<i32>,face_offset_indices:Vec<i32>)->Self{
        Self{ edge_verts, corner_verts, corner_edges, face_offset_indices } }
    /// `same_topology_as`: all four topology arrays identical.
    pub fn same_topology_as(&self,other:&MeshTopologyState)->bool{ self==other }
    pub fn verts_num_hint(&self)->usize{
        self.corner_verts.iter().max().map(|m|(*m+1).max(0) as usize).unwrap_or(0) }
    pub fn faces_num(&self)->usize{ self.face_offset_indices.len().saturating_sub(1) }
    pub fn corners_num(&self)->usize{ self.corner_verts.len() }
    pub fn edges_num(&self)->usize{ self.edge_verts.len() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn topology_compare(){ let a=MeshTopologyState::new(
        vec![[0,1],[1,2],[2,0]],vec![0,1,2],vec![0,1,2],vec![0,3]);
        let b=a.clone(); assert!(a.same_topology_as(&b));
        let mut c=a.clone(); c.corner_verts[0]=1; assert!(!a.same_topology_as(&c));
        assert_eq!(a.faces_num(),1); } }
