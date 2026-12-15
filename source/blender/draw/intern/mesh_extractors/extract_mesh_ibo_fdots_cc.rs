// Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_fdots.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_fdots.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written";

pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct IndexBuf{pub prim:&'static str,pub indices:Vec<u32>,pub index_max:usize,
                    pub uses_restart:bool}
impl IndexBuf{
    pub fn new(prim:&'static str,indices:Vec<u32>,index_max:usize)->Self{
        Self{prim,indices,index_max,uses_restart:false}}
}
pub fn face_corner_next(face:&std::ops::Range<usize>,corner:usize)->usize{
    if corner+1>=face.end{face.start}else{corner+1}}
pub fn edge_from_corners(face:&std::ops::Range<usize>,corner:usize)->[u32;2]{
    [corner as u32,face_corner_next(face,corner) as u32]}
pub fn poly_to_tri_count(faces:usize,corners:usize)->usize{
    corners.saturating_sub(2*faces)}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub faces_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub hide_poly:Vec<bool>,pub use_subsurf_fdots:bool,pub facedot_tags:Vec<bool>,
    pub bm_face_hidden:Vec<bool>,pub bm_totface:usize,
}
pub fn calc_face_visibility_mesh(mr:&MeshRenderData)->Vec<usize>{
    (0..mr.faces_num).filter(|&f|{
        if mr.hide_poly.get(f).copied().unwrap_or(false){return false;}
        if mr.use_subsurf_fdots{
            let mut range=mr.face_offsets[f] as usize..mr.face_offsets[f+1] as usize;
            return range.any(|c|mr.facedot_tags
                .get(mr.corner_verts[c] as usize).copied().unwrap_or(false));
        }
        true}).collect()
}
pub fn index_mask_to_ibo(mask:&[usize])->IndexBuf{
    let max_index=mask.iter().max().map(|m|m+1).unwrap_or(0);
    IndexBuf::new("points",mask.iter().map(|&i|i as u32).collect(),max_index)
}
pub fn extract_face_dots_mesh(mr:&MeshRenderData)->IndexBuf{
    index_mask_to_ibo(&calc_face_visibility_mesh(mr))}
pub fn extract_face_dots_bmesh(mr:&MeshRenderData)->IndexBuf{
    let visible:Vec<usize>=(0..mr.bm_totface)
        .filter(|&i|!mr.bm_face_hidden.get(i).copied().unwrap_or(false)).collect();
    index_mask_to_ibo(&visible)
}
pub fn extract_face_dots(mr:&MeshRenderData)->IndexBuf{
    if mr.extract_type==Some(MeshExtractType::Mesh){extract_face_dots_mesh(mr)}
    else{extract_face_dots_bmesh(mr)}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn hidden_excluded(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),faces_num:3,
            hide_poly:vec![false,true,false],..Default::default()};
        assert_eq!(extract_face_dots(&mr).indices,vec![0,2]);
    }
    #[test] fn subsurf_tags(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),faces_num:2,
            face_offsets:vec![0,3,6],corner_verts:vec![0,1,2,3,4,5],
            use_subsurf_fdots:true,facedot_tags:vec![false,false,false,true,false,false],
            ..Default::default()};
        assert_eq!(extract_face_dots(&mr).indices,vec![1]);
    }
}
