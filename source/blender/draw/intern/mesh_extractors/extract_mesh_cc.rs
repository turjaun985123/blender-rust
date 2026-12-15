//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

pub const VFLAG_FACE_ACTIVE: u8 = 1 << 0;
pub const VFLAG_FACE_SELECTED: u8 = 1 << 1;
pub const VFLAG_FACE_FREESTYLE: u8 = 1 << 2;
pub const VFLAG_VERT_UV_SELECT: u8 = 1 << 3;
pub const VFLAG_VERT_UV_PINNED: u8 = 1 << 4;
pub const VFLAG_EDGE_UV_SELECT: u8 = 1 << 5;
pub const VFLAG_FACE_UV_ACTIVE: u8 = 1 << 6;
pub const VFLAG_FACE_UV_SELECT: u8 = 1 << 7;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EditLoopData { pub v_flag:u8, pub e_flag:u8, pub crease:u8, pub bweight:u8 }
impl std::ops::BitOr for EditLoopData {
    type Output=Self;
    fn bitor(self,o:Self)->Self{Self{v_flag:self.v_flag|o.v_flag,e_flag:self.e_flag|o.e_flag,
        crease:self.crease|o.crease,bweight:self.bweight|o.bweight}}
}

/// Selection state resolved by the caller (stand-in for tool-settings tests).
#[derive(Clone,Debug,Default)]
pub struct MeshFlagInput {
    pub orig_act_face: i32,
    pub orig_select_poly: Vec<bool>,
    pub has_uv_map: bool,
    pub face_hidden: Vec<bool>,
    pub face_uv_selected: Vec<bool>,
    pub corner_uv_selected: Vec<bool>,
    pub corner_edge_uv_selected: Vec<bool>,
}
impl MeshFlagInput {
    fn get(v:&[bool],i:usize)->bool{v.get(i).copied().unwrap_or(false)}
}
pub fn mesh_render_data_face_flag_mesh(mr:&MeshFlagInput, face:usize, eattr:&mut EditLoopData){
    if face as i32==mr.orig_act_face { eattr.v_flag|=VFLAG_FACE_ACTIVE; }
    if MeshFlagInput::get(&mr.orig_select_poly,face){ eattr.v_flag|=VFLAG_FACE_SELECTED; }
}
pub fn mesh_render_data_face_flag_uv_mesh(mr:&MeshFlagInput, face:usize, eattr:&mut EditLoopData){
    if !mr.has_uv_map { return; }
    if face as i32==mr.orig_act_face { eattr.v_flag|=VFLAG_FACE_UV_ACTIVE; }
    if !MeshFlagInput::get(&mr.face_hidden,face)
        && MeshFlagInput::get(&mr.face_uv_selected,face){
        eattr.v_flag|=VFLAG_FACE_UV_SELECT;
    }
}
pub fn mesh_render_data_loop_flag_mesh(mr:&MeshFlagInput, uv_pin:&[bool], corner:usize,
                                       eattr:&mut EditLoopData){
    if !mr.has_uv_map { return; }
    if MeshFlagInput::get(uv_pin,corner){ eattr.v_flag|=VFLAG_VERT_UV_PINNED; }
    if MeshFlagInput::get(&mr.corner_uv_selected,corner){ eattr.v_flag|=VFLAG_VERT_UV_SELECT; }
}
pub fn mesh_render_data_loop_edge_flag_mesh(mr:&MeshFlagInput, corner:usize, eattr:&mut EditLoopData){
    if !mr.has_uv_map { return; }
    if MeshFlagInput::get(&mr.corner_edge_uv_selected,corner){
        eattr.v_flag|=VFLAG_EDGE_UV_SELECT|VFLAG_VERT_UV_SELECT;
    }
}

#[derive(Clone,Copy,Debug,Default)]
pub struct BmFaceFlags {
    pub is_active:bool, pub selected:bool, pub is_active_uv:bool,
    pub hidden:bool, pub uv_selected:bool, pub freestyle:Option<bool>,
}
#[derive(Clone,Copy,Debug,Default)]
pub struct BmLoopFlags { pub pinned:bool, pub uv_selected:bool, pub edge_uv_selected:bool }
#[derive(Clone,Copy,Debug)]
pub struct BmUvOffsets { pub uv:i32, pub pin:i32 }

pub fn mesh_render_data_face_flag(face:&BmFaceFlags, offsets:BmUvOffsets, eattr:&mut EditLoopData){
    if face.is_active { eattr.v_flag|=VFLAG_FACE_ACTIVE; }
    if face.selected { eattr.v_flag|=VFLAG_FACE_SELECTED; }
    if face.is_active_uv { eattr.v_flag|=VFLAG_FACE_UV_ACTIVE; }
    if offsets.uv!=-1 && !face.hidden && face.uv_selected { eattr.v_flag|=VFLAG_FACE_UV_SELECT; }
    if face.freestyle==Some(true){ eattr.v_flag|=VFLAG_FACE_FREESTYLE; }
}
pub fn mesh_render_data_loop_flag(l:&BmLoopFlags, offsets:BmUvOffsets, eattr:&mut EditLoopData){
    if offsets.uv==-1 { return; }
    if l.pinned { eattr.v_flag|=VFLAG_VERT_UV_PINNED; }
    if l.uv_selected { eattr.v_flag|=VFLAG_VERT_UV_SELECT; }
}
pub fn mesh_render_data_loop_edge_flag(l:&BmLoopFlags, offsets:BmUvOffsets, eattr:&mut EditLoopData){
    if offsets.uv==-1 { return; }
    if l.edge_uv_selected { eattr.v_flag|=VFLAG_EDGE_UV_SELECT|VFLAG_VERT_UV_SELECT; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mesh_flags() {
        let mr=MeshFlagInput{orig_act_face:1,orig_select_poly:vec![false,true],
            has_uv_map:true,face_uv_selected:vec![false,true],..Default::default()};
        let mut e=EditLoopData::default();
        mesh_render_data_face_flag_mesh(&mr,1,&mut e);
        mesh_render_data_face_flag_uv_mesh(&mr,1,&mut e);
        assert_eq!(e.v_flag, VFLAG_FACE_ACTIVE|VFLAG_FACE_SELECTED|VFLAG_FACE_UV_ACTIVE|VFLAG_FACE_UV_SELECT);
    }
    #[test] fn no_uv_map_no_loop_flags() {
        let mr=MeshFlagInput::default(); let mut e=EditLoopData::default();
        mesh_render_data_loop_flag_mesh(&mr,&[true],0,&mut e);
        assert_eq!(e.v_flag,0);
    }
    #[test] fn bmesh_edge_flag_sets_vert_too() {
        let l=BmLoopFlags{edge_uv_selected:true,..Default::default()};
        let mut e=EditLoopData::default();
        mesh_render_data_loop_edge_flag(&l,BmUvOffsets{uv:0,pin:0},&mut e);
        assert_eq!(e.v_flag,VFLAG_EDGE_UV_SELECT|VFLAG_VERT_UV_SELECT);
    }
}
