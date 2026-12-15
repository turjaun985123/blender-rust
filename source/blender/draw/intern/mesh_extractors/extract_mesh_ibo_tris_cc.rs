//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_tris.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_tris.cc";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written-partial: subdiv triangle buffer build on device is a CPU stand-in";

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
pub struct SortedFaceData{pub visible_tris_num:usize,
    pub face_tri_offsets:Option<Vec<i32>>,pub tris_num_by_material:Vec<i32>}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_tris:Vec<[i32;3]>,pub hide_poly:Vec<bool>,
    pub bm_face_hidden:Vec<bool>,pub bm_face_offsets:Vec<i32>,
    pub bm_looptris:Vec<[i32;3]>,pub bm_totface:usize,pub bm_totloop:usize,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_triangles:usize,pub num_subdiv_loops:usize,
    pub mat_start:Vec<i32>,pub mat_end:Vec<i32>}
#[derive(Clone,Debug,Default)]
pub struct MeshBatchCache{pub mat_len:usize,pub tris_per_mat:Vec<Option<IndexBuf>>}

fn face_triangles_range(offsets:&[i32],face:usize)->std::ops::Range<usize>{
    let start=poly_to_tri_count(face,offsets[face] as usize);
    let len=(offsets[face+1]-offsets[face]-2).max(0) as usize;
    start..start+len
}
pub fn extract_tris_mesh(mr:&MeshRenderData,sorted:&SortedFaceData)->IndexBuf{
    if sorted.face_tri_offsets.is_none(){
        debug_assert_eq!(sorted.visible_tris_num,mr.corner_tris.len());
        let idx=mr.corner_tris.iter().flat_map(|t|t.iter().map(|&x|x as u32)).collect();
        return IndexBuf::new("tris",idx,mr.corners_num);
    }
    let offsets=sorted.face_tri_offsets.as_ref().unwrap();
    let mut data=vec![0u32;sorted.visible_tris_num*3];
    for face in 0..mr.face_offsets.len()-1{
        if mr.hide_poly.get(face).copied().unwrap_or(false){continue;}
        let range=face_triangles_range(&mr.face_offsets,face);
        let dst=offsets[face] as usize;
        for (k,t) in range.enumerate(){
            for j in 0..3{data[(dst+k)*3+j]=mr.corner_tris[t][j] as u32;}
        }
    }
    IndexBuf::new("tris",data,mr.corners_num)
}
pub fn extract_tris_bmesh(mr:&MeshRenderData,sorted:&SortedFaceData)->IndexBuf{
    let offsets=sorted.face_tri_offsets.as_ref().expect("sorted offsets");
    let mut data=vec![0u32;sorted.visible_tris_num*3];
    for face in 0..mr.bm_totface{
        if mr.bm_face_hidden.get(face).copied().unwrap_or(false){continue;}
        let range=face_triangles_range(&mr.bm_face_offsets,face);
        let dst=offsets[face] as usize;
        for (k,t) in range.enumerate(){
            for j in 0..3{data[(dst+k)*3+j]=mr.bm_looptris[t][j] as u32;}
        }
    }
    IndexBuf::new("tris",data,mr.bm_totloop)
}
pub fn create_material_subranges(sorted:&SortedFaceData,tris_ibo:&IndexBuf,
                                 ibos:&mut [Option<IndexBuf>]){
    let mut mat_start=0i32;
    for (i,&mat_tri_len) in sorted.tris_num_by_material.iter().enumerate(){
        let start=(mat_start*3) as usize;
        let len=(mat_tri_len*3) as usize;
        let mut sub=IndexBuf::new("tris",
            tris_ibo.indices[start..start+len].to_vec(),tris_ibo.index_max);
        sub.uses_restart=tris_ibo.uses_restart;
        ibos[i]=Some(sub);
        mat_start+=mat_tri_len;
    }
}
pub fn extract_tris(mr:&MeshRenderData,sorted:&SortedFaceData)->IndexBuf{
    if mr.extract_type==Some(MeshExtractType::Mesh){extract_tris_mesh(mr,sorted)}
    else{extract_tris_bmesh(mr,sorted)}
}
pub fn extract_tris_subdiv(cache:&SubdivCache,batch:&mut MeshBatchCache)->IndexBuf{
    // Device-built upstream; CPU stand-in emits two tris per quad in order.
    let quads=cache.num_subdiv_triangles/2;
    let mut idx=Vec::with_capacity(cache.num_subdiv_triangles*3);
    for q in 0..quads{
        let s=(q*4) as u32;
        idx.extend([s,s+1,s+2,s,s+2,s+3]);
    }
    let ibo=IndexBuf::new("tris",idx,cache.num_subdiv_loops);
    if !batch.tris_per_mat.is_empty(){
        for i in 0..batch.mat_len{
            let start=(cache.mat_start[i]*6) as usize;
            let len=((cache.mat_end[i]-cache.mat_start[i])*6) as usize;
            batch.tris_per_mat[i]=Some(IndexBuf::new("tris",
                ibo.indices[start..start+len].to_vec(),ibo.index_max));
        }
    }
    ibo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn direct_copy(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:3,
            face_offsets:vec![0,3],corner_tris:vec![[0,1,2]],..Default::default()};
        let sorted=SortedFaceData{visible_tris_num:1,..Default::default()};
        assert_eq!(extract_tris(&mr,&sorted).indices,vec![0,1,2]);
    }
    #[test] fn material_ranges(){
        let sorted=SortedFaceData{visible_tris_num:2,tris_num_by_material:vec![1,1],
            ..Default::default()};
        let ibo=IndexBuf::new("tris",vec![0,1,2,3,4,5],6);
        let mut ibos=vec![None,None];
        create_material_subranges(&sorted,&ibo,&mut ibos);
        assert_eq!(ibos[1].as_ref().unwrap().indices,vec![3,4,5]);
    }
}
