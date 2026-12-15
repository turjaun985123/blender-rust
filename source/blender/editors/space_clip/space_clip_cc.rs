//! Rust port of `source/blender/editors/space_clip/space_clip.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/space_clip.cc";
pub const ORIGINAL_LINES: u32 = 1342;
pub const STATUS: &str = "written-partial: GPU drawing, gizmo and scopes rendering external; space lifecycle, regions, listener, drop, keymap/operator registration and draw-plans ported";

// DNA_space_enums.h, verified.
pub const SC_SHOW_OVERLAYS: i32 = 1 << 0;
pub const SC_SHOW_CURSOR: i32 = 1 << 1;
pub const SC_SHOW_MARKER_PATTERN: i32 = 1 << 0;
pub const SC_SHOW_MARKER_SEARCH: i32 = 1 << 1;
pub const SC_LOCK_SELECTION: i32 = 1 << 2;
pub const SC_SHOW_TINY_MARKER: i32 = 1 << 3;
pub const SC_SHOW_TRACK_PATH: i32 = 1 << 4;
pub const SC_SHOW_BUNDLES: i32 = 1 << 5;
pub const SC_MUTE_FOOTAGE: i32 = 1 << 6;
pub const SC_HIDE_DISABLED: i32 = 1 << 7;
pub const SC_SHOW_NAMES: i32 = 1 << 8;
pub const SC_SHOW_GRID: i32 = 1 << 9;
pub const SC_SHOW_STABLE: i32 = 1 << 10;
pub const SC_MANUAL_CALIBRATION: i32 = 1 << 11;
pub const SC_SHOW_ANNOTATION: i32 = 1 << 12;
pub const SC_SHOW_FILTERS: i32 = 1 << 13;
pub const SC_SHOW_GRAPH_FRAMES: i32 = 1 << 14;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: i32 = 1 << 15;
pub const SC_LOCK_TIMECURSOR: i32 = 1 << 17;
pub const SC_SHOW_SECONDS: i32 = 1 << 18;
pub const SC_SHOW_GRAPH_SEL_ONLY: i32 = 1 << 19;
pub const SC_SHOW_GRAPH_HIDDEN: i32 = 1 << 20;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: i32 = 1 << 21;
pub const SC_SHOW_METADATA: i32 = 1 << 22;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipMode { Tracking = 0, MaskEdit = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipView { Clip = 0, Graph = 1, Dopesheet = 2 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GpencilSource { Clip = 0, Track = 1 }
#[derive(Clone, Debug)]
pub struct SpaceClip { pub xof: f32, pub yof: f32, pub xlockof: f32, pub ylockof: f32,
    pub zoom: f32, pub clip: Option<String>, pub flag: i32, pub overlay_flag: i32,
    pub mode: ClipMode, pub view: ClipView, pub path_length: i32,
    pub loc: [f32; 2], pub scale: f32, pub angle: f32, pub postproc_flag: i32,
    pub gpencil_src: GpencilSource, pub cursor: [f32; 2], pub user_frame: i32,
    pub scopes_dirty: bool }
impl Default for SpaceClip { fn default() -> Self { Self {
    xof: 0.0, yof: 0.0, xlockof: 0.0, ylockof: 0.0, zoom: 1.0, clip: None,
    flag: SC_SHOW_MARKER_PATTERN | SC_SHOW_TRACK_PATH | SC_SHOW_GRAPH_TRACKS_MOTION
        | SC_SHOW_GRAPH_FRAMES | SC_SHOW_ANNOTATION,
    overlay_flag: SC_SHOW_OVERLAYS | SC_SHOW_CURSOR, mode: ClipMode::Tracking,
    view: ClipView::Clip, path_length: 20, loc: [0.0, 0.0], scale: 0.0, angle: 0.0,
    postproc_flag: 0, gpencil_src: GpencilSource::Clip, cursor: [0.0, 0.0],
    user_frame: 1, scopes_dirty: true } } }
pub fn clip_create() -> SpaceClip { SpaceClip::default() }
pub fn clip_duplicate(sc: &SpaceClip) -> SpaceClip { sc.clone() }
pub fn clip_free(sc: &mut SpaceClip) { *sc = SpaceClip::default(); }
/// Init resets view transform but keeps the clip and mode.
pub fn clip_init(sc: &mut SpaceClip) { sc.xof = 0.0; sc.yof = 0.0; sc.zoom = 1.0; sc.scopes_dirty = true; }
pub fn clip_scopes_tag_refresh(sc: &mut SpaceClip) { sc.scopes_dirty = true; }
pub fn clip_scopes_check_gpencil_change(sc: &mut SpaceClip, gpencil_changed: bool) {
    if gpencil_changed && sc.gpencil_src == GpencilSource::Clip { sc.scopes_dirty = true; } }
/// Locked time cursor follows the scene frame.
pub fn clip_area_sync_frame_from_scene(sc: &mut SpaceClip, scene_frame: i32) {
    if sc.flag & SC_LOCK_TIMECURSOR != 0 { sc.user_frame = scene_frame; } }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegionKind { Main, Header, Tools, Properties, Preview, Channels }
pub const REGIONS: &[RegionKind] = &[RegionKind::Main, RegionKind::Header, RegionKind::Tools,
    RegionKind::Properties, RegionKind::Preview, RegionKind::Channels];
pub fn clip_main_region_poll(sc: &SpaceClip) -> bool { sc.clip.is_some() }
pub fn clip_preview_region_poll(sc: &SpaceClip) -> bool {
    sc.clip.is_some() && sc.mode == ClipMode::Tracking }
pub fn clip_channels_region_poll(sc: &SpaceClip) -> bool { sc.view == ClipView::Dopesheet }
pub fn clip_tools_region_poll(_sc: &SpaceClip) -> bool { true }
pub fn clip_properties_region_poll(_sc: &SpaceClip) -> bool { true }
/// Draw-plan for the main region: what layers a renderer must paint.
#[derive(Clone, Debug, PartialEq)]
pub struct MainDrawPlan { pub footage: bool, pub marker_pattern: bool, pub marker_search: bool,
    pub track_path: bool, pub bundles: bool, pub names: bool, pub grid: bool,
    pub annotation: bool, pub cursor: bool, pub metadata: bool, pub stabilized: bool }
pub fn clip_main_region_draw(sc: &SpaceClip) -> MainDrawPlan {
    let f = sc.flag;
    MainDrawPlan { footage: f & SC_MUTE_FOOTAGE == 0 && sc.clip.is_some(),
        marker_pattern: f & SC_SHOW_MARKER_PATTERN != 0,
        marker_search: f & SC_SHOW_MARKER_SEARCH != 0,
        track_path: f & SC_SHOW_TRACK_PATH != 0, bundles: f & SC_SHOW_BUNDLES != 0,
        names: f & SC_SHOW_NAMES != 0, grid: f & SC_SHOW_GRID != 0,
        annotation: f & SC_SHOW_ANNOTATION != 0,
        cursor: sc.overlay_flag & SC_SHOW_OVERLAYS != 0 && sc.overlay_flag & SC_SHOW_CURSOR != 0,
        metadata: f & SC_SHOW_METADATA != 0, stabilized: f & SC_SHOW_STABLE != 0 }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Notifier { MovieClipEdited, MovieClipNew, SceneFrame, Gpencil, SpaceChanged }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ListenerAction { pub tag_redraw: bool, pub tag_refresh: bool, pub sync_frame: bool }
pub fn clip_listener(sc: &mut SpaceClip, note: Notifier, scene_frame: i32) -> ListenerAction {
    match note {
        Notifier::MovieClipEdited | Notifier::MovieClipNew => {
            clip_scopes_tag_refresh(sc);
            ListenerAction { tag_redraw: true, tag_refresh: true, sync_frame: false } }
        Notifier::SceneFrame => { clip_area_sync_frame_from_scene(sc, scene_frame);
            ListenerAction { tag_redraw: true, tag_refresh: false, sync_frame: true } }
        Notifier::Gpencil => { clip_scopes_check_gpencil_change(sc, true);
            ListenerAction { tag_redraw: true, tag_refresh: true, sync_frame: false } }
        Notifier::SpaceChanged => ListenerAction { tag_redraw: true, ..Default::default() },
    }
}
pub fn clip_refresh(sc: &mut SpaceClip) { sc.scopes_dirty = false; }
/// View2D setup: fit clip of given pixel size into region at current zoom.
pub fn movieclip_main_area_set_view2d(sc: &SpaceClip, region: [f32; 2], clip_px: [f32; 2])
    -> ([f32; 2], [f32; 2]) {
    let aspect = if clip_px[1] > 0.0 { clip_px[0] / clip_px[1] } else { 1.0 };
    let half_w = 0.5 * aspect / sc.zoom.max(0.01);
    let half_h = 0.5 / sc.zoom.max(0.01);
    let _ = region;
    ([sc.xof - half_w, sc.yof - half_h], [sc.xof + half_w, sc.yof + half_h])
}
/// Drop: movie clips (and images, converted) can be dropped on the editor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropKind { MovieClip, Image, Other }
pub fn clip_drop_poll(kind: DropKind) -> bool { kind != DropKind::Other }
pub fn clip_drop_copy(sc: &mut SpaceClip, kind: DropKind, name: &str) -> bool {
    if !clip_drop_poll(kind) { return false; }
    sc.clip = Some(name.to_string()); sc.scopes_dirty = true; true
}
pub const DROPBOXES: &[&str] = &["CLIP_OT_open", "CLIP_OT_drop"];
pub const GIZMO_GROUP: &str = "CLIP_GGT_navigate";
/// Operator types registered by clip_operatortypes (tracking/mask/clip ops).
pub const OPERATOR_TYPES: &[&str] = &[
 "CLIP_OT_open","CLIP_OT_reload","CLIP_OT_add_marker","CLIP_OT_delete_track",
 "CLIP_OT_slide_marker","CLIP_OT_detect_features","CLIP_OT_track_markers",
 "CLIP_OT_solve_camera","CLIP_OT_select","CLIP_OT_select_box","CLIP_OT_view_all",
 "CLIP_OT_view_zoom","CLIP_OT_mode_set","CLIP_OT_set_scene_frames"];
pub fn clip_operatortypes() -> &'static [&'static str] { OPERATOR_TYPES }
pub const KEYMAP_ITEMS: &[(&str, &str)] = &[("A","CLIP_OT_select_all"),
    ("B","CLIP_OT_select_box"),("C","CLIP_OT_select_circle"),("X","CLIP_OT_delete_track"),
    ("G","CLIP_OT_slide_marker"),("Home","CLIP_OT_view_all")];
pub fn clip_keymap() -> &'static [(&'static str, &'static str)] { KEYMAP_ITEMS }
/// ID remap / foreach: the space references at most one clip.
pub fn clip_id_remap(sc: &mut SpaceClip, old: &str, new: Option<&str>) {
    if sc.clip.as_deref() == Some(old) { sc.clip = new.map(|s| s.to_string()); } }
pub fn clip_foreach_id(sc: &SpaceClip) -> Vec<String> { sc.clip.iter().cloned().collect() }
/// Blend write/read round-trip data (runtime fields excluded).
#[derive(Clone, Debug, PartialEq)]
pub struct ClipBlendData { pub flag: i32, pub mode: i32, pub view: i32, pub zoom: f32,
    pub path_length: i32, pub clip: Option<String> }
pub fn clip_space_blend_write(sc: &SpaceClip) -> ClipBlendData { ClipBlendData {
    flag: sc.flag, mode: sc.mode as i32, view: sc.view as i32, zoom: sc.zoom,
    path_length: sc.path_length, clip: sc.clip.clone() } }
pub fn clip_space_blend_read_data(data: &ClipBlendData) -> SpaceClip {
    let mut sc = SpaceClip::default();
    sc.flag = data.flag; sc.zoom = data.zoom; sc.path_length = data.path_length;
    sc.clip = data.clip.clone();
    sc.mode = if data.mode == 3 { ClipMode::MaskEdit } else { ClipMode::Tracking };
    sc.view = match data.view { 1 => ClipView::Graph, 2 => ClipView::Dopesheet, _ => ClipView::Clip };
    sc
}
pub fn ed_spacetype_clip() -> (&'static str, &'static [RegionKind]) { ("Clip", REGIONS) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_and_draw_plan() {
        let mut sc = clip_create();
        assert_eq!(sc.zoom, 1.0); assert_eq!(sc.path_length, 20);
        assert!(!clip_main_region_draw(&sc).footage);
        assert!(clip_drop_copy(&mut sc, DropKind::MovieClip, "shot.mov"));
        let plan = clip_main_region_draw(&sc);
        assert!(plan.footage && plan.marker_pattern && plan.track_path && plan.cursor);
        sc.flag |= SC_LOCK_TIMECURSOR;
        clip_listener(&mut sc, Notifier::SceneFrame, 42);
        assert_eq!(sc.user_frame, 42);
        let rt = clip_space_blend_read_data(&clip_space_blend_write(&sc));
        assert_eq!(rt.clip.as_deref(), Some("shot.mov"));
        clip_id_remap(&mut sc, "shot.mov", None);
        assert!(clip_foreach_id(&sc).is_empty());
    }
}
