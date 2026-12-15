//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_type.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_type.cc";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: RNA struct registration, Python rna_ext ownership, live screen/area/region unlink traversal";

//! Gizmo-type registry keyed by idname (upstream CustomIDVectorSet, reserve 128).
use std::collections::BTreeMap;
pub const GIZMO_TYPE_RESERVE: usize = 128;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoType {
    pub idname: String, pub name: String, pub struct_size: usize,
    pub target_property_defs: Vec<String>, pub callbacks: Vec<&'static str>,
    pub python_owned_idname: bool, pub srna_identifier: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum GizmoTypeAction { RnaAddStruct { parent: &'static str }, RnaSetIdentifier(String),
    UnlinkInstance { screen: String, area: String, region: String, gizmo: u64 },
    TagRedrawEditorOverlays { region: String }, FreePythonIdname(String), WarnUnknown(String), WarnEmpty }
#[derive(Clone, Debug, Default)]
pub struct GizmoTypeRegistry { pub types: BTreeMap<String, WmGizmoType>, pub reserved: usize, pub actions: Vec<GizmoTypeAction> }
impl GizmoTypeRegistry {
    pub fn init(&mut self) { self.reserved = GIZMO_TYPE_RESERVE; }
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&WmGizmoType> {
        if idname.is_empty() { if !quiet { self.actions.push(GizmoTypeAction::WarnEmpty); } return None; }
        if !self.types.contains_key(idname) && !quiet { self.actions.push(GizmoTypeAction::WarnUnknown(idname.into())); }
        self.types.get(idname)
    }
    fn append_begin(&mut self) -> WmGizmoType { self.actions.push(GizmoTypeAction::RnaAddStruct { parent: "GizmoProperties" }); WmGizmoType::default() }
    fn append_end(&mut self, mut gzt: WmGizmoType) -> String {
        debug_assert!(gzt.struct_size > 0);
        gzt.srna_identifier = gzt.idname.clone();
        self.actions.push(GizmoTypeAction::RnaSetIdentifier(gzt.idname.clone()));
        let id = gzt.idname.clone(); self.types.insert(id.clone(), gzt); id
    }
    pub fn append<F: FnOnce(&mut WmGizmoType)>(&mut self, f: F) -> String { let mut g = self.append_begin(); f(&mut g); self.append_end(g) }
    pub fn append_ptr<F: FnOnce(&mut WmGizmoType, u64)>(&mut self, f: F, userdata: u64) -> String {
        let mut g = self.append_begin(); f(&mut g, userdata); self.append_end(g)
    }
    pub fn free_ptr(&mut self, idname: &str) -> Option<WmGizmoType> {
        let g = self.types.remove(idname)?;
        if g.python_owned_idname { self.actions.push(GizmoTypeAction::FreePythonIdname(idname.into())); }
        Some(g)
    }
    /// Remove + record unlinking every live instance of this type.
    pub fn remove_ptr(&mut self, idname: &str, instances: &[(String, String, String, u64)]) {
        self.types.remove(idname);
        for (s, a, r, gz) in instances {
            self.actions.push(GizmoTypeAction::UnlinkInstance { screen: s.clone(), area: a.clone(), region: r.clone(), gizmo: *gz });
            self.actions.push(GizmoTypeAction::TagRedrawEditorOverlays { region: r.clone() });
        }
    }
    pub fn remove(&mut self, idname: &str, instances: &[(String, String, String, u64)]) -> bool {
        if !self.types.contains_key(idname) { return false; } self.remove_ptr(idname, instances); true
    }
    pub fn free_all(&mut self) { let ids: Vec<String> = self.types.keys().cloned().collect(); for id in ids { self.free_ptr(&id); } self.types.clear(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry() { let mut r = GizmoTypeRegistry::default(); r.init(); assert_eq!(r.reserved, 128);
        r.append(|g| { g.idname = "GIZMO_GT_arrow_3d".into(); g.struct_size = 256; });
        assert!(r.find("GIZMO_GT_arrow_3d", false).is_some()); assert!(r.find("", false).is_none());
        assert!(r.remove("GIZMO_GT_arrow_3d", &[("s".into(), "a".into(), "r".into(), 7)])); assert!(!r.remove("x", &[])); }
}
