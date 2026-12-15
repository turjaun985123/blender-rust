//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_group_type.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_group_type.cc";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written-partial: RNA struct registration, Python rna_ext ownership";

//! Gizmo-group-type registry; append installs the default generic keymap
//! (select variant when WM_GIZMOGROUPTYPE_SELECT) and tags keymap-init.
use std::collections::BTreeMap;
pub const GIZMO_GROUP_TYPE_RESERVE: usize = 128;
pub const WM_GIZMOGROUPTYPE_3D: u32 = 1 << 0;
pub const WM_GIZMOGROUPTYPE_SCALE: u32 = 1 << 1;
pub const WM_GIZMOGROUPTYPE_DEPTH_3D: u32 = 1 << 2;
pub const WM_GIZMOGROUPTYPE_SELECT: u32 = 1 << 3;
pub const WM_GIZMOGROUPTYPE_PERSISTENT: u32 = 1 << 4;
pub const WM_GIZMOGROUPTYPE_DRAW_MODAL_ALL: u32 = 1 << 5;
pub const WM_GIZMOGROUPTYPE_DRAW_MODAL_EXCLUDE: u32 = 1 << 6;
pub const WM_GIZMOGROUPTYPE_TOOL_INIT: u32 = 1 << 7;
pub const WM_GIZMOGROUPTYPE_TOOL_FALLBACK_KEYMAP: u32 = 1 << 8;
pub const WM_GIZMOGROUPTYPE_DELAY_REFRESH_FOR_TWEAK: u32 = 1 << 9;
pub const WM_GIZMOGROUPTYPE_VR_REDRAWS: u32 = 1 << 10;
pub const WM_GIZMOMAPTYPE_KEYMAP_INIT: u32 = 1 << 2;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoGroupType {
    pub idname: String, pub name: String, pub flag: u32, pub type_update_flag: u32,
    pub setup_keymap: Option<&'static str>, pub spaceid: i16, pub regionid: i16,
    pub python_owned_idname: bool, pub callbacks: Vec<&'static str>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum GroupTypeAction { RnaAddStruct, RnaSetIdentifier(String), WarnUnknown(String), WarnEmpty, FreePythonIdname(String), LinkToMapType { spaceid: i16, regionid: i16, idname: String } }
#[derive(Clone, Debug, Default)]
pub struct GizmoGroupTypeRegistry { pub types: BTreeMap<String, WmGizmoGroupType>, pub reserved: usize, pub actions: Vec<GroupTypeAction> }
impl GizmoGroupTypeRegistry {
    pub fn init(&mut self) { self.reserved = GIZMO_GROUP_TYPE_RESERVE; }
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&WmGizmoGroupType> {
        if idname.is_empty() { if !quiet { self.actions.push(GroupTypeAction::WarnEmpty); } return None; }
        if !self.types.contains_key(idname) && !quiet { self.actions.push(GroupTypeAction::WarnUnknown(idname.into())); }
        self.types.get(idname)
    }
    fn append_end(&mut self, mut g: WmGizmoGroupType) -> String {
        debug_assert!(!g.name.is_empty() && !g.idname.is_empty());
        self.actions.push(GroupTypeAction::RnaSetIdentifier(g.idname.clone()));
        g.type_update_flag |= WM_GIZMOMAPTYPE_KEYMAP_INIT;
        if g.setup_keymap.is_none() {
            g.setup_keymap = Some(if g.flag & WM_GIZMOGROUPTYPE_SELECT != 0 { "generic_select" } else { "generic" });
        }
        let id = g.idname.clone(); self.types.insert(id.clone(), g); id
    }
    pub fn append<F: FnOnce(&mut WmGizmoGroupType)>(&mut self, f: F) -> String {
        self.actions.push(GroupTypeAction::RnaAddStruct); let mut g = WmGizmoGroupType::default(); f(&mut g); self.append_end(g)
    }
    pub fn append_ptr<F: FnOnce(&mut WmGizmoGroupType, u64)>(&mut self, f: F, userdata: u64) -> String {
        self.actions.push(GroupTypeAction::RnaAddStruct); let mut g = WmGizmoGroupType::default(); f(&mut g, userdata); self.append_end(g)
    }
    pub fn append_and_link<F: FnOnce(&mut WmGizmoGroupType)>(&mut self, spaceid: i16, regionid: i16, f: F) -> String {
        let id = self.append(f);
        if let Some(g) = self.types.get_mut(&id) { g.spaceid = spaceid; g.regionid = regionid; }
        self.actions.push(GroupTypeAction::LinkToMapType { spaceid, regionid, idname: id.clone() }); id
    }
    pub fn free_ptr(&mut self, idname: &str) -> bool {
        match self.types.remove(idname) { None => false, Some(g) => {
            if g.python_owned_idname { self.actions.push(GroupTypeAction::FreePythonIdname(idname.into())); } true } }
    }
    pub fn free_by_idname(&mut self, idname: &str) -> bool { self.free_ptr(idname) }
    pub fn free_all(&mut self) { let ids: Vec<String> = self.types.keys().cloned().collect(); for id in ids { self.free_ptr(&id); } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_keymap() { let mut r = GizmoGroupTypeRegistry::default();
        r.append(|g| { g.idname = "A".into(); g.name = "A".into(); g.flag = WM_GIZMOGROUPTYPE_SELECT; });
        r.append(|g| { g.idname = "B".into(); g.name = "B".into(); });
        assert_eq!(r.types["A"].setup_keymap, Some("generic_select"));
        assert_eq!(r.types["B"].setup_keymap, Some("generic"));
        assert_ne!(r.types["A"].type_update_flag & WM_GIZMOMAPTYPE_KEYMAP_INIT, 0); }
    #[test] fn append_and_link_sets_space() { let mut r = GizmoGroupTypeRegistry::default();
        let id = r.append_and_link(3, 1, |g| { g.idname = "C".into(); g.name = "C".into(); });
        assert_eq!((r.types[&id].spaceid, r.types[&id].regionid), (3, 1)); }
}
