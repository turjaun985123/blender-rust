//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_uvselect.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: ranked-bitspan/grouped-span storage; UV selection topology queries modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_uvselect.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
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

use std::collections::HashMap;
/// Topology view used by UV selection (`UVSelectTopology`).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct UvSelectTopology { pub mesh:Mesh, pub hide_poly:Vec<bool>,
    pub uv_map:Vec<[f32;2]>, vert_to_corner:HashMap<u32,Vec<usize>>,
    edge_to_corner:HashMap<(u32,u32),Vec<usize>> }
impl UvSelectTopology {
    pub fn from_mesh(mesh:Mesh,hide_poly:Vec<bool>,uv_map:Vec<[f32;2]>)->Self{
        let mut vert_to_corner:HashMap<u32,Vec<usize>>=HashMap::new();
        let mut edge_to_corner:HashMap<(u32,u32),Vec<usize>>=HashMap::new();
        for f in 0..mesh.faces_num(){ let v=mesh.face_verts(f);
            for (i,vert) in v.iter().enumerate(){
                let corner=mesh.face_offsets[f] as usize+i;
                vert_to_corner.entry(*vert).or_default().push(corner);
                let next=v[(i+1)%v.len()];
                edge_to_corner.entry((*vert).min(next),(*vert).max(next))
                    .or_default().push(corner); } }
        Self{ mesh, hide_poly, uv_map, vert_to_corner, edge_to_corner } }
    pub fn is_empty(&self)->bool{ self.mesh.corners_num()==0 }
    pub fn face_of_corner(&self,corner:usize)->Option<usize>{
        (0..self.mesh.faces_num()).find(|&f|self.mesh.face_corners(f).contains(&corner)) }
    /// Next/previous corner within the same face (wrapping).
    pub fn face_corner_next(&self,corner:usize)->usize{
        let f=self.face_of_corner(corner).unwrap_or(0); let r=self.mesh.face_corners(f);
        if corner+1<r.end{ corner+1 } else { r.start } }
    pub fn face_corner_prev(&self,corner:usize)->usize{
        let f=self.face_of_corner(corner).unwrap_or(0); let r=self.mesh.face_corners(f);
        if corner>r.start{ corner-1 } else { r.end-1 } }
    pub fn vert_corners(&self,vert:u32)->&[usize]{
        self.vert_to_corner.get(&vert).map(|v|v.as_slice()).unwrap_or(&[]) }
    pub fn edge_corners(&self,a:u32,b:u32)->&[usize]{
        self.edge_to_corner.get(&(a.min(b),a.max(b))).map(|v|v.as_slice()).unwrap_or(&[]) }
    pub fn is_face_hidden(&self,face:usize)->bool{
        self.hide_poly.get(face).copied().unwrap_or(false) }
    /// Corners sharing the UV coordinate of `corner` (UV-vertex group).
    pub fn uv_vertex_group(&self,corner:usize,limit:f32)->Vec<usize>{
        let Some(&uv)=self.uv_map.get(corner) else { return Vec::new() };
        self.uv_map.iter().enumerate()
            .filter(|(_,o)|(o[0]-uv[0]).abs()<=limit&&(o[1]-uv[1]).abs()<=limit)
            .map(|(i,_)|i).collect() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn uv_topology(){ let m=Mesh{ positions:vec![[0.0;3];4],
        corner_verts:vec![0,1,2,3], face_offsets:vec![0,4], ..Default::default() };
        let t=UvSelectTopology::from_mesh(m,vec![false],
            vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]]);
        assert_eq!(t.face_corner_next(3),0); assert_eq!(t.face_corner_prev(0),3);
        assert_eq!(t.vert_corners(2),&[2]); assert!(!t.is_empty()); } }
