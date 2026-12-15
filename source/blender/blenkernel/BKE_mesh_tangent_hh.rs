// Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_tangent.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: full tangent-space orthonormalization and orco tangents; UV-gradient tangent computation modelled.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_tangent.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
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

/// Tangent (xyz) + bitangent sign (w) per corner for one UV map,
/// from position/UV gradients of each triangle (`calc_uv_tangent_*`).
pub fn calc_uv_tangents(mesh:&Mesh,corner_normals:&[[f32;3]],uv_map:&[[f32;2]])
    ->Vec<[f32;4]>{
    let mut tangents=vec![[0.0;3];mesh.corners_num()];
    let mut bitangents=vec![[0.0;3];mesh.corners_num()];
    for f in 0..mesh.faces_num(){ let corners:Vec<usize>=mesh.face_corners(f).collect();
        for i in 1..corners.len().saturating_sub(1){
            let tri=[corners[0],corners[i],corners[i+1]];
            let p:Vec<[f32;3]>=tri.iter().map(|c|mesh.positions[mesh.corner_verts[*c] as usize]).collect();
            let uv:Vec<[f32;2]>=tri.iter().map(|c|uv_map.get(*c).copied().unwrap_or([0.0;2])).collect();
            let e1=sub(p[1],p[0]); let e2=sub(p[2],p[0]);
            let duv1=[uv[1][0]-uv[0][0],uv[1][1]-uv[0][1]];
            let duv2=[uv[2][0]-uv[0][0],uv[2][1]-uv[0][1]];
            let det=duv1[0]*duv2[1]-duv2[0]*duv1[1];
            if det.abs()<f32::EPSILON{ continue; }
            let r=1.0/det;
            let t:[f32;3]=std::array::from_fn(|k|(e1[k]*duv2[1]-e2[k]*duv1[1])*r);
            let b:[f32;3]=std::array::from_fn(|k|(e2[k]*duv1[0]-e1[k]*duv2[0])*r);
            for c in tri{ for k in 0..3{ tangents[c][k]+=t[k]; bitangents[c][k]+=b[k]; } } } }
    (0..mesh.corners_num()).map(|c|{
        let n=corner_normals.get(c).copied().unwrap_or([0.0,0.0,1.0]);
        // Gram-Schmidt against the normal.
        let d=dot(n,tangents[c]);
        let t=normalize(sub(tangents[c],std::array::from_fn(|k|n[k]*d)));
        let sign=if dot(cross(n,t),bitangents[c])<0.0{-1.0}else{1.0};
        [t[0],t[1],t[2],sign] }).collect() }
/// Orco tangents: same computation with 3D orco coords projected to XY.
pub fn calc_orco_tangents(mesh:&Mesh,corner_normals:&[[f32;3]],vert_orco:&[[f32;3]])
    ->Vec<[f32;4]>{
    let uv:Vec<[f32;2]>=(0..mesh.corners_num()).map(|c|{
        let o=vert_orco.get(mesh.corner_verts[c] as usize).copied().unwrap_or([0.0;3]);
        [o[0],o[1]] }).collect();
    calc_uv_tangents(mesh,corner_normals,&uv) }
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{ std::array::from_fn(|i|a[i]-b[i]) }
pub fn dot(a:[f32;3],b:[f32;3])->f32{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
pub fn normalize(v:[f32;3])->[f32;3]{ let l=dot(v,v).sqrt();
    if l<=f32::EPSILON{ [1.0,0.0,0.0] } else { std::array::from_fn(|i|v[i]/l) } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn uv_tangent(){ let m=Mesh{ positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
        corner_verts:vec![0,1,2], face_offsets:vec![0,3], ..Default::default() };
        let t=calc_uv_tangents(&m,&[[0.0,0.0,1.0];3],&[[0.0,0.0],[1.0,0.0],[0.0,1.0]]);
        assert!((t[0][0]-1.0).abs()<1e-5); assert_eq!(t[0][3],1.0); } }
