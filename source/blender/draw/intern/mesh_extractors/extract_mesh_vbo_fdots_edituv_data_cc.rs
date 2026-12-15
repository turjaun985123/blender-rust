//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_edituv_data.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_edituv_data.cc";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

pub const VFLAG_FACE_ACTIVE:u8=1<<0;
pub const VFLAG_FACE_SELECTED:u8=1<<1;
pub const VFLAG_FACE_FREESTYLE:u8=1<<2;
pub const VFLAG_FACE_UV_ACTIVE:u8=1<<6;
pub const VFLAG_FACE_UV_SELECT:u8=1<<7;
pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EditLoopData{pub v_flag:u8,pub e_flag:u8,pub crease:u8,pub bweight:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Copy,Debug,Default)]
pub struct FaceFlags{pub active:bool,pub selected:bool,pub active_uv:bool,
    pub hidden:bool,pub uv_selected:bool,pub freestyle:Option<bool>}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub alias:String,pub values:Vec<EditLoopData>}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub faces_num:usize,pub has_bmesh:bool,
    pub orig_index_face:Option<Vec<i32>>,
    pub bm_faces:Vec<FaceFlags>,pub bm_uv_offset:i32,
    pub orig_bm_faces:Vec<FaceFlags>,
    pub orig_act_face:i32,pub orig_select_poly:Vec<bool>,
    pub has_uv_map:bool,pub orig_face_hidden:Vec<bool>,
    pub orig_face_uv_selected:Vec<bool>,
}
fn face_flag(face:&FaceFlags,has_uv:bool,value:&mut EditLoopData){
    if face.active{value.v_flag|=VFLAG_FACE_ACTIVE;}
    if face.selected{value.v_flag|=VFLAG_FACE_SELECTED;}
    if face.active_uv{value.v_flag|=VFLAG_FACE_UV_ACTIVE;}
    if has_uv && !face.hidden && face.uv_selected{value.v_flag|=VFLAG_FACE_UV_SELECT;}
    if face.freestyle==Some(true){value.v_flag|=VFLAG_FACE_FREESTYLE;}
}
pub fn extract_face_dots_edituv_data_bmesh(mr:&MeshRenderData,out:&mut [EditLoopData]){
    for (i,face) in mr.bm_faces.iter().enumerate(){
        let mut value=EditLoopData::default();
        face_flag(face,mr.bm_uv_offset!=-1,&mut value);
        out[i]=value;
    }
}
pub fn extract_face_dots_edituv_data_mapped_bmesh(mr:&MeshRenderData,out:&mut [EditLoopData]){
    let Some(orig_index)=&mr.orig_index_face else {
        out.fill(EditLoopData::default());
        return;
    };
    for face in 0..mr.faces_num{
        let mut value=EditLoopData::default();
        if orig_index[face]!=ORIGINDEX_NONE{
            face_flag(&mr.orig_bm_faces[orig_index[face] as usize],
                      mr.bm_uv_offset!=-1,&mut value);
        }
        out[face]=value;
    }
}
pub fn extract_face_dots_edituv_data_mapped_mesh(mr:&MeshRenderData,out:&mut [EditLoopData]){
    for face in 0..mr.faces_num{
        let mut value=EditLoopData::default();
        let orig=mr.orig_index_face.as_ref().map(|o|o[face]).unwrap_or(ORIGINDEX_NONE);
        if orig!=ORIGINDEX_NONE{
            let orig=orig as usize;
            if orig as i32==mr.orig_act_face{value.v_flag|=VFLAG_FACE_ACTIVE;}
            if mr.orig_select_poly.get(orig).copied().unwrap_or(false){
                value.v_flag|=VFLAG_FACE_SELECTED;
            }
            if mr.has_uv_map{
                if orig as i32==mr.orig_act_face{value.v_flag|=VFLAG_FACE_UV_ACTIVE;}
                if !mr.orig_face_hidden.get(orig).copied().unwrap_or(false)
                    && mr.orig_face_uv_selected.get(orig).copied().unwrap_or(false){
                    value.v_flag|=VFLAG_FACE_UV_SELECT;
                }
            }
        }
        out[face]=value;
    }
}
pub fn extract_face_dots_edituv_data(mr:&MeshRenderData)->VertBuf{
    let mut vbo=VertBuf{name:"data".into(),alias:"flag".into(),
        values:vec![EditLoopData::default();mr.faces_num]};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        extract_face_dots_edituv_data_bmesh(mr,&mut vbo.values);
    } else if mr.has_bmesh {
        extract_face_dots_edituv_data_mapped_bmesh(mr,&mut vbo.values);
    } else {
        extract_face_dots_edituv_data_mapped_mesh(mr,&mut vbo.values);
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn mapped_without_orig_layer_zeroed(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),faces_num:2,
            has_bmesh:true,..Default::default()};
        let vbo=extract_face_dots_edituv_data(&mr);
        assert!(vbo.values.iter().all(|v|v.v_flag==0));
    }
    #[test] fn bmesh_active_uv(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::BMesh),faces_num:1,
            bm_faces:vec![FaceFlags{active_uv:true,uv_selected:true,..Default::default()}],
            bm_uv_offset:0,..Default::default()};
        assert_eq!(extract_face_dots_edituv_data(&mr).values[0].v_flag,
                   VFLAG_FACE_UV_ACTIVE|VFLAG_FACE_UV_SELECT);
    }
}
