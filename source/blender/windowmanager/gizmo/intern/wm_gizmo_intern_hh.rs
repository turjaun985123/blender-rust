//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_intern.hh` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_intern.hh";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

//! Internal gizmo declarations: visibility bits, tweak modal codes and the
//! gizmo-map / gizmo-map-type records shared inside the gizmo subsystem.
pub const WM_GIZMO_IS_VISIBLE_UPDATE: i32 = 1 << 0;
pub const WM_GIZMO_IS_VISIBLE_DRAW: i32 = 1 << 1;
pub const TWEAK_MODAL_CANCEL: i32 = 1;
pub const TWEAK_MODAL_CONFIRM: i32 = 2;
pub const TWEAK_MODAL_PRECISION_ON: i32 = 3;
pub const TWEAK_MODAL_PRECISION_OFF: i32 = 4;
pub const TWEAK_MODAL_SNAP_ON: i32 = 5;
pub const TWEAK_MODAL_SNAP_OFF: i32 = 6;
pub const WM_GIZMOMAP_DRAWSTEP_2D: i32 = 0;
pub const WM_GIZMOMAP_DRAWSTEP_3D: i32 = 1;
pub const WM_GIZMOMAP_DRAWSTEP_MAX: usize = 2;
pub const WM_GIZMOMAPTYPE_UPDATE_INIT: u32 = 1 << 0;
pub const WM_GIZMOMAPTYPE_UPDATE_REMOVE: u32 = 1 << 1;
pub const WM_GIZMOMAPTYPE_KEYMAP_INIT: u32 = 1 << 2;
/// Stand-in identity for a gizmo/group/type (upstream uses raw pointers).
pub type GizmoId = u64;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoMapSelectState { pub items: Vec<GizmoId> }
impl WmGizmoMapSelectState {
    pub fn clear(&mut self) { self.items.clear(); }
    pub fn push_back(&mut self, gz: GizmoId) { if !self.items.contains(&gz) { self.items.push(gz); } }
    pub fn remove(&mut self, gz: GizmoId) { self.items.retain(|&x| x != gz); }
    pub fn contains(&self, gz: GizmoId) -> bool { self.items.contains(&gz) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoMapContext {
    pub highlight: Option<GizmoId>, pub modal: Option<GizmoId>,
    pub select: WmGizmoMapSelectState, pub event_xy: [i32; 2],
    pub event_grabcursor: i16, pub last_cursor: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoMap {
    pub type_idname: String, pub groups: Vec<GizmoId>,
    pub update_flag: [i8; WM_GIZMOMAP_DRAWSTEP_MAX], pub is_init: bool,
    pub tag_remove_group: bool, pub tag_highlight_pending: bool,
    pub context: GizmoMapContext,
}
impl WmGizmoMap {
    pub fn new(type_idname: &str) -> Self { Self { type_idname: type_idname.into(), ..Default::default() } }
    pub fn select_array_clear(&mut self) { self.context.select.clear(); }
    pub fn select_array_push_back(&mut self, gz: GizmoId) { self.context.select.push_back(gz); }
    pub fn select_array_remove(&mut self, gz: GizmoId) { self.context.select.remove(gz); }
    pub fn deselect_all(&mut self) -> bool { let c = !self.context.select.items.is_empty(); self.context.select.clear(); c }
    pub fn tag_refresh_drawstep(&mut self, step: i32) {
        if (0..WM_GIZMOMAP_DRAWSTEP_MAX as i32).contains(&step) { self.update_flag[step as usize] = 1; }
    }
    pub fn tag_refresh(&mut self) { self.update_flag = [1; WM_GIZMOMAP_DRAWSTEP_MAX]; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoMapType {
    pub spaceid: i16, pub regionid: i16, pub grouptype_refs: Vec<String>,
    pub type_update_flag: u32,
}
impl WmGizmoMapType {
    pub fn group_find(&self, idname: &str) -> Option<usize> { self.grouptype_refs.iter().position(|x| x == idname) }
    pub fn group_link(&mut self, idname: &str) -> usize {
        if let Some(i) = self.group_find(idname) { return i; }
        self.grouptype_refs.push(idname.into()); self.grouptype_refs.len() - 1
    }
}
/// Declaration surface of the header, as recorded intents.
#[derive(Clone, Debug, PartialEq)]
pub enum InternAction {
    SelectSetEx { gizmo: GizmoId, select: bool, use_array: bool, use_callback: bool },
    SelectAndHighlight { gizmo: GizmoId }, CalculateScale { gizmo: GizmoId },
    Update { gizmo: GizmoId, refresh_map: bool }, GroupNewFromType { group_type: String },
    GroupFree { group: GizmoId }, GizmoRegister { group: GizmoId, gizmo: GizmoId },
    GroupFindByType { group_type: String }, FindIntersected { group: GizmoId, mval: [i32; 2] },
    IntersectableToList { group: GizmoId }, GroupVisibleInDrawstep { group: GizmoId, step: i32 },
    SetupKeymap { group_type: String }, TweakModalKeymap,
}
pub fn tweak_modal_name(code: i32) -> Option<&'static str> {
    Some(match code { TWEAK_MODAL_CANCEL => "cancel", TWEAK_MODAL_CONFIRM => "confirm",
        TWEAK_MODAL_PRECISION_ON => "precision_on", TWEAK_MODAL_PRECISION_OFF => "precision_off",
        TWEAK_MODAL_SNAP_ON => "snap_on", TWEAK_MODAL_SNAP_OFF => "snap_off", _ => return None })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constants() { assert_eq!(WM_GIZMO_IS_VISIBLE_DRAW, 2); assert_eq!(TWEAK_MODAL_SNAP_OFF, 6); assert_eq!(WM_GIZMOMAP_DRAWSTEP_MAX, 2); }
    #[test] fn select_state() { let mut m = WmGizmoMap::new("VIEW3D_GGT_x"); m.select_array_push_back(3); m.select_array_push_back(3); assert_eq!(m.context.select.items, vec![3]); assert!(m.deselect_all()); assert!(!m.deselect_all()); }
    #[test] fn map_type_link_dedupes() { let mut t = WmGizmoMapType::default(); assert_eq!(t.group_link("A"), t.group_link("A")); }
}
