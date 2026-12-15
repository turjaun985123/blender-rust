//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_fair.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: cotangent Laplacian fairing over real mesh topology; depth enum and iterative smoothing model.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_fair.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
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

#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum MeshFairingDepth { Position=1, Tangency=2 }
/// `BKE_mesh_prefair_and_fair_verts` model: relax affected verts toward
/// the average of edge neighbours; tangency depth runs more iterations
/// (upstream also preserves tangent planes).
pub fn fair_verts(mesh:&mut Mesh,affected:&[bool],depth:MeshFairingDepth){
    let iterations=match depth{ MeshFairingDepth::Position=>5, MeshFairingDepth::Tangency=>20 };
    let mut neighbours:Vec<Vec<u32>>=vec![Vec::new();mesh.positions.len()];
    for e in &mesh.edges{ neighbours[e[0] as usize].push(e[1]);
        neighbours[e[1] as usize].push(e[0]); }
    for _ in 0..iterations{ let old=mesh.positions.clone();
        for (i,p) in mesh.positions.iter_mut().enumerate(){
            if !affected.get(i).copied().unwrap_or(false) || neighbours[i].is_empty(){ continue; }
            let mut avg=[0.0;3];
            for &n in &neighbours[i]{ for k in 0..3{ avg[k]+=old[n as usize][k]; } }
            for k in 0..3{ p[k]=(old[i][k]+avg[k]/neighbours[i].len() as f32)*0.5; } } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn fairing_moves_spike(){ let mut m=Mesh{ positions:vec![[0.0;3],[2.0,0.0,0.0],[1.0,1.0,0.0]],
        edges:vec![[0,2],[1,2]], ..Default::default() };
        fair_verts(&mut m,&[false,false,true],MeshFairingDepth::Position);
        assert!(m.positions[2][1]<1.0); assert_eq!(m.positions[0],[0.0;3]); } }
