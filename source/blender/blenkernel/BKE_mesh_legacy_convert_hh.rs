//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_legacy_convert.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: CustomData layer conversion; legacy flag/element arrays converted to generic attribute arrays.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_legacy_convert.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 154;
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

/// Legacy per-element flag bits converted by this header.
pub const LEGACY_FLAG_SELECT: u8=1<<0;
pub const LEGACY_FLAG_HIDE: u8=1<<1;
pub const LEGACY_FLAG_SEAM: u8=1<<2;
pub const LEGACY_FLAG_SHARP: u8=1<<3;
pub fn flags_to_bool(flags:&[u8],bit:u8)->Vec<bool>{ flags.iter().map(|f|f&bit!=0).collect() }
pub fn convert_flags_to_hide_layers(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_HIDE) }
pub fn convert_flags_to_selection_layers(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_SELECT) }
pub fn sharp_faces_from_flags(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_SHARP) }
pub fn sharp_edges_from_flags(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_SHARP) }
pub fn uv_seam_from_flags(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_SEAM) }
/// Legacy MVert positions -> generic position attribute.
pub fn convert_verts_to_positions(legacy:&[[f32;3]])->Vec<[f32;3]>{ legacy.to_vec() }
/// Legacy MEdge pairs -> generic edge attribute.
pub fn convert_edges_to_generic(legacy:&[[u32;2]])->Vec<[u32;2]>{ legacy.to_vec() }
/// Legacy MPoly (loopstart/totloop) -> face offsets.
pub fn convert_polys_to_offsets(polys:&[(u32,u32)])->Vec<u32>{
    let mut out=Vec::with_capacity(polys.len()+1);
    for (start,_) in polys{ out.push(*start); }
    out.push(polys.last().map(|(s,n)|s+n).unwrap_or(0)); out }
/// Legacy MLoop vertex indices -> corner_verts.
pub fn convert_loops_to_corners(loops:&[u32])->Vec<u32>{ loops.to_vec() }
/// Legacy MPoly material indices -> material_index attribute.
pub fn convert_mpoly_to_material_indices(material_indices:&[i16])->Vec<i32>{
    material_indices.iter().map(|i|*i as i32).collect() }
/// Crease/bevel weights stored as bytes -> float attribute in 0..1.
pub fn byte_weight_to_generic(weights:&[u8])->Vec<f32>{
    weights.iter().map(|w|*w as f32/255.0).collect() }
pub fn crease_to_generic(weights:&[u8])->Vec<f32>{ byte_weight_to_generic(weights) }
pub fn bevel_weight_to_generic(weights:&[u8])->Vec<f32>{ byte_weight_to_generic(weights) }
/// UV select flags -> single bool attribute.
pub fn uv_select_to_single_attribute(flags:&[u8])->Vec<bool>{ flags_to_bool(flags,LEGACY_FLAG_SELECT) }
/// Validate legacy MFace indices (`BKE_mesh_mface_index_validate`).
pub fn mface_index_validate(faces:&[[u32;4]],verts_num:usize)->bool{
    faces.iter().all(|f|f.iter().all(|v|(*v as usize)<verts_num)) }
/// Convert quad/tri MFaces to polygons (corner_verts + offsets).
pub fn convert_mfaces_to_mpolys(faces:&[[u32;4]])->(Vec<u32>,Vec<u32>){
    let mut corners=Vec::new(); let mut offsets=vec![0];
    for f in faces{ // v4 == v3 encodes a triangle in legacy data.
        let n=if f[3]==f[2]{3}else{4};
        corners.extend_from_slice(&f[..n]); offsets.push(corners.len() as u32); }
    (corners,offsets) }
/// Strip faces with fewer than 3 distinct verts (`BKE_mesh_strip_loose_faces`).
pub fn strip_loose_faces(mesh:&mut Mesh)->usize{ let before=mesh.faces_num();
    let mut corners=Vec::new(); let mut offsets=vec![0];
    for f in 0..mesh.faces_num(){ let v=mesh.face_verts(f);
        let mut distinct=v.clone(); distinct.sort_unstable(); distinct.dedup();
        if distinct.len()>=3{ corners.extend(&v); offsets.push(corners.len() as u32); } }
    mesh.corner_verts=corners; mesh.face_offsets=offsets; before-mesh.faces_num() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn conversions(){ assert_eq!(convert_polys_to_offsets(&[(0,3),(3,4)]),vec![0,3,7]);
        let (c,o)=convert_mfaces_to_mpolys(&[[0,1,2,2],[0,1,2,3]]);
        assert_eq!(o,vec![0,3,7]); assert_eq!(c.len(),7);
        assert_eq!(byte_weight_to_generic(&[0,255]),vec![0.0,1.0]);
        assert!(mface_index_validate(&[[0,1,2,2]],3)); } }
