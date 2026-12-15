//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_mirror.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: modifier bisect/clipping geometry; axis mirroring and merge-map logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_mirror.hh";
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

/// Mirror positions across the plane through origin with normal axis
/// `axis` (0=X,1=Y,2=Z) — `BKE_mesh_mirror_apply_mirror_on_axis` core.
pub fn mirror_positions(positions:&[[f32;3]],axis:usize)->Vec<[f32;3]>{
    positions.iter().map(|p|{ let mut q=*p; q[axis.min(2)]*=-1.0; q }).collect() }
/// Apply mirroring to a mesh: duplicate geometry mirrored, merging
/// verts within `dist` of the mirror plane. Returns vert merge map
/// (new index -> original index, -1 for merged-away).
pub fn apply_mirror_on_axis(mesh:&mut Mesh,axis:usize,dist:f32)->Vec<i32>{
    let axis=axis.min(2); let orig_verts=mesh.positions.len();
    let mirrored=mirror_positions(&mesh.positions.clone(),axis);
    let mut merge_map:Vec<i32>=(0..orig_verts as i32).collect();
    let mut remap:Vec<u32>=(0..orig_verts as u32).collect();
    for (i,p) in mirrored.iter().enumerate(){
        if mesh.positions[i][axis].abs()<=dist{ remap[i]=i as u32; merge_map.push(i as i32); }
        else { remap[i]=mesh.positions.len() as u32; mesh.positions.push(*p);
            merge_map.push(-1); } }
    let orig_faces:Vec<Vec<u32>>=(0..mesh.faces_num()).map(|f|mesh.face_verts(f)).collect();
    for face in orig_faces{ let mut mirrored_face:Vec<u32>=
            face.iter().map(|v|remap[*v as usize]).collect();
        mirrored_face.reverse(); // keep winding outward
        mesh.corner_verts.extend(&mirrored_face);
        let end=mesh.corner_verts.len() as u32; mesh.face_offsets.push(end); }
    merge_map }
/// Bisect test: which side of a mirror plane each vert lies on.
pub fn bisect_side(positions:&[[f32;3]],plane_no:[f32;3],plane_co:[f32;3])->Vec<i32>{
    positions.iter().map(|p|{ let d=(0..3).map(|i|(p[i]-plane_co[i])*plane_no[i]).sum::<f32>();
        if d>0.0{1}else if d<0.0{-1}else{0} }).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn mirror(){ let mut m=Mesh{ positions:vec![[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
        corner_verts:vec![0,1,2], face_offsets:vec![0,3], ..Default::default() };
        let map=apply_mirror_on_axis(&mut m,0,0.001);
        assert_eq!(m.faces_num(),2); assert_eq!(m.positions.len(),4);
        assert_eq!(map.len(),6); } }
