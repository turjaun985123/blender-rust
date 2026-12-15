//! Rust equivalent of the internal window declarations. GHOST
//! windows are stand-ins recording lifecycle and drawable state.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_window.hh";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str =
    "written-partial: GHOST window/clipboard operations recorded as state, not executed";

pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPERATOR_FINISHED: i32 = 1 << 2;

#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String, pub has_unsaved_changes: bool }

#[derive(Clone, Debug, Default)]
pub struct WmWindow {
    pub id: u64,
    pub size: [i32; 2],
    pub position: [i32; 2],
    pub dialog: bool,
    pub child: bool,
    pub parent_id: Option<u64>,
    pub ghost_window_valid: bool,
    pub drawable: bool,
    pub raised: bool,
    pub close_requested: bool,
    pub fullscreen: bool,
    pub swap_interval: i32,
    pub swap_acquired: bool,
    pub cursor_xy: [i32; 2],
    pub events_processed: u32,
}

#[derive(Clone, Debug, Default)]
pub struct WmTimer { pub removed: bool }

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub windows: Vec<WmWindow>,
    pub timers: Vec<WmTimer>,
    pub ghost_initialised: bool,
    pub background: bool,
    pub clipboard: Option<String>,
    pub screen_size: [i32; 2],
    pub desktop_size: [i32; 2],
    pub next_window_id: u64,
    pub quit_prompt_shown: bool,
    pub autorun_warning_shown: bool,
    pub foreign_file_warning_shown: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BContext { pub main: Main, pub wm: WmWindowManager }

#[derive(Clone, Debug, Default)]
pub struct WmOperatorType { pub name: String, pub idname: String }
#[derive(Clone, Debug, Default)]
pub struct WmOperator { pub type_idname: String }

pub fn wm_ghost_init(ctx: &mut BContext) {
    ctx.wm.ghost_initialised = true;
    ctx.wm.background = false;
}
pub fn wm_ghost_init_background(wm: &mut WmWindowManager) {
    wm.ghost_initialised = true;
    wm.background = true;
}
pub fn wm_ghost_exit(wm: &mut WmWindowManager) {
    wm.ghost_initialised = false;
    for win in &mut wm.windows { win.ghost_window_valid = false; }
}
pub fn wm_clipboard_free(wm: &mut WmWindowManager) {
    wm.clipboard = None;
}
pub fn wm_get_screensize(wm: &WmWindowManager) -> Option<[i32; 2]> {
    if wm.screen_size[0] > 0 && wm.screen_size[1] > 0 {
        Some(wm.screen_size)
    } else { None }
}
pub fn wm_get_desktopsize(wm: &WmWindowManager) -> Option<[i32; 2]> {
    if wm.desktop_size[0] > 0 && wm.desktop_size[1] > 0 {
        Some(wm.desktop_size)
    } else { None }
}

pub fn wm_window_new(
    _main: &Main, wm: &mut WmWindowManager, parent: Option<u64>, dialog: bool,
) -> u64 {
    wm.next_window_id += 1;
    let id = wm.next_window_id;
    wm.windows.push(WmWindow {
        id, size: [1280, 720], dialog, parent_id: parent,
        child: parent.is_some(), ghost_window_valid: wm.ghost_initialised,
        ..Default::default() });
    id
}

pub fn wm_window_copy(
    _main: &mut Main, wm: &mut WmWindowManager, source_id: u64,
    duplicate_layout: bool, child: bool,
) -> Option<u64> {
    let source = wm.windows.iter().find(|w| w.id == source_id)?.clone();
    wm.next_window_id += 1;
    let id = wm.next_window_id;
    wm.windows.push(WmWindow {
        id,
        size: if duplicate_layout { source.size } else { [1280, 720] },
        position: source.position,
        dialog: source.dialog,
        child,
        parent_id: if child { Some(source_id) } else { None },
        ghost_window_valid: wm.ghost_initialised,
        ..Default::default() });
    Some(id)
}

/// Copy only when a new window can actually be added.
pub fn wm_window_copy_test(
    ctx: &mut BContext, source_id: u64, duplicate_layout: bool, child: bool,
) -> Option<u64> {
    if !ctx.wm.ghost_initialised && !ctx.wm.background { return None; }
    wm_window_copy(&mut ctx.main, &mut ctx.wm, source_id, duplicate_layout, child)
}

pub fn wm_window_free(wm: &mut WmWindowManager, window_id: u64) -> bool {
    let before = wm.windows.len();
    wm.windows.retain(|w| w.id != window_id);
    wm.windows.len() != before
}

/// Close may be deferred while the file has unsaved changes.
pub fn wm_window_close_request(ctx: &mut BContext, window_id: u64) -> bool {
    if ctx.main.has_unsaved_changes {
        if let Some(win) = ctx.wm.windows.iter_mut().find(|w| w.id == window_id) {
            win.close_requested = true;
        }
        return false;
    }
    wm_window_close(&mut ctx.wm, window_id)
}

pub fn wm_window_close(wm: &mut WmWindowManager, window_id: u64) -> bool {
    wm_window_free(wm, window_id)
}

pub fn wm_window_ghostwindows_ensure(wm: &mut WmWindowManager) {
    for win in &mut wm.windows {
        if win.size[0] == 0 || win.size[1] == 0 { win.size = [1280, 720]; }
        win.ghost_window_valid = wm.ghost_initialised;
    }
}
pub fn wm_window_ghostwindows_remove_invalid(wm: &mut WmWindowManager) {
    wm.windows.retain(|w| w.ghost_window_valid);
}
pub fn wm_window_events_process(wm: &mut WmWindowManager) {
    for win in &mut wm.windows { win.events_processed += 1; }
}
pub fn wm_window_clear_drawable(wm: &mut WmWindowManager) {
    for win in &mut wm.windows { win.drawable = false; }
}
pub fn wm_window_make_drawable(wm: &mut WmWindowManager, window_id: u64) {
    wm_window_clear_drawable(wm);
    if let Some(win) = wm.windows.iter_mut().find(|w| w.id == window_id) {
        win.drawable = true;
    }
}
pub fn wm_window_reset_drawable(wm: &mut WmWindowManager) {
    if let Some(win) = wm.windows.iter_mut().find(|w| w.drawable) {
        win.drawable = true;
    }
}
pub fn wm_window_raise(win: &mut WmWindow) { win.raised = true; }
pub fn wm_window_lower(win: &mut WmWindow) { win.raised = false; }
pub fn wm_window_set_size(win: &mut WmWindow, width: i32, height: i32) {
    win.size = [width.max(1), height.max(1)];
}
pub fn wm_window_swap_buffer_acquire(win: &mut WmWindow) { win.swap_acquired = true; }
pub fn wm_window_swap_buffer_release(win: &mut WmWindow) { win.swap_acquired = false; }
pub fn wm_window_set_swap_interval(win: &mut WmWindow, interval: i32) {
    win.swap_interval = interval;
}
pub fn wm_window_get_swap_interval(win: &WmWindow) -> Option<i32> {
    if win.ghost_window_valid { Some(win.swap_interval) } else { None }
}
pub fn wm_cursor_position_get(win: &WmWindow) -> Option<[i32; 2]> {
    if win.ghost_window_valid { Some(win.cursor_xy) } else { None }
}
/// Screen coords are absolute; client coords are window-relative.
pub fn wm_cursor_position_from_ghost_screen_coords(win: &WmWindow, xy: &mut [i32; 2]) {
    xy[0] -= win.position[0];
    xy[1] -= win.position[1];
}
pub fn wm_cursor_position_to_ghost_screen_coords(win: &WmWindow, xy: &mut [i32; 2]) {
    xy[0] += win.position[0];
    xy[1] += win.position[1];
}
pub fn wm_cursor_position_from_ghost_client_coords(_win: &WmWindow, _xy: &mut [i32; 2]) {}
pub fn wm_cursor_position_to_ghost_client_coords(_win: &WmWindow, _xy: &mut [i32; 2]) {}

pub fn wm_window_timers_delete_removed(wm: &mut WmWindowManager) {
    wm.timers.retain(|t| !t.removed);
}

pub fn wm_window_close_exec(ctx: &mut BContext, window_id: u64) -> i32 {
    if wm_window_close_request(ctx, window_id) {
        OPERATOR_FINISHED
    } else {
        OPERATOR_CANCELLED
    }
}
pub fn wm_window_fullscreen_toggle_exec(wm: &mut WmWindowManager, window_id: u64) -> i32 {
    match wm.windows.iter_mut().find(|w| w.id == window_id) {
        Some(win) => { win.fullscreen = !win.fullscreen; OPERATOR_FINISHED }
        None => OPERATOR_CANCELLED,
    }
}
pub fn wm_quit_with_optional_confirmation_prompt(ctx: &mut BContext, _window_id: u64) {
    if ctx.main.has_unsaved_changes {
        ctx.wm.quit_prompt_shown = true;
    }
}
pub fn wm_window_new_exec(ctx: &mut BContext) -> i32 {
    wm_window_new(&ctx.main.clone(), &mut ctx.wm, None, false);
    OPERATOR_FINISHED
}
pub fn wm_window_new_main_exec(ctx: &mut BContext) -> i32 {
    wm_window_new_exec(ctx)
}
pub fn wm_test_autorun_warning(ctx: &mut BContext) {
    ctx.wm.autorun_warning_shown = true;
}
pub fn wm_test_foreign_file_warning(ctx: &mut BContext) {
    ctx.wm.foreign_file_warning_shown = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_lifecycle() {
        let mut ctx = BContext::default();
        wm_ghost_init(&mut ctx);
        ctx.wm.screen_size = [1920, 1080];
        assert_eq!(wm_get_screensize(&ctx.wm), Some([1920, 1080]));
        assert_eq!(wm_get_desktopsize(&ctx.wm), None);
        let main = ctx.main.clone();
        let a = wm_window_new(&main, &mut ctx.wm, None, false);
        let b = wm_window_copy_test(&mut ctx, a, true, true).unwrap();
        assert_eq!(ctx.wm.windows.len(), 2);
        wm_window_make_drawable(&mut ctx.wm, b);
        assert!(ctx.wm.windows.iter().find(|w| w.id == b).unwrap().drawable);
        ctx.main.has_unsaved_changes = true;
        assert!(!wm_window_close_request(&mut ctx, a), "deferred while unsaved");
        ctx.main.has_unsaved_changes = false;
        assert!(wm_window_close_request(&mut ctx, a));
        assert_eq!(ctx.wm.windows.len(), 1);
    }
    #[test]
    fn coords_and_swap() {
        let mut win = WmWindow { position: [100, 50], ghost_window_valid: true,
                                 cursor_xy: [3, 4], ..Default::default() };
        let mut xy = [110, 60];
        wm_cursor_position_from_ghost_screen_coords(&win, &mut xy);
        assert_eq!(xy, [10, 10]);
        wm_cursor_position_to_ghost_screen_coords(&win, &mut xy);
        assert_eq!(xy, [110, 60]);
        wm_window_set_swap_interval(&mut win, 1);
        assert_eq!(wm_window_get_swap_interval(&win), Some(1));
        assert_eq!(wm_cursor_position_get(&win), Some([3, 4]));
        wm_window_set_size(&mut win, 0, -5);
        assert_eq!(win.size, [1, 1]);
    }
}
