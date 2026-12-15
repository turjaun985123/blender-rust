//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_group.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_group.cc";
pub const ORIGINAL_LINES: u32 = 1298;
pub const STATUS: &str = "written-partial: live keymap/operator registration, Python instance, screen/area traversal, undo push";

//! Gizmo group instance, select/tweak operators, modal keymap, generic
//! keymap templates and group-type add/ensure/remove/reinit bookkeeping.
use std::cmp::Ordering;
pub const WM_GIZMOGROUPTYPE_3D: u32 = 1 << 0;
pub const WM_GIZMOGROUPTYPE_SELECT: u32 = 1 << 3;
pub const WM_GIZMOGROUP_INIT_SETUP: u32 = 1 << 0;
pub const WM_GIZMOGROUP_INIT_REFRESH: u32 = 1 << 1;
pub const WM_GIZMO_HIDDEN: u32 = 1 << 3;
pub const WM_GIZMO_HIDDEN_SELECT: u32 = 1 << 4;
pub const WM_GIZMO_STATE_SELECT: u32 = 1 << 2;
pub const WM_GIZMO_NEEDS_UNDO: u32 = 1 << 13;
pub const WM_GIZMO_TWEAK_PRECISE: u32 = 1 << 0;
pub const WM_GIZMO_TWEAK_SNAP: u32 = 1 << 1;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 0;
pub const OPERATOR_FINISHED: u32 = 1 << 1;
pub const OPERATOR_CANCELLED: u32 = 1 << 2;
pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 3;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 4;
pub const OPTYPE_GRAB_CURSOR_XY: u32 = 1 << 7;
pub const KM_ANY: i32 = -1;
pub const KM_PRESS: i32 = 1;
pub const KM_RELEASE: i32 = 2;
pub const KM_PRESS_DRAG: i32 = 5;
pub const KM_SHIFT: i32 = 1 << 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupGizmo { pub id: u64, pub name: String, pub flag: u32, pub state: u32,
    pub temp_f: f32, pub has_test_select: bool, pub has_draw_select: bool,
    pub test_part: i32, pub keymap_uses_modifier: Option<bool>, pub has_exit: bool, pub has_modal: bool }
pub fn cmp_temp_fl(a: f32, b: f32) -> Ordering { a.partial_cmp(&b).unwrap_or(Ordering::Equal) }
pub fn cmp_temp_fl_reverse(a: f32, b: f32) -> Ordering { cmp_temp_fl(b, a) }
#[derive(Clone, Debug, PartialEq)]
pub enum GroupAction { ClearHighlight, ClearModal, SelectUnlink(u64), FreePython, CustomDataFree,
    ConfigTagGroupRemove, InitCallback, RefreshCallback, SetupKeymap, TagRedrawOverlays,
    ExitCallback { cancel: bool }, UndoPush(String), AddModalHandler, KeymapRemove,
    ConfigTagTypeInit, ConfigTagTypeRemove, TagRefreshDrawstep(i32) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoGroup {
    pub id: u64, pub type_idname: String, pub type_name: String, pub type_flag: u32,
    pub gizmos: Vec<GroupGizmo>, pub init_flag: u32, pub tag_remove: bool,
    pub has_init: bool, pub has_refresh: bool, pub has_keymap: bool,
    pub type_keymap_uses_modifier: Option<bool>, pub hide_delay_refresh_for_tweak: bool,
    pub actions: Vec<GroupAction>,
}
impl WmGizmoGroup {
    pub fn new_from_type(id: u64, type_idname: &str, type_flag: u32) -> Self {
        Self { id, type_idname: type_idname.into(), type_flag, ..Default::default() }
    }
    pub fn gizmo_register(&mut self, mut gz: GroupGizmo) {
        if gz.name.is_empty() { gz.name = format!("gizmo.{}", self.gizmos.len()); }
        let mut name = gz.name.clone(); let mut n = 1;
        while self.gizmos.iter().any(|g| g.name == name) { name = format!("{}.{:03}", gz.name, n); n += 1; }
        gz.name = name; self.gizmos.push(gz);
    }
    pub fn free(&mut self, highlight: Option<u64>, modal: Option<u64>, selected: &mut Vec<u64>) {
        let ids: Vec<u64> = self.gizmos.iter().map(|g| g.id).collect();
        if highlight.map(|h| ids.contains(&h)).unwrap_or(false) { self.actions.push(GroupAction::ClearHighlight); }
        if modal.map(|m| ids.contains(&m)).unwrap_or(false) { self.actions.push(GroupAction::ClearModal); }
        for id in &ids { if selected.contains(id) { selected.retain(|x| x != id); self.actions.push(GroupAction::SelectUnlink(*id)); } }
        self.actions.push(GroupAction::CustomDataFree); self.gizmos.clear();
    }
    pub fn tag_remove(&mut self) {
        if !self.tag_remove { self.tag_remove = true; self.actions.push(GroupAction::ConfigTagGroupRemove); }
    }
    fn keymap_uses_modifier(&self, gz: &GroupGizmo, cached: &mut i32) -> bool {
        if let Some(u) = gz.keymap_uses_modifier { return u; }
        if *cached == -1 { *cached = if self.type_keymap_uses_modifier.unwrap_or(true) { 1 } else { 0 }; }
        *cached != 0
    }
    pub fn find_intersected(&self, mval: [i32; 2]) -> Option<(u64, i32)> {
        let _ = mval; let mut cached = -1;
        for gz in &self.gizmos {
            if gz.has_test_select && gz.flag & (WM_GIZMO_HIDDEN | WM_GIZMO_HIDDEN_SELECT) == 0 {
                if !self.keymap_uses_modifier(gz, &mut cached) { continue; }
                if gz.test_part != -1 { return Some((gz.id, gz.test_part)); }
            }
        } None
    }
    pub fn intersectable_to_list(&self) -> Vec<u64> {
        let mut cached = -1; let mut out = Vec::new();
        for gz in &self.gizmos {
            if gz.flag & (WM_GIZMO_HIDDEN | WM_GIZMO_HIDDEN_SELECT) != 0 { continue; }
            let ok = if self.type_flag & WM_GIZMOGROUPTYPE_3D != 0 { gz.has_draw_select || gz.has_test_select } else { gz.has_test_select };
            if ok && self.keymap_uses_modifier(gz, &mut cached) { out.push(gz.id); }
        } out
    }
    pub fn ensure_init(&mut self) {
        if self.init_flag & WM_GIZMOGROUP_INIT_SETUP == 0 {
            if !self.has_keymap { self.actions.push(GroupAction::SetupKeymap); self.has_keymap = true; }
            if self.has_init { self.actions.push(GroupAction::InitCallback); }
            self.init_flag |= WM_GIZMOGROUP_INIT_SETUP;
        }
        if self.init_flag & WM_GIZMOGROUP_INIT_REFRESH == 0 {
            self.init_flag |= WM_GIZMOGROUP_INIT_REFRESH;
            if self.has_refresh { self.actions.push(GroupAction::RefreshCallback); }
        }
    }
    pub fn is_visible_in_drawstep(&self, step: i32) -> bool {
        match step { 0 => self.type_flag & WM_GIZMOGROUPTYPE_3D == 0, 1 => self.type_flag & WM_GIZMOGROUPTYPE_3D != 0, _ => false }
    }
    pub fn is_any_selected(&self) -> bool {
        self.type_flag & WM_GIZMOGROUPTYPE_SELECT != 0 && self.gizmos.iter().any(|g| g.state & WM_GIZMO_STATE_SELECT != 0)
    }
    pub fn refresh(&mut self, delay_for_tweak: bool, drawstep: i32) {
        if delay_for_tweak { self.actions.push(GroupAction::TagRefreshDrawstep(drawstep)); self.hide_delay_refresh_for_tweak = true; return; }
        self.hide_delay_refresh_for_tweak = false;
        if self.has_refresh { self.actions.push(GroupAction::RefreshCallback); }
    }
}
pub fn find_by_type<'a>(groups: &'a [WmGizmoGroup], type_idname: &str) -> Option<&'a WmGizmoGroup> {
    groups.iter().find(|g| g.type_idname == type_idname)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorTypeDef { pub name: &'static str, pub idname: &'static str, pub flag: u32,
    pub has_invoke: bool, pub has_modal: bool, pub poll: &'static str, pub mouse_select_props: bool }
pub fn gizmo_select_operator() -> OperatorTypeDef { OperatorTypeDef { name: "Gizmo Select",
    idname: "GIZMOGROUP_OT_gizmo_select", flag: OPTYPE_UNDO, has_invoke: true, has_modal: false,
    poll: "ED_operator_region_gizmo_active", mouse_select_props: true } }
pub fn gizmo_tweak_operator() -> OperatorTypeDef { OperatorTypeDef { name: "Gizmo Tweak",
    idname: "GIZMOGROUP_OT_gizmo_tweak", flag: OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY,
    has_invoke: true, has_modal: true, poll: "ED_operator_region_gizmo_active", mouse_select_props: false } }
/// gizmo_select_invoke: extend/deselect/toggle over highlighted gizmo.
pub fn gizmo_select_invoke(selected: &mut Vec<u64>, highlight: Option<u64>, extend: bool, mut deselect: bool, toggle: bool) -> (u32, bool) {
    let mut redraw = false;
    if !extend && !deselect && !toggle && !selected.is_empty() { selected.clear(); redraw = true; }
    if let Some(h) = highlight {
        let is_selected = selected.contains(&h);
        if toggle { deselect = is_selected; }
        if deselect { if is_selected { selected.retain(|x| *x != h); redraw = true; } }
        else if !is_selected { selected.push(h); redraw = true; }
        return (OPERATOR_FINISHED, redraw);
    }
    (OPERATOR_CANCELLED | OPERATOR_PASS_THROUGH, redraw)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoTweakData { pub init_event: i32, pub gizmo: u64, pub group: u64, pub flag: u32 }
pub const TWEAK_MODAL_CANCEL: i32 = 1; pub const TWEAK_MODAL_CONFIRM: i32 = 2;
pub const TWEAK_MODAL_PRECISION_ON: i32 = 3; pub const TWEAK_MODAL_PRECISION_OFF: i32 = 4;
pub const TWEAK_MODAL_SNAP_ON: i32 = 5; pub const TWEAK_MODAL_SNAP_OFF: i32 = 6;
#[derive(Clone, Debug, PartialEq)]
pub struct KeyMapItem { pub op: &'static str, pub event_type: &'static str, pub value: i32, pub modifier: i32, pub modal_value: i32 }
pub fn tweak_modal_keymap() -> Vec<KeyMapItem> {
    let item = |t, v, m| KeyMapItem { op: "GIZMOGROUP_OT_gizmo_tweak", event_type: t, value: v, modifier: KM_ANY, modal_value: m };
    vec![item("EVT_ESCKEY", KM_PRESS, TWEAK_MODAL_CANCEL), item("RIGHTMOUSE", KM_PRESS, TWEAK_MODAL_CANCEL),
        item("EVT_RETKEY", KM_PRESS, TWEAK_MODAL_CONFIRM), item("EVT_PADENTER", KM_PRESS, TWEAK_MODAL_CONFIRM),
        item("EVT_RIGHTSHIFTKEY", KM_PRESS, TWEAK_MODAL_PRECISION_ON), item("EVT_RIGHTSHIFTKEY", KM_RELEASE, TWEAK_MODAL_PRECISION_OFF),
        item("EVT_LEFTSHIFTKEY", KM_PRESS, TWEAK_MODAL_PRECISION_ON), item("EVT_LEFTSHIFTKEY", KM_RELEASE, TWEAK_MODAL_PRECISION_OFF),
        item("EVT_RIGHTCTRLKEY", KM_PRESS, TWEAK_MODAL_SNAP_ON), item("EVT_RIGHTCTRLKEY", KM_RELEASE, TWEAK_MODAL_SNAP_OFF),
        item("EVT_LEFTCTRLKEY", KM_PRESS, TWEAK_MODAL_SNAP_ON), item("EVT_LEFTCTRLKEY", KM_RELEASE, TWEAK_MODAL_SNAP_OFF)]
}
pub fn tweak_modal_apply(flag: &mut u32, modal_value: i32) -> Option<bool> {
    // Returns Some(cancel) when finished.
    match modal_value { TWEAK_MODAL_CANCEL => Some(true), TWEAK_MODAL_CONFIRM => Some(false),
        TWEAK_MODAL_PRECISION_ON => { *flag |= WM_GIZMO_TWEAK_PRECISE; None }
        TWEAK_MODAL_PRECISION_OFF => { *flag &= !WM_GIZMO_TWEAK_PRECISE; None }
        TWEAK_MODAL_SNAP_ON => { *flag |= WM_GIZMO_TWEAK_SNAP; None }
        TWEAK_MODAL_SNAP_OFF => { *flag &= !WM_GIZMO_TWEAK_SNAP; None } _ => None }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericKeymap { Generic, GenericSelect, GenericDrag, GenericPressDrag, GenericMaybeDrag }
impl GenericKeymap {
    pub fn name(&self) -> &'static str { match self { Self::Generic => "Generic Gizmo",
        Self::GenericSelect => "Generic Gizmo Select", Self::GenericDrag => "Generic Gizmo Drag",
        Self::GenericPressDrag => "Generic Gizmo Click Drag", Self::GenericMaybeDrag => "Generic Gizmo Maybe Drag" } }
    pub fn items(&self, left_mouse_select: bool) -> Vec<KeyMapItem> {
        let (select_mouse, action_mouse) = if left_mouse_select { ("LEFTMOUSE", "RIGHTMOUSE") } else { ("RIGHTMOUSE", "LEFTMOUSE") };
        let tweak = |t, v, m| KeyMapItem { op: "GIZMOGROUP_OT_gizmo_tweak", event_type: t, value: v, modifier: m, modal_value: 0 };
        match self {
            Self::Generic => vec![tweak(action_mouse, KM_PRESS, KM_ANY)],
            Self::GenericDrag => vec![tweak(action_mouse, KM_PRESS_DRAG, KM_ANY)],
            Self::GenericPressDrag | Self::GenericMaybeDrag => vec![tweak(action_mouse, KM_PRESS, KM_ANY), tweak(action_mouse, KM_PRESS_DRAG, KM_ANY)],
            Self::GenericSelect => vec![tweak(action_mouse, KM_PRESS, KM_ANY),
                tweak(select_mouse, KM_PRESS_DRAG, 0),
                KeyMapItem { op: "GIZMOGROUP_OT_gizmo_select", event_type: select_mouse, value: KM_PRESS, modifier: 0, modal_value: 0 },
                KeyMapItem { op: "GIZMOGROUP_OT_gizmo_select", event_type: select_mouse, value: KM_PRESS, modifier: KM_SHIFT, modal_value: 0 }],
        }
    }
}
/// Group-type lifecycle against a map-type ref list.
#[derive(Clone, Debug, Default)]
pub struct GroupTypeLifecycle { pub refs: Vec<String>, pub actions: Vec<GroupAction> }
impl GroupTypeLifecycle {
    pub fn group_find(&self, idname: &str) -> Option<usize> { self.refs.iter().position(|r| r == idname) }
    pub fn group_link(&mut self, idname: &str) -> usize {
        if let Some(i) = self.group_find(idname) { return i; } self.refs.push(idname.into()); self.refs.len() - 1
    }
    pub fn add(&mut self, idname: &str) { self.group_link(idname); self.actions.push(GroupAction::ConfigTagTypeInit); }
    pub fn ensure(&mut self, idname: &str) -> bool {
        if self.group_find(idname).is_some() { return false; } self.add(idname); true
    }
    pub fn unlink(&mut self, idname: &str) { self.refs.retain(|r| r != idname); self.actions.push(GroupAction::KeymapRemove); }
    pub fn remove(&mut self, idname: &str) { self.unlink(idname); }
    pub fn reinit(&mut self, idname: &str) { self.unlink(idname); self.add(idname); }
    pub fn unlink_delayed(&mut self, _idname: &str) { self.actions.push(GroupAction::ConfigTagTypeRemove); }
}
pub fn group_type_poll(owner_ok: bool, poll: Option<bool>) -> bool { owner_ok && poll.unwrap_or(true) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn select_logic() { let mut s = vec![1]; assert_eq!(gizmo_select_invoke(&mut s, Some(2), false, false, false).0, OPERATOR_FINISHED); assert_eq!(s, vec![2]);
        gizmo_select_invoke(&mut s, Some(2), true, false, true); assert!(s.is_empty());
        assert_eq!(gizmo_select_invoke(&mut s, None, true, false, false).0, OPERATOR_CANCELLED | OPERATOR_PASS_THROUGH); }
    #[test] fn tweak_keymap_and_flag() { assert_eq!(tweak_modal_keymap().len(), 12); let mut f = 0;
        assert_eq!(tweak_modal_apply(&mut f, TWEAK_MODAL_PRECISION_ON), None); assert_eq!(f, 1);
        assert_eq!(tweak_modal_apply(&mut f, TWEAK_MODAL_CANCEL), Some(true)); }
    #[test] fn group_init_drawstep() { let mut g = WmGizmoGroup::new_from_type(1, "VIEW3D_GGT_x", WM_GIZMOGROUPTYPE_3D);
        g.has_init = true; g.ensure_init(); g.ensure_init(); assert_eq!(g.actions.len(), 2);
        assert!(g.is_visible_in_drawstep(1) && !g.is_visible_in_drawstep(0)); }
    #[test] fn lifecycle() { let mut l = GroupTypeLifecycle::default(); assert!(l.ensure("A")); assert!(!l.ensure("A")); l.reinit("A"); assert_eq!(l.refs, vec!["A".to_string()]); }
}
