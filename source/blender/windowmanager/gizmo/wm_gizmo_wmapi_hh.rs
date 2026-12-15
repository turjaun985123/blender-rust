//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/wm_gizmo_wmapi.hh` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/wm_gizmo_wmapi.hh";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

//! Window-manager-facing gizmo API declarations, as an action surface over
//! stand-in map/group/gizmo identities.
pub type GizmoId = u64;
#[derive(Clone, Debug, PartialEq)]
pub enum WmApiAction {
    GizmoTypeFree, GizmoTypeInit, GizmoGroupTypeFree, GizmoGroupTypeInit,
    RegisterSelectOperator, RegisterTweakOperator, GroupIsAnySelected { group: GizmoId },
    MapRemove, GizmosKeymap, HandledModalUpdate, HandlerContextOp, HandlerContextGizmo,
    HighlightPending, HighlightHandled, HighlightFind { xy: [i32; 2] },
    HighlightSet { gizmo: Option<GizmoId>, part: i32 }, HighlightGet,
    ModalSet { gizmo: Option<GizmoId>, enable: bool }, ModalGet, SelectedGet, GroupsGet,
    MapTypesFree,
}
impl WmApiAction {
    pub fn name(&self) -> &'static str {
        match self { Self::GizmoTypeFree => "wm_gizmotype_free", Self::GizmoTypeInit => "wm_gizmotype_init",
            Self::GizmoGroupTypeFree => "wm_gizmogrouptype_free", Self::GizmoGroupTypeInit => "wm_gizmogrouptype_init",
            Self::RegisterSelectOperator => "GIZMOGROUP_OT_gizmo_select", Self::RegisterTweakOperator => "GIZMOGROUP_OT_gizmo_tweak",
            Self::GroupIsAnySelected { .. } => "wm_gizmogroup_is_any_selected", Self::MapRemove => "wm_gizmomap_remove",
            Self::GizmosKeymap => "wm_gizmos_keymap", Self::HandledModalUpdate => "wm_gizmomaps_handled_modal_update",
            Self::HandlerContextOp => "wm_gizmomap_handler_context_op", Self::HandlerContextGizmo => "wm_gizmomap_handler_context_gizmo",
            Self::HighlightPending => "wm_gizmomap_highlight_pending", Self::HighlightHandled => "wm_gizmomap_highlight_handled",
            Self::HighlightFind { .. } => "wm_gizmomap_highlight_find", Self::HighlightSet { .. } => "wm_gizmomap_highlight_set",
            Self::HighlightGet => "wm_gizmomap_highlight_get", Self::ModalSet { .. } => "wm_gizmomap_modal_set",
            Self::ModalGet => "wm_gizmomap_modal_get", Self::SelectedGet => "wm_gizmomap_selected_get",
            Self::GroupsGet => "wm_gizmomap_groups_get", Self::MapTypesFree => "wm_gizmomaptypes_free" }
    }
}
/// Minimal map state the WM API queries/mutates.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmApiMap {
    pub groups: Vec<GizmoId>, pub selected: Vec<GizmoId>,
    pub highlight: Option<GizmoId>, pub highlight_part: i32,
    pub modal: Option<GizmoId>, pub tag_highlight_pending: bool, pub actions: Vec<WmApiAction>,
}
impl WmApiMap {
    pub fn highlight_pending(&self) -> bool { self.tag_highlight_pending }
    pub fn highlight_handled(&mut self) -> bool { let p = self.tag_highlight_pending; self.tag_highlight_pending = false; p }
    pub fn highlight_set(&mut self, gizmo: Option<GizmoId>, part: i32) -> bool {
        let changed = self.highlight != gizmo || self.highlight_part != part;
        self.highlight = gizmo; self.highlight_part = if gizmo.is_some() { part } else { -1 };
        self.actions.push(WmApiAction::HighlightSet { gizmo, part }); changed
    }
    pub fn highlight_get(&self) -> Option<GizmoId> { self.highlight }
    pub fn modal_set(&mut self, gizmo: Option<GizmoId>, enable: bool) {
        self.modal = if enable { gizmo } else { None };
        self.actions.push(WmApiAction::ModalSet { gizmo, enable });
    }
    pub fn modal_get(&self) -> Option<GizmoId> { self.modal }
    pub fn selected_get(&self) -> &[GizmoId] { &self.selected }
    pub fn groups_get(&self) -> &[GizmoId] { &self.groups }
    pub fn group_is_any_selected(&self, group_gizmos: &[GizmoId]) -> bool {
        group_gizmos.iter().any(|g| self.selected.contains(g))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn highlight_modal() { let mut m = WmApiMap::default(); assert!(m.highlight_set(Some(2), 1)); assert!(!m.highlight_set(Some(2), 1)); m.modal_set(Some(2), true); assert_eq!(m.modal_get(), Some(2)); m.modal_set(None, false); assert_eq!(m.modal_get(), None); }
    #[test] fn pending() { let mut m = WmApiMap { tag_highlight_pending: true, ..Default::default() }; assert!(m.highlight_pending()); assert!(m.highlight_handled()); assert!(!m.highlight_handled()); }
}
