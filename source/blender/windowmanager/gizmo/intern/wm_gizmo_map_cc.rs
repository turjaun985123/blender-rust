//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_map.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_map.cc";
pub const ORIGINAL_LINES: u32 = 1452;
pub const STATUS: &str = "written-partial: GPU draw/select rendering, 3D intersect depth test, msg-bus, tooltip creation";

//! Gizmo map: groups per region, drawstep refresh tagging, highlight/modal
//! state with cursor save/restore, selection, handlers, map-type registry
//! and deferred config update (init/remove/reinit).
pub const WM_GIZMOMAP_DRAWSTEP_2D: i32 = 0;
pub const WM_GIZMOMAP_DRAWSTEP_3D: i32 = 1;
pub const WM_GIZMOMAP_DRAWSTEP_MAX: usize = 2;
pub const GIZMOMAP_IS_PREPARE_DRAW: i8 = 1 << 0;
pub const GIZMOMAP_IS_REFRESH_CALLBACK: i8 = 1 << 1;
pub const WM_GIZMOMAPTYPE_GLOBAL_UPDATE_INIT: u32 = 1 << 0;
pub const WM_GIZMOMAPTYPE_GLOBAL_UPDATE_REMOVE: u32 = 1 << 1;
pub const WM_GIZMOTYPE_GLOBAL_UPDATE_REMOVE: u32 = 1 << 2;
pub const WM_GIZMOTYPE_GLOBAL_REINIT_ALL: u32 = 1 << 3;
pub const WM_GIZMOMAPTYPE_UPDATE_INIT: u32 = 1 << 0;
pub const WM_GIZMOMAPTYPE_UPDATE_REMOVE: u32 = 1 << 1;
pub const WM_GIZMOMAPTYPE_KEYMAP_INIT: u32 = 1 << 2;
pub const WM_GIZMOGROUPTYPE_3D: u32 = 1 << 0;
pub const WM_GIZMOGROUPTYPE_SELECT: u32 = 1 << 3;
pub const WM_GIZMO_HIDDEN: u32 = 1 << 3;
pub const WM_GIZMO_HIDDEN_SELECT: u32 = 1 << 4;
pub const WM_GIZMO_MOVE_CURSOR: u32 = 1 << 8;
pub const SEL_SELECT: i32 = 1;
pub const SEL_DESELECT: i32 = 2;
pub const SEL_INVERT: i32 = 3;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapGizmo { pub id: u64, pub group: u64, pub flag: u32, pub location: [f32; 3],
    pub highlight_part: i32, pub cursor: Option<i32>, pub has_invoke: bool, pub has_modal: bool,
    pub has_exit: bool, pub operator: Option<String> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapGroup { pub id: u64, pub type_idname: String, pub type_flag: u32,
    pub gizmos: Vec<MapGizmo>, pub hidden: bool, pub init_setup: bool, pub tag_remove: bool,
    pub delay_refresh_for_tweak: bool, pub poll_ok: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum MapAction { Draw { step: i32 }, DrawSelect { step: i32 }, PrepareDraw { step: i32 },
    RefreshGroup(u64), UpdateGizmo(u64), CursorSet(i32), CursorGrabEnable, CursorGrabDisable { xy: [i32; 2] },
    CursorWarp { xy: [i32; 2] }, InvokePrepare(u64), Invoke(u64), Exit { gizmo: u64, cancel: bool },
    OperatorInvoke { gizmo: u64, op: String }, AddHandler, SubscribeAll(u64), GroupMsgSubscribe(u64),
    SetupKeymap(String), TweakModalKeymap, FreeGroup(u64), TagRedraw }
#[derive(Clone, Debug, Default)]
pub struct WmGizmoMap {
    pub spaceid: i16, pub regionid: i16, pub groups: Vec<MapGroup>,
    pub update_flag: [i8; WM_GIZMOMAP_DRAWSTEP_MAX], pub is_init: bool,
    pub tag_remove_group: bool, pub tag_highlight_pending: bool,
    pub highlight: Option<u64>, pub modal: Option<u64>, pub selected: Vec<u64>,
    pub event_xy: [i32; 2], pub event_grabcursor: i16, pub last_cursor: i32,
    pub has_gizmo_handler: bool, pub actions: Vec<MapAction>,
}
impl WmGizmoMap {
    pub fn new_from_type(spaceid: i16, regionid: i16, groups: Vec<MapGroup>) -> Self {
        let mut m = Self { spaceid, regionid, groups, last_cursor: -1, event_xy: [i32::MAX, i32::MAX], ..Default::default() };
        m.tag_refresh(); m
    }
    pub fn reinit(&mut self) { self.groups.clear(); self.selected.clear(); self.highlight = None; self.modal = None; self.is_init = false; self.tag_refresh(); }
    pub fn remove(&mut self) { for g in &self.groups { self.actions.push(MapAction::FreeGroup(g.id)); } self.groups.clear(); }
    pub fn group_find(&self, idname: &str) -> Option<&MapGroup> { self.groups.iter().find(|g| g.type_idname == idname) }
    pub fn is_any_selected(&self) -> bool { !self.selected.is_empty() }
    pub fn get_modal(&self) -> Option<u64> { self.modal }
    pub fn minmax(&self, use_select: bool) -> Option<([f32; 3], [f32; 3])> {
        let mut mn = [f32::MAX; 3]; let mut mx = [f32::MIN; 3]; let mut ok = false;
        for g in &self.groups { for gz in &g.gizmos {
            if use_select && !self.selected.contains(&gz.id) { continue; }
            if !use_select && gz.flag & WM_GIZMO_HIDDEN != 0 { continue; }
            for i in 0..3 { mn[i] = mn[i].min(gz.location[i]); mx[i] = mx[i].max(gz.location[i]); } ok = true;
        } }
        if ok { Some((mn, mx)) } else { None }
    }
    pub fn drawstep_from_group(group: &MapGroup) -> i32 {
        if group.type_flag & WM_GIZMOGROUPTYPE_3D != 0 { WM_GIZMOMAP_DRAWSTEP_3D } else { WM_GIZMOMAP_DRAWSTEP_2D }
    }
    pub fn tag_refresh_drawstep(&mut self, step: i32) {
        debug_assert!((step as usize) < WM_GIZMOMAP_DRAWSTEP_MAX);
        self.update_flag[step as usize] |= GIZMOMAP_IS_PREPARE_DRAW | GIZMOMAP_IS_REFRESH_CALLBACK;
        self.tag_highlight_pending = true;
    }
    pub fn tag_refresh(&mut self) { for s in 0..WM_GIZMOMAP_DRAWSTEP_MAX { self.tag_refresh_drawstep(s as i32); } }
    pub fn tag_delay_refresh_for_tweak_check(&self) -> bool { self.groups.iter().any(|g| g.delay_refresh_for_tweak) }
    /// Prepare + draw one step; returns gizmo ids drawn (visible, polled).
    pub fn draw(&mut self, step: i32) -> Vec<u64> {
        let mut drawn = Vec::new();
        if self.update_flag[step as usize] & GIZMOMAP_IS_REFRESH_CALLBACK != 0 {
            let ids: Vec<u64> = self.groups.iter().filter(|g| Self::drawstep_from_group(g) == step).map(|g| g.id).collect();
            for id in ids { self.actions.push(MapAction::RefreshGroup(id)); }
        }
        self.actions.push(MapAction::PrepareDraw { step });
        for g in &self.groups {
            if Self::drawstep_from_group(g) != step || g.hidden || !g.poll_ok { continue; }
            for gz in &g.gizmos { if gz.flag & WM_GIZMO_HIDDEN == 0 {
                self.actions.push(MapAction::UpdateGizmo(gz.id)); drawn.push(gz.id); } }
        }
        self.update_flag[step as usize] = 0;
        self.actions.push(MapAction::Draw { step }); drawn
    }
    pub fn highlight_pending(&self) -> bool { self.tag_highlight_pending }
    pub fn highlight_handled(&mut self) -> bool { self.tag_highlight_pending = false; false }
    /// 2D intersection wins over 3D (upstream priority).
    pub fn highlight_find(&self, hit_2d: Option<(u64, i32)>, hit_3d: Option<(u64, i32)>, press_drag: bool) -> Option<(u64, i32)> {
        if press_drag { return None; } hit_2d.or(hit_3d)
    }
    pub fn add_handlers(&mut self) {
        if self.has_gizmo_handler { return; } self.has_gizmo_handler = true; self.actions.push(MapAction::AddHandler);
    }
    pub fn deselect_all(&mut self) -> bool {
        if self.selected.is_empty() { return false; } self.selected.clear(); true
    }
    pub fn select_all(&mut self, action: i32) -> bool {
        let changed = match action {
            SEL_SELECT => { let mut c = false;
                for g in &self.groups { if g.type_flag & WM_GIZMOGROUPTYPE_SELECT == 0 { continue; }
                    for gz in &g.gizmos { if gz.flag & (WM_GIZMO_HIDDEN | WM_GIZMO_HIDDEN_SELECT) == 0
                        && !self.selected.contains(&gz.id) { self.selected.push(gz.id); c = true; } } }
                if c { if let Some(&first) = self.selected.first() { self.highlight = Some(first); } } c }
            SEL_DESELECT => self.deselect_all(),
            SEL_INVERT => { let all: Vec<u64> = self.groups.iter().filter(|g| g.type_flag & WM_GIZMOGROUPTYPE_SELECT != 0)
                    .flat_map(|g| g.gizmos.iter().filter(|z| z.flag & (WM_GIZMO_HIDDEN | WM_GIZMO_HIDDEN_SELECT) == 0).map(|z| z.id)).collect();
                let old = self.selected.clone();
                self.selected = all.iter().copied().filter(|id| !old.contains(id)).collect();
                self.selected != old }
            _ => false,
        };
        if changed { self.actions.push(MapAction::TagRedraw); } changed
    }
    pub fn cursor_set(&mut self) -> bool {
        let Some(h) = self.highlight else { return false };
        for g in &self.groups { for gz in &g.gizmos { if gz.id == h {
            if let Some(c) = gz.cursor { self.actions.push(MapAction::CursorSet(c)); return true; } return false; } } }
        false
    }
    pub fn highlight_set(&mut self, gizmo: Option<u64>, part: i32, window_cursor: i32) -> bool {
        let cur_part = self.highlight.and_then(|h| self.groups.iter().flat_map(|g| &g.gizmos).find(|z| z.id == h).map(|z| z.highlight_part)).unwrap_or(-1);
        if gizmo == self.highlight && (gizmo.is_none() || part == cur_part) { return false; }
        let init_last = !(self.highlight.is_some() && self.last_cursor != -1);
        self.highlight = gizmo;
        if let Some(h) = gizmo {
            let mut cursor = None;
            for g in &mut self.groups { for gz in &mut g.gizmos { if gz.id == h { gz.highlight_part = part; cursor = gz.cursor; } } }
            if init_last { self.last_cursor = -1; }
            if let Some(c) = cursor { if init_last { self.last_cursor = window_cursor; } self.actions.push(MapAction::CursorSet(c)); }
        } else if self.last_cursor != -1 {
            self.actions.push(MapAction::CursorSet(self.last_cursor)); self.last_cursor = -1;
        }
        self.actions.push(MapAction::TagRedraw); true
    }
    pub fn highlight_get(&self) -> Option<u64> { self.highlight }
    pub fn modal_set(&mut self, gizmo: Option<u64>, enable: bool, event_xy: [i32; 2], tablet_absolute: bool, invoke_running_modal: bool) {
        if enable {
            let Some(id) = gizmo else { return };
            debug_assert!(self.modal.is_none());
            let (flag, has_invoke, has_modal, op) = self.groups.iter().flat_map(|g| &g.gizmos)
                .find(|z| z.id == id).map(|z| (z.flag, z.has_invoke, z.has_modal, z.operator.clone()))
                .unwrap_or((0, false, false, None));
            self.actions.push(MapAction::InvokePrepare(id));
            if has_invoke && has_modal {
                self.actions.push(MapAction::Invoke(id));
                if !invoke_running_modal { return; }
            }
            self.modal = Some(id); self.event_xy = event_xy;
            if flag & WM_GIZMO_MOVE_CURSOR != 0 && !tablet_absolute { self.actions.push(MapAction::CursorGrabEnable); }
            if let Some(op) = op { self.actions.push(MapAction::OperatorInvoke { gizmo: id, op });
                if !invoke_running_modal { self.modal_set(Some(id), false, event_xy, tablet_absolute, false); } }
        } else {
            if self.modal.is_some() {
                self.modal = None;
                if self.event_xy[0] != i32::MAX {
                    self.actions.push(MapAction::CursorGrabDisable { xy: self.event_xy });
                    self.actions.push(MapAction::CursorWarp { xy: self.event_xy });
                }
                self.tag_refresh();
            }
        }
    }
    pub fn modal_get(&self) -> Option<u64> { self.modal }
    pub fn selected_get(&self) -> &[u64] { &self.selected }
    pub fn message_subscribe(&mut self) {
        let mut acts = Vec::new();
        for g in &self.groups {
            if g.hidden || !g.init_setup { continue; }
            for gz in &g.gizmos { if gz.flag & WM_GIZMO_HIDDEN == 0 { acts.push(MapAction::SubscribeAll(gz.id)); } }
            acts.push(MapAction::GroupMsgSubscribe(g.id));
        }
        self.actions.extend(acts);
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapTypeEntry { pub spaceid: i16, pub regionid: i16, pub type_update_flag: u32, pub group_types: Vec<(String, u32)> }
#[derive(Clone, Debug, Default)]
pub struct GizmoConfig { pub map_types: Vec<MapTypeEntry>, pub global_flag: u32, pub actions: Vec<MapAction> }
impl GizmoConfig {
    pub fn maptype_find(&self, spaceid: i16, regionid: i16) -> Option<usize> {
        self.map_types.iter().position(|t| t.spaceid == spaceid && t.regionid == regionid)
    }
    pub fn maptype_ensure(&mut self, spaceid: i16, regionid: i16) -> usize {
        if let Some(i) = self.maptype_find(spaceid, regionid) { return i; }
        self.map_types.push(MapTypeEntry { spaceid, regionid, ..Default::default() }); self.map_types.len() - 1
    }
    pub fn maptypes_free(&mut self) { self.map_types.clear(); }
    pub fn gizmos_keymap(&mut self) {
        let names: Vec<String> = self.map_types.iter().flat_map(|t| t.group_types.iter().map(|g| g.0.clone())).collect();
        for n in names { self.actions.push(MapAction::SetupKeymap(n)); }
        self.actions.push(MapAction::TweakModalKeymap);
    }
    pub fn tag_group_type_init(&mut self, map_type: usize, group_type: &str) {
        if let Some(t) = self.map_types.get_mut(map_type) {
            t.type_update_flag |= WM_GIZMOMAPTYPE_UPDATE_INIT | WM_GIZMOMAPTYPE_KEYMAP_INIT;
            for g in &mut t.group_types { if g.0 == group_type { g.1 |= WM_GIZMOMAPTYPE_UPDATE_INIT | WM_GIZMOMAPTYPE_KEYMAP_INIT; } }
        }
        self.global_flag |= WM_GIZMOMAPTYPE_GLOBAL_UPDATE_INIT;
    }
    pub fn tag_group_type_remove(&mut self, map_type: usize, group_type: &str) {
        if let Some(t) = self.map_types.get_mut(map_type) {
            t.type_update_flag |= WM_GIZMOMAPTYPE_UPDATE_REMOVE;
            for g in &mut t.group_types { if g.0 == group_type { g.1 |= WM_GIZMOMAPTYPE_UPDATE_REMOVE; } }
        }
        self.global_flag |= WM_GIZMOMAPTYPE_GLOBAL_UPDATE_REMOVE;
    }
    pub fn tag_group_remove(&mut self) { self.global_flag |= WM_GIZMOTYPE_GLOBAL_UPDATE_REMOVE; }
    pub fn tag_reinit_all(&mut self) { self.global_flag |= WM_GIZMOTYPE_GLOBAL_REINIT_ALL; }
    /// Deferred update; background mode and no-flag are no-ops upstream.
    pub fn update(&mut self, background: bool, maps: &mut [WmGizmoMap]) {
        if background || self.global_flag == 0 { return; }
        if self.global_flag & WM_GIZMOMAPTYPE_GLOBAL_UPDATE_REMOVE != 0 {
            for t in &mut self.map_types { t.type_update_flag &= !WM_GIZMOMAPTYPE_UPDATE_REMOVE;
                t.group_types.retain(|g| { let keep = g.1 & WM_GIZMOMAPTYPE_UPDATE_REMOVE == 0; keep }); }
            self.global_flag &= !WM_GIZMOMAPTYPE_GLOBAL_UPDATE_REMOVE;
        }
        if self.global_flag & WM_GIZMOMAPTYPE_GLOBAL_UPDATE_INIT != 0 {
            for t in &mut self.map_types {
                t.type_update_flag &= !(WM_GIZMOMAPTYPE_UPDATE_INIT | WM_GIZMOMAPTYPE_KEYMAP_INIT);
                for g in &mut t.group_types {
                    if g.1 & WM_GIZMOMAPTYPE_KEYMAP_INIT != 0 { self.actions.push(MapAction::SetupKeymap(g.0.clone())); }
                    g.1 &= !(WM_GIZMOMAPTYPE_UPDATE_INIT | WM_GIZMOMAPTYPE_KEYMAP_INIT);
                }
            }
            self.global_flag &= !WM_GIZMOMAPTYPE_GLOBAL_UPDATE_INIT;
        }
        if self.global_flag & WM_GIZMOTYPE_GLOBAL_UPDATE_REMOVE != 0 {
            for m in maps.iter_mut() { if m.tag_remove_group {
                m.groups.retain(|g| !g.tag_remove); m.tag_remove_group = false; } }
            self.global_flag &= !WM_GIZMOTYPE_GLOBAL_UPDATE_REMOVE;
        }
        if self.global_flag & WM_GIZMOTYPE_GLOBAL_REINIT_ALL != 0 {
            for m in maps.iter_mut() { if !m.is_init { m.reinit(); } }
            self.global_flag &= !WM_GIZMOTYPE_GLOBAL_REINIT_ALL;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> WmGizmoMap {
        let g = MapGroup { id: 1, type_idname: "VIEW3D_GGT_x".into(), type_flag: WM_GIZMOGROUPTYPE_3D | WM_GIZMOGROUPTYPE_SELECT,
            gizmos: vec![MapGizmo { id: 10, group: 1, location: [1.0, 2.0, 3.0], cursor: Some(7), ..Default::default() },
                         MapGizmo { id: 11, group: 1, flag: WM_GIZMO_HIDDEN, location: [0.0; 3], ..Default::default() }],
            init_setup: true, poll_ok: true, ..Default::default() };
        WmGizmoMap::new_from_type(3, 1, vec![g])
    }
    #[test] fn draw_and_select() { let mut m = sample(); assert_eq!(m.draw(WM_GIZMOMAP_DRAWSTEP_3D), vec![10]);
        assert!(m.select_all(SEL_SELECT)); assert_eq!(m.selected, vec![10]); assert!(m.select_all(SEL_DESELECT)); }
    #[test] fn highlight_cursor_restore() { let mut m = sample(); assert!(m.highlight_set(Some(10), 0, 1));
        assert_eq!(m.last_cursor, 1); assert!(m.highlight_set(None, 0, 1)); assert_eq!(m.last_cursor, -1); }
    #[test] fn config_update() { let mut c = GizmoConfig::default(); let i = c.maptype_ensure(3, 1);
        c.map_types[i].group_types.push(("A".into(), 0)); c.tag_group_type_init(i, "A");
        let mut maps = vec![sample()]; c.update(false, &mut maps); assert_eq!(c.global_flag, 0); }
    #[test] fn minmax() { let m = sample(); assert_eq!(m.minmax(false), Some(([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]))); }
}
