//! Window management core (stand-in port).
//! GHOST system/windows, GPU contexts, clipboard, IME and event dispatch
//! are modelled as owned records, inputs and recorded actions; window
//! lifecycle, title/DPI arithmetic, timers, capability mapping, modifier
//! reconciliation and clipboard text transforms are real.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window.cc";
pub const ORIGINAL_LINES: u32 = 3765;
pub const STATUS: &str = "written-partial: GHOST system/window FFI, GPU context lifecycle, OS clipboard/IME, screen/workspace datablock graph and handler dispatch modelled as records/inputs/recorded actions";

pub const WIN_OVERRIDE_GEOM: u32 = 1 << 0;
pub const WIN_OVERRIDE_WINSTATE: u32 = 1 << 1;
pub const GHOST_K_WINDOW_STATE_NORMAL: i32 = 0;
pub const GHOST_K_WINDOW_STATE_MAXIMIZED: i32 = 1;
pub const GHOST_K_WINDOW_STATE_MINIMIZED: i32 = 2;
pub const GHOST_K_WINDOW_STATE_FULLSCREEN: i32 = 3;
pub const GHOST_WINDOW_STATE_DEFAULT: i32 = GHOST_K_WINDOW_STATE_MAXIMIZED;
pub const KM_SHIFT: u8 = 1 << 0;
pub const KM_CTRL: u8 = 1 << 1;
pub const KM_ALT: u8 = 1 << 2;
pub const KM_OSKEY: u8 = 1 << 3;
pub const KM_HYPER: u8 = 1 << 4;
pub const USER_SAVE_PROMPT: u32 = 1 << 30;
pub const VIRTUAL_PIXEL_NATIVE: i32 = 0;
pub const VIRTUAL_PIXEL_DOUBLE: i32 = 1;
pub const WM_WINDOW_DECORATION_STYLE_NONE: u32 = 0;
pub const WM_WINDOW_DECORATION_STYLE_COLORED_TITLEBAR: u32 = 1 << 0;
pub const GHOST_K_DECORATION_NONE: u32 = 0;
pub const GHOST_K_DECORATION_COLORED_TITLEBAR: u32 = 1;
pub const SPACE_EMPTY: i32 = 0;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_TOPBAR: i32 = 21;
pub const SPACE_PROJECT: i32 = 24;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 2;
pub const WM_TIMER_TAGGED_FOR_REMOVAL: u32 = 1 << 16;
pub const WM_TIMER_NO_FREE_CUSTOM_DATA: u32 = 1 << 17;
pub const WIN_ALIGN_ABSOLUTE: i32 = 0;
pub const WIN_ALIGN_LOCATION_CENTER: i32 = 1;
pub const WIN_ALIGN_PARENT_CENTER: i32 = 2;
pub const WM_CURSOR_DEFAULT_LOGICAL_SIZE: u32 = 24;
// Capability flags.
pub const WM_CAPABILITY_CURSOR_WARP: u32 = 1 << 0;
pub const WM_CAPABILITY_WINDOW_POSITION: u32 = 1 << 1;
pub const WM_CAPABILITY_CLIPBOARD_PRIMARY: u32 = 1 << 2;
pub const WM_CAPABILITY_GPU_FRONT_BUFFER_READ: u32 = 1 << 3;
pub const WM_CAPABILITY_CLIPBOARD_IMAGE: u32 = 1 << 4;
pub const WM_CAPABILITY_DESKTOP_SAMPLE: u32 = 1 << 5;
pub const WM_CAPABILITY_INPUT_IME: u32 = 1 << 6;
pub const WM_CAPABILITY_TRACKPAD_PHYSICAL_DIRECTION: u32 = 1 << 7;
pub const WM_CAPABILITY_WINDOW_DECORATION_STYLES: u32 = 1 << 8;
pub const WM_CAPABILITY_KEYBOARD_HYPER_KEY: u32 = 1 << 9;
pub const WM_CAPABILITY_CURSOR_RGBA: u32 = 1 << 10;
pub const WM_CAPABILITY_CURSOR_GENERATOR: u32 = 1 << 11;
pub const WM_CAPABILITY_MULTIMONITOR_PLACEMENT: u32 = 1 << 12;
pub const WM_CAPABILITY_WINDOW_PATH: u32 = 1 << 13;
pub const WM_CAPABILITY_WINDOW_DECORATION_SERVER_SIDE: u32 = 1 << 14;
pub const WM_CAPABILITY_INITIALIZED: u32 = 1 << 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ModSide { Left = 0, Right = 1 }
/// Modifier table: (KM flag, left/right key names).
pub const MODIFIER_TABLE: [(u8, [&str; 2]); 5] = [
    (KM_SHIFT, ["LeftShift", "RightShift"]),
    (KM_CTRL, ["LeftControl", "RightControl"]),
    (KM_ALT, ["LeftAlt", "RightAlt"]),
    (KM_OSKEY, ["LeftOS", "RightOS"]),
    (KM_HYPER, ["LeftHyper", "RightHyper"]),
];
#[derive(Clone, Debug, PartialEq)]
pub struct WmInitState {
    pub size: [i32; 2], pub start: [i32; 2], pub windowstate: i32,
    pub override_flag: u32, pub window_frame: bool, pub window_focus: bool,
    pub native_pixels: bool,
}
impl Default for WmInitState {
    fn default() -> Self {
        Self { size: [0, 0], start: [0, 0], windowstate: GHOST_WINDOW_STATE_DEFAULT,
            override_flag: 0, window_frame: true, window_focus: true, native_pixels: true }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhostWindowRec {
    pub title: String, pub path: Option<String>, pub modified: bool,
    pub state: i32, pub dpi_hint: u16, pub native_pixel_size: f32,
    pub client_bounds: [i32; 4], // left, top, width, height (GHOST coords)
    pub is_dialog: bool, pub has_alpha: bool, pub hdr_enabled: bool,
    pub decoration_style_flags: u32, pub swap_interval: i32,
    pub progress: Option<f32>, pub cursor_xy: Option<[i32; 2]>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventState { pub xy: [i32; 2], pub modifier: u8, pub keymodifier: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenRec {
    pub id: u64, pub temp: bool, pub area_count: usize,
    pub first_area_spacetype: i32, pub first_area_name: String,
    pub global_area_height: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmWindow {
    pub winid: i32, pub parent: Option<i32>,
    pub posx: i32, pub posy: i32, pub sizex: i32, pub sizey: i32,
    pub windowstate: i32, pub active: bool, pub cursor: i32,
    pub scene_id: Option<u64>, pub view_layer_name: String,
    pub workspace_id: Option<u64>, pub layout_id: Option<u64>,
    pub screen: Option<ScreenRec>,
    pub stereo_display_mode: i32,
    pub ghostwin: Option<GhostWindowRec>, pub has_gpu_context: bool,
    pub eventstate: Option<EventState>,
    pub addmousemove: bool, pub tag_cursor_refresh: bool,
    pub recents_storage_key: String,
    pub ime_composing: bool, pub ime_owner: Option<&'static str>,
    pub ime_composite: String, pub ime_sel: [i32; 2],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmTimer {
    pub id: u64, pub winid: Option<i32>, pub event_type: i32,
    pub time_step: f64, pub time_start: f64, pub time_last: f64,
    pub time_next: f64, pub time_delta: f64, pub time_duration: f64,
    pub sleep: bool, pub flags: u32,
    pub customdata: Option<u64>, pub notifier_type: Option<u32>,
}
pub const TIMER: i32 = 0x0502;
pub const TIMERJOBS: i32 = 0x0503;
pub const TIMERAUTOSAVE: i32 = 0x0504;
pub const TIMERNOTIFIER: i32 = 0x0505;
#[derive(Clone, Debug, Default)]
pub struct WindowManager {
    pub windows: Vec<WmWindow>,
    pub winactive: Option<i32>, pub windrawable: Option<i32>,
    pub timers: Vec<WmTimer>, pub next_timer_id: u64,
    pub file_saved: bool, pub init_flag_window: bool,
    pub report_timer: Option<u64>,
    pub actions: Vec<String>,
}
impl WindowManager {
    fn act(&mut self, s: impl Into<String>) { self.actions.push(s.into()); }
    pub fn find(&self, winid: i32) -> Option<&WmWindow> {
        self.windows.iter().find(|w| w.winid == winid)
    }
    pub fn find_mut(&mut self, winid: i32) -> Option<&mut WmWindow> {
        self.windows.iter_mut().find(|w| w.winid == winid)
    }
}
// ---- Screen size / geometry ----
pub fn wm_get_screensize(main_display: [u32; 2]) -> Option<[i32; 2]> {
    if main_display == [0, 0] { None }
    else { Some([main_display[0] as i32, main_display[1] as i32]) }
}
pub fn wm_get_desktopsize(all_displays: [u32; 2]) -> Option<[i32; 2]> {
    wm_get_screensize(all_displays)
}
pub fn wm_window_check_size(rect: &mut Rcti, screen_size: Option<[i32; 2]>) {
    if let Some(scr) = screen_size {
        if rect.size_x() > scr[0] { rect.xmax = rect.xmin + scr[0]; }
        if rect.size_y() > scr[1] { rect.ymax = rect.ymin + scr[1]; }
    }
}
pub fn find_free_winid(wm: &WindowManager) -> i32 {
    let mut id = 1;
    for win in &wm.windows {
        if id <= win.winid { id = win.winid + 1; }
    }
    id
}
pub fn wm_window_new(
    wm: &mut WindowManager, parent: Option<i32>, dialog: bool,
) -> i32 {
    // Dialogs may parent to a child; otherwise a child is never a parent.
    let parent = match parent {
        Some(pid) if !dialog => {
            match wm.find(pid).and_then(|p| p.parent) {
                Some(grand) => Some(grand),
                None => Some(pid),
            }
        }
        other => other,
    };
    let winid = find_free_winid(wm);
    wm.windows.push(WmWindow { winid, parent, ime_sel: [-1, -1], ..Default::default() });
    winid
}
pub fn wm_ghostwindow_destroy(wm: &mut WindowManager, winid: i32) {
    let has_ghost = wm.find(winid).map(|w| w.ghostwin.is_some()).unwrap_or(false);
    if !has_ghost { return; }
    wm_window_clear_drawable(wm);
    if wm.winactive == Some(winid) { wm.winactive = None; }
    wm.act(format!("ghost_destroy:{winid}"));
    if let Some(win) = wm.find_mut(winid) {
        win.ghostwin = None; win.has_gpu_context = false;
    }
}
/// Free a window record: end its job timers, remove its timers, drop state.
pub fn wm_window_free(wm: &mut WindowManager, winid: i32, has_context: bool) {
    if has_context { wm.act(format!("remove_handlers:{winid}")); }
    let job_timers: Vec<u64> = wm.timers.iter()
        .filter(|t| t.flags & WM_TIMER_TAGGED_FOR_REMOVAL == 0
            && t.winid == Some(winid) && t.event_type == TIMERJOBS)
        .map(|t| t.id).collect();
    for id in job_timers { wm.act(format!("jobs_timer_end:{id}")); }
    let timers: Vec<u64> = wm.timers.iter()
        .filter(|t| t.flags & WM_TIMER_TAGGED_FOR_REMOVAL == 0 && t.winid == Some(winid))
        .map(|t| t.id).collect();
    for id in timers { wm_event_timer_remove(wm, id); }
    wm_window_timers_delete_removed(wm);
    wm_ghostwindow_destroy(wm, winid);
    wm.windows.retain(|w| w.winid != winid);
}
pub fn wm_window_copy(
    wm: &mut WindowManager, src_id: i32, duplicate_layout: bool, child: bool,
) -> Option<i32> {
    let src = wm.find(src_id)?.clone();
    let is_dialog = src.ghostwin.as_ref().map(|g| g.is_dialog).unwrap_or(false);
    let parent = if child { Some(src_id) } else { src.parent };
    let dst_id = wm_window_new(wm, parent, is_dialog);
    let dst = wm.find_mut(dst_id)?;
    dst.posx = src.posx + 10; dst.posy = src.posy;
    dst.sizex = src.sizex; dst.sizey = src.sizey;
    dst.scene_id = src.scene_id;
    dst.view_layer_name = src.view_layer_name.clone();
    dst.workspace_id = src.workspace_id;
    dst.layout_id = if duplicate_layout { src.layout_id.map(|l| l + 100_000) } else { src.layout_id };
    dst.screen = src.screen.clone();
    dst.stereo_display_mode = src.stereo_display_mode;
    Some(dst_id)
}
pub fn wm_window_copy_test(
    wm: &mut WindowManager, src_id: i32, duplicate_layout: bool, child: bool,
    ghost_created: bool,
) -> Option<i32> {
    let dst_id = wm_window_copy(wm, src_id, duplicate_layout, child)?;
    wm.act("wm_check");
    if ghost_created {
        if let Some(dst) = wm.find_mut(dst_id) {
            dst.ghostwin = Some(GhostWindowRec::default());
        }
        wm.act("notifier:NC_WINDOW|NA_ADDED");
        Some(dst_id)
    } else {
        wm_window_close(wm, dst_id);
        None
    }
}
// ---- Quit / close ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitAction { ConfirmDialog, ExitDelayed }
pub fn wm_save_file_on_quit_dialog_callback() -> QuitAction { QuitAction::ExitDelayed }
pub fn wm_confirm_quit() -> QuitAction { QuitAction::ConfirmDialog }
pub fn wm_quit_with_optional_confirmation_prompt(
    uiflag: u32, has_unsaved_changes: bool, background: bool,
) -> QuitAction {
    if uiflag & USER_SAVE_PROMPT != 0 && has_unsaved_changes && !background {
        wm_confirm_quit()
    } else { QuitAction::ExitDelayed }
}
pub fn wm_window_is_temp_screen(win: &WmWindow) -> bool {
    win.screen.as_ref().map(|s| s.temp).unwrap_or(false)
}
pub fn wm_window_is_last_main_window(wm: &WindowManager, winid: i32) -> bool {
    let Some(win) = wm.find(winid) else { return false };
    if win.parent.is_some() { return false; }
    !wm.windows.iter().any(|other| {
        other.winid != winid && other.parent.is_none() && !wm_window_is_temp_screen(other)
    })
}
#[derive(Clone, Debug, PartialEq)]
pub enum CloseRequest {
    Quit(QuitAction),
    Close { recents_bounds: Option<(String, [f32; 4])> },
}
pub fn wm_window_close_request(
    wm: &WindowManager, winid: i32, uiflag: u32,
    has_unsaved_changes: bool, background: bool, ui_scale: f32,
) -> CloseRequest {
    if wm_window_is_last_main_window(wm, winid) {
        return CloseRequest::Quit(wm_quit_with_optional_confirmation_prompt(
            uiflag, has_unsaved_changes, background));
    }
    let mut recents_bounds = None;
    if let Some(win) = wm.find(winid) {
        let maximized_or_full = matches!(win.windowstate,
            GHOST_K_WINDOW_STATE_MAXIMIZED | GHOST_K_WINDOW_STATE_FULLSCREEN);
        if !maximized_or_full && win.ghostwin.is_some() {
            if let Some(screen) = &win.screen {
                if screen.temp && screen.area_count == 1
                    && !win.recents_storage_key.is_empty()
                {
                    let fac = win.ghostwin.as_ref().unwrap().native_pixel_size / ui_scale;
                    recents_bounds = Some((win.recents_storage_key.clone(), [
                        win.posx as f32 * fac,
                        win.posx as f32 * fac + win.sizex as f32 * fac,
                        win.posy as f32 * fac,
                        win.posy as f32 * fac + win.sizey as f32 * fac,
                    ]));
                }
            }
        }
    }
    CloseRequest::Close { recents_bounds }
}
pub fn wm_window_close(wm: &mut WindowManager, winid: i32) {
    // Close children first.
    let children: Vec<i32> = wm.windows.iter()
        .filter(|w| w.parent == Some(winid)).map(|w| w.winid).collect();
    for child in children { wm_window_close(wm, child); }
    let Some(win) = wm.find(winid).cloned() else { return };
    wm.act(format!("remove_handlers:{winid}"));
    if win.screen.is_some() { wm.act(format!("screen_exit:{winid}")); }
    let is_single_editor = !wm_window_is_main_top_level(&win)
        && win.screen.as_ref().map(|s| s.area_count == 1).unwrap_or(false);
    let delete_layout = win.screen.as_ref().map(|s| s.temp).unwrap_or(false)
        || is_single_editor;
    wm_window_free(wm, winid, true);
    if delete_layout { wm.act("notifier:NC_SCREEN|ND_LAYOUTDELETE"); }
    wm.act("notifier:NC_WINDOW|NA_REMOVED");
}
// ---- Title ----
pub fn wm_window_title_project_append(title: &mut String, project_name: Option<&str>) {
    if let Some(name) = project_name {
        title.push_str(" - ");
        title.push_str(name);
    }
}
pub struct TitleInputs<'a> {
    pub file_saved: bool, pub filepath: &'a str, pub recovered: bool,
    pub project_name: Option<&'a str>, pub version: &'a str,
    pub native_filepath_display: bool, pub home_dir: Option<&'a str>,
    pub is_apple: bool, pub sanitize_utf8: bool,
}
/// Build the main-window title; returns (title, path handed to GHOST).
pub fn wm_window_title_text(
    win: &WmWindow, inp: &TitleInputs,
) -> (String, Option<String>) {
    if win.parent.is_some() || wm_window_is_temp_screen(win) {
        let mut title = match &win.screen {
            Some(screen) if screen.area_count == 1
                && screen.first_area_spacetype != SPACE_EMPTY =>
            {
                let mut t = screen.first_area_name.clone();
                if screen.first_area_spacetype == SPACE_PROJECT {
                    wm_window_title_project_append(&mut t, inp.project_name);
                }
                t
            }
            _ => "Blender".to_string(),
        };
        return (std::mem::take(&mut title), None);
    }
    let filepath = if inp.sanitize_utf8 {
        inp.filepath.chars().map(|c| if c == '\u{fffd}' { '?' } else { c }).collect::<String>()
    } else { inp.filepath.to_string() };
    let filename = filepath.rsplit('/').next().unwrap_or("").to_string();
    let has_filepath = !filepath.is_empty();
    let native_path = inp.native_filepath_display.then(|| inp.filepath.to_string());
    let include_filepath = has_filepath && filepath != filename
        && !inp.native_filepath_display;
    let mut title = String::new();
    if !inp.file_saved { title.push_str("* "); }
    if include_filepath {
        let stem_end = filename.rfind('.').unwrap_or(filename.len());
        title.push_str(&filename[..stem_end]);
    } else if has_filepath {
        title.push_str(&filename);
    } else {
        title.push_str(if inp.is_apple { "Untitled" } else { "(Unsaved)" });
    }
    if inp.recovered { title.push_str(" (Recovered)"); }
    if include_filepath {
        let mut shown = None;
        if let Some(home) = inp.home_dir {
            let home = home.trim_end_matches('/');
            if !home.is_empty() {
                if let Some(rest) = filepath.strip_prefix(home) {
                    if rest.starts_with('/') {
                        shown = Some(format!(" [~{rest}]"));
                    }
                }
            }
        }
        title.push_str(&shown.unwrap_or_else(|| format!(" [{filepath}]")));
    }
    wm_window_title_project_append(&mut title, inp.project_name);
    title.push_str(" — Blender ");
    title.push_str(inp.version);
    (title, native_path)
}
pub fn wm_window_title_state_refresh(wm: &mut WindowManager, winid: i32) {
    let saved = wm.file_saved;
    if let Some(g) = wm.find_mut(winid).and_then(|w| w.ghostwin.as_mut()) {
        g.modified = !saved;
    }
}
pub fn wm_window_title_set(wm: &mut WindowManager, winid: i32, title: &str) {
    if let Some(g) = wm.find_mut(winid).and_then(|w| w.ghostwin.as_mut()) {
        g.title = title.to_string();
    }
}
pub fn wm_window_title_refresh(wm: &mut WindowManager, winid: i32, inp: &TitleInputs) {
    let Some(win) = wm.find(winid).cloned() else { return };
    if win.ghostwin.is_none() { return; }
    let (title, path) = wm_window_title_text(&win, inp);
    if let Some(g) = wm.find_mut(winid).and_then(|w| w.ghostwin.as_mut()) {
        if let Some(p) = path { g.path = Some(p); }
        g.title = title;
    }
    wm_window_title_state_refresh(wm, winid);
}
// ---- DPI ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDefDpi {
    pub dpi: f32, pub ui_scale: f32, pub pixelsize: f32,
    pub virtual_pixel: i32, pub scale_factor: f32, pub inv_scale_factor: f32,
    pub widget_unit: i32, pub ui_line_width: i32,
}
impl Default for UserDefDpi {
    fn default() -> Self {
        Self { dpi: 0.0, ui_scale: 0.0, pixelsize: 1.0, virtual_pixel: 0,
            scale_factor: 1.0, inv_scale_factor: 1.0, widget_unit: 20, ui_line_width: 0 }
    }
}
pub fn wm_window_dpi_set_userdef(
    dpi_hint: f32, native_pixel_size: f32, userdef: &mut UserDefDpi,
) {
    let mut auto_dpi = dpi_hint.max(96.0);
    if userdef.ui_scale == 0.0 {
        let virtual_pixel = if userdef.virtual_pixel == VIRTUAL_PIXEL_NATIVE { 1.0 } else { 2.0 };
        userdef.ui_scale = if userdef.dpi == 0.0 { virtual_pixel }
            else { (virtual_pixel * userdef.dpi * 96.0) / (auto_dpi * 72.0) };
        userdef.ui_scale = userdef.ui_scale.clamp(0.25, 4.0);
    }
    auto_dpi *= native_pixel_size;
    userdef.dpi = auto_dpi * userdef.ui_scale * (72.0 / 96.0);
    let mut pixelsize = ((userdef.dpi / 64.0) as i32).max(1);
    pixelsize = (pixelsize + userdef.ui_line_width).max(1);
    userdef.pixelsize = pixelsize as f32;
    userdef.virtual_pixel = if pixelsize == 1 {
        VIRTUAL_PIXEL_NATIVE } else { VIRTUAL_PIXEL_DOUBLE };
    userdef.scale_factor = userdef.dpi / 72.0;
    userdef.inv_scale_factor = 1.0 / userdef.scale_factor;
    userdef.widget_unit = (18.0 * userdef.scale_factor).round() as i32 + 2 * pixelsize;
}
pub fn wm_window_dpi_get_scale(dpi_hint: u16, native_pixel_size: f32, is_mac: bool) -> f32 {
    let mut dpi = dpi_hint.max(96) as f32;
    if is_mac { dpi *= native_pixel_size; }
    dpi / 96.0
}
// ---- Decoration style ----
pub fn wm_window_decoration_style_flags_get(ghost_flags: u32) -> u32 {
    if ghost_flags & GHOST_K_DECORATION_COLORED_TITLEBAR != 0 {
        WM_WINDOW_DECORATION_STYLE_COLORED_TITLEBAR
    } else { WM_WINDOW_DECORATION_STYLE_NONE }
}
pub fn wm_window_decoration_style_flags_set(style_flags: u32) -> u32 {
    if style_flags & WM_WINDOW_DECORATION_STYLE_COLORED_TITLEBAR != 0 {
        GHOST_K_DECORATION_COLORED_TITLEBAR
    } else { GHOST_K_DECORATION_NONE }
}
pub fn wm_window_is_main_top_level(win: &WmWindow) -> bool {
    if win.parent.is_some() { return false; }
    !win.screen.as_ref().map(|s| s.temp).unwrap_or(false)
}
/// Theme context (space type, region type) for the titlebar.
pub fn wm_window_titlebar_theme_context_set(win: &WmWindow) -> (i32, i32) {
    if wm_window_is_main_top_level(win) {
        (SPACE_TOPBAR, RGN_TYPE_HEADER)
    } else if let Some(screen) = &win.screen {
        if screen.area_count == 1 {
            (screen.first_area_spacetype, RGN_TYPE_HEADER)
        } else { (0, RGN_TYPE_WINDOW) }
    } else { (0, RGN_TYPE_WINDOW) }
}
pub fn wm_window_decoration_style_set_from_theme(
    win: &WmWindow, theme_back_color: [f32; 3],
) -> ((i32, i32), [f32; 3]) {
    (wm_window_titlebar_theme_context_set(win), theme_back_color)
}
pub fn wm_window_decoration_style_apply(
    win: &WmWindow, theme_back_color: [f32; 3],
) -> ((i32, i32), [f32; 3], &'static str) {
    let (ctx, color) = wm_window_decoration_style_set_from_theme(win, theme_back_color);
    (ctx, color, "apply_window_decoration_style")
}
// ---- Modifier / event state ----
pub fn wm_ghost_modifier_query(side: ModSide, held: &[[bool; 2]; 5]) -> u8 {
    let mut result = 0u8;
    for (i, (flag, _)) in MODIFIER_TABLE.iter().enumerate() {
        if held[i][side as usize] { result |= flag; }
    }
    result
}
/// Synthetic key events reconciling event-state modifiers with reality:
/// (key name, is_down). Releases send one side only; presses send each held side.
pub fn wm_window_update_eventstate_modifiers(
    eventstate_modifier: u8, sided: [u8; 2],
) -> Vec<(&'static str, bool)> {
    let keymodifier = sided[0] | sided[1];
    let mut events = vec![];
    if keymodifier == eventstate_modifier { return events; }
    for (flag, keys) in MODIFIER_TABLE {
        if eventstate_modifier & flag != 0 {
            if keymodifier & flag == 0 {
                for side in 0..2 {
                    if sided[side] & flag == 0 {
                        events.push((keys[side], false));
                        break;
                    }
                }
            }
        } else if keymodifier & flag != 0 {
            for side in 0..2 {
                if sided[side] & flag != 0 { events.push((keys[side], true)); }
            }
        }
    }
    events
}
pub fn wm_window_update_eventstate_modifiers_clear(
    eventstate_modifier: u8, sided: [u8; 2],
) -> Vec<(&'static str, bool)> {
    if eventstate_modifier == 0 { return vec![]; }
    let unhandled = eventstate_modifier & !(sided[0] | sided[1]);
    let sided = [sided[0] | unhandled, sided[1]];
    let mut events = vec![];
    for (flag, keys) in MODIFIER_TABLE {
        if eventstate_modifier & flag != 0 {
            for side in 0..2 {
                if sided[side] & flag == 0 { events.push((keys[side], false)); }
            }
        }
    }
    events
}
pub fn wm_window_update_eventstate(win: &mut WmWindow) {
    if let (Some(g), Some(es)) = (&win.ghostwin, &mut win.eventstate) {
        if let Some(xy) = g.cursor_xy { es.xy = xy; }
    }
}
pub fn wm_window_ensure_eventstate(win: &mut WmWindow) {
    if win.eventstate.is_none() {
        win.eventstate = Some(EventState::default());
        wm_window_update_eventstate(win);
    }
}
// ---- Ghost window creation / ensure ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuSettingsPlan {
    pub stereo_visual: bool, pub debug_context: bool, pub no_hw_raytracing: bool,
    pub vsync_overridden: bool,
}
pub fn ghost_gpu_settings(
    stereo_pageflip: bool, debug_gpu: bool, debug_no_hw_raytracing: bool,
    vsync_overridden: bool,
) -> GpuSettingsPlan {
    GpuSettingsPlan { stereo_visual: stereo_pageflip, debug_context: debug_gpu,
        no_hw_raytracing: debug_no_hw_raytracing, vsync_overridden }
}
/// Position handed to GHOST (Y flipped against the desktop when supported).
pub fn ghost_window_position(
    win: &WmWindow, can_position: bool, desktop_size: Option<[i32; 2]>,
) -> [i32; 2] {
    if can_position {
        if let Some(scr) = desktop_size {
            return [win.posx, scr[1] - win.posy - win.sizey];
        }
    }
    [0, 0]
}
pub fn wm_window_update_size_position(
    win: &mut WmWindow, can_position: bool, desktop_size: Option<[i32; 2]>,
) -> bool {
    let Some(g) = &win.ghostwin else { return false };
    let (sizex, sizey) = (g.client_bounds[2], g.client_bounds[3]);
    let (mut posx, mut posy) = (0, 0);
    if can_position {
        if let Some(scr) = desktop_size {
            posx = g.client_bounds[0];
            posy = scr[1] - g.client_bounds[1] - win.sizey;
        }
    }
    if win.sizex != sizex || win.sizey != sizey || win.posx != posx || win.posy != posy {
        win.sizex = sizex; win.sizey = sizey; win.posx = posx; win.posy = posy;
        true
    } else { false }
}
/// Apply init-state geometry/state overrides before first creation.
pub fn wm_window_ghostwindow_ensure_geometry(
    win: &mut WmWindow, init: &mut WmInitState,
) -> bool {
    let new_window = win.ghostwin.is_none();
    if new_window {
        if win.sizex == 0 || init.override_flag & WIN_OVERRIDE_GEOM != 0 {
            win.posx = init.start[0]; win.posy = init.start[1];
            win.sizex = init.size[0]; win.sizey = init.size[1];
            if init.override_flag & WIN_OVERRIDE_GEOM != 0 {
                win.windowstate = GHOST_K_WINDOW_STATE_NORMAL;
                init.override_flag &= !WIN_OVERRIDE_GEOM;
            } else {
                win.windowstate = GHOST_WINDOW_STATE_DEFAULT;
            }
        }
        if init.override_flag & WIN_OVERRIDE_WINSTATE != 0 {
            win.windowstate = init.windowstate;
            init.override_flag &= !WIN_OVERRIDE_WINSTATE;
        }
        if win.cursor == 0 { win.cursor = 1; } // WM_CURSOR_DEFAULT (modelled)
    }
    new_window
}
pub fn wm_window_ghostwindows_ensure_init(
    init: &mut WmInitState, screen_size: Option<[i32; 2]>,
) {
    if init.size[0] == 0 {
        init.size = screen_size.unwrap_or([0, 0]);
        init.start = [0, 0];
    }
}
pub fn wm_window_ghostwindows_remove_invalid(wm: &mut WindowManager) -> Vec<i32> {
    let invalid: Vec<i32> = wm.windows.iter()
        .filter(|w| w.ghostwin.is_none()).map(|w| w.winid).collect();
    for id in &invalid { wm_window_close(wm, *id); }
    invalid
}
// ---- Open window ----
pub struct OpenWindowInputs {
    pub rect_unscaled: Rcti, pub alignment: i32, pub native_pixel_size: f32,
    pub parent_pos: [i32; 2], pub parent_size: [i32; 2],
    pub screen_size: Option<[i32; 2]>,
}
/// Geometry for a new window: minimum size, native-pixel conversion,
/// alignment, then clamp to the screen.
pub fn wm_window_open_geometry(inp: &OpenWindowInputs) -> Rcti {
    let nps = if inp.native_pixel_size == 0.0 { 1.0 } else { inp.native_pixel_size };
    let mut sizex = inp.rect_unscaled.size_x().max(200);
    let mut sizey = inp.rect_unscaled.size_y().max(150);
    let mut rect = Rcti {
        xmin: (inp.rect_unscaled.xmin as f32 / nps) as i32,
        ymin: (inp.rect_unscaled.ymin as f32 / nps) as i32,
        xmax: 0, ymax: 0,
    };
    sizex = (sizex as f32 / nps) as i32;
    sizey = (sizey as f32 / nps) as i32;
    match inp.alignment {
        WIN_ALIGN_LOCATION_CENTER => {
            rect.xmin += inp.parent_pos[0] - sizex / 2;
            rect.ymin += inp.parent_pos[1] - sizey / 2;
        }
        WIN_ALIGN_PARENT_CENTER => {
            rect.xmin += inp.parent_pos[0] + (inp.parent_size[0] - sizex) / 2;
            rect.ymin += inp.parent_pos[1] + (inp.parent_size[1] - sizey) / 2;
        }
        _ => {}
    }
    rect.xmax = rect.xmin + sizex;
    rect.ymax = rect.ymin + sizey;
    wm_window_check_size(&mut rect, inp.screen_size);
    rect
}
/// Reusable temp window: temp screen, single area, matching space type.
pub fn find_reusable_temp_window(
    wm: &WindowManager, space_type: i32, area_space_types: &[(i32, i32, i32)],
) -> Option<i32> {
    // area_space_types: (winid, butspacetype, spacetype)
    for win in &wm.windows {
        if let Some(screen) = &win.screen {
            if screen.temp && screen.area_count == 1 {
                if let Some((_, but, space)) =
                    area_space_types.iter().find(|(id, _, _)| *id == win.winid)
                {
                    if space_type == if *but != 0 { *but } else { *space } {
                        return Some(win.winid);
                    }
                }
            }
        }
    }
    None
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub fn wm_window_close_exec() -> OperatorStatus { OperatorStatus::Finished }
pub fn wm_window_new_exec(has_window: bool) -> OperatorStatus {
    if has_window { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}
pub fn wm_window_fullscreen_toggle_exec(is_fullscreen: bool) -> (OperatorStatus, i32) {
    (OperatorStatus::Finished,
     if is_fullscreen { GHOST_K_WINDOW_STATE_NORMAL } else { GHOST_K_WINDOW_STATE_FULLSCREEN })
}
// ---- Cursor coordinates ----
pub fn wm_cursor_position_from_ghost_client_coords(
    xy: [i32; 2], csd_body_offset_y: i32,
) -> [i32; 2] {
    [xy[0], xy[1] - csd_body_offset_y]
}
pub fn wm_cursor_position_to_ghost_client_coords(
    xy: [i32; 2], csd_body_offset_y: i32,
) -> [i32; 2] {
    [xy[0], xy[1] + csd_body_offset_y]
}
pub fn wm_cursor_position_get(
    simulate_events: bool, simulated_xy: [i32; 2], ghost_xy: Option<[i32; 2]>,
) -> Option<[i32; 2]> {
    if simulate_events { Some(simulated_xy) } else { ghost_xy }
}
// ---- Drawable ----
pub fn wm_window_set_drawable(wm: &mut WindowManager, winid: i32, activate: bool) {
    debug_assert!(wm.windrawable.is_none() || wm.windrawable == Some(winid));
    wm.windrawable = Some(winid);
    if activate { wm.act(format!("activate_drawing_context:{winid}")); }
    wm.act(format!("gpu_context_active_set:{winid}"));
}
pub fn wm_window_clear_drawable(wm: &mut WindowManager) {
    if let Some(winid) = wm.windrawable.take() {
        wm.act(format!("release_drawing_context:{winid}"));
        wm.act("gpu_context_active_set:none");
    }
}
pub fn wm_window_make_drawable(wm: &mut WindowManager, winid: i32) {
    let has_ghost = wm.find(winid).map(|w| w.ghostwin.is_some()).unwrap_or(false);
    if wm.windrawable != Some(winid) && has_ghost {
        wm_window_clear_drawable(wm);
        wm_window_set_drawable(wm, winid, true);
        if let Some(win) = wm.find(winid).cloned() {
            let (dpi, nps) = win.ghostwin.as_ref()
                .map(|g| (g.dpi_hint as f32, g.native_pixel_size)).unwrap_or((96.0, 1.0));
            let mut userdef = UserDefDpi::default();
            wm_window_dpi_set_userdef(dpi, nps, &mut userdef);
            wm.act(format!("dpi_set_userdef:{}", userdef.dpi));
        }
    }
}
pub fn wm_window_reset_drawable(wm: &mut WindowManager) {
    if let Some(winid) = wm.windrawable {
        let has_ghost = wm.find(winid).map(|w| w.ghostwin.is_some()).unwrap_or(false);
        if has_ghost {
            wm_window_clear_drawable(wm);
            wm_window_set_drawable(wm, winid, true);
        }
    }
}
// ---- Ghost event routing ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GhostEventKind {
    QuitRequest, WindowDeactivate, WindowActivate, WindowClose, WindowUpdate,
    WindowUpdateDecor, WindowSize, WindowMove, WindowDpiHintChanged,
    OpenMainFile, DraggingDropDone, NativeResolutionChange,
    ButtonDown, ButtonUp, Other,
}
/// Route a GHOST event to window-manager actions (state changes applied).
pub fn ghost_event_proc(
    wm: &mut WindowManager, kind: GhostEventKind, winid: Option<i32>,
    valid_window: bool, ghost_state: i32,
) -> Vec<String> {
    let start = wm.actions.len();
    if kind == GhostEventKind::QuitRequest {
        let target = if valid_window { winid } else { wm.winactive };
        match target {
            Some(id) => wm.act(format!("quit_prompt:{id}")),
            None => wm.act("exit_schedule_delayed"),
        }
        return wm.actions[start..].to_vec();
    }
    if !wm.init_flag_window { return vec![]; }
    let Some(winid) = winid else {
        wm.act("event_has_no_window");
        return wm.actions[start..].to_vec();
    };
    if !valid_window {
        wm.act("event_has_invalid_window");
        return wm.actions[start..].to_vec();
    }
    match kind {
        GhostEventKind::WindowDeactivate => {
            wm.act(format!("modifiers_clear:{winid}"));
            wm.act(format!("add_ghostevent:{winid}"));
            if let Some(win) = wm.find_mut(winid) { win.active = false; }
            wm.act(format!("csd_title_redraw_tag:{winid}"));
        }
        GhostEventKind::WindowActivate => {
            wm.act(format!("modifiers_update:{winid}"));
            wm.winactive = Some(winid);
            if let Some(win) = wm.find_mut(winid) {
                win.active = true;
                win.addmousemove = true;
                if let Some(es) = &mut win.eventstate { es.keymodifier = 0; }
            }
            wm.act(format!("csd_title_redraw_tag:{winid}"));
            wm_window_make_drawable(wm, winid);
            wm.act(format!("add_mousemove:{winid}"));
        }
        GhostEventKind::WindowClose => wm.act(format!("close_request:{winid}")),
        GhostEventKind::WindowUpdate => {
            wm_window_make_drawable(wm, winid);
            wm.act("notifier:NC_WINDOW");
        }
        GhostEventKind::WindowUpdateDecor => {
            if let Some(win) = wm.find_mut(winid) { win.windowstate = ghost_state; }
            wm_window_make_drawable(wm, winid);
            wm.act("notifier:NC_SCREEN|NA_EDITED");
            wm.act("notifier:NC_WINDOW|NA_EDITED");
        }
        GhostEventKind::WindowSize | GhostEventKind::WindowMove => {
            if let Some(win) = wm.find_mut(winid) { win.windowstate = ghost_state; }
            wm.act(format!("dpi_set_userdef:{winid}"));
            if ghost_state != GHOST_K_WINDOW_STATE_MINIMIZED {
                wm.act(format!("update_size_position:{winid}"));
            }
        }
        GhostEventKind::WindowDpiHintChanged => {
            wm.act(format!("dpi_set_userdef:{winid}"));
            wm.act("blf_cache_clear");
            wm.act("notifier:NC_WINDOW");
            wm.act("notifier:NC_SCREEN|NA_EDITED");
        }
        GhostEventKind::OpenMainFile => wm.act(format!("open_mainfile:{winid}")),
        GhostEventKind::DraggingDropDone => {
            wm.act(format!("modifiers_update:{winid}"));
            wm.winactive = Some(winid);
            if let Some(win) = wm.find_mut(winid) { win.active = true; }
            wm.act(format!("add_mousemove:{winid}"));
            wm.act(format!("add_drop_event:{winid}"));
        }
        GhostEventKind::NativeResolutionChange => {
            wm.act(format!("dpi_set_userdef:{winid}"));
            wm.act("notifier:NC_SCREEN|NA_EDITED");
            wm.act("notifier:NC_WINDOW|NA_EDITED");
        }
        GhostEventKind::ButtonDown | GhostEventKind::ButtonUp => {
            let inactive = wm.find(winid).map(|w| !w.active).unwrap_or(false);
            if inactive { wm.act(format!("modifiers_update:{winid}")); }
            wm.act(format!("add_ghostevent:{winid}"));
        }
        _ => wm.act(format!("add_ghostevent:{winid}")),
    }
    wm.actions[start..].to_vec()
}
pub fn ghost_event_proc_timestamp_warning(
    event_ms: u64, reference_ms: u64, now_ms: u64,
) -> bool {
    // Warn when timestamps go backwards or lag far behind wall time.
    const ERROR_MS: u64 = 1000;
    const OK_MS: u64 = 60_000;
    if reference_ms == u64::MAX { return false; }
    reference_ms < ERROR_MS
        || reference_ms < now_ms.saturating_sub(OK_MS)
        || event_ms < reference_ms.saturating_sub(ERROR_MS)
}
// ---- Timers ----
pub fn wm_window_timer_reset(timer: &mut WmTimer, now: f64) {
    timer.time_last = now;
    timer.time_next = now + timer.time_step;
    timer.time_start = now;
    timer.time_duration = 0.0;
}
pub fn wm_event_timer_add(
    wm: &mut WindowManager, winid: Option<i32>, event_type: i32,
    time_step: f64, now: f64,
) -> u64 {
    debug_assert!(time_step >= 0.0);
    wm.next_timer_id += 1;
    let id = wm.next_timer_id;
    let mut timer = WmTimer { id, winid, event_type, time_step, ..Default::default() };
    wm_window_timer_reset(&mut timer, now);
    wm.timers.push(timer);
    id
}
pub fn wm_event_timer_add_notifier(
    wm: &mut WindowManager, winid: Option<i32>, notifier_type: u32,
    time_step: f64, now: f64,
) -> u64 {
    let id = wm_event_timer_add(wm, winid, TIMERNOTIFIER, time_step, now);
    if let Some(t) = wm.timers.iter_mut().find(|t| t.id == id) {
        t.notifier_type = Some(notifier_type);
        t.flags |= WM_TIMER_NO_FREE_CUSTOM_DATA;
    }
    id
}
pub fn wm_event_timer_sleep(wm: &mut WindowManager, timer_id: u64, do_sleep: bool) {
    if let Some(t) = wm.timers.iter_mut().find(|t| t.id == timer_id) {
        if t.flags & WM_TIMER_TAGGED_FOR_REMOVAL != 0 { return; }
        t.sleep = do_sleep;
    }
}
pub fn wm_event_timer_free_data(timer: &mut WmTimer) {
    if timer.customdata.is_some() && timer.flags & WM_TIMER_NO_FREE_CUSTOM_DATA == 0 {
        timer.customdata = None;
    }
}
pub fn wm_event_timer_remove(wm: &mut WindowManager, timer_id: u64) {
    let Some(pos) = wm.timers.iter().position(|t| t.id == timer_id) else { return };
    wm.timers[pos].flags |= WM_TIMER_TAGGED_FOR_REMOVAL;
    if wm.report_timer == Some(timer_id) { wm.report_timer = None; }
    wm.act(format!("clear_timer_event_refs:{timer_id}"));
    let mut timer = wm.timers[pos].clone();
    wm_event_timer_free_data(&mut timer);
    wm.timers[pos].customdata = timer.customdata;
}
pub fn wm_event_timer_remove_notifier(wm: &mut WindowManager, timer_id: u64) {
    if let Some(t) = wm.timers.iter_mut().find(|t| t.id == timer_id) {
        t.customdata = None;
        t.notifier_type = None;
    }
    wm_event_timer_remove(wm, timer_id);
}
pub fn wm_window_timers_delete_removed(wm: &mut WindowManager) {
    wm.timers.retain(|t| t.flags & WM_TIMER_TAGGED_FOR_REMOVAL == 0);
}
/// Fire due timers (at most one event per timer per cycle); returns
/// (has_event, possibly shortened sleep in microseconds).
pub fn wm_window_timers_process(
    wm: &mut WindowManager, now: f64, sleep_us: i32,
) -> (bool, i32) {
    let mut has_event = false;
    let mut ntime_min = f64::MAX;
    let mut fired: Vec<String> = vec![];
    for wt in &mut wm.timers {
        if wt.flags & WM_TIMER_TAGGED_FOR_REMOVAL != 0 || wt.sleep { continue; }
        if wt.time_next >= now {
            if !has_event && sleep_us != 0 {
                ntime_min = ntime_min.min(wt.time_next);
            }
            continue;
        }
        wt.time_delta = now - wt.time_last;
        wt.time_duration += wt.time_delta;
        wt.time_last = now;
        wt.time_next = wt.time_start;
        if wt.time_step != 0.0 {
            wt.time_next += wt.time_step * (wt.time_duration / wt.time_step).ceil();
        }
        match wt.event_type {
            TIMERJOBS => fired.push(format!("jobs_timer:{}", wt.id)),
            TIMERAUTOSAVE => fired.push(format!("autosave_timer:{}", wt.id)),
            TIMERNOTIFIER => fired.push(format!("notifier:{}", wt.notifier_type.unwrap_or(0))),
            _ => {
                if wt.winid.is_some() {
                    fired.push(format!("timer_event:{}:{}", wt.winid.unwrap(), wt.event_type));
                    has_event = true;
                }
            }
        }
    }
    for f in fired { wm.act(f); }
    let mut sleep_us = sleep_us;
    if !has_event && sleep_us != 0 && ntime_min != f64::MAX {
        let sleep_sec = sleep_us as f64 / 1_000_000.0;
        let sleep_sec_next = ntime_min - now;
        if sleep_sec_next < sleep_sec {
            sleep_us = (sleep_sec_next * 1_000_000.0).ceil() as i32;
        }
    }
    wm_window_timers_delete_removed(wm);
    (has_event, sleep_us)
}
pub fn wm_window_events_process_sleep_us(has_event: bool, simulate: bool) -> i32 {
    if has_event || simulate { 0 } else { 5000 }
}
// ---- Ghost init / capabilities ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhostSystemRec {
    pub initialized: bool, pub backend_id: Option<String>,
    pub use_csd: bool, pub capabilities: u32,
}
pub fn wm_ghost_init(system: &mut GhostSystemRec, background: bool) -> bool {
    if system.initialized { return true; }
    debug_assert!(!background);
    system.initialized = true;
    true
}
pub fn wm_ghost_init_background(system: &mut GhostSystemRec) {
    system.initialized = true;
}
pub fn wm_ghost_exit(system: &mut GhostSystemRec) {
    system.initialized = false;
    system.backend_id = None;
}
pub fn wm_ghost_backend(system: &GhostSystemRec, unix_like: bool) -> &str {
    if unix_like {
        system.backend_id.as_deref().unwrap_or("NONE")
    } else if system.initialized { "DEFAULT" } else { "NONE" }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend { None, OpenGl, Vulkan, Metal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingContextType { None, OpenGl, Vulkan, Metal }
pub fn wm_ghost_drawing_context_type(backend: GpuBackend) -> DrawingContextType {
    match backend {
        GpuBackend::OpenGl => DrawingContextType::OpenGl,
        GpuBackend::Vulkan => DrawingContextType::Vulkan,
        GpuBackend::Metal => DrawingContextType::Metal,
        GpuBackend::None => DrawingContextType::None,
    }
}
/// GHOST capability bits (modelled in the same order as the mapping below).
pub mod ghost_cap {
    pub const CURSOR_WARP: u32 = 1 << 0;
    pub const WINDOW_POSITION: u32 = 1 << 1;
    pub const CLIPBOARD_PRIMARY: u32 = 1 << 2;
    pub const GPU_READ_FRONT_BUFFER: u32 = 1 << 3;
    pub const CLIPBOARD_IMAGE: u32 = 1 << 4;
    pub const DESKTOP_SAMPLE: u32 = 1 << 5;
    pub const INPUT_IME: u32 = 1 << 6;
    pub const TRACKPAD_PHYSICAL_DIRECTION: u32 = 1 << 7;
    pub const WINDOW_DECORATION_STYLES: u32 = 1 << 8;
    pub const KEYBOARD_HYPER_KEY: u32 = 1 << 9;
    pub const CURSOR_RGBA: u32 = 1 << 10;
    pub const CURSOR_GENERATOR: u32 = 1 << 11;
    pub const MULTIMONITOR_PLACEMENT: u32 = 1 << 12;
    pub const WINDOW_PATH: u32 = 1 << 13;
    pub const WINDOW_DECORATION_SERVER_SIDE: u32 = 1 << 14;
}
pub fn wm_capabilities_flag(ghost_flag: u32) -> u32 {
    use ghost_cap::*;
    let pairs = [
        (CURSOR_WARP, WM_CAPABILITY_CURSOR_WARP),
        (WINDOW_POSITION, WM_CAPABILITY_WINDOW_POSITION),
        (CLIPBOARD_PRIMARY, WM_CAPABILITY_CLIPBOARD_PRIMARY),
        (GPU_READ_FRONT_BUFFER, WM_CAPABILITY_GPU_FRONT_BUFFER_READ),
        (CLIPBOARD_IMAGE, WM_CAPABILITY_CLIPBOARD_IMAGE),
        (DESKTOP_SAMPLE, WM_CAPABILITY_DESKTOP_SAMPLE),
        (INPUT_IME, WM_CAPABILITY_INPUT_IME),
        (TRACKPAD_PHYSICAL_DIRECTION, WM_CAPABILITY_TRACKPAD_PHYSICAL_DIRECTION),
        (WINDOW_DECORATION_STYLES, WM_CAPABILITY_WINDOW_DECORATION_STYLES),
        (KEYBOARD_HYPER_KEY, WM_CAPABILITY_KEYBOARD_HYPER_KEY),
        (CURSOR_RGBA, WM_CAPABILITY_CURSOR_RGBA),
        (CURSOR_GENERATOR, WM_CAPABILITY_CURSOR_GENERATOR),
        (MULTIMONITOR_PLACEMENT, WM_CAPABILITY_MULTIMONITOR_PLACEMENT),
        (WINDOW_PATH, WM_CAPABILITY_WINDOW_PATH),
        (WINDOW_DECORATION_SERVER_SIDE, WM_CAPABILITY_WINDOW_DECORATION_SERVER_SIDE),
    ];
    let mut flag = WM_CAPABILITY_INITIALIZED;
    for (ghost, wm_flag) in pairs {
        if ghost_flag & ghost != 0 { flag |= wm_flag; }
    }
    flag
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdParams {
    pub cursor_drag_threshold: i32, pub cursor_double_click_ms: i32,
    pub resize_margin_size: i32, pub corner_radius: i32,
}
pub fn wm_window_csd_params_update(
    use_csd: bool, drag_threshold: i32, double_click_ms: i32,
    resize_margin_size: i32, corner_radius: i32,
) -> Option<CsdParams> {
    use_csd.then_some(CsdParams { cursor_drag_threshold: drag_threshold,
        cursor_double_click_ms: double_click_ms, resize_margin_size, corner_radius })
}
// ---- Clipboard ----
#[derive(Clone, Debug, Default)]
pub struct ClipboardSimulate { pub buffers: [Option<String>; 2] }
pub fn wm_clipboard_free(sim: &mut Option<ClipboardSimulate>) { *sim = None; }
pub fn wm_clipboard_text_get_impl(
    simulate: bool, sim: &Option<ClipboardSimulate>, selection: bool,
    system_text: Option<String>,
) -> Option<String> {
    if simulate {
        sim.as_ref().and_then(|s| s.buffers[selection as usize].clone())
    } else { system_text }
}
pub fn wm_clipboard_text_set_impl(
    simulate: bool, sim: &mut Option<ClipboardSimulate>, buf: &str, selection: bool,
) -> Option<String> {
    if simulate {
        let sim = sim.get_or_insert_with(ClipboardSimulate::default);
        sim.buffers[selection as usize] = Some(buf.to_string());
        None
    } else { Some(buf.to_string()) }
}
/// Strip invalid UTF-8 sequences (replacement chars from lossy decode).
pub fn strip_invalid_utf8(text: &str) -> String {
    text.chars().filter(|c| *c != '\u{fffd}').collect()
}
pub fn wm_clipboard_text_get_ex(
    background: bool, buf: Option<String>, ensure_utf8: bool, firstline: bool,
) -> Option<String> {
    if background { return None; }
    let buf = buf?;
    let buf = if ensure_utf8 { strip_invalid_utf8(&buf) } else { buf };
    if firstline {
        Some(buf.chars().take_while(|c| *c != '\n' && *c != '\r').collect())
    } else {
        Some(buf.chars().filter(|c| *c != '\r').collect())
    }
}
pub fn wm_clipboard_text_get(
    background: bool, buf: Option<String>, ensure_utf8: bool,
) -> Option<String> {
    wm_clipboard_text_get_ex(background, buf, ensure_utf8, false)
}
pub fn wm_clipboard_text_get_firstline(
    background: bool, buf: Option<String>, ensure_utf8: bool,
) -> Option<String> {
    wm_clipboard_text_get_ex(background, buf, ensure_utf8, true)
}
pub fn wm_clipboard_text_set(
    background: bool, buf: &str, is_windows: bool,
) -> Option<String> {
    if background { return None; }
    if is_windows {
        Some(buf.replace('\n', "\r\n").replace("\r\r\n", "\r\n"))
    } else { Some(buf.to_string()) }
}
pub fn wm_clipboard_image_available(background: bool, system_has_image: bool) -> bool {
    !background && system_has_image
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipboardImagePlan { pub width: i32, pub height: i32, pub channels: i32 }
pub fn wm_clipboard_image_get(
    background: bool, rgba_size: Option<[i32; 2]>,
) -> Option<ClipboardImagePlan> {
    if background { return None; }
    rgba_size.map(|[w, h]| ClipboardImagePlan { width: w, height: h, channels: 4 })
}
pub fn wm_clipboard_image_set_byte_buffer(
    background: bool, has_byte_data: bool, system_set_ok: bool,
) -> bool {
    !background && has_byte_data && system_set_ok
}
// ---- Window operations ----
pub fn wm_progress_set(win: &mut WmWindow, progress: f32) {
    if let Some(g) = &mut win.ghostwin { g.progress = Some(progress); }
}
pub fn wm_progress_clear(win: &mut WmWindow) {
    if let Some(g) = &mut win.ghostwin { g.progress = None; }
}
pub fn wm_window_set_size(win: &mut WmWindow, width: i32, height: i32) -> [i32; 2] {
    win.sizex = width; win.sizey = height;
    [width, height]
}
pub fn wm_window_lower(win: &WmWindow) -> Option<&'static str> {
    win.ghostwin.as_ref().map(|_| "lower")
}
pub fn wm_window_raise(win: &mut WmWindow) -> Vec<&'static str> {
    let mut actions = vec![];
    if let Some(g) = &mut win.ghostwin {
        if g.state == GHOST_K_WINDOW_STATE_MINIMIZED {
            g.state = GHOST_K_WINDOW_STATE_NORMAL;
            win.windowstate = GHOST_K_WINDOW_STATE_NORMAL;
            actions.push("set_state_normal");
        }
        actions.push("raise");
    }
    actions
}
pub fn wm_window_swap_buffer_acquire(win: &WmWindow) -> bool { win.ghostwin.is_some() }
pub fn wm_window_swap_buffer_release(win: &WmWindow) -> bool { win.ghostwin.is_some() }
pub fn wm_window_set_swap_interval(win: &mut WmWindow, interval: i32) {
    if let Some(g) = &mut win.ghostwin { g.swap_interval = interval; }
}
pub fn wm_window_get_swap_interval(win: &WmWindow) -> Option<i32> {
    win.ghostwin.as_ref().map(|g| g.swap_interval)
}
/// Window under the cursor: needs window-position support; the topmost
/// window whose bounds contain the cursor wins.
pub fn wm_window_find_under_cursor(
    wm: &WindowManager, capabilities: u32, cursor_screen_xy: [i32; 2],
) -> Option<i32> {
    if capabilities & WM_CAPABILITY_WINDOW_POSITION == 0 { return None; }
    wm.windows.iter().rev().find(|w| {
        cursor_screen_xy[0] >= w.posx && cursor_screen_xy[0] < w.posx + w.sizex
            && cursor_screen_xy[1] >= w.posy && cursor_screen_xy[1] < w.posy + w.sizey
    }).map(|w| w.winid)
}
pub fn wm_window_find_by_area(wm: &WindowManager, screen_id: u64) -> Option<i32> {
    wm.windows.iter()
        .find(|w| w.screen.as_ref().map(|s| s.id) == Some(screen_id))
        .map(|w| w.winid)
}
// ---- Init state setters ----
pub fn wm_init_state_size_set(init: &mut WmInitState, start: [i32; 2], size: [i32; 2]) {
    init.start = start; init.size = size;
    init.override_flag |= WIN_OVERRIDE_GEOM;
}
pub fn wm_init_state_fullscreen_set(init: &mut WmInitState) {
    init.windowstate = GHOST_K_WINDOW_STATE_FULLSCREEN;
    init.override_flag |= WIN_OVERRIDE_WINSTATE;
}
pub fn wm_init_state_normal_set(init: &mut WmInitState) {
    init.windowstate = GHOST_K_WINDOW_STATE_NORMAL;
    init.override_flag |= WIN_OVERRIDE_WINSTATE;
}
pub fn wm_init_state_maximized_set(init: &mut WmInitState) {
    init.windowstate = GHOST_K_WINDOW_STATE_MAXIMIZED;
    init.override_flag |= WIN_OVERRIDE_WINSTATE;
}
pub fn wm_init_window_frame_get(init: &WmInitState) -> bool { init.window_frame }
pub fn wm_init_window_frame_set(init: &mut WmInitState, do_it: bool) {
    init.window_frame = do_it;
}
pub fn wm_init_window_focus_set(init: &mut WmInitState, do_it: bool) {
    init.window_focus = do_it;
}
pub fn wm_init_native_pixels(init: &mut WmInitState, do_it: bool) {
    init.native_pixels = do_it;
}
pub fn wm_init_input_devices(has_system: bool, tablet_api: i32) -> Option<i32> {
    has_system.then_some(tablet_api)
}
pub fn wm_cursor_warp(win: &WmWindow, x: i32, y: i32) -> Option<[i32; 2]> {
    win.ghostwin.as_ref().map(|_| [x, y])
}
pub fn wm_cursor_preferred_logical_size(
    hardware_cursor: bool, is_mac: bool, system_size: u32,
) -> u32 {
    if is_mac && !hardware_cursor {
        WM_CURSOR_DEFAULT_LOGICAL_SIZE
    } else { system_size }
}
// ---- Native pixels / CSD queries ----
pub fn native_pixel_factor(win: &WmWindow) -> f32 {
    win.ghostwin.as_ref().map(|g| g.native_pixel_size).unwrap_or(1.0)
}
pub fn wm_window_native_pixel_x(win: &WmWindow) -> i32 {
    (native_pixel_factor(win) * win.sizex as f32) as i32
}
pub fn wm_window_native_pixel_y(win: &WmWindow) -> i32 {
    (native_pixel_factor(win) * win.sizey as f32) as i32
}
pub fn wm_window_native_pixel_size(win: &WmWindow) -> [i32; 2] {
    [wm_window_native_pixel_x(win), wm_window_native_pixel_y(win)]
}
pub fn wm_window_native_pixel_coords(win: &WmWindow, xy: [i32; 2]) -> [i32; 2] {
    let fac = native_pixel_factor(win);
    [(fac * xy[0] as f32) as i32, (fac * xy[1] as f32) as i32]
}
pub fn wm_window_is_fullscreen(win: &WmWindow) -> bool {
    win.windowstate == GHOST_K_WINDOW_STATE_FULLSCREEN
}
pub fn wm_window_is_maximized(win: &WmWindow) -> bool {
    win.windowstate == GHOST_K_WINDOW_STATE_MAXIMIZED
}
pub fn wm_window_csd_is_active(use_csd: bool) -> bool { use_csd }
pub fn wm_window_is_csd(win: &WmWindow, use_csd: bool) -> bool {
    use_csd && !wm_window_is_fullscreen(win)
}
pub fn wm_window_csd_title_redraw_tag(
    wm: &mut WindowManager, winid: i32, use_csd: bool,
) {
    let is_csd = wm.find(winid).map(|w| wm_window_is_csd(w, use_csd)).unwrap_or(false);
    if is_csd { wm.act(format!("notifier:NC_WINDOW:{winid}")); }
}
/// Content rect: CSD body rect when decorated, else the full window.
pub fn wm_window_rect_calc(win: &WmWindow, use_csd: bool) -> Rcti {
    let size = wm_window_native_pixel_size(win);
    if wm_window_is_csd(win, use_csd) {
        let dpi = win.ghostwin.as_ref().map(|g| g.dpi_hint as i32).unwrap_or(96);
        let title = 25 * dpi / 96;
        Rcti { xmin: 0, xmax: size[0], ymin: 0, ymax: size[1] - title }
    } else {
        Rcti { xmin: 0, xmax: size[0], ymin: 0, ymax: size[1] }
    }
}
pub fn wm_window_screen_rect_calc(win: &WmWindow, use_csd: bool) -> Rcti {
    let mut rect = wm_window_rect_calc(win, use_csd);
    if let Some(screen) = &win.screen {
        rect.ymax -= screen.global_area_height;
    }
    rect
}
pub fn wm_window_support_hdr_color(win: &WmWindow, gpu_hdr_support: bool) -> bool {
    gpu_hdr_support
        && win.ghostwin.as_ref().map(|g| g.hdr_enabled).unwrap_or(false)
}
// ---- Scene / view-layer / workspace / screen accessors ----
pub fn wm_windows_scene_data_sync(wm: &mut WindowManager, scene_id: u64) {
    for win in &mut wm.windows { win.scene_id = Some(scene_id); }
}
pub fn wm_windows_scene_get_from_screen(wm: &WindowManager, screen_id: u64)
    -> Option<u64>
{
    wm_window_find_by_area(wm, screen_id)
        .and_then(|id| wm.find(id)).and_then(|w| w.scene_id)
}
pub fn wm_windows_view_layer_get_from_screen(wm: &WindowManager, screen_id: u64)
    -> Option<String>
{
    wm_window_find_by_area(wm, screen_id)
        .and_then(|id| wm.find(id)).map(|w| w.view_layer_name.clone())
}
pub fn wm_windows_workspace_get_from_screen(wm: &WindowManager, screen_id: u64)
    -> Option<u64>
{
    wm_window_find_by_area(wm, screen_id)
        .and_then(|id| wm.find(id)).and_then(|w| w.workspace_id)
}
pub fn wm_window_get_active_scene(win: &WmWindow) -> Option<u64> { win.scene_id }
/// Set scene on a window and its children; true when anything changed.
pub fn wm_window_set_active_scene(
    wm: &mut WindowManager, winid: i32, scene_id: u64,
) -> bool {
    let parent_id = wm.find(winid).and_then(|w| w.parent).unwrap_or(winid);
    let mut changed = false;
    for win in &mut wm.windows {
        if win.winid == parent_id || win.parent == Some(parent_id) {
            if win.scene_id != Some(scene_id) {
                win.scene_id = Some(scene_id);
                changed = true;
            }
        }
    }
    if changed { wm.act("scene_change"); }
    changed
}
pub fn wm_window_get_active_view_layer(
    win: &WmWindow, scene_view_layers: &[String],
) -> Option<String> {
    if win.scene_id.is_none() { return None; }
    if scene_view_layers.iter().any(|n| n == &win.view_layer_name) {
        Some(win.view_layer_name.clone())
    } else {
        scene_view_layers.first().cloned()
    }
}
pub fn wm_window_set_active_view_layer(
    wm: &mut WindowManager, winid: i32, view_layer_name: &str,
) {
    let scene_id = wm.find(winid).and_then(|w| w.scene_id);
    for win in &mut wm.windows {
        if win.scene_id == scene_id {
            win.view_layer_name = view_layer_name.to_string();
        }
    }
}
pub fn wm_window_ensure_active_view_layer(
    win: &mut WmWindow, scene_view_layers: &[String],
) {
    if win.scene_id.is_some()
        && !scene_view_layers.iter().any(|n| n == &win.view_layer_name)
    {
        if let Some(first) = scene_view_layers.first() {
            win.view_layer_name = first.clone();
        }
    }
}
pub fn wm_window_get_active_workspace(win: &WmWindow) -> Option<u64> {
    win.workspace_id
}
pub fn wm_window_set_active_workspace(
    wm: &mut WindowManager, winid: i32, workspace_id: u64,
) {
    for win in &mut wm.windows {
        if win.winid == winid || win.parent == Some(winid) {
            win.workspace_id = Some(workspace_id);
        }
    }
    wm.act(format!("workspace_change:{winid}"));
}
pub fn wm_window_get_active_layout(win: &WmWindow) -> Option<u64> {
    win.workspace_id.and(win.layout_id)
}
pub fn wm_window_set_active_layout(
    win: &mut WmWindow, workspace_id: u64, layout_id: u64,
) {
    win.workspace_id = Some(workspace_id);
    win.layout_id = Some(layout_id);
}
pub fn wm_window_get_active_screen(win: &WmWindow) -> Option<&ScreenRec> {
    win.workspace_id.and(win.screen.as_ref())
}
pub fn wm_window_set_active_screen(
    win: &mut WmWindow, workspace_id: u64, screen: ScreenRec,
) {
    win.workspace_id = Some(workspace_id);
    win.screen = Some(screen);
}
// ---- IME ----
pub fn wm_window_ime_position_set(
    capabilities: u32, x: i32, y: i32, w: i32, h: i32,
) -> Option<[i32; 4]> {
    (capabilities & WM_CAPABILITY_INPUT_IME != 0).then_some([x, y, w, h])
}
pub fn wm_window_ime_begin(
    win: &mut WmWindow, capabilities: u32, owner: &'static str,
) -> bool {
    if capabilities & WM_CAPABILITY_INPUT_IME == 0 { return false; }
    win.ime_owner = Some(owner);
    true
}
pub fn wm_window_ime_reposition(
    capabilities: u32, x: i32, y: i32, w: i32, h: i32,
) -> Option<[i32; 4]> {
    wm_window_ime_position_set(capabilities, x, y, w, h)
}
pub fn wm_window_ime_end(win: &mut WmWindow, capabilities: u32) -> bool {
    if capabilities & WM_CAPABILITY_INPUT_IME == 0 { return false; }
    let was_composing = win.ime_composing;
    win.ime_composing = false;
    win.ime_owner = None;
    win.ime_composite.clear();
    was_composing
}
pub fn wm_window_ime_end_if_needed(win: &mut WmWindow, capabilities: u32) -> bool {
    if win.ime_owner.is_none() { return false; }
    wm_window_ime_end(win, capabilities);
    true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImeCursor { pub xy: [i32; 2], pub position_set: bool }
pub fn wm_window_ime_region_refresh(
    use_ime_prev: bool, use_ime_next: bool, cursor: Option<ImeCursor>,
) -> Option<ImeCursor> {
    if !use_ime_prev && !use_ime_next { return None; }
    cursor
}
pub fn wm_window_ime_data_get<'a>(
    win: &'a WmWindow, region_is_active: bool,
) -> Option<&'a str> {
    if !win.ime_composing || win.ime_owner != Some("Region") || !region_is_active {
        return None;
    }
    if win.ime_composite.is_empty() { None } else { Some(&win.ime_composite) }
}
pub fn wm_window_ime_composite_select_range(win: &WmWindow) -> Option<(usize, usize)> {
    let [start, end] = win.ime_sel;
    if start == -1 || end == -1 { return None; }
    let (start, end) = (start.min(end), start.max(end));
    if start >= end { return None; }
    Some((start as usize, end as usize))
}
// ---- System GPU context / message box ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemGpuContextPlan {
    pub debug_context: bool, pub no_hw_raytracing: bool, pub vsync_overridden: bool,
}
pub fn wm_system_gpu_context_create(
    debug_gpu: bool, debug_no_hw_raytracing: bool, vsync_overridden: bool,
) -> SystemGpuContextPlan {
    SystemGpuContextPlan { debug_context: debug_gpu,
        no_hw_raytracing: debug_no_hw_raytracing, vsync_overridden }
}
pub fn wm_system_gpu_context_dispose(has_context: bool) -> bool { has_context }
pub fn wm_system_gpu_context_activate(has_context: bool) -> bool { has_context }
pub fn wm_system_gpu_context_release(has_context: bool) -> bool { has_context }
#[derive(Clone, Debug, PartialEq)]
pub struct MessageBoxPlan {
    pub title: String, pub message: String,
    pub button_ok: String, pub button_cancel: String,
    pub link: String, pub dialog_options: u32,
}
pub fn wm_ghost_show_message_box(
    title: &str, message: &str, button_ok: &str, button_cancel: &str,
    link: &str, dialog_options: u32,
) -> MessageBoxPlan {
    MessageBoxPlan { title: title.into(), message: message.into(),
        button_ok: button_ok.into(), button_cancel: button_cancel.into(),
        link: link.into(), dialog_options }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn manager_with_windows() -> WindowManager {
        let mut wm = WindowManager { init_flag_window: true, file_saved: true,
            ..Default::default() };
        let main = wm_window_new(&mut wm, None, false);
        let child = wm_window_new(&mut wm, Some(main), false);
        let grandchild = wm_window_new(&mut wm, Some(child), false);
        // Non-dialog grandchild re-parents to the main window.
        assert_eq!(wm.find(grandchild).unwrap().parent, Some(main));
        wm
    }
    #[test] fn lifecycle_and_last_main() {
        let mut wm = manager_with_windows();
        assert_eq!(wm.windows.len(), 3);
        assert!(wm_window_is_last_main_window(&wm, 1));
        assert!(!wm_window_is_last_main_window(&wm, 2));
        wm_window_close(&mut wm, 1);
        assert!(wm.windows.is_empty());
    }
    #[test] fn title_building() {
        let mut win = WmWindow::default();
        win.workspace_id = Some(1);
        let inp = TitleInputs { file_saved: false, filepath: "/home/u/scene.blend",
            recovered: true, project_name: Some("Proj"), version: "5.0",
            native_filepath_display: false, home_dir: Some("/home/u"),
            is_apple: false, sanitize_utf8: false };
        let (title, _) = wm_window_title_text(&win, &inp);
        assert_eq!(title, "* scene (Recovered) [~/scene.blend] - Proj — Blender 5.0");
        let inp2 = TitleInputs { filepath: "", file_saved: true, recovered: false,
            project_name: None, ..TitleInputs { file_saved: true, filepath: "",
                recovered: false, project_name: None, version: "5.0",
                native_filepath_display: false, home_dir: None,
                is_apple: false, sanitize_utf8: false } };
        assert_eq!(wm_window_title_text(&win, &inp2).0, "(Unsaved) — Blender 5.0");
    }
    #[test] fn dpi_math() {
        let mut u = UserDefDpi::default();
        wm_window_dpi_set_userdef(96.0, 1.0, &mut u);
        assert_eq!(u.dpi, 72.0);
        assert_eq!(u.widget_unit, 20);
        assert_eq!(wm_window_dpi_get_scale(192, 1.0, false), 2.0);
        assert_eq!(wm_window_dpi_get_scale(48, 1.0, false), 1.0);
    }
    #[test] fn timers_fire_and_sleep() {
        let mut wm = WindowManager::default();
        let id = wm_event_timer_add(&mut wm, Some(1), TIMER, 0.5, 10.0);
        let (has, _) = wm_window_timers_process(&mut wm, 10.4, 5000);
        assert!(!has);
        let (has, _) = wm_window_timers_process(&mut wm, 10.6, 5000);
        assert!(has);
        wm_event_timer_remove(&mut wm, id);
        wm_window_timers_delete_removed(&mut wm);
        assert!(wm.timers.is_empty());
    }
    #[test] fn modifiers_and_clipboard() {
        let events = wm_window_update_eventstate_modifiers(KM_SHIFT, [0, 0]);
        assert_eq!(events, vec![("LeftShift", false)]);
        let events = wm_window_update_eventstate_modifiers(0, [KM_CTRL, KM_CTRL]);
        assert_eq!(events.len(), 2);
        assert_eq!(wm_clipboard_text_get(false, Some("a\r\nb".into()), false).unwrap(), "a\nb");
        assert_eq!(wm_clipboard_text_get_firstline(false, Some("a\r\nb".into()), false).unwrap(), "a");
        assert_eq!(wm_clipboard_text_set(false, "a\nb", true).unwrap(), "a\r\nb");
        assert!(wm_clipboard_text_get(true, Some("x".into()), false).is_none());
    }
    #[test] fn capabilities_and_geometry() {
        let flag = wm_capabilities_flag(ghost_cap::CURSOR_WARP | ghost_cap::WINDOW_PATH);
        assert!(flag & WM_CAPABILITY_CURSOR_WARP != 0);
        assert!(flag & WM_CAPABILITY_WINDOW_PATH != 0);
        assert!(flag & WM_CAPABILITY_INITIALIZED != 0);
        let rect = wm_window_open_geometry(&OpenWindowInputs {
            rect_unscaled: Rcti { xmin: 0, xmax: 100, ymin: 0, ymax: 50 },
            alignment: WIN_ALIGN_PARENT_CENTER, native_pixel_size: 1.0,
            parent_pos: [0, 0], parent_size: [1000, 800], screen_size: None });
        assert_eq!((rect.size_x(), rect.size_y()), (200, 150));
        assert_eq!((rect.xmin, rect.ymin), (400, 325));
    }
}
