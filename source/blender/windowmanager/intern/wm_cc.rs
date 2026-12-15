//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm.cc";
pub const ORIGINAL_LINES: u32 = 658;
pub const STATUS: &str = "written-partial: blend read/write, XR session, Python callbacks, GHOST main loop";

//! Window-manager core: operator stack (cap 32 registered), keyconfig init,
//! WM_check sequencing, default WM creation, close/free, main-loop steps.
pub const MAX_OP_REGISTERED: usize = 32;
pub const WM_INIT_FLAG_WINDOW: u32 = 1 << 0;
pub const WM_INIT_FLAG_KEYCONFIG: u32 = 1 << 1;
pub const KEYCONF_INIT_DEFAULT: u32 = 1 << 2;
pub const WM_KEYCONFIG_STR_DEFAULT: &str = "Blender";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const RPT_FREE: u32 = 1 << 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmOperator { pub id: u64, pub type_idname: String, pub type_flag: u32,
    pub properties: Vec<(String, String)>, pub reports_flag: u32, pub has_reports: bool,
    pub macro_ops: Vec<WmOperator>, pub python_instance: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum WmAction { FreeOperator(u64), FreePythonInstance(u64), FreeReports(u64),
    Notifier(&'static str), KeyconfigNew(String), WindowKeymap, SpaceTypesKeymap,
    KeyconfigReload, KeyconfigUpdateTag, MsgBusCreate, AutosaveInit, InitGpuBackend,
    GhostWindowsEnsure, ScreensInit, AllocWindowManager, WindowNew, MakeDrawable,
    AutosaveTimerEnd, XrExit, XrShadingPropFree, WindowFree(u64), ReportsTimerRemove,
    ContextManagerClear, RefreshDepsgraph, ProcessWindowEvents, DoHandlers, DoNotifiers,
    DrawUpdate, FrameMark, HandlerDoFree(u64), BlendWriteXr, BlendReadXr, ForeachId(String) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmWindow { pub id: u64, pub sizex: i32, pub sizey: i32, pub posx: i32, pub posy: i32,
    pub workspace: Option<String>, pub scene: Option<String>, pub view_layer_name: String,
    pub event_queue_check_click: i32, pub event_queue_check_drag: i32, pub event_queue_check_drag_handled: i32 }
#[derive(Clone, Debug, Default)]
pub struct WindowManager {
    pub windows: Vec<WmWindow>, pub operators: Vec<WmOperator>, pub init_flag: u32,
    pub defaultconf: Option<(String, u32)>, pub addonconf: Option<String>, pub userconf: Option<String>,
    pub message_bus: bool, pub autosave_timer: bool, pub xr_shading_prop: bool,
    pub file_saved: i32, pub winactive: Option<u64>, pub actions: Vec<WmAction>,
}
impl WindowManager {
    pub fn operator_free(&mut self, op: &WmOperator) {
        if op.python_instance { self.actions.push(WmAction::FreePythonInstance(op.id)); }
        if op.has_reports && op.reports_flag & RPT_FREE != 0 { self.actions.push(WmAction::FreeReports(op.id)); }
        for m in &op.macro_ops { self.operator_free(m); }
        self.actions.push(WmAction::FreeOperator(op.id));
    }
    pub fn operator_free_all_after(&mut self, op_id: u64) {
        if let Some(pos) = self.operators.iter().position(|o| o.id == op_id) {
            let removed: Vec<WmOperator> = self.operators.drain(pos + 1..).collect();
            for op in &removed { self.operator_free(op); }
        }
    }
    pub fn operator_type_set(op: &mut WmOperator, type_idname: &str, defaults: &[(String, String)]) {
        op.type_idname = type_idname.into();
        for (k, v) in defaults { if !op.properties.iter().any(|p| &p.0 == k) { op.properties.push((k.clone(), v.clone())); } }
    }
    pub fn operator_register(&mut self, op: WmOperator) {
        self.operators.push(op);
        // Walk newest-first; free oldest registered beyond the cap.
        let mut tot = 0usize; let mut i = self.operators.len();
        while i > 0 { i -= 1;
            if self.operators[i].type_flag & OPTYPE_REGISTER != 0 { tot += 1; }
            if tot > MAX_OP_REGISTERED { let old = self.operators.remove(i); self.operator_free(&old); }
        }
        self.actions.push(WmAction::Notifier("NC_SPACE|ND_SPACE_INFO_REPORT"));
        self.actions.push(WmAction::Notifier("NC_WM|ND_HISTORY"));
    }
    pub fn operator_stack_clear(&mut self) {
        let ops: Vec<WmOperator> = self.operators.drain(..).collect();
        for op in &ops { self.operator_free(op); }
        self.actions.push(WmAction::Notifier("NC_WM|ND_HISTORY"));
    }
    pub fn operator_stack_clear_types(&mut self, types: &[&str]) {
        let mut removed = Vec::new(); let mut kept = Vec::new();
        for op in self.operators.drain(..) { if types.contains(&op.type_idname.as_str()) { removed.push(op); } else { kept.push(op); } }
        self.operators = kept;
        if !removed.is_empty() { for op in &removed { self.operator_free(op); }
            self.actions.push(WmAction::Notifier("NC_WM|ND_HISTORY")); }
    }
    pub fn operator_handlers_clear(&mut self, handler_ops: &mut Vec<(u64, String, bool)>, types: &[&str]) {
        for h in handler_ops.iter_mut() { if types.contains(&h.1.as_str()) { h.2 = true; self.actions.push(WmAction::HandlerDoFree(h.0)); } }
    }
    pub fn keyconfig_reload(&mut self, py_init: bool, background: bool) {
        if py_init && !background { self.actions.push(WmAction::KeyconfigReload); }
    }
    pub fn keyconfig_init(&mut self, py_init: bool, background: bool) {
        if self.defaultconf.is_none() { self.defaultconf = Some((WM_KEYCONFIG_STR_DEFAULT.into(), 0));
            self.actions.push(WmAction::KeyconfigNew(WM_KEYCONFIG_STR_DEFAULT.into())); }
        if self.addonconf.is_none() { self.addonconf = Some(format!("{WM_KEYCONFIG_STR_DEFAULT} addon")); }
        if self.userconf.is_none() { self.userconf = Some(format!("{WM_KEYCONFIG_STR_DEFAULT} user")); }
        if py_init && self.init_flag & WM_INIT_FLAG_KEYCONFIG == 0 {
            if let Some((_, flag)) = &mut self.defaultconf {
                if *flag & KEYCONF_INIT_DEFAULT == 0 {
                    self.actions.push(WmAction::WindowKeymap);
                    self.actions.push(WmAction::SpaceTypesKeymap);
                    *flag |= KEYCONF_INIT_DEFAULT;
                }
            }
            self.keyconfig_reload(py_init, background);
            if !background { self.actions.push(WmAction::KeyconfigUpdateTag); }
            self.init_flag |= WM_INIT_FLAG_KEYCONFIG;
        }
    }
    pub fn check(&mut self, background: bool, py_init: bool) {
        if self.windows.is_empty() { return; }
        if !self.message_bus { self.message_bus = true; self.actions.push(WmAction::MsgBusCreate); }
        if !background {
            if self.init_flag & WM_INIT_FLAG_WINDOW == 0 {
                self.keyconfig_init(py_init, background);
                self.actions.push(WmAction::AutosaveInit);
            }
            self.actions.push(WmAction::InitGpuBackend);
            self.actions.push(WmAction::GhostWindowsEnsure);
        }
        if self.init_flag & WM_INIT_FLAG_WINDOW == 0 {
            self.actions.push(WmAction::ScreensInit);
            self.init_flag |= WM_INIT_FLAG_WINDOW;
        }
    }
    pub fn clear_default_size(&mut self) {
        for w in &mut self.windows { w.sizex = 0; w.sizey = 0; w.posx = 0; w.posy = 0; }
    }
    pub fn add_default(&mut self, scene: &str, view_layer: &str, workspace: &str) {
        self.actions.push(WmAction::AllocWindowManager);
        let win = WmWindow { id: 1, scene: Some(scene.into()), view_layer_name: view_layer.into(),
            workspace: Some(workspace.into()), ..Default::default() };
        self.winactive = Some(win.id); self.windows.push(win); self.file_saved = 1;
        self.actions.push(WmAction::WindowNew); self.actions.push(WmAction::MakeDrawable);
    }
    pub fn close_and_free(&mut self, context_is_self: bool) {
        if self.autosave_timer { self.actions.push(WmAction::AutosaveTimerEnd); self.autosave_timer = false; }
        self.actions.push(WmAction::XrExit);
        if self.xr_shading_prop { self.actions.push(WmAction::XrShadingPropFree); self.xr_shading_prop = false; }
        let wins: Vec<WmWindow> = self.windows.drain(..).collect();
        for w in &wins { self.actions.push(WmAction::WindowFree(w.id)); }
        self.actions.push(WmAction::ReportsTimerRemove);
        if context_is_self { self.actions.push(WmAction::ContextManagerClear); }
    }
    pub fn foreach_id(&mut self, include_ui: bool) -> Vec<String> {
        let mut out = Vec::new();
        for w in &self.windows { if let Some(ws) = &w.workspace { out.push(ws.clone());
            self.actions.push(WmAction::ForeachId(ws.clone())); } }
        if include_ui { out.push("xr.base_pose_object".into()); }
        out
    }
    pub fn blend_write(&mut self) { self.actions.push(WmAction::BlendWriteXr);
        for w in &mut self.windows { w.event_queue_check_click = 0; w.event_queue_check_drag = 0; w.event_queue_check_drag_handled = 0; } }
    pub fn blend_read_data(&mut self) { self.actions.push(WmAction::BlendReadXr); self.init_flag = 0;
        for w in &mut self.windows { w.event_queue_check_click = 0; w.event_queue_check_drag = 0; w.event_queue_check_drag_handled = 0; } }
}
/// One WM_main iteration (upstream loops forever).
pub fn main_loop_iteration() -> Vec<WmAction> {
    vec![WmAction::ProcessWindowEvents, WmAction::DoHandlers, WmAction::DoNotifiers,
         WmAction::DrawUpdate, WmAction::FrameMark]
}
pub fn main_loop_start() -> Vec<WmAction> { vec![WmAction::RefreshDepsgraph] }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn operator_cap() { let mut wm = WindowManager::default();
        for i in 0..40 { wm.operator_register(WmOperator { id: i, type_idname: "X_OT_y".into(), type_flag: OPTYPE_REGISTER, ..Default::default() }); }
        assert_eq!(wm.operators.len(), MAX_OP_REGISTERED); assert_eq!(wm.operators[0].id, 8); }
    #[test] fn check_sequence() { let mut wm = WindowManager::default(); wm.add_default("Scene", "ViewLayer", "Layout");
        wm.check(false, true); assert_eq!(wm.init_flag, WM_INIT_FLAG_WINDOW | WM_INIT_FLAG_KEYCONFIG);
        assert_eq!(wm.defaultconf.as_ref().unwrap().0, "Blender"); }
    #[test] fn stack_clear_types() { let mut wm = WindowManager::default();
        wm.operators = vec![WmOperator { id: 1, type_idname: "A".into(), ..Default::default() },
                            WmOperator { id: 2, type_idname: "B".into(), ..Default::default() }];
        wm.operator_stack_clear_types(&["A"]); assert_eq!(wm.operators.len(), 1); }
}
