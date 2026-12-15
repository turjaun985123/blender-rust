//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_remesh_voxel.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: OpenVDB voxel remesh and QuadriFlow; parameter validation, pole fixing and attribute reprojection modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_remesh_voxel.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VoxelRemeshParams { pub voxel_size:f32, pub adaptivity:f32, pub isovalue:f32 }
impl Default for VoxelRemeshParams { fn default()->Self{ Self{
    voxel_size:0.1, adaptivity:0.0, isovalue:0.0 } } }
impl VoxelRemeshParams {
    pub fn validate(&self)->Result<(),&'static str>{
        if self.voxel_size<=0.0{ return Err("voxel size must be positive"); }
        if !(0.0..=1.0).contains(&self.adaptivity){ return Err("adaptivity out of range"); }
        Ok(()) }
    /// Grid resolution needed to cover `extent` at this voxel size.
    pub fn grid_resolution(&self,extent:[f32;3])->[usize;3]{
        std::array::from_fn(|i|(extent[i]/self.voxel_size).ceil().max(1.0) as usize) }
}
/// `BKE_mesh_remesh_voxel_fix_poles`: vertices where more than the
/// regular number of quads meet are poles; report them.
pub fn fix_poles(mesh:&Mesh)->Vec<u32>{
    let mut valence=vec![0u32;mesh.positions.len()];
    for e in &mesh.edges{ valence[e[0] as usize]+=1; valence[e[1] as usize]+=1; }
    valence.iter().enumerate().filter(|(_,v)|**v>4).map(|(i,_)|i as u32).collect() }
/// `mesh_remesh_reproject_attributes`: nearest-source-vertex transfer.
pub fn reproject_attributes(src_positions:&[[f32;3]],src_values:&[f32],
    dst_positions:&[[f32;3]])->Vec<f32>{
    dst_positions.iter().map(|p|{ let mut best=(f32::INFINITY,0.0);
        for (i,q) in src_positions.iter().enumerate(){
            let d=(0..3).map(|k|(p[k]-q[k]).powi(2)).sum::<f32>();
            if d<best.0{ best=(d,src_values.get(i).copied().unwrap_or(0.0)); } }
        best.1 }).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn params_and_reproject(){ let p=VoxelRemeshParams::default();
        assert!(p.validate().is_ok()); assert_eq!(p.grid_resolution([1.0,0.5,0.0]),[10,5,1]);
        assert_eq!(reproject_attributes(&[[0.0;3],[10.0,0.0,0.0]],&[1.0,2.0],
            &[[1.0,0.0,0.0],[9.0,0.0,0.0]]),vec![1.0,2.0]); } }
