//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/wm_gizmo_fn.hh` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/wm_gizmo_fn.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

//! Gizmo callback signatures. Upstream function pointers become named
//! callback slots; invoking one records an action instead of calling C++.
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 0;
pub const OPERATOR_FINISHED: u32 = 1 << 1;
pub const OPERATOR_CANCELLED: u32 = 1 << 2;
pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 3;
pub const WM_GIZMO_TWEAK_PRECISE: u32 = 1 << 0;
pub const WM_GIZMO_TWEAK_SNAP: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti { pub fn width(&self) -> i32 { self.xmax - self.xmin } pub fn height(&self) -> i32 { self.ymax - self.ymin } }
#[derive(Clone, Debug, PartialEq)]
pub enum GizmoCallback {
    GroupPoll, GroupInit, GroupRefresh, GroupDrawPrepare, GroupDrawBackground,
    GroupInvokePrepare, GroupSetupKeymap, GroupMsgBusSubscribe,
    Setup, Draw, DrawSelect { select_id: i32 }, TestSelect { mval: [i32; 2] },
    Modal { tweak_flag: u32 }, PropertyUpdate, MatrixBasisGet, Invoke, Exit { cancel: bool },
    CursorGet, ScreenBoundsGet, SelectRefresh, Free,
}
impl GizmoCallback {
    pub fn name(&self) -> &'static str {
        match self { Self::GroupPoll => "poll", Self::GroupInit => "init", Self::GroupRefresh => "refresh",
            Self::GroupDrawPrepare => "draw_prepare", Self::GroupDrawBackground => "draw_background",
            Self::GroupInvokePrepare => "invoke_prepare", Self::GroupSetupKeymap => "setup_keymap",
            Self::GroupMsgBusSubscribe => "msgbus_subscribe", Self::Setup => "setup", Self::Draw => "draw",
            Self::DrawSelect { .. } => "draw_select", Self::TestSelect { .. } => "test_select",
            Self::Modal { .. } => "modal", Self::PropertyUpdate => "property_update",
            Self::MatrixBasisGet => "matrix_basis_get", Self::Invoke => "invoke", Self::Exit { .. } => "exit",
            Self::CursorGet => "cursor_get", Self::ScreenBoundsGet => "screen_bounds_get",
            Self::SelectRefresh => "select_refresh", Self::Free => "free" }
    }
    pub fn returns_status(&self) -> bool { matches!(self, Self::Modal { .. } | Self::Invoke) }
}
/// Property get/set/range/free/foreach-RNA callback bundle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoPropertyFnParams {
    pub value_get_fn: Option<String>, pub value_set_fn: Option<String>,
    pub range_get_fn: Option<String>, pub free_fn: Option<String>,
    pub foreach_rna_prop_fn: Option<String>, pub user_data: Option<u64>,
}
impl WmGizmoPropertyFnParams {
    pub fn is_valid(&self) -> bool { self.value_get_fn.is_some() && self.value_set_fn.is_some() }
    pub fn has_range(&self) -> bool { self.range_get_fn.is_some() }
}
/// A callback table for one gizmo type (presence = upstream non-null fn ptr).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoFnTable { pub present: Vec<&'static str>, pub actions: Vec<GizmoCallback> }
impl GizmoFnTable {
    pub fn set(&mut self, cb: &GizmoCallback) { let n = cb.name(); if !self.present.contains(&n) { self.present.push(n); } }
    pub fn has(&self, name: &str) -> bool { self.present.contains(&name) }
    pub fn invoke(&mut self, cb: GizmoCallback) -> bool {
        if !self.has(cb.name()) { return false; } self.actions.push(cb); true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table() { let mut t = GizmoFnTable::default(); assert!(!t.invoke(GizmoCallback::Draw)); t.set(&GizmoCallback::Draw); assert!(t.invoke(GizmoCallback::Draw)); }
    #[test] fn params_validity() { let p = WmGizmoPropertyFnParams { value_get_fn: Some("g".into()), value_set_fn: Some("s".into()), ..Default::default() }; assert!(p.is_valid() && !p.has_range()); }
    #[test] fn tweak_bits() { assert_eq!(WM_GIZMO_TWEAK_PRECISE | WM_GIZMO_TWEAK_SNAP, 3); }
}
