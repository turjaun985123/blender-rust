//! Rust port of upstream `source/blender/bmesh/intern/bmesh_uvselect.hh`.
//! Status: written (written, unverified; no build run).
//! Header only upstream: it declares the UV-selection synchronisation API
//! and its validation records. Here those declarations become typed ids,
//! flag constants, parameter/validation structs and a trait an
//! implementation (see the `.cc` port) satisfies. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_uvselect.hh";
pub const ORIGINAL_LINES: u32 = 581;
pub const STATUS: &str = "written";

/// Element header flags relevant to UV selection (`BM_ELEM_*` values are
/// kept symbolic; only distinctness matters in this self-contained port).
pub mod hflag {
    pub const SELECT: u8 = 1 << 0;
    pub const SELECT_UV: u8 = 1 << 1;
    pub const SELECT_UV_EDGE: u8 = 1 << 2;
    pub const HIDDEN: u8 = 1 << 3;
    pub const TAG: u8 = 1 << 4;
}
/// Selection modes (`SCE_SELECT_*`).
pub mod select_mode {
    pub const VERTEX: u16 = 1;
    pub const EDGE: u16 = 2;
    pub const FACE: u16 = 4;
}
macro_rules! id { ($n:ident) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
    pub struct $n(pub usize);
}}
id!(VertId); id!(EdgeId); id!(FaceId); id!(LoopId);

/// `BMUVSelectPickParams`: UV layer offset (-1 = no connectivity checks)
/// and whether selection spreads to UV-coincident elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UvSelectPickParams { pub cd_loop_uv_offset: i32, pub shared: bool }
impl Default for UvSelectPickParams {
    fn default() -> Self { Self { cd_loop_uv_offset: -1, shared: true } }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateSync {
    pub uv_vert_any_selected_with_vert_unselected: i32,
    pub uv_vert_none_selected_with_vert_selected: i32,
    pub uv_edge_any_selected_with_edge_unselected: i32,
    pub uv_edge_none_selected_with_edge_selected: i32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateFlush {
    pub uv_edge_selected_with_any_verts_unselected: i32,
    pub uv_edge_unselected_with_all_verts_selected: i32,
    pub uv_face_selected_with_any_verts_unselected: i32,
    pub uv_face_unselected_with_all_verts_selected: i32,
    pub uv_face_selected_with_any_edges_unselected: i32,
    pub uv_face_unselected_with_all_edges_selected: i32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateContiguous {
    pub uv_vert_non_contiguous_selected: i32,
    pub uv_edge_non_contiguous_selected: i32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateFlushAndContiguous {
    pub uv_vert_isolated_in_edge_or_face_mode: i32,
    pub uv_vert_isolated_in_face_mode: i32,
    pub uv_edge_isolated_in_face_mode: i32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct UvSelectValidateInfo {
    pub sync: ValidateSync,
    pub flush: ValidateFlush,
    pub contiguous: ValidateContiguous,
    pub flush_contiguous: ValidateFlushAndContiguous,
}
impl UvSelectValidateInfo {
    pub fn sync_error_count(&self) -> i32 {
        let s = &self.sync;
        s.uv_vert_any_selected_with_vert_unselected
            + s.uv_vert_none_selected_with_vert_selected
            + s.uv_edge_any_selected_with_edge_unselected
            + s.uv_edge_none_selected_with_edge_selected
    }
    pub fn is_sync_valid(&self) -> bool { self.sync_error_count() == 0 }
}

/// The declared API surface. Hidden faces are never UV-selected; setters
/// flush down unless the `_noflush` form is used; flushing up and
/// mesh<->UV synchronisation are explicit whole-mesh operations.
pub trait UvSelectApi {
    fn loop_vert_test(&self, l: LoopId) -> bool;
    fn loop_edge_test(&self, l: LoopId) -> bool;
    fn face_test(&self, f: FaceId) -> bool;
    fn loop_vert_check_other_loop_vert(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn loop_vert_check_other_loop_edge(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn loop_vert_check_other_edge(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn loop_vert_check_other_face(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn loop_edge_check_other_loop_edge(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn loop_edge_check_other_face(&self, l: LoopId, hflag: u8, uv_offset: i32) -> bool;
    fn face_check_edges_all(&self, f: FaceId) -> bool;
    fn loop_vert_set_noflush(&mut self, l: LoopId, select: bool);
    fn loop_edge_set_noflush(&mut self, l: LoopId, select: bool);
    fn loop_edge_set(&mut self, l: LoopId, select: bool);
    fn face_set_noflush(&mut self, f: FaceId, select: bool);
    fn face_set(&mut self, f: FaceId, select: bool);
    /// Invalidate synchronised UV selection; true if that changed state.
    fn mesh_clear(&mut self) -> bool;
    fn loop_vert_set_shared(&mut self, l: LoopId, select: bool, uv_offset: i32);
    fn loop_edge_set_shared(&mut self, l: LoopId, select: bool, uv_offset: i32);
    fn face_set_shared(&mut self, f: FaceId, select: bool, uv_offset: i32);
    fn mesh_set_elem_shared(&mut self, select: bool, uv_offset: i32,
        loop_verts: &[LoopId], loop_edges: &[LoopId], faces: &[FaceId]);
    fn vert_set_pick(&mut self, v: VertId, select: bool, p: &UvSelectPickParams);
    fn edge_set_pick(&mut self, e: EdgeId, select: bool, p: &UvSelectPickParams);
    fn face_set_pick(&mut self, f: FaceId, select: bool, p: &UvSelectPickParams);
    fn mesh_set_elem_from_mesh(&mut self, select: bool, p: &UvSelectPickParams,
        verts: &[VertId], edges: &[EdgeId], faces: &[FaceId]);
    fn flush_from_loop_verts_only_select(&mut self);
    fn flush_from_loop_verts_only_deselect(&mut self);
    fn flush_from_loop_edges_only_select(&mut self);
    fn flush_from_loop_edges_only_deselect(&mut self);
    fn flush_from_faces_only_select(&mut self);
    fn flush_from_faces_only_deselect(&mut self);
    fn flush_shared_only_select(&mut self, uv_offset: i32);
    fn flush_shared_only_deselect(&mut self, uv_offset: i32);
    fn flush_from_loop_verts(&mut self);
    fn flush_from_loop_edges(&mut self, flush_down: bool);
    fn flush_from_faces(&mut self, flush_down: bool);
    fn flush_from_verts(&mut self, select: bool);
    fn mode_flush_ex(&mut self, selectmode: u16, flush_down: bool);
    fn mode_flush(&mut self);
    fn mode_flush_only_select(&mut self);
    fn mode_flush_update(&mut self, old: u16, new: u16, uv_offset: i32);
    fn flush_post_subdivide(&mut self, uv_offset: i32);
    fn sync_from_mesh_sticky_location(&mut self, uv_offset: i32);
    fn sync_from_mesh_sticky_disabled(&mut self);
    fn sync_from_mesh_sticky_vert(&mut self);
    fn sync_to_mesh(&mut self);
    fn is_valid(&self, uv_offset: i32, check_sync: bool, check_flush: bool,
        check_contiguous: bool) -> (bool, UvSelectValidateInfo);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_sync_count() {
        assert_eq!(UvSelectPickParams::default().cd_loop_uv_offset, -1);
        let mut i = UvSelectValidateInfo::default();
        assert!(i.is_sync_valid());
        i.sync.uv_vert_none_selected_with_vert_selected = 2;
        assert_eq!(i.sync_error_count(), 2);
    }
}
