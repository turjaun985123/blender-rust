//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_sculpt_data.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_sculpt_data.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: face-set overlay color hash and subdiv interleave shader are stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SculptData{pub face_set_color:[u8;4],pub mask:f32}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub attrs:Vec<(String,String)>,pub values:Vec<SculptData>,
                   pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub face_sets_color_default:i32,pub face_sets_color_seed:i32,
    pub sculpt_mask:Vec<f32>,pub sculpt_face_set:Vec<i32>,
    pub bm_faces:Vec<BmFace>,
    pub bm_mask:Vec<Option<f32>>,pub bm_face_set:Vec<Option<i32>>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub corner_verts:Vec<usize>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,
    pub subdiv_loop_face_index:Vec<i32>,pub subdiv_mask:Vec<f32>}

pub fn sculpt_data_format()->Vec<(String,String)>{
    vec![("fset".into(),"UNORM_8_8_8_8".into()),
         ("msk".into(),"SFLOAT_32".into())]
}
/// Deterministic stand-in for the face-set overlay color hash.
pub fn face_set_overlay_color_get(face_set_id:i32,seed:i32)->[u8;4]{
    let mut h=(face_set_id as u32).wrapping_mul(0x9E3779B1)
        ^ (seed as u32).wrapping_mul(0x85EBCA6B);
    let mut color=[0u8;4];
    for c in color.iter_mut().take(3){
        h^=h<<13; h^=h>>17; h^=h<<5;
        *c=(h & 0xff) as u8;
    }
    color[3]=255;
    color
}
fn face_set_color(mr:&MeshRenderData,face_set_id:Option<i32>)->[u8;4]{
    match face_set_id{
        Some(id) if id!=mr.face_sets_color_default=>
            face_set_overlay_color_get(id,mr.face_sets_color_seed),
        _=>[255;4],
    }
}
pub fn extract_sculpt_data(mr:&MeshRenderData)->VertBuf{
    let mut vbo=VertBuf{attrs:sculpt_data_format(),
        values:vec![SculptData::default();mr.corners_num],on_device:false};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for (face_index,face) in mr.bm_faces.iter().enumerate(){
            let color=face_set_color(mr,
                mr.bm_face_set.get(face_index).copied().flatten());
            for (i,&corner) in face.corners.iter().enumerate(){
                let mask=mr.bm_mask.get(face.corner_verts[i])
                    .copied().flatten().unwrap_or(0.0);
                vbo.values[corner]=SculptData{face_set_color:color,mask};
            }
        }
    } else {
        for face in 0..mr.face_offsets.len()-1{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            let color=face_set_color(mr,mr.sculpt_face_set.get(face).copied());
            for corner in range{
                let mask=if mr.sculpt_mask.is_empty(){0.0}
                    else{mr.sculpt_mask[mr.corner_verts[corner] as usize]};
                vbo.values[corner]=SculptData{face_set_color:color,mask};
            }
        }
    }
    vbo
}
pub fn extract_sculpt_data_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->VertBuf{
    let mut vbo=VertBuf{attrs:sculpt_data_format(),
        values:vec![SculptData::default();cache.num_subdiv_loops],on_device:true};
    for i in 0..cache.num_subdiv_loops{
        let face_index=cache.subdiv_loop_face_index[i] as usize;
        let mut color=face_set_color(mr,mr.sculpt_face_set.get(face_index).copied());
        // Upstream copies only RGB into the face-set buffer.
        color[3]=255;
        let mask=cache.subdiv_mask.get(i).copied().unwrap_or(0.0);
        vbo.values[i]=SculptData{face_set_color:color,mask};
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn default_face_set_white(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:3,
            face_offsets:vec![0,3],corner_verts:vec![0,1,2],
            face_sets_color_default:1,sculpt_face_set:vec![1],
            sculpt_mask:vec![0.1,0.2,0.3],..Default::default()};
        let vbo=extract_sculpt_data(&mr);
        assert_eq!(vbo.values[0].face_set_color,[255;4]);
        assert_eq!(vbo.values[2].mask,0.3);
    }
    #[test] fn non_default_colored(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:3,
            face_offsets:vec![0,3],corner_verts:vec![0,1,2],
            face_sets_color_default:1,face_sets_color_seed:7,
            sculpt_face_set:vec![2],..Default::default()};
        assert_ne!(extract_sculpt_data(&mr).values[0].face_set_color,[255;4]);
    }
}
