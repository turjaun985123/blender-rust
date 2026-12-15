//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_paint_overlay_flag.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_paint_overlay_flag.cc";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: subdiv flag build shader is a CPU stand-in";

pub const ME_EDIT_PAINT_FACE_SEL:i32=1<<3;
pub const ME_EDIT_PAINT_VERT_SEL:i32=1<<5;
pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<i32>,
                   pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize,pub loose_indices_num:usize,pub verts_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub orig_editflag:i32,pub select_poly:Vec<bool>,pub select_vert:Vec<bool>,
    pub hide_poly:Vec<bool>,pub has_edit_mesh:bool,
    pub orig_index_vert:Option<Vec<i32>>,
    pub bm_faces:Vec<BmFace>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub hidden:bool}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub full_vbo_size:usize,
    pub subdiv_corner_flags:Vec<i32>}

pub fn extract_paint_overlay_flags_mesh(mr:&MeshRenderData,flags:&mut [i32]){
    let use_face_select=mr.orig_editflag & ME_EDIT_PAINT_FACE_SEL!=0;
    let selection:Option<&[bool]>=if use_face_select{Some(&mr.select_poly)}
        else if mr.orig_editflag & ME_EDIT_PAINT_VERT_SEL!=0{Some(&mr.select_vert)}
        else{None};
    let orig_indices:Option<&[i32]>=if mr.has_edit_mesh{
        mr.orig_index_vert.as_deref()}else{None};
    if selection.map(|s|s.is_empty()).unwrap_or(true)
        && mr.hide_poly.is_empty() && orig_indices.is_none(){
        flags.fill(0);
        return;
    }
    for face in 0..mr.face_offsets.len()-1{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        if mr.hide_poly.get(face).copied().unwrap_or(false){
            for corner in range{flags[corner]=-1;}
            continue;
        }
        for corner in range{
            let vert=mr.corner_verts[corner] as usize;
            flags[corner]=if orig_indices.map(|o|o[vert]==ORIGINDEX_NONE).unwrap_or(false){
                -1
            } else if let Some(sel)=selection{
                if sel.is_empty(){0}
                else if sel[if use_face_select{face}else{vert}]{1}else{0}
            } else {0};
        }
    }
}
pub fn extract_edit_flags_bmesh(mr:&MeshRenderData,flags:&mut [i32]){
    for face in &mr.bm_faces{
        let value=if face.hidden{-1}else{0};
        for &corner in &face.corners{flags[corner]=value;}
    }
}
pub fn get_paint_overlay_flag_format()->(String,String){
    ("paint_overlay_flag".into(),"SINT_32".into())}
pub fn extract_paint_overlay_flags(mr:&MeshRenderData)->VertBuf{
    let (name,attr_type)=get_paint_overlay_flag_format();
    let size=mr.corners_num+mr.loose_indices_num;
    let mut vbo=VertBuf{name,attr_type,values:vec![0;size],on_device:false};
    let (corners,loose)=vbo.values.split_at_mut(mr.corners_num);
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_paint_overlay_flags_mesh(mr,corners);
    } else {
        extract_edit_flags_bmesh(mr,corners);
    }
    loose.fill(0);
    vbo
}
pub fn update_loose_flags(cache:&SubdivCache,flags:&mut VertBuf){
    for i in cache.num_subdiv_loops..cache.full_vbo_size{flags.values[i]=0;}
}
pub fn extract_paint_overlay_flags_subdiv(_mr:&MeshRenderData,cache:&SubdivCache)->VertBuf{
    let (name,attr_type)=get_paint_overlay_flag_format();
    let mut vbo=VertBuf{name,attr_type,
        values:vec![0;cache.full_vbo_size],on_device:true};
    vbo.values[..cache.num_subdiv_loops]
        .copy_from_slice(&cache.subdiv_corner_flags[..cache.num_subdiv_loops]);
    update_loose_flags(cache,&mut vbo);
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn face_select_and_hidden(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:6,face_offsets:vec![0,3,6],corner_verts:vec![0,1,2,0,1,2],
            orig_editflag:ME_EDIT_PAINT_FACE_SEL,select_poly:vec![true,true],
            hide_poly:vec![false,true],..Default::default()};
        assert_eq!(extract_paint_overlay_flags(&mr).values,vec![1,1,1,-1,-1,-1]);
    }
    #[test] fn vert_select_unmapped(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:3,verts_num:3,face_offsets:vec![0,3],
            corner_verts:vec![0,1,2],orig_editflag:ME_EDIT_PAINT_VERT_SEL,
            select_vert:vec![true,true,false],has_edit_mesh:true,
            orig_index_vert:Some(vec![0,-1,2]),..Default::default()};
        assert_eq!(extract_paint_overlay_flags(&mr).values,vec![1,-1,0]);
    }
}
