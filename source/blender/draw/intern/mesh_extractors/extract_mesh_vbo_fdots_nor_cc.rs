//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_nor.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_nor.cc";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";

pub const NOR_AND_FLAG_DEFAULT:i32=0;
pub const NOR_AND_FLAG_SELECT:i32=1;
pub const NOR_AND_FLAG_ACTIVE:i32=-1;
pub const NOR_AND_FLAG_HIDDEN:i32=-2;
pub const ORIGINDEX_NONE:i32=-1;
pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertFormat{pub name:String,pub attr_type:String}
pub fn get_fdots_nor_format(use_hq:bool)->VertFormat{
    VertFormat{name:"norAndFlag".into(),
        attr_type:if use_hq{"SNORM_16_16_16_16"}else{"SNORM_10_10_10_2"}.into()}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PackedNormal{pub xyz:[i32;3],pub w:i32,pub hq:bool}
pub fn convert_normal(n:Float3,use_hq:bool)->PackedNormal{
    let bits=if use_hq{16}else{10};
    let max=((1i32<<(bits-1))-1) as f32;
    PackedNormal{xyz:[0,1,2].map(|i|(n[i].clamp(-1.0,1.0)*max).round() as i32),
        w:0,hq:use_hq}
}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:VertFormat,pub values:Vec<PackedNormal>}
#[derive(Clone,Copy,Debug,Default)]
pub struct BmFaceInput{pub hidden:bool,pub selected:bool,pub is_active:bool,
                       pub normal:Float3}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub faces_num:usize,pub has_bmesh:bool,
    pub face_normals:Vec<Float3>,
    pub orig_index_face:Option<Vec<i32>>,
    pub orig_hide_poly:Vec<bool>,pub orig_select_poly:Vec<bool>,pub orig_act_face:i32,
    pub bm_faces:Vec<BmFaceInput>,pub mapped_bm_faces:Vec<Option<BmFaceInput>>,
}
pub fn extract_face_dot_normals_mapped_bmesh(mr:&MeshRenderData,use_hq:bool,
                                             out:&mut [PackedNormal]){
    let invalid=convert_normal([0.0;3],use_hq);
    for i in 0..mr.faces_num{
        let face=mr.mapped_bm_faces.get(i).copied().flatten();
        out[i]=match face{
            None=>{let mut v=invalid;v.w=NOR_AND_FLAG_HIDDEN;v}
            Some(f) if f.hidden=>{let mut v=invalid;v.w=NOR_AND_FLAG_HIDDEN;v}
            Some(f)=>{
                let mut v=convert_normal(mr.face_normals[i],use_hq);
                if f.selected{
                    v.w=if f.is_active{NOR_AND_FLAG_ACTIVE}else{NOR_AND_FLAG_SELECT};
                }
                v
            }
        };
    }
}
pub fn extract_face_dot_normals_mapped_mesh(mr:&MeshRenderData,use_hq:bool,
                                            out:&mut [PackedNormal]){
    let invalid=convert_normal([0.0;3],use_hq);
    for i in 0..mr.faces_num{
        let face=mr.orig_index_face.as_ref().map(|o|o[i]).unwrap_or(ORIGINDEX_NONE);
        let hidden=face==ORIGINDEX_NONE
            || mr.orig_hide_poly.get(face.max(0) as usize).copied().unwrap_or(false);
        out[i]=if hidden{
            let mut v=invalid;v.w=NOR_AND_FLAG_HIDDEN;v
        } else {
            let mut v=convert_normal(mr.face_normals[i],use_hq);
            if mr.orig_select_poly.get(face as usize).copied().unwrap_or(false){
                v.w=if face==mr.orig_act_face{NOR_AND_FLAG_ACTIVE}else{NOR_AND_FLAG_SELECT};
            }
            v
        };
    }
}
pub fn extract_face_dot_normals_bmesh(mr:&MeshRenderData,use_hq:bool,
                                      out:&mut [PackedNormal]){
    let invalid=convert_normal([0.0;3],use_hq);
    for i in 0..mr.faces_num{
        let face=mr.bm_faces[i];
        out[i]=if face.hidden{
            let mut v=invalid;v.w=NOR_AND_FLAG_HIDDEN;v
        } else {
            let mut v=convert_normal(face.normal,use_hq);
            v.w=if face.selected{
                if face.is_active{NOR_AND_FLAG_ACTIVE}else{NOR_AND_FLAG_SELECT}
            } else {NOR_AND_FLAG_DEFAULT};
            v
        };
    }
}
pub fn extract_face_dot_normals(mr:&MeshRenderData,use_hq:bool)->VertBuf{
    let mut vbo=VertBuf{format:get_fdots_nor_format(use_hq),
        values:vec![PackedNormal::default();mr.faces_num]};
    if mr.extract_type==Some(MeshExtractType::Mesh){
        if mr.has_bmesh{extract_face_dot_normals_mapped_bmesh(mr,use_hq,&mut vbo.values);}
        else{extract_face_dot_normals_mapped_mesh(mr,use_hq,&mut vbo.values);}
    } else {
        extract_face_dot_normals_bmesh(mr,use_hq,&mut vbo.values);
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn hidden_and_active_flags(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::BMesh),faces_num:2,
            bm_faces:vec![
                BmFaceInput{hidden:true,..Default::default()},
                BmFaceInput{selected:true,is_active:true,normal:[0.0,0.0,1.0],
                            ..Default::default()}],
            ..Default::default()};
        let vbo=extract_face_dot_normals(&mr,false);
        assert_eq!(vbo.values[0].w,NOR_AND_FLAG_HIDDEN);
        assert_eq!(vbo.values[1].w,NOR_AND_FLAG_ACTIVE);
        assert_eq!(vbo.format.attr_type,"SNORM_10_10_10_2");
    }
    #[test] fn hq_format(){
        assert_eq!(get_fdots_nor_format(true).attr_type,"SNORM_16_16_16_16");
    }
}
