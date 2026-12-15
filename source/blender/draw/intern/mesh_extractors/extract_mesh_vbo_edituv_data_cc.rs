//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_data.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_data.cc";
pub const ORIGINAL_LINES: u32 = 399;
pub const STATUS: &str = "written";

pub const VFLAG_FACE_ACTIVE:u8=1<<0;
pub const VFLAG_FACE_SELECTED:u8=1<<1;
pub const VFLAG_FACE_FREESTYLE:u8=1<<2;
pub const VFLAG_VERT_UV_SELECT:u8=1<<3;
pub const VFLAG_VERT_UV_PINNED:u8=1<<4;
pub const VFLAG_EDGE_UV_SELECT:u8=1<<5;
pub const VFLAG_FACE_UV_ACTIVE:u8=1<<6;
pub const VFLAG_FACE_UV_SELECT:u8=1<<7;
pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EditLoopData{pub v_flag:u8,pub e_flag:u8,pub crease:u8,pub bweight:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub alias:String,pub values:Vec<EditLoopData>}
pub fn edituv_data_format()->(String,String){("data".into(),"flag".into())}

#[derive(Clone,Copy,Debug,Default)]
pub struct FaceFlags{pub active:bool,pub selected:bool,pub active_uv:bool,
    pub hidden:bool,pub uv_selected:bool,pub freestyle:Option<bool>}
#[derive(Clone,Copy,Debug,Default)]
pub struct LoopFlags{pub pinned:bool,pub uv_selected:bool,pub edge_uv_selected:bool}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,pub has_bmesh:bool,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,
    pub orig_index_vert:Option<Vec<i32>>,pub orig_index_edge:Option<Vec<i32>>,
    pub orig_index_face:Option<Vec<i32>>,
    pub orig_face_offsets:Vec<i32>,pub orig_corner_edges:Vec<i32>,
    pub orig_act_face:i32,pub orig_select_poly:Vec<bool>,
    // Resolved UV selection state for original-mesh corners/faces.
    pub has_uv_map:bool,pub orig_face_hidden:Vec<bool>,
    pub orig_face_uv_selected:Vec<bool>,pub orig_corner_uv_selected:Vec<bool>,
    pub orig_corner_edge_uv_selected:Vec<bool>,pub uv_pin:Vec<bool>,
    // BMesh inputs.
    pub bm_faces:Vec<FaceFlags>,pub bm_face_corners:Vec<Vec<usize>>,
    pub bm_loops:Vec<LoopFlags>,pub bm_uv_offset:i32,
    /// For mapped paths: original face/loop flag lookup by original index,
    /// plus loop index sharing each original face edge.
    pub orig_bm_faces:Vec<FaceFlags>,pub orig_bm_loops:Vec<LoopFlags>,
    pub orig_face_edge_loop:Vec<Vec<(i32,usize)>>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,
    pub subdiv_loop_face_index:Vec<i32>,pub verts_orig_index:Vec<i32>,
    pub edges_orig_index:Vec<i32>}

fn get(v:&[bool],i:usize)->bool{v.get(i).copied().unwrap_or(false)}
pub fn face_flag(face:&FaceFlags,has_uv:bool,value:&mut EditLoopData){
    if face.active{value.v_flag|=VFLAG_FACE_ACTIVE;}
    if face.selected{value.v_flag|=VFLAG_FACE_SELECTED;}
    if face.active_uv{value.v_flag|=VFLAG_FACE_UV_ACTIVE;}
    if has_uv && !face.hidden && face.uv_selected{value.v_flag|=VFLAG_FACE_UV_SELECT;}
    if face.freestyle==Some(true){value.v_flag|=VFLAG_FACE_FREESTYLE;}
}
pub fn loop_flag(l:&LoopFlags,has_uv:bool,value:&mut EditLoopData){
    if !has_uv{return;}
    if l.pinned{value.v_flag|=VFLAG_VERT_UV_PINNED;}
    if l.uv_selected{value.v_flag|=VFLAG_VERT_UV_SELECT;}
}
pub fn loop_edge_flag(l:&LoopFlags,has_uv:bool,value:&mut EditLoopData){
    if !has_uv{return;}
    if l.edge_uv_selected{value.v_flag|=VFLAG_EDGE_UV_SELECT|VFLAG_VERT_UV_SELECT;}
}
fn mesh_face_value(mr:&MeshRenderData,orig_face:usize)->EditLoopData{
    let mut value=EditLoopData::default();
    if orig_face as i32==mr.orig_act_face{value.v_flag|=VFLAG_FACE_ACTIVE;}
    if get(&mr.orig_select_poly,orig_face){value.v_flag|=VFLAG_FACE_SELECTED;}
    if mr.has_uv_map{
        if orig_face as i32==mr.orig_act_face{value.v_flag|=VFLAG_FACE_UV_ACTIVE;}
        if !get(&mr.orig_face_hidden,orig_face)
            && get(&mr.orig_face_uv_selected,orig_face){
            value.v_flag|=VFLAG_FACE_UV_SELECT;
        }
    }
    value
}
fn mesh_loop_flags(mr:&MeshRenderData,corner:usize,value:&mut EditLoopData,edge_only:bool){
    if !mr.has_uv_map{return;}
    if !edge_only{
        if get(&mr.uv_pin,corner){value.v_flag|=VFLAG_VERT_UV_PINNED;}
        if get(&mr.orig_corner_uv_selected,corner){value.v_flag|=VFLAG_VERT_UV_SELECT;}
    }
    if get(&mr.orig_corner_edge_uv_selected,corner){
        value.v_flag|=VFLAG_EDGE_UV_SELECT|VFLAG_VERT_UV_SELECT;
    }
}
pub fn orig_face_edge_corner(mr:&MeshRenderData,face:usize,edge:i32)->i32{
    let range=mr.orig_face_offsets[face] as usize..mr.orig_face_offsets[face+1] as usize;
    for corner in range{
        if mr.orig_corner_edges[corner]==edge{return corner as i32;}
    }
    -1
}
fn orig_index(layer:Option<&[i32]>,index:usize)->i32{
    layer.map(|o|o[index]).unwrap_or(ORIGINDEX_NONE)}
fn face_corner_prev(range:&std::ops::Range<usize>,corner:usize)->usize{
    if corner==range.start{range.end-1}else{corner-1}}

pub fn extract_edituv_data_bmesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let has_uv=mr.bm_uv_offset!=-1;
    for (face_index,face) in mr.bm_faces.iter().enumerate(){
        let mut face_value=EditLoopData::default();
        face_flag(face,has_uv,&mut face_value);
        for &corner in &mr.bm_face_corners[face_index]{
            let mut value=face_value;
            loop_flag(&mr.bm_loops[corner],has_uv,&mut value);
            loop_edge_flag(&mr.bm_loops[corner],has_uv,&mut value);
            vbo_data[corner]=value;
        }
    }
}
fn bm_loop_for_edge(mr:&MeshRenderData,orig_face:usize,edge:i32)->Option<LoopFlags>{
    mr.orig_face_edge_loop.get(orig_face)?
        .iter().find(|(e,_)|*e==edge)
        .map(|(_,loop_idx)|mr.orig_bm_loops[*loop_idx])
}
pub fn extract_edituv_data_mapped_bmesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let has_uv=mr.bm_uv_offset!=-1;
    for face in 0..mr.face_offsets.len()-1{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        let orig_face=orig_index(mr.orig_index_face.as_deref(),face);
        if orig_face==ORIGINDEX_NONE{
            for c in range{vbo_data[c]=EditLoopData::default();}
            continue;
        }
        let orig_face=orig_face as usize;
        let mut face_value=EditLoopData::default();
        face_flag(&mr.orig_bm_faces[orig_face],has_uv,&mut face_value);
        for corner in range.clone(){
            let mut value=face_value;
            let vert=orig_index(mr.orig_index_vert.as_deref(),
                                mr.corner_verts[corner] as usize);
            let mut edge=orig_index(mr.orig_index_edge.as_deref(),
                                    mr.corner_edges[corner] as usize);
            if edge!=ORIGINDEX_NONE && vert!=ORIGINDEX_NONE{
                if let Some(l)=bm_loop_for_edge(mr,orig_face,edge){
                    loop_flag(&l,has_uv,&mut value);
                    loop_edge_flag(&l,has_uv,&mut value);
                }
            } else {
                if edge==ORIGINDEX_NONE{
                    let prev=face_corner_prev(&range,corner);
                    edge=orig_index(mr.orig_index_edge.as_deref(),
                                    mr.corner_edges[prev] as usize);
                }
                if edge!=ORIGINDEX_NONE{
                    if let Some(l)=bm_loop_for_edge(mr,orig_face,edge){
                        loop_edge_flag(&l,has_uv,&mut value);
                    }
                }
            }
            vbo_data[corner]=value;
        }
    }
}
pub fn extract_edituv_data_mapped_mesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let is_identity=mr.orig_index_vert.is_none() && mr.orig_index_edge.is_none()
        && mr.orig_index_face.is_none();
    for face in 0..mr.face_offsets.len()-1{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        // Identity topology maps faces directly (upstream orig_index_get
        // would yield -1 without a layer, but the identity shortcut in the
        // corner loop implies direct mapping; face value uses the face).
        let orig_face=if is_identity{face as i32}
            else{orig_index(mr.orig_index_face.as_deref(),face)};
        if orig_face==ORIGINDEX_NONE{
            for c in range{vbo_data[c]=EditLoopData::default();}
            continue;
        }
        let orig_face=orig_face as usize;
        let face_value=mesh_face_value(mr,orig_face);
        for corner in range.clone(){
            let mut value=face_value;
            if is_identity{
                mesh_loop_flags(mr,corner,&mut value,false);
                vbo_data[corner]=value;
                continue;
            }
            let vert=orig_index(mr.orig_index_vert.as_deref(),
                                mr.corner_verts[corner] as usize);
            let mut edge=orig_index(mr.orig_index_edge.as_deref(),
                                    mr.corner_edges[corner] as usize);
            if edge!=ORIGINDEX_NONE && vert!=ORIGINDEX_NONE{
                let orig_corner=orig_face_edge_corner(mr,orig_face,edge);
                if orig_corner!=-1{
                    mesh_loop_flags(mr,orig_corner as usize,&mut value,false);
                }
            } else {
                if edge==ORIGINDEX_NONE{
                    let prev=face_corner_prev(&range,corner);
                    edge=orig_index(mr.orig_index_edge.as_deref(),
                                    mr.corner_edges[prev] as usize);
                }
                if edge!=ORIGINDEX_NONE{
                    let orig_corner=orig_face_edge_corner(mr,orig_face,edge);
                    if orig_corner!=-1{
                        mesh_loop_flags(mr,orig_corner as usize,&mut value,true);
                    }
                }
            }
            vbo_data[corner]=value;
        }
    }
}
pub fn extract_edituv_data(mr:&MeshRenderData)->VertBuf{
    let (name,alias)=edituv_data_format();
    let mut vbo=VertBuf{name,alias,
        values:vec![EditLoopData::default();mr.corners_num]};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        extract_edituv_data_bmesh(mr,&mut vbo.values);
    } else if mr.has_bmesh {
        extract_edituv_data_mapped_bmesh(mr,&mut vbo.values);
    } else {
        extract_edituv_data_mapped_mesh(mr,&mut vbo.values);
    }
    vbo
}
pub fn extract_edituv_data_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->VertBuf{
    let (name,alias)=edituv_data_format();
    let mut vbo=VertBuf{name,alias,
        values:vec![EditLoopData::default();cache.num_subdiv_loops]};
    let has_uv=mr.bm_uv_offset!=-1;
    for q in 0..cache.num_subdiv_quads{
        let range=q*4..q*4+4;
        let coarse_face=cache.subdiv_loop_face_index[range.start] as usize;
        // Resolve the original face for this quad.
        let (face_value,orig_face)=if mr.extract_type==Some(MeshExtractType::BMesh){
            let mut v=EditLoopData::default();
            face_flag(&mr.bm_faces[coarse_face],has_uv,&mut v);
            (v,Some(coarse_face))
        } else if mr.has_bmesh {
            let orig=orig_index(mr.orig_index_face.as_deref(),coarse_face);
            if orig==ORIGINDEX_NONE{
                for c in range.clone(){vbo.values[c]=EditLoopData::default();}
                continue;
            }
            let mut v=EditLoopData::default();
            face_flag(&mr.orig_bm_faces[orig as usize],has_uv,&mut v);
            (v,Some(orig as usize))
        } else {
            let orig=orig_index(mr.orig_index_face.as_deref(),coarse_face);
            if orig==ORIGINDEX_NONE{
                for c in range.clone(){vbo.values[c]=EditLoopData::default();}
                continue;
            }
            (mesh_face_value(mr,orig as usize),Some(orig as usize))
        };
        let orig_face=orig_face.unwrap();
        for corner in range.clone(){
            let mut value=face_value;
            let vert_orig=cache.verts_orig_index[corner];
            let mut edge_orig=cache.edges_orig_index[corner];
            if vert_orig!=-1 && edge_orig!=-1{
                if mr.extract_type==Some(MeshExtractType::Mesh) && !mr.has_bmesh{
                    let orig_corner=orig_face_edge_corner(mr,orig_face,edge_orig);
                    if orig_corner!=-1{
                        mesh_loop_flags(mr,orig_corner as usize,&mut value,false);
                    }
                } else if let Some(l)=bm_loop_for_edge(mr,orig_face,edge_orig){
                    loop_flag(&l,has_uv,&mut value);
                    loop_edge_flag(&l,has_uv,&mut value);
                }
            } else {
                if edge_orig==-1{
                    edge_orig=cache.edges_orig_index[face_corner_prev(&range,corner)];
                }
                if edge_orig!=-1{
                    if mr.extract_type==Some(MeshExtractType::Mesh) && !mr.has_bmesh{
                        let orig_corner=orig_face_edge_corner(mr,orig_face,edge_orig);
                        if orig_corner!=-1{
                            mesh_loop_flags(mr,orig_corner as usize,&mut value,true);
                        }
                    } else if let Some(l)=bm_loop_for_edge(mr,orig_face,edge_orig){
                        loop_edge_flag(&l,has_uv,&mut value);
                    }
                }
            }
            vbo.values[corner]=value;
        }
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn bmesh_flags(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::BMesh),corners_num:3,
            bm_faces:vec![FaceFlags{active:true,uv_selected:true,..Default::default()}],
            bm_face_corners:vec![vec![0,1,2]],
            bm_loops:vec![LoopFlags{pinned:true,uv_selected:true,edge_uv_selected:true},
                          LoopFlags::default(),LoopFlags::default()],
            bm_uv_offset:0,..Default::default()};
        let vbo=extract_edituv_data(&mr);
        assert_eq!(vbo.values[0].v_flag,
            VFLAG_FACE_ACTIVE|VFLAG_FACE_UV_SELECT|VFLAG_VERT_UV_PINNED
            |VFLAG_VERT_UV_SELECT|VFLAG_EDGE_UV_SELECT);
    }
    #[test] fn identity_mesh(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:3,
            face_offsets:vec![0,3],corner_verts:vec![0,1,2],corner_edges:vec![0,1,2],
            orig_face_offsets:vec![0,3],orig_corner_edges:vec![0,1,2],
            has_uv_map:true,uv_pin:vec![true,false,false],
            orig_corner_uv_selected:vec![true,false,false],..Default::default()};
        let vbo=extract_edituv_data(&mr);
        assert!(vbo.values[0].v_flag & VFLAG_VERT_UV_PINNED!=0);
    }
}
