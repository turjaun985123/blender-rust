//! Rust equivalent of the internal window-manager declarations:
//! lifecycle, operator registration, drags, gestures, jobs, autosave,
//! splash and stereo helpers. State is held in a local stand-in WM.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm.hh";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str =
    "written-partial: GHOST/GPU drawing and file IO recorded as state, not executed";

pub const OPERATOR_RUNNING_MODAL: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPERATOR_FINISHED: i32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: i32 = 1 << 3;

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub has_unsaved_changes: bool,
    pub last_project: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct WmOperatorType {
    pub name: String,
    pub idname: String,
    pub description: String,
    pub flag: u32,
}

#[derive(Clone, Debug, Default)]
pub struct WmOperator {
    pub type_idname: String,
    pub properties: Vec<(String, String)>,
    pub load_ui: bool,
    pub use_prefs: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmTimer {
    pub event_type: i32,
    pub time_step: f64,
    pub removed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmDrag {
    pub asset_paths: Vec<String>,
    pub icon_drawn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindow {
    pub size: [i32; 2],
    pub gesture_active: bool,
    pub gesture_redraw: bool,
    pub stereo_view: i32,
    pub mouse_xy: [i32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct WmEvent { pub event_type: i32, pub mouse_xy: [i32; 2] }

#[derive(Clone, Debug, Default)]
pub struct Job {
    pub name: String,
    pub finished: bool,
    pub killed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub windows: Vec<WmWindow>,
    pub operators: Vec<WmOperator>,
    pub operator_types: Vec<WmOperatorType>,
    pub timers: Vec<WmTimer>,
    pub jobs: Vec<Job>,
    pub exit_scheduled: bool,
    pub closed_and_freed: bool,
    pub default_size_cleared: bool,
    pub autosave_timer_active: bool,
    pub autosave_count: u32,
    pub autosave_deleted: bool,
    pub keymaps_registered: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BContext {
    pub main: Main,
    pub wm: WmWindowManager,
}

pub fn wm_exit_schedule_delayed(ctx: &mut BContext) {
    ctx.wm.exit_scheduled = true;
}

/// Context may be absent upstream; here the WM is always present.
pub fn wm_close_and_free(wm: &mut WmWindowManager) {
    wm.windows.clear();
    wm.operators.clear();
    wm.timers.clear();
    wm.jobs.clear();
    wm.closed_and_freed = true;
}

pub fn wm_add_default(ctx: &mut BContext) {
    if ctx.wm.windows.is_empty() {
        ctx.wm.windows.push(WmWindow { size: [1280, 720], ..Default::default() });
    }
    wm_operatortypes_register(&mut ctx.wm);
}

pub fn wm_clear_default_size(ctx: &mut BContext) {
    ctx.wm.default_size_cleared = true;
    for win in &mut ctx.wm.windows { win.size = [0, 0]; }
}

pub fn wm_init_last_project_on_startup(main: &mut Main) -> bool {
    match &main.last_project {
        Some(path) if !path.is_empty() => {
            main.filepath = path.clone();
            true
        }
        _ => false,
    }
}

pub fn wm_operator_register(ctx: &mut BContext, op: WmOperator) {
    ctx.wm.operators.push(op);
}

pub fn wm_operatortype_free(wm: &mut WmWindowManager) {
    wm.operator_types.clear();
}

pub fn wm_window_keymap(wm: &mut WmWindowManager) {
    for name in ["Window", "Screen"] {
        if !wm.keymaps_registered.iter().any(|k| k == name) {
            wm.keymaps_registered.push(name.into());
        }
    }
}

pub fn wm_operatortypes_register(wm: &mut WmWindowManager) {
    wm_window_keymap(wm);
    for (name, idname) in [("Splash Screen", "WM_OT_splash"),
                           ("About", "WM_OT_splash_about")] {
        if !wm.operator_types.iter().any(|ot| ot.idname == idname) {
            wm.operator_types.push(WmOperatorType {
                name: name.into(), idname: idname.into(),
                description: String::new(), flag: 0 });
        }
    }
}

/// None when the drag carries no asset paths at all.
pub fn wm_drag_asset_path_exists(drag: &WmDrag) -> Option<bool> {
    if drag.asset_paths.is_empty() { return None; }
    Some(drag.asset_paths.iter().any(|p| std::path::Path::new(p).exists()))
}

pub fn wm_gesture_draw(win: &mut WmWindow) {
    if win.gesture_active { win.gesture_redraw = false; }
}
pub fn wm_gesture_tag_redraw(win: &mut WmWindow) {
    win.gesture_redraw = true;
}

/// Jobs timer is hard-coded to the TIMERJOBS event upstream.
pub const TIMERJOBS: i32 = 0x0114;

pub fn wm_jobs_timer(wm: &mut WmWindowManager, timer: &mut WmTimer) {
    timer.event_type = TIMERJOBS;
    wm_jobs_handle_finished(wm);
}
pub fn wm_jobs_handle_finished(wm: &mut WmWindowManager) {
    wm.jobs.retain(|job| !job.finished);
}
pub fn wm_jobs_timer_end(wm: &mut WmWindowManager, timer: &mut WmTimer) {
    for job in &mut wm.jobs { job.killed = true; }
    wm.jobs.clear();
    timer.removed = true;
}

pub fn wm_autosave_timer(main: &mut Main, wm: &mut WmWindowManager, _timer: &mut WmTimer) {
    if wm.autosave_timer_active && main.has_unsaved_changes {
        wm.autosave_count += 1;
    }
}
pub fn wm_autosave_timer_begin(wm: &mut WmWindowManager) {
    wm.autosave_timer_active = true;
}
pub fn wm_autosave_timer_end(wm: &mut WmWindowManager) {
    wm.autosave_timer_active = false;
}
pub fn wm_autosave_delete(wm: &mut WmWindowManager) {
    wm.autosave_deleted = true;
    wm.autosave_count = 0;
}

pub fn wm_ot_splash(ot: &mut WmOperatorType) {
    ot.name = "Splash Screen".into();
    ot.idname = "WM_OT_splash".into();
}
pub fn wm_ot_splash_about(ot: &mut WmOperatorType) {
    ot.name = "About".into();
    ot.idname = "WM_OT_splash_about".into();
}

pub fn wm_stereo3d_draw_sidebyside(win: &mut WmWindow, view: i32) {
    win.stereo_view = view.clamp(0, 1);
}
pub fn wm_stereo3d_draw_topbottom(win: &mut WmWindow, view: i32) {
    win.stereo_view = view.clamp(0, 1);
}

/// In side-by-side stereo the drawn cursor sits in one half; offset
/// the handled position so both agree.
pub fn wm_stereo3d_mouse_offset_apply(win: &WmWindow, mouse_xy: &mut [i32; 2]) {
    if win.stereo_view == 1 {
        mouse_xy[0] += win.size[0] / 2;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StereoDisplayMode { #[default] Mono, SideBySide, TopBottom }

#[derive(Clone, Debug, Default)]
pub struct StereoSetOperator {
    pub mode: StereoDisplayMode,
    pub drawn: bool,
    pub cancelled: bool,
}
pub fn wm_stereo3d_set_exec(op: &mut StereoSetOperator) -> i32 {
    let _ = op;
    OPERATOR_FINISHED
}
pub fn wm_stereo3d_set_invoke(op: &mut StereoSetOperator, _event: &WmEvent) -> i32 {
    op.drawn = true;
    OPERATOR_RUNNING_MODAL
}
pub fn wm_stereo3d_set_draw(op: &mut StereoSetOperator) { op.drawn = true; }
pub fn wm_stereo3d_set_check(op: &StereoSetOperator) -> bool {
    op.mode != StereoDisplayMode::Mono
}
pub fn wm_stereo3d_set_cancel(op: &mut StereoSetOperator) {
    op.cancelled = true;
    op.drawn = false;
}

pub fn wm_open_init_load_ui(op: &mut WmOperator, use_prefs: bool) {
    op.load_ui = true;
    op.use_prefs = use_prefs;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_registration() {
        let mut ctx = BContext::default();
        wm_add_default(&mut ctx);
        assert_eq!(ctx.wm.windows.len(), 1);
        assert_eq!(ctx.wm.operator_types.len(), 2);
        wm_add_default(&mut ctx);
        assert_eq!(ctx.wm.operator_types.len(), 2, "registration is idempotent");
        wm_operator_register(&mut ctx, WmOperator::default());
        wm_exit_schedule_delayed(&mut ctx);
        assert!(ctx.wm.exit_scheduled);
        wm_close_and_free(&mut ctx.wm);
        assert!(ctx.wm.closed_and_freed && ctx.wm.windows.is_empty());
    }
    #[test]
    fn jobs_autosave_stereo() {
        let mut wm = WmWindowManager::default();
        wm.jobs.push(Job { name: "a".into(), finished: true, killed: false });
        wm.jobs.push(Job { name: "b".into(), finished: false, killed: false });
        let mut timer = WmTimer::default();
        wm_jobs_timer(&mut wm, &mut timer);
        assert_eq!(timer.event_type, TIMERJOBS);
        assert_eq!(wm.jobs.len(), 1);
        wm_jobs_timer_end(&mut wm, &mut timer);
        assert!(wm.jobs.is_empty() && timer.removed);

        let mut main = Main { has_unsaved_changes: true, ..Default::default() };
        wm_autosave_timer_begin(&mut wm);
        wm_autosave_timer(&mut main, &mut wm, &mut timer);
        assert_eq!(wm.autosave_count, 1);
        wm_autosave_delete(&mut wm);
        assert_eq!(wm.autosave_count, 0);

        let mut win = WmWindow { size: [800, 600], ..Default::default() };
        wm_stereo3d_draw_sidebyside(&mut win, 1);
        let mut xy = [10, 20];
        wm_stereo3d_mouse_offset_apply(&win, &mut xy);
        assert_eq!(xy, [410, 20]);
        assert_eq!(wm_drag_asset_path_exists(&WmDrag::default()), None);
    }
}
