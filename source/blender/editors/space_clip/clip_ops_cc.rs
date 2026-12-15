//! Clip operators: open/reload, view pan/zoom/all/selected, change frame,
//! proxy rebuild, mode set, NDOF, prefetch, scene frames, cursor, lock.
//! Original: `source/blender/editors/space_clip/clip_ops.cc` (1891 lines).
//! STATUS: written-partial — omitted: wmOperator/event/modal plumbing,
//! file selector, threaded proxy/prefetch jobs, NDOF device input.
//! Operator/macro tables + exec logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_ops.cc";
pub const ORIGINAL_LINES: u32 = 1891;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_movieclip_types.h.
pub const SC_MODE_TRACKING: i16 = 0;
pub const SC_MODE_MASKEDIT: i16 = 3;
pub const SC_VIEW_CLIP: i16 = 0;
pub const SC_LOCK_SELECTION: i32 = 1 << 2;
pub const MCLIP_SRC_MOVIE: i32 = 2;
pub const MCLIP_USE_PROXY: i32 = 1 << 0;
pub const MCLIP_PROXY_SIZE_25: i32 = 1 << 0;
pub const MCLIP_PROXY_SIZE_50: i32 = 1 << 1;
pub const MCLIP_PROXY_SIZE_75: i32 = 1 << 2;
pub const MCLIP_PROXY_SIZE_100: i32 = 1 << 3;
pub const MCLIP_PROXY_UNDISTORTED_SIZE_25: i32 = 1 << 4;
pub const MCLIP_PROXY_UNDISTORTED_SIZE_50: i32 = 1 << 5;
pub const MCLIP_PROXY_UNDISTORTED_SIZE_75: i32 = 1 << 6;
pub const MCLIP_PROXY_UNDISTORTED_SIZE_100: i32 = 1 << 7;
pub const OPERATOR_FINISHED: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPERATOR_RUNNING_MODAL: i32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: i32 = 1 << 3;
pub const OPTYPE_REGISTER: i32 = 1 << 0;
pub const OPTYPE_UNDO: i32 = 1 << 1;
pub const OPTYPE_BLOCKING: i32 = 1 << 2;
pub const OPTYPE_GRAB_CURSOR_XY: i32 = 1 << 5;
pub const USER_ZOOM_CONTINUE: i32 = 1 << 0;
pub const USER_ZOOM_INVERT: i32 = 1 << 2;
pub const USER_ZOOM_TO_MOUSEPOS: i32 = 1 << 3;
pub const MINAFRAME: i32 = -1_000_000;
pub const MAXFRAME: i32 = 1_000_000;

#[derive(Clone, Debug)]
pub struct ClipState {
    pub mode: i16, pub view: i16, pub space_flag: i32, pub has_clip: bool,
    pub filepath: String, pub source: i32, pub frame_duration: i32,
    pub frame_start: i32, pub frame_offset: i32, pub clip_size: [f32; 2],
    pub zoom: f32, pub offset: [f32; 2], pub cursor: [f32; 2],
    pub proxy_flag: i32, pub build_size_flag: i32, pub scene_frame: i32,
}
impl Default for ClipState {
    fn default() -> Self {
        Self { mode: SC_MODE_TRACKING, view: SC_VIEW_CLIP, space_flag: 0, has_clip: false,
               filepath: String::new(), source: MCLIP_SRC_MOVIE, frame_duration: 1,
               frame_start: 1, frame_offset: 0, clip_size: [1920.0, 1080.0],
               zoom: 1.0, offset: [0.0, 0.0], cursor: [0.5, 0.5],
               proxy_flag: 0, build_size_flag: MCLIP_PROXY_SIZE_25, scene_frame: 1 }
    }
}
impl ClipState {
    pub fn poll(&self) -> bool { self.view == SC_VIEW_CLIP }
    pub fn clip_poll(&self) -> bool { self.has_clip && self.poll() }
}

// --- Zoom helpers (`sclip_zoom_set*`) ---
pub fn sclip_zoom_set(sc: &mut ClipState, zoom: f32) {
    sc.zoom = zoom.clamp(0.01, 100.0);
}
pub fn sclip_zoom_set_factor(sc: &mut ClipState, factor: f32) {
    sclip_zoom_set(sc, sc.zoom * factor);
}
pub fn sclip_zoom_set_factor_exec(sc: &mut ClipState, factor: f32) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    sclip_zoom_set_factor(sc, factor);
    OPERATOR_FINISHED
}

// --- Open / reload ---
#[derive(Clone, Debug, Default)]
pub struct OpenData { pub filepath: String, pub files: Vec<String>, pub directory: String }
pub fn clip_filesel_is_movie_or_image(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".mov", ".mp4", ".avi", ".mkv", ".png", ".jpg", ".jpeg", ".exr", ".tif", ".tiff", ".dpx"]
        .iter().any(|ext| lower.ends_with(ext))
}
pub fn open_exec(sc: &mut ClipState, data: &OpenData) -> i32 {
    let path = if !data.filepath.is_empty() { data.filepath.clone() }
        else if let Some(f) = data.files.first() { format!("{}{}", data.directory, f) }
        else { return OPERATOR_CANCELLED };
    if !clip_filesel_is_movie_or_image(&path) { return OPERATOR_CANCELLED; }
    sc.filepath = path;
    sc.has_clip = true;
    OPERATOR_FINISHED
}
pub fn open_invoke(sc: &mut ClipState, data: &OpenData, has_filesel: bool) -> i32 {
    if has_filesel && data.filepath.is_empty() && data.files.is_empty() {
        OPERATOR_RUNNING_MODAL // file selector opened
    } else { open_exec(sc, data) }
}
pub fn open_cancel() -> i32 { OPERATOR_CANCELLED }
pub fn reload_exec(sc: &mut ClipState) -> i32 {
    if !sc.has_clip || sc.filepath.is_empty() { OPERATOR_CANCELLED } else { OPERATOR_FINISHED }
}

// --- View pan / zoom modal logic ---
#[derive(Clone, Copy, Debug)]
pub struct ViewPanData { pub start_mouse: [f32; 2], pub start_offset: [f32; 2] }
pub fn view_pan_init(sc: &ClipState, mouse: [f32; 2]) -> ViewPanData {
    ViewPanData { start_mouse: mouse, start_offset: sc.offset }
}
pub fn view_pan_exec(sc: &mut ClipState, data: &ViewPanData, mouse: [f32; 2]) -> i32 {
    sc.offset = [data.start_offset[0] + mouse[0] - data.start_mouse[0],
                 data.start_offset[1] + mouse[1] - data.start_mouse[1]];
    OPERATOR_RUNNING_MODAL
}
pub fn view_pan_modal(sc: &mut ClipState, data: &ViewPanData, mouse: [f32; 2], confirm: bool, cancel: bool) -> i32 {
    if cancel { sc.offset = data.start_offset; return OPERATOR_CANCELLED; }
    view_pan_exec(sc, data, mouse);
    if confirm { OPERATOR_FINISHED } else { OPERATOR_RUNNING_MODAL }
}
pub fn view_pan_invoke(sc: &ClipState, mouse: [f32; 2]) -> (ViewPanData, i32) {
    (view_pan_init(sc, mouse), OPERATOR_RUNNING_MODAL)
}
pub fn view_pan_exit() {}
pub fn view_pan_cancel(sc: &mut ClipState, data: &ViewPanData) { sc.offset = data.start_offset; }

#[derive(Clone, Copy, Debug)]
pub struct ViewZoomData {
    pub start_mouse: [f32; 2], pub start_zoom: f32, pub start_offset: [f32; 2],
    pub user_flag: i32,
}
pub fn view_zoom_init(sc: &ClipState, mouse: [f32; 2], user_flag: i32) -> ViewZoomData {
    ViewZoomData { start_mouse: mouse, start_zoom: sc.zoom, start_offset: sc.offset, user_flag }
}
pub fn view_zoom_apply(sc: &mut ClipState, data: &ViewZoomData, mouse: [f32; 2], region_centre: [f32; 2]) {
    let dy = mouse[1] - data.start_mouse[1];
    let invert = if data.user_flag & USER_ZOOM_INVERT != 0 { -1.0 } else { 1.0 };
    let factor = (1.0 + dy * 0.005 * invert).max(0.01);
    let new_zoom = (data.start_zoom * factor).clamp(0.01, 100.0);
    if data.user_flag & USER_ZOOM_TO_MOUSEPOS != 0 {
        // Keep the point under the cursor stationary.
        let ratio = new_zoom / data.start_zoom.max(f32::EPSILON);
        sc.offset = [
            data.start_mouse[0] - region_centre[0] - (data.start_mouse[0] - region_centre[0] - data.start_offset[0]) * ratio,
            data.start_mouse[1] - region_centre[1] - (data.start_mouse[1] - region_centre[1] - data.start_offset[1]) * ratio,
        ];
    }
    sc.zoom = new_zoom;
}
pub fn view_zoom_exec(sc: &mut ClipState, factor: f32) -> i32 { sclip_zoom_set_factor_exec(sc, factor) }
pub fn view_zoom_invoke(sc: &ClipState, mouse: [f32; 2], user_flag: i32) -> (ViewZoomData, i32) {
    (view_zoom_init(sc, mouse, user_flag), OPERATOR_RUNNING_MODAL)
}
pub fn view_zoom_modal(sc: &mut ClipState, data: &ViewZoomData, mouse: [f32; 2], centre: [f32; 2], confirm: bool, cancel: bool) -> i32 {
    if cancel { sc.zoom = data.start_zoom; sc.offset = data.start_offset; return OPERATOR_CANCELLED; }
    view_zoom_apply(sc, data, mouse, centre);
    if confirm { OPERATOR_FINISHED } else { OPERATOR_RUNNING_MODAL }
}
pub fn view_zoom_exit() {}
pub fn view_zoom_cancel(sc: &mut ClipState, data: &ViewZoomData) {
    sc.zoom = data.start_zoom; sc.offset = data.start_offset;
}
pub fn view_zoom_in_exec(sc: &mut ClipState) -> i32 { sclip_zoom_set_factor_exec(sc, 1.2) }
pub fn view_zoom_out_exec(sc: &mut ClipState) -> i32 { sclip_zoom_set_factor_exec(sc, 1.0 / 1.2) }
pub fn view_zoom_in_invoke(sc: &mut ClipState) -> i32 { view_zoom_in_exec(sc) }
pub fn view_zoom_out_invoke(sc: &mut ClipState) -> i32 { view_zoom_out_exec(sc) }
pub fn view_zoom_ratio_exec(sc: &mut ClipState, ratio: f32) -> i32 {
    if ratio <= 0.0 { return OPERATOR_CANCELLED; }
    sclip_zoom_set_factor_exec(sc, ratio)
}

// --- View all / centre / selected ---
pub fn view_all_exec(sc: &mut ClipState, region: [f32; 2]) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    let fit = (region[0] / sc.clip_size[0].max(1.0)).min(region[1] / sc.clip_size[1].max(1.0));
    sc.zoom = fit.clamp(0.01, 100.0);
    sc.offset = [0.0, 0.0];
    OPERATOR_FINISHED
}
pub fn view_center_cursor_exec(sc: &mut ClipState) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    sc.offset = [-(sc.cursor[0] - 0.5) * sc.clip_size[0] * sc.zoom,
                 -(sc.cursor[1] - 0.5) * sc.clip_size[1] * sc.zoom];
    OPERATOR_FINISHED
}
pub fn view_selected_exec(
    sc: &mut ClipState, bounds: Option<([f32; 2], [f32; 2])>, region: [f32; 2], fit: bool,
) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    let Some((min, max)) = bounds else { return OPERATOR_CANCELLED };
    if fit {
        let size = [(max[0] - min[0]).max(1e-6) * sc.clip_size[0],
                    (max[1] - min[1]).max(1e-6) * sc.clip_size[1]];
        sc.zoom = (region[0] / size[0]).min(region[1] / size[1]).clamp(0.01, 100.0);
    }
    let centre = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    sc.offset = [-(centre[0] - 0.5) * sc.clip_size[0] * sc.zoom,
                 -(centre[1] - 0.5) * sc.clip_size[1] * sc.zoom];
    OPERATOR_FINISHED
}

// --- Change frame (scrub) ---
pub fn change_frame_poll(sc: &ClipState) -> bool { sc.clip_poll() }
pub fn frame_from_event(x: f32, region_width: f32, first: i32, last: i32) -> i32 {
    if region_width <= 0.0 { return first; }
    let t = (x / region_width).clamp(0.0, 1.0);
    first + (t * (last - first) as f32).round() as i32
}
pub fn change_frame_apply(sc: &mut ClipState, frame: i32) -> i32 {
    sc.scene_frame = frame.clamp(MINAFRAME, MAXFRAME);
    sc.scene_frame
}
pub fn change_frame_exec(sc: &mut ClipState, frame: i32) -> i32 {
    if !change_frame_poll(sc) { return OPERATOR_CANCELLED; }
    change_frame_apply(sc, frame);
    OPERATOR_FINISHED
}
pub fn change_frame_invoke(sc: &mut ClipState, x: f32, region_width: f32) -> i32 {
    if !change_frame_poll(sc) { return OPERATOR_CANCELLED; }
    let last = sc.frame_start + sc.frame_duration.max(1) - 1;
    change_frame_apply(sc, frame_from_event(x, region_width, sc.frame_start, last));
    OPERATOR_RUNNING_MODAL
}
pub fn change_frame_modal(sc: &mut ClipState, x: f32, region_width: f32, confirm: bool, cancel: bool) -> i32 {
    if cancel { return OPERATOR_CANCELLED; }
    let last = sc.frame_start + sc.frame_duration.max(1) - 1;
    change_frame_apply(sc, frame_from_event(x, region_width, sc.frame_start, last));
    if confirm { OPERATOR_FINISHED } else { OPERATOR_RUNNING_MODAL }
}

// --- Proxy rebuild planning ---
pub fn proxy_bitflag_to_array(build_size_flag: i32) -> Vec<i32> {
    [MCLIP_PROXY_SIZE_25, MCLIP_PROXY_SIZE_50, MCLIP_PROXY_SIZE_75, MCLIP_PROXY_SIZE_100,
     MCLIP_PROXY_UNDISTORTED_SIZE_25, MCLIP_PROXY_UNDISTORTED_SIZE_50,
     MCLIP_PROXY_UNDISTORTED_SIZE_75, MCLIP_PROXY_UNDISTORTED_SIZE_100]
        .into_iter().filter(|f| build_size_flag & f != 0).collect()
}
pub fn proxy_size_percent(flag: i32) -> i32 {
    match flag {
        MCLIP_PROXY_SIZE_25 | MCLIP_PROXY_UNDISTORTED_SIZE_25 => 25,
        MCLIP_PROXY_SIZE_50 | MCLIP_PROXY_UNDISTORTED_SIZE_50 => 50,
        MCLIP_PROXY_SIZE_75 | MCLIP_PROXY_UNDISTORTED_SIZE_75 => 75,
        MCLIP_PROXY_SIZE_100 | MCLIP_PROXY_UNDISTORTED_SIZE_100 => 100,
        _ => 0,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ProxyJobPlan { pub sizes: Vec<i32>, pub frames: Vec<i32>, pub undistorted: bool }
pub fn do_movie_proxy(sc: &ClipState) -> ProxyJobPlan {
    let sizes = proxy_bitflag_to_array(sc.build_size_flag);
    ProxyJobPlan {
        undistorted: sizes.iter().any(|f| *f >= MCLIP_PROXY_UNDISTORTED_SIZE_25),
        sizes,
        frames: (sc.frame_start..sc.frame_start + sc.frame_duration.max(1)).collect(),
    }
}
pub fn do_sequence_proxy(sc: &ClipState) -> ProxyJobPlan { do_movie_proxy(sc) }
pub fn clip_rebuild_proxy_exec(sc: &ClipState) -> Option<ProxyJobPlan> {
    if !sc.has_clip || sc.proxy_flag & MCLIP_USE_PROXY == 0 { return None; }
    Some(do_movie_proxy(sc))
}
pub fn proxy_startjob(sc: &ClipState) -> Option<ProxyJobPlan> { clip_rebuild_proxy_exec(sc) }
pub fn proxy_endjob() {}
pub fn proxy_freejob() {}

// --- Mode / NDOF / prefetch / misc ---
pub fn mode_set_exec(sc: &mut ClipState, mode: i16) -> i32 {
    if mode != SC_MODE_TRACKING && mode != SC_MODE_MASKEDIT { return OPERATOR_CANCELLED; }
    sc.mode = mode;
    OPERATOR_FINISHED
}
pub fn clip_view_ndof_invoke(sc: &mut ClipState, pan: [f32; 2], zoom_delta: f32) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    sc.offset[0] += pan[0]; sc.offset[1] += pan[1];
    sclip_zoom_set_factor(sc, (1.0 + zoom_delta).max(0.01));
    OPERATOR_FINISHED
}
pub fn clip_prefetch_invoke(sc: &ClipState) -> i32 {
    if sc.has_clip { OPERATOR_RUNNING_MODAL } else { OPERATOR_CANCELLED }
}
pub fn clip_prefetch_modal(done: bool, cancel: bool) -> i32 {
    if cancel { OPERATOR_CANCELLED } else if done { OPERATOR_FINISHED } else { OPERATOR_RUNNING_MODAL }
}
pub fn clip_set_scene_frames_exec(sc: &ClipState) -> Option<(i32, i32)> {
    if !sc.has_clip { return None; }
    Some((sc.frame_start, sc.frame_start + sc.frame_duration.max(1) - 1))
}
pub fn clip_set_2d_cursor_exec(sc: &mut ClipState, pos: [f32; 2]) -> i32 {
    if !sc.clip_poll() { return OPERATOR_CANCELLED; }
    sc.cursor = pos;
    OPERATOR_FINISHED
}
pub fn clip_set_2d_cursor_invoke(sc: &mut ClipState, pos: [f32; 2]) -> i32 {
    clip_set_2d_cursor_exec(sc, pos)
}
pub fn lock_selection_toggle_exec(sc: &mut ClipState) -> i32 {
    sc.space_flag ^= SC_LOCK_SELECTION;
    OPERATOR_FINISHED
}

// --- Operator & macro tables ---
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub flag: i32,
    pub poll: &'static str, pub exec_fn: &'static str, pub invoke_fn: Option<&'static str>,
}
const fn op(idname: &'static str, name: &'static str, flag: i32, exec_fn: &'static str, invoke_fn: Option<&'static str>) -> OperatorDef {
    OperatorDef { idname, name, flag, poll: "ED_space_clip_view_clip_poll", exec_fn, invoke_fn }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("CLIP_OT_open", "Open Clip", OPTYPE_REGISTER | OPTYPE_UNDO, "open_exec", Some("open_invoke")),
    op("CLIP_OT_reload", "Reload Clip", OPTYPE_REGISTER | OPTYPE_UNDO, "reload_exec", None),
    op("CLIP_OT_view_pan", "Pan View", OPTYPE_REGISTER | OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY, "view_pan_exec", Some("view_pan_invoke")),
    op("CLIP_OT_view_zoom", "Zoom View", OPTYPE_REGISTER | OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY, "view_zoom_exec", Some("view_zoom_invoke")),
    op("CLIP_OT_view_zoom_in", "Zoom In", OPTYPE_REGISTER, "view_zoom_in_exec", Some("view_zoom_in_invoke")),
    op("CLIP_OT_view_zoom_out", "Zoom Out", OPTYPE_REGISTER, "view_zoom_out_exec", Some("view_zoom_out_invoke")),
    op("CLIP_OT_view_zoom_ratio", "Zoom Ratio", OPTYPE_REGISTER, "view_zoom_ratio_exec", None),
    op("CLIP_OT_view_all", "View All", OPTYPE_REGISTER, "view_all_exec", None),
    op("CLIP_OT_view_center_cursor", "Center View to Cursor", OPTYPE_REGISTER, "view_center_cursor_exec", None),
    op("CLIP_OT_view_selected", "View Selected", OPTYPE_REGISTER, "view_selected_exec", None),
    op("CLIP_OT_change_frame", "Change Frame", OPTYPE_REGISTER | OPTYPE_BLOCKING, "change_frame_exec", Some("change_frame_invoke")),
    op("CLIP_OT_rebuild_proxy", "Rebuild Proxy", OPTYPE_REGISTER, "clip_rebuild_proxy_exec", None),
    op("CLIP_OT_mode_set", "Set Mode", OPTYPE_REGISTER | OPTYPE_UNDO, "mode_set_exec", None),
    op("CLIP_OT_view_ndof", "NDOF View", OPTYPE_REGISTER | OPTYPE_BLOCKING, "clip_view_ndof_invoke", Some("clip_view_ndof_invoke")),
    op("CLIP_OT_prefetch", "Prefetch Frames", OPTYPE_REGISTER, "clip_prefetch_invoke", Some("clip_prefetch_invoke")),
    op("CLIP_OT_set_scene_frames", "Set Scene Frames", OPTYPE_REGISTER | OPTYPE_UNDO, "clip_set_scene_frames_exec", None),
    op("CLIP_OT_cursor_set", "Set 2D Cursor", OPTYPE_REGISTER | OPTYPE_UNDO, "clip_set_2d_cursor_exec", Some("clip_set_2d_cursor_invoke")),
    op("CLIP_OT_lock_selection_toggle", "Lock Selection", OPTYPE_REGISTER, "lock_selection_toggle_exec", None),
];
/// `ED_operatormacros_clip`
pub const OPERATOR_MACROS: &[(&str, &[&str])] = &[
    ("CLIP_OT_add_marker", &["CLIP_OT_add_marker_at_click", "TRANSFORM_OT_translate"]),
    ("CLIP_OT_add_marker_move", &["CLIP_OT_add_marker_at_click", "TRANSFORM_OT_translate"]),
    ("CLIP_OT_add_marker_slide", &["CLIP_OT_add_marker_at_click", "CLIP_OT_slide_marker"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> ClipState { let mut s = ClipState::default(); s.has_clip = true; s }
    #[test] fn open_and_zoom() {
        let mut sc = ClipState::default();
        assert_eq!(open_exec(&mut sc, &OpenData { filepath: "a.txt".into(), ..Default::default() }), OPERATOR_CANCELLED);
        assert_eq!(open_exec(&mut sc, &OpenData { filepath: "a.mp4".into(), ..Default::default() }), OPERATOR_FINISHED);
        assert_eq!(view_zoom_in_exec(&mut sc), OPERATOR_FINISHED);
        assert!((sc.zoom - 1.2).abs() < 1e-6);
        assert_eq!(view_all_exec(&mut sc, [960.0, 540.0]), OPERATOR_FINISHED);
        assert!((sc.zoom - 0.5).abs() < 1e-6);
    }
    #[test] fn pan_frame_proxy() {
        let mut sc = state();
        let data = view_pan_init(&sc, [0.0, 0.0]);
        assert_eq!(view_pan_modal(&mut sc, &data, [10.0, -5.0], true, false), OPERATOR_FINISHED);
        assert_eq!(sc.offset, [10.0, -5.0]);
        assert_eq!(frame_from_event(50.0, 100.0, 1, 101), 51);
        sc.proxy_flag = MCLIP_USE_PROXY;
        sc.build_size_flag = MCLIP_PROXY_SIZE_25 | MCLIP_PROXY_SIZE_50;
        let plan = clip_rebuild_proxy_exec(&sc).unwrap();
        assert_eq!(plan.sizes.len(), 2);
        assert_eq!(proxy_size_percent(MCLIP_PROXY_SIZE_50), 50);
        assert_eq!(OPERATORS.len(), 18);
    }
}
