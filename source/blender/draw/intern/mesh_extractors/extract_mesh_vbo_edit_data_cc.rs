//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edit_data.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edit_data.cc";
pub const ORIGINAL_LINES: u32 = 641;
pub const STATUS: &str = "written";

pub const VFLAG_VERT_ACTIVE:u8=1<<0;
pub const VFLAG_VERT_SELECTED:u8=1<<1;
pub const VFLAG_EDGE_ACTIVE:u8=1<<3;
pub const VFLAG_EDGE_SELECTED:u8=1<<4;
pub const VFLAG_EDGE_SEAM:u8=1<<5;
pub const VFLAG_EDGE_SHARP:u8=1<<6;
pub const VFLAG_EDGE_FREESTYLE:u8=1<<7;
pub const VFLAG_FACE_ACTIVE:u8=1<<0;
pub const VFLAG_FACE_SELECTED:u8=1<<1;
pub const VFLAG_FACE_FREESTYLE:u8=1<<2;
pub const SCE_SELECT_VERTEX:i32=1<<0;
pub const SCE_SELECT_FACE:i32=1<<2;
pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EditLoopData{pub v_flag:u8,pub e_flag:u8,pub crease:u8,pub bweight:u8}
impl std::ops::BitOr for EditLoopData{
    type Output=Self;
    fn bitor(self,o:Self)->Self{Self{v_flag:self.v_flag|o.v_flag,e_flag:self.e_flag|o.e_flag,
        crease:self.crease|o.crease,bweight:self.bweight|o.bweight}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub alias:String,pub values:Vec<EditLoopData>}
pub fn edit_data_format()->(String,String){("data".into(),"flag".into())}

#[derive(Clone,Copy,Debug,Default)]
pub struct BmEdgeInput{
    pub is_active:bool,pub selected:bool,pub v1_selected:bool,pub v2_selected:bool,
    pub seam:bool,pub smooth:bool,pub in_active_face:bool,
    pub crease:Option<f32>,pub bweight:Option<f32>,pub freestyle:Option<bool>,
}
#[derive(Clone,Copy,Debug,Default)]
pub struct BmVertInput{pub is_active:bool,pub selected:bool,pub crease:Option<f32>}
#[derive(Clone,Copy,Debug,Default)]
pub struct BmFaceInput{pub is_active:bool,pub selected:bool,pub freestyle:Option<bool>}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize,pub loose_indices_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,
    pub edges:Vec<[i32;2]>,pub loose_edges:Vec<i32>,pub loose_verts:Vec<i32>,
    pub selectmode:Option<i32>,pub has_bmesh:bool,
    pub orig_index_vert:Option<Vec<i32>>,pub orig_index_edge:Option<Vec<i32>>,
    pub orig_index_face:Option<Vec<i32>>,
    // Original-mesh attribute inputs.
    pub orig_verts_num:usize,pub orig_edges_num:usize,pub orig_faces_num:usize,
    pub orig_edges:Vec<[i32;2]>,pub orig_face_offsets:Vec<i32>,
    pub orig_corner_edges:Vec<i32>,
    pub orig_select_vert:Vec<bool>,pub orig_select_edge:Vec<bool>,
    pub orig_select_poly:Vec<bool>,
    pub orig_act_vert:i32,pub orig_act_edge:i32,pub orig_act_face:i32,
    pub crease_vert:Vec<f32>,pub crease_edge:Vec<f32>,pub bweight_edge:Vec<f32>,
    pub sharp_edge:Vec<bool>,pub uv_seam:Vec<bool>,
    pub freestyle_edge:Vec<bool>,pub freestyle_face:Vec<bool>,
    // BMesh inputs, indexed by element; faces list their corners.
    pub bm_faces:Vec<BmFaceInput>,pub bm_face_corners:Vec<Vec<usize>>,
    pub bm_corner_edge:Vec<usize>,pub bm_corner_vert:Vec<usize>,
    pub bm_edges:Vec<BmEdgeInput>,pub bm_edge_verts:Vec<[usize;2]>,
    pub bm_verts:Vec<BmVertInput>,
    // Mapped-BMesh originals (None = no original element).
    pub mapped_face:Vec<Option<BmFaceInput>>,
    pub mapped_vert:Vec<Option<BmVertInput>>,
    pub mapped_edge:Vec<Option<BmEdgeInput>>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,
    pub verts_per_coarse_edge:usize,pub full_vbo_size:usize,
    pub subdiv_loop_face_index:Vec<i32>,
    pub verts_orig_index:Vec<i32>,pub edges_orig_index:Vec<i32>,
}

pub fn mesh_render_data_edge_flag(mr:&MeshRenderData,eed:&BmEdgeInput,eattr:&mut EditLoopData){
    let vertex_mode=mr.selectmode.map(|m|m & SCE_SELECT_VERTEX!=0).unwrap_or(false);
    let face_only=mr.selectmode==Some(SCE_SELECT_FACE);
    if eed.is_active{eattr.e_flag|=VFLAG_EDGE_ACTIVE;}
    if !vertex_mode && eed.selected{eattr.e_flag|=VFLAG_EDGE_SELECTED;}
    if vertex_mode && eed.v1_selected && eed.v2_selected{
        eattr.e_flag|=VFLAG_EDGE_SELECTED|VFLAG_VERT_SELECTED;
    }
    if eed.seam{eattr.e_flag|=VFLAG_EDGE_SEAM;}
    if !eed.smooth{eattr.e_flag|=VFLAG_EDGE_SHARP;}
    if face_only && eed.in_active_face{eattr.e_flag|=VFLAG_EDGE_ACTIVE;}
    if let Some(crease)=eed.crease{
        if crease>0.0{eattr.crease|=(crease*15.0).ceil() as u8;}
    }
    if let Some(bweight)=eed.bweight{
        if bweight>0.0{eattr.bweight=(bweight*255.0) as u8;}
    }
    if eed.freestyle==Some(true){eattr.e_flag|=VFLAG_EDGE_FREESTYLE;}
}
pub fn mesh_render_data_vert_flag(eve:&BmVertInput,eattr:&mut EditLoopData){
    if eve.is_active{eattr.e_flag|=VFLAG_VERT_ACTIVE;}
    if eve.selected{eattr.e_flag|=VFLAG_VERT_SELECTED;}
    if let Some(crease)=eve.crease{
        if crease>0.0{eattr.crease|=((crease*15.0).ceil() as u8)<<4;}
    }
}
pub fn mesh_render_data_face_flag(face:&BmFaceInput,eattr:&mut EditLoopData){
    if face.is_active{eattr.v_flag|=VFLAG_FACE_ACTIVE;}
    if face.selected{eattr.v_flag|=VFLAG_FACE_SELECTED;}
    if face.freestyle==Some(true){eattr.v_flag|=VFLAG_FACE_FREESTYLE;}
}
fn get(v:&[bool],i:usize)->bool{v.get(i).copied().unwrap_or(false)}
fn getf(v:&[f32],i:usize)->f32{v.get(i).copied().unwrap_or(0.0)}

pub fn calc_orig_vert_flags(mr:&MeshRenderData)->Vec<EditLoopData>{
    let mut flags=vec![EditLoopData::default();mr.orig_verts_num];
    for vert in 0..mr.orig_verts_num{
        let mut value=EditLoopData::default();
        if get(&mr.orig_select_vert,vert){value.e_flag|=VFLAG_VERT_SELECTED;}
        let crease=getf(&mr.crease_vert,vert);
        if crease>0.0{value.crease|=((crease*15.0).ceil() as u8)<<4;}
        flags[vert]=value;
    }
    if mr.orig_act_vert!=-1{
        flags[mr.orig_act_vert as usize].e_flag|=VFLAG_VERT_ACTIVE;
    }
    flags
}
pub fn calc_orig_edge_flags(mr:&MeshRenderData)->Vec<EditLoopData>{
    let vertex_mode=mr.selectmode.map(|m|m & SCE_SELECT_VERTEX!=0).unwrap_or(false);
    let face_only=mr.selectmode==Some(SCE_SELECT_FACE);
    let mut flags=vec![EditLoopData::default();mr.orig_edges_num];
    for edge in 0..mr.orig_edges_num{
        let mut value=EditLoopData::default();
        if !vertex_mode && get(&mr.orig_select_edge,edge){
            value.e_flag|=VFLAG_EDGE_SELECTED;
        }
        if vertex_mode{
            let e=mr.orig_edges[edge];
            if get(&mr.orig_select_vert,e[0] as usize)
                && get(&mr.orig_select_vert,e[1] as usize){
                value.e_flag|=VFLAG_EDGE_SELECTED|VFLAG_VERT_SELECTED;
            }
        }
        if get(&mr.uv_seam,edge){value.e_flag|=VFLAG_EDGE_SEAM;}
        if get(&mr.sharp_edge,edge){value.e_flag|=VFLAG_EDGE_SHARP;}
        let crease=getf(&mr.crease_edge,edge);
        if crease>0.0{value.crease|=(crease*15.0).ceil() as u8;}
        let bweight=getf(&mr.bweight_edge,edge);
        if bweight>0.0{value.bweight=(bweight*255.0) as u8;}
        if get(&mr.freestyle_edge,edge){value.e_flag|=VFLAG_EDGE_FREESTYLE;}
        flags[edge]=value;
    }
    if mr.orig_act_edge!=-1{
        flags[mr.orig_act_edge as usize].e_flag|=VFLAG_EDGE_ACTIVE;
    }
    if face_only && mr.orig_act_face!=-1{
        let face=mr.orig_act_face as usize;
        let range=mr.orig_face_offsets[face] as usize
            ..mr.orig_face_offsets[face+1] as usize;
        for corner in range{
            flags[mr.orig_corner_edges[corner] as usize].e_flag|=VFLAG_EDGE_ACTIVE;
        }
    }
    flags
}
pub fn calc_orig_face_flags(mr:&MeshRenderData)->Vec<EditLoopData>{
    let mut flags=vec![EditLoopData::default();mr.orig_faces_num];
    for face in 0..mr.orig_faces_num{
        let mut value=EditLoopData::default();
        if face as i32==mr.orig_act_face{value.v_flag|=VFLAG_FACE_ACTIVE;}
        if get(&mr.orig_select_poly,face){value.v_flag|=VFLAG_FACE_SELECTED;}
        if get(&mr.freestyle_face,face){value.v_flag|=VFLAG_FACE_FREESTYLE;}
        flags[face]=value;
    }
    flags
}
pub fn orig_flags_get(orig_flags:&[EditLoopData],orig_index:Option<&[i32]>,index:usize)
    -> EditLoopData{
    let orig=orig_index.map(|o|o[index]).unwrap_or(ORIGINDEX_NONE);
    if orig==ORIGINDEX_NONE{EditLoopData::default()}else{orig_flags[orig as usize]}
}

fn split_loose<'a>(mr:&MeshRenderData,vbo:&'a mut [EditLoopData])
    -> (&'a mut [EditLoopData],&'a mut [EditLoopData],&'a mut [EditLoopData]){
    let (corners,rest)=vbo.split_at_mut(mr.corners_num);
    let (loose_edge,loose_vert)=rest.split_at_mut(mr.loose_edges.len()*2);
    (corners,loose_edge,loose_vert)
}
pub fn extract_edit_data_mapped_bmesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let (corners,loose_edge,loose_vert)=split_loose(mr,vbo_data);
    for face in 0..mr.face_offsets.len()-1{
        let mut face_value=EditLoopData::default();
        if let Some(Some(f))=mr.mapped_face.get(face){
            mesh_render_data_face_flag(f,&mut face_value);
        }
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        for corner in range{
            let mut value=face_value;
            if let Some(Some(v))=mr.mapped_vert.get(mr.corner_verts[corner] as usize){
                mesh_render_data_vert_flag(v,&mut value);
            }
            if let Some(Some(e))=mr.mapped_edge.get(mr.corner_edges[corner] as usize){
                mesh_render_data_edge_flag(mr,e,&mut value);
            }
            corners[corner]=value;
        }
    }
    for (pos,&edge_i) in mr.loose_edges.iter().enumerate(){
        let mut v1=EditLoopData::default();
        if let Some(Some(e))=mr.mapped_edge.get(edge_i as usize){
            mesh_render_data_edge_flag(mr,e,&mut v1);
        }
        let mut v2=v1;
        let edge=mr.edges[edge_i as usize];
        if let Some(Some(v))=mr.mapped_vert.get(edge[0] as usize){
            mesh_render_data_vert_flag(v,&mut v1);
        }
        if let Some(Some(v))=mr.mapped_vert.get(edge[1] as usize){
            mesh_render_data_vert_flag(v,&mut v2);
        }
        loose_edge[pos*2]=v1; loose_edge[pos*2+1]=v2;
    }
    for (pos,&vert) in mr.loose_verts.iter().enumerate(){
        let mut value=EditLoopData::default();
        if let Some(Some(v))=mr.mapped_vert.get(vert as usize){
            mesh_render_data_vert_flag(v,&mut value);
        }
        loose_vert[pos]=value;
    }
}
pub fn extract_edit_data_mapped_mesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let vert_flags=calc_orig_vert_flags(mr);
    let edge_flags=calc_orig_edge_flags(mr);
    let face_flags=calc_orig_face_flags(mr);
    let (corners,loose_edge,loose_vert)=split_loose(mr,vbo_data);
    for face in 0..mr.face_offsets.len()-1{
        let face_value=orig_flags_get(&face_flags,mr.orig_index_face.as_deref(),face);
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        for corner in range{
            corners[corner]=face_value
                | orig_flags_get(&vert_flags,mr.orig_index_vert.as_deref(),
                                 mr.corner_verts[corner] as usize)
                | orig_flags_get(&edge_flags,mr.orig_index_edge.as_deref(),
                                 mr.corner_edges[corner] as usize);
        }
    }
    for (pos,&edge_i) in mr.loose_edges.iter().enumerate(){
        let value=orig_flags_get(&edge_flags,mr.orig_index_edge.as_deref(),edge_i as usize);
        let edge=mr.edges[edge_i as usize];
        loose_edge[pos*2]=value|orig_flags_get(&vert_flags,
            mr.orig_index_vert.as_deref(),edge[0] as usize);
        loose_edge[pos*2+1]=value|orig_flags_get(&vert_flags,
            mr.orig_index_vert.as_deref(),edge[1] as usize);
    }
    for (pos,&vert) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=orig_flags_get(&vert_flags,
            mr.orig_index_vert.as_deref(),vert as usize);
    }
}
pub fn extract_edit_data_bmesh(mr:&MeshRenderData,vbo_data:&mut [EditLoopData]){
    let (corners,loose_edge,loose_vert)=split_loose(mr,vbo_data);
    for (face_index,face) in mr.bm_faces.iter().enumerate(){
        let mut face_value=EditLoopData::default();
        mesh_render_data_face_flag(face,&mut face_value);
        for &corner in &mr.bm_face_corners[face_index]{
            let mut value=face_value;
            mesh_render_data_edge_flag(mr,&mr.bm_edges[mr.bm_corner_edge[corner]],&mut value);
            mesh_render_data_vert_flag(&mr.bm_verts[mr.bm_corner_vert[corner]],&mut value);
            corners[corner]=value;
        }
    }
    for (pos,&edge_i) in mr.loose_edges.iter().enumerate(){
        let edge=&mr.bm_edges[edge_i as usize];
        let mut v1=EditLoopData::default();
        mesh_render_data_edge_flag(mr,edge,&mut v1);
        let mut v2=v1;
        let verts=mr.bm_edge_verts[edge_i as usize];
        mesh_render_data_vert_flag(&mr.bm_verts[verts[0]],&mut v1);
        mesh_render_data_vert_flag(&mr.bm_verts[verts[1]],&mut v2);
        loose_edge[pos*2]=v1; loose_edge[pos*2+1]=v2;
    }
    for (pos,&vert) in mr.loose_verts.iter().enumerate(){
        let mut value=EditLoopData::default();
        mesh_render_data_vert_flag(&mr.bm_verts[vert as usize],&mut value);
        loose_vert[pos]=value;
    }
}
pub fn extract_edit_data(mr:&MeshRenderData)->VertBuf{
    let (name,alias)=edit_data_format();
    let mut vbo=VertBuf{name,alias,
        values:vec![EditLoopData::default();mr.corners_num+mr.loose_indices_num]};
    if mr.extract_type==Some(MeshExtractType::Mesh){
        if mr.has_bmesh{extract_edit_data_mapped_bmesh(mr,&mut vbo.values);}
        else{extract_edit_data_mapped_mesh(mr,&mut vbo.values);}
    } else {
        extract_edit_data_bmesh(mr,&mut vbo.values);
    }
    vbo
}

// Subdiv variants share the same per-element flag combination.
fn subdiv_split<'a>(mr:&MeshRenderData,cache:&SubdivCache,vbo:&'a mut [EditLoopData])
    -> (&'a mut [EditLoopData],&'a mut [EditLoopData],&'a mut [EditLoopData]){
    let (corners,rest)=vbo.split_at_mut(cache.num_subdiv_loops);
    let (loose_edge,loose_vert)=
        rest.split_at_mut(mr.loose_edges.len()*cache.verts_per_coarse_edge);
    (corners,loose_edge,loose_vert)
}
pub fn extract_edit_data_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->VertBuf{
    let (name,alias)=edit_data_format();
    let mut vbo=VertBuf{name,alias,
        values:vec![EditLoopData::default();cache.full_vbo_size]};
    let vert_flags=calc_orig_vert_flags(mr);
    let edge_flags=calc_orig_edge_flags(mr);
    let face_flags=calc_orig_face_flags(mr);
    let (corners,loose_edge,loose_vert)=subdiv_split(mr,cache,&mut vbo.values);
    for q in 0..cache.num_subdiv_quads{
        let coarse_face=cache.subdiv_loop_face_index[q*4] as usize;
        let face_value=if mr.extract_type==Some(MeshExtractType::BMesh){
            let mut v=EditLoopData::default();
            mesh_render_data_face_flag(&mr.bm_faces[coarse_face],&mut v); v
        } else if mr.has_bmesh {
            let mut v=EditLoopData::default();
            if let Some(Some(f))=mr.mapped_face.get(coarse_face){
                mesh_render_data_face_flag(f,&mut v);
            }
            v
        } else {
            orig_flags_get(&face_flags,mr.orig_index_face.as_deref(),coarse_face)
        };
        for corner in q*4..q*4+4{
            let mut value=face_value;
            let vert_orig=cache.verts_orig_index[corner];
            if vert_orig!=-1{
                if mr.extract_type==Some(MeshExtractType::BMesh){
                    mesh_render_data_vert_flag(&mr.bm_verts[vert_orig as usize],&mut value);
                } else if mr.has_bmesh {
                    if let Some(Some(v))=mr.mapped_vert.get(vert_orig as usize){
                        mesh_render_data_vert_flag(v,&mut value);
                    }
                } else {
                    value=value|orig_flags_get(&vert_flags,
                        mr.orig_index_vert.as_deref(),vert_orig as usize);
                }
            }
            let edge_orig=cache.edges_orig_index[corner];
            if edge_orig!=-1{
                if mr.extract_type==Some(MeshExtractType::BMesh) || mr.has_bmesh{
                    if let Some(e)=mr.bm_edges.get(edge_orig as usize){
                        mesh_render_data_edge_flag(mr,e,&mut value);
                    }
                } else {
                    value=value|edge_flags[edge_orig as usize];
                }
            }
            corners[corner]=value;
        }
    }
    for (pos,&edge_i) in mr.loose_edges.iter().enumerate(){
        let data=&mut loose_edge[pos*cache.verts_per_coarse_edge
            ..(pos+1)*cache.verts_per_coarse_edge];
        let base=if mr.extract_type==Some(MeshExtractType::Mesh) && !mr.has_bmesh{
            orig_flags_get(&edge_flags,mr.orig_index_edge.as_deref(),edge_i as usize)
        } else {
            let mut v=EditLoopData::default();
            if let Some(e)=mr.bm_edges.get(edge_i as usize){
                mesh_render_data_edge_flag(mr,e,&mut v);
            }
            v
        };
        for d in data.iter_mut(){*d=base;}
        let edge=mr.edges[edge_i as usize];
        if mr.extract_type==Some(MeshExtractType::Mesh) && !mr.has_bmesh{
            let first=data[0]|orig_flags_get(&vert_flags,
                mr.orig_index_vert.as_deref(),edge[0] as usize);
            let last=data[data.len()-1]|orig_flags_get(&vert_flags,
                mr.orig_index_vert.as_deref(),edge[1] as usize);
            data[0]=first; let n=data.len(); data[n-1]=last;
        }
    }
    for (pos,&vert) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=if mr.extract_type==Some(MeshExtractType::Mesh) && !mr.has_bmesh{
            orig_flags_get(&vert_flags,mr.orig_index_vert.as_deref(),vert as usize)
        } else {
            let mut v=EditLoopData::default();
            if let Some(bv)=mr.bm_verts.get(vert as usize){
                mesh_render_data_vert_flag(bv,&mut v);
            }
            v
        };
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn crease_packing(){
        let mr=MeshRenderData::default();
        let mut e=EditLoopData::default();
        mesh_render_data_edge_flag(&mr,&BmEdgeInput{crease:Some(1.0),smooth:true,
            ..Default::default()},&mut e);
        mesh_render_data_vert_flag(&BmVertInput{crease:Some(0.5),..Default::default()},&mut e);
        assert_eq!(e.crease&0x0f,15);
        assert_eq!(e.crease>>4,8);
    }
    #[test] fn vertex_select_mode_edge(){
        let mr=MeshRenderData{selectmode:Some(SCE_SELECT_VERTEX),..Default::default()};
        let mut e=EditLoopData::default();
        mesh_render_data_edge_flag(&mr,&BmEdgeInput{v1_selected:true,v2_selected:true,
            smooth:true,..Default::default()},&mut e);
        assert_eq!(e.e_flag,VFLAG_EDGE_SELECTED|VFLAG_VERT_SELECTED);
    }
    #[test] fn mapped_mesh_combines(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:3,face_offsets:vec![0,3],corner_verts:vec![0,1,2],
            corner_edges:vec![0,1,2],orig_verts_num:3,orig_edges_num:3,orig_faces_num:1,
            orig_edges:vec![[0,1],[1,2],[2,0]],orig_face_offsets:vec![0,3],
            orig_corner_edges:vec![0,1,2],
            orig_index_vert:Some(vec![0,1,2]),orig_index_edge:Some(vec![0,1,2]),
            orig_index_face:Some(vec![0]),
            orig_select_vert:vec![true,false,false],orig_act_face:0,
            orig_act_vert:-1,orig_act_edge:-1,..Default::default()};
        let vbo=extract_edit_data(&mr);
        assert_eq!(vbo.values[0].v_flag,VFLAG_FACE_ACTIVE);
        assert_eq!(vbo.values[0].e_flag,VFLAG_VERT_SELECTED);
    }
}
