//! Clip editor core: polls, size/zoom/aspect, frame mapping, selection,
//! stabilisation transforms, prefetch job planning.
//! Original: `source/blender/editors/space_clip/clip_editor.cc` (1214 lines).
//! STATUS: written-partial — omitted: ImBuf/movie decoding, threaded
//! prefetch execution, depsgraph updates. Pure logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_editor.cc";
pub const ORIGINAL_LINES: u32 = 1214;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_movieclip_types.h, DNA_tracking_types.h.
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
pub const SC_SHOW_GRAPH_FRAMES: i32 = 1 << 14;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: i32 = 1 << 15;
pub const SC_SHOW_GRAPH_SEL_ONLY: i32 = 1 << 19;
pub const SC_SHOW_GRAPH_HIDDEN: i32 = 1 << 20;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: i32 = 1 << 21;
pub const SC_SHOW_METADATA: i32 = 1 << 22;
pub const SC_MODE_TRACKING: i16 = 0;
pub const SC_MODE_MASKEDIT: i16 = 3;
pub const SC_VIEW_CLIP: i16 = 0;
pub const SC_VIEW_GRAPH: i16 = 1;
pub const SC_VIEW_DOPESHEET: i16 = 2;
pub const MCLIP_SRC_SEQUENCE: i32 = 1;
pub const MCLIP_SRC_MOVIE: i32 = 2;
pub const MCLIP_USE_PROXY: i32 = 1 << 0;
pub const MCLIP_PROXY_RENDER_SIZE_FULL: i32 = 0;
pub const MCLIP_PROXY_RENDER_UNDISTORT: i32 = 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const PLANE_TRACK_SELECT: i32 = 1 << 0;
pub const PLANE_TRACK_HIDDEN: i32 = 1 << 1;
pub const IMG_SIZE_FALLBACK: i32 = 256;
pub const SEL_SELECT: i32 = 1;
pub const SEL_DESELECT: i32 = 2;
pub const SEL_TOGGLE: i32 = 3;
pub const SEL_INVERT: i32 = 4;

#[derive(Clone, Debug)]
pub struct SpaceClip {
    pub mode: i16, pub view: i16, pub flag: i32, pub show_overlays: bool,
    pub has_clip: bool, pub has_mask: bool, pub mask_visible_splines: bool,
    pub zoom: f32, pub offset: [f32; 2], pub cursor: [f32; 2],
    pub clip_size: [i32; 2], pub aspx: f32, pub aspy: f32,
    pub user_frame: i32, // clip user current frame
}
impl Default for SpaceClip {
    fn default() -> Self {
        Self { mode: SC_MODE_TRACKING, view: SC_VIEW_CLIP,
               flag: SC_SHOW_MARKER_PATTERN | SC_SHOW_TRACK_PATH | SC_SHOW_GRAPH_TRACKS_MOTION | SC_SHOW_GRAPH_FRAMES | SC_SHOW_ANNOTATION,
               show_overlays: true, has_clip: false, has_mask: false, mask_visible_splines: false,
               zoom: 1.0, offset: [0.0, 0.0], cursor: [0.5, 0.5],
               clip_size: [0, 0], aspx: 1.0, aspy: 1.0, user_frame: 1 }
    }
}

// --- Polls ---
pub fn ed_space_clip_poll(sc: Option<&SpaceClip>) -> bool { sc.is_some() }
pub fn ed_space_clip_view_clip_poll(sc: &SpaceClip) -> bool { sc.view == SC_VIEW_CLIP }
pub fn ed_space_clip_view_clip_with_region_poll(sc: &SpaceClip, has_region: bool) -> bool {
    ed_space_clip_view_clip_poll(sc) && has_region
}
pub fn ed_space_clip_tracking_poll(sc: &SpaceClip) -> bool {
    sc.has_clip && sc.mode == SC_MODE_TRACKING && sc.view == SC_VIEW_CLIP
}
pub fn ed_space_clip_maskedit_poll(sc: &SpaceClip) -> bool {
    sc.mode == SC_MODE_MASKEDIT && sc.view == SC_VIEW_CLIP
}
pub fn ed_space_clip_maskedit_visible_splines_poll(sc: &SpaceClip) -> bool {
    ed_space_clip_maskedit_poll(sc) && sc.mask_visible_splines
}
pub fn ed_space_clip_maskedit_mask_poll(sc: &SpaceClip) -> bool {
    ed_space_clip_maskedit_poll(sc) && sc.has_mask
}
pub fn ed_space_clip_maskedit_mask_visible_splines_poll(sc: &SpaceClip) -> bool {
    ed_space_clip_maskedit_mask_poll(sc) && sc.mask_visible_splines
}
pub fn ed_space_clip_check_show_trackedit(sc: &SpaceClip) -> bool {
    sc.mode == SC_MODE_TRACKING && sc.show_overlays
}
pub fn ed_space_clip_check_show_maskedit(sc: &SpaceClip) -> bool {
    sc.mode == SC_MODE_MASKEDIT && sc.show_overlays
}

// --- Size / zoom / aspect ---
pub fn ed_space_clip_get_size(sc: &SpaceClip) -> [i32; 2] {
    if sc.clip_size[0] > 0 && sc.clip_size[1] > 0 { sc.clip_size }
    else { [IMG_SIZE_FALLBACK, IMG_SIZE_FALLBACK] }
}
pub fn ed_space_clip_get_size_fl(sc: &SpaceClip) -> [f32; 2] {
    let s = ed_space_clip_get_size(sc); [s[0] as f32, s[1] as f32]
}
pub fn ed_space_clip_get_zoom(sc: &SpaceClip, region_w: f32, region_h: f32) -> f32 {
    // Zoom relative to fitting the clip height in the region.
    let size = ed_space_clip_get_size_fl(sc);
    let fit = (region_w / size[0]).min(region_h / size[1]);
    if fit <= 0.0 { sc.zoom } else { sc.zoom / fit.max(f32::EPSILON) * fit }
}
pub fn ed_space_clip_get_aspect(sc: &SpaceClip) -> f32 {
    if sc.aspy == 0.0 { 1.0 } else { sc.aspx / sc.aspy }
}
pub fn ed_space_clip_get_aspect_dimension_aware(sc: &SpaceClip) -> f32 {
    let size = ed_space_clip_get_size_fl(sc);
    (size[0] * sc.aspx) / (size[1] * sc.aspy).max(f32::EPSILON)
}

// --- Frame mapping ---
#[derive(Clone, Copy, Debug)]
pub struct ClipUser { pub frame_current: i32, pub render_size: i32, pub render_flag: i32 }
pub fn ed_space_clip_get_clip_frame_number(
    scene_frame: i32, clip_frame_start: i32, clip_frame_offset: i32, scene_frame_start: i32,
) -> i32 {
    scene_frame - scene_frame_start + clip_frame_start + clip_frame_offset
}
pub fn ed_clip_update_frame(user: &mut ClipUser, scene_frame: i32, clip_start: i32, offset: i32, scene_start: i32) -> i32 {
    user.frame_current = ed_space_clip_get_clip_frame_number(scene_frame, clip_start, offset, scene_start);
    user.frame_current
}

// --- Coordinate transforms ---
pub fn ed_space_clip_get_position(sc: &SpaceClip, region: [f32; 2], mouse: [f32; 2]) -> [f32; 2] {
    let size = ed_space_clip_get_size_fl(sc);
    let zoom = sc.zoom.max(f32::EPSILON);
    [
        (mouse[0] - region[0] * 0.5 - sc.offset[0]) / (size[0] * zoom) + 0.5,
        (mouse[1] - region[1] * 0.5 - sc.offset[1]) / (size[1] * zoom) + 0.5,
    ]
}
pub fn ed_clip_mouse_pos(sc: &SpaceClip, region: [f32; 2], mouse: [f32; 2]) -> [f32; 2] {
    ed_space_clip_get_position(sc, region, mouse)
}
/// Undistorted position: radial model stand-in (k1 only); identity when k1=0.
pub fn ed_clip_point_undistorted_pos(pos: [f32; 2], k1: f32) -> [f32; 2] {
    let d = [pos[0] - 0.5, pos[1] - 0.5];
    let r2 = d[0] * d[0] + d[1] * d[1];
    let s = 1.0 + k1 * r2;
    [0.5 + d[0] * s, 0.5 + d[1] * s]
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Stabilization { pub translation: [f32; 2], pub scale: f32, pub rotation: f32 }
pub fn ed_clip_point_stable_pos(pos: [f32; 2], stab: &Stabilization) -> [f32; 2] {
    let scale = if stab.scale == 0.0 { 1.0 } else { stab.scale };
    let (sin, cos) = stab.rotation.sin_cos();
    let d = [(pos[0] - 0.5) * scale, (pos[1] - 0.5) * scale];
    [0.5 + d[0] * cos - d[1] * sin + stab.translation[0],
     0.5 + d[0] * sin + d[1] * cos + stab.translation[1]]
}
pub fn ed_clip_point_stable_pos_reverse(pos: [f32; 2], stab: &Stabilization) -> [f32; 2] {
    let scale = if stab.scale == 0.0 { 1.0 } else { stab.scale };
    let inv = Stabilization { translation: [-stab.translation[0], -stab.translation[1]],
                              scale: 1.0 / scale, rotation: -stab.rotation };
    // Apply inverse rotation/scale about centre after removing translation.
    let shifted = [pos[0] + inv.translation[0], pos[1] + inv.translation[1]];
    ed_clip_point_stable_pos(shifted, &Stabilization { translation: [0.0, 0.0], ..inv })
}

/// Colour sample plan: returns normalised coords to sample, clamped.
pub fn ed_space_clip_color_sample(sc: &SpaceClip, region: [f32; 2], mouse: [f32; 2]) -> Option<[f32; 2]> {
    if !sc.has_clip { return None; }
    let p = ed_space_clip_get_position(sc, region, mouse);
    if (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1]) { Some(p) } else { None }
}

// --- Selection ---
#[derive(Clone, Debug)]
pub struct TrackSel { pub flag: i32 }
pub fn apply_select_action(flag: &mut i32, bit: i32, action: i32) {
    match action {
        SEL_SELECT => *flag |= bit,
        SEL_DESELECT => *flag &= !bit,
        SEL_TOGGLE => *flag ^= bit,
        SEL_INVERT => *flag ^= bit,
        _ => {}
    }
}
pub fn ed_clip_select_all(tracks: &mut [TrackSel], plane_flags: &mut [i32], action: i32) {
    for t in tracks.iter_mut() {
        if t.flag & TRACK_HIDDEN == 0 { apply_select_action(&mut t.flag, TRACK_SELECT, action); }
    }
    for f in plane_flags.iter_mut() {
        if *f & PLANE_TRACK_HIDDEN == 0 { apply_select_action(f, PLANE_TRACK_SELECT, action); }
    }
}
pub fn ed_clip_view_selection(tracks: &[TrackSel]) -> bool {
    tracks.iter().any(|t| t.flag & TRACK_SELECT != 0 && t.flag & TRACK_HIDDEN == 0)
}

pub fn ed_space_clip_set_clip(sc: &mut SpaceClip, size: [i32; 2]) {
    sc.has_clip = true; sc.clip_size = size;
}
pub fn ed_space_clip_set_mask(sc: &mut SpaceClip, visible_splines: bool) {
    sc.has_mask = true; sc.mask_visible_splines = visible_splines;
}

// --- Prefetch planning ---
#[derive(Clone, Debug)]
pub struct PrefetchPlan {
    pub frames: Vec<i32>, pub direction: i32,
}
pub fn prefetch_get_content_start(clip_start: i32, _offset: i32) -> i32 { clip_start }
pub fn prefetch_get_final_frame(clip_start: i32, duration: i32) -> i32 {
    clip_start + duration.max(1) - 1
}
pub fn check_prefetch_break(cancelled: bool, clip_changed: bool) -> bool { cancelled || clip_changed }
pub fn prefetch_check_early_out(cached_count: usize, cache_limit: usize) -> bool {
    cache_limit > 0 && cached_count >= cache_limit
}
/// Next uncached frame walking from `current` in `direction`, wrapping once.
pub fn prefetch_find_uncached_frame(
    current: i32, direction: i32, first: i32, last: i32, is_cached: impl Fn(i32) -> bool,
) -> Option<i32> {
    if first > last { return None; }
    let dir = if direction < 0 { -1 } else { 1 };
    let mut f = current.clamp(first, last);
    for _ in 0..=(last - first) {
        if !is_cached(f) { return Some(f); }
        f += dir;
        if f > last { f = first; }
        if f < first { f = last; }
    }
    None
}
pub fn do_prefetch_movie(current: i32, direction: i32, first: i32, last: i32, cached: &[i32], limit: usize) -> PrefetchPlan {
    let mut frames = Vec::new();
    let mut cached_set: Vec<i32> = cached.to_vec();
    while frames.len() < limit {
        match prefetch_find_uncached_frame(current, direction, first, last, |f| cached_set.contains(&f)) {
            Some(f) => { frames.push(f); cached_set.push(f); }
            None => break,
        }
    }
    PrefetchPlan { frames, direction }
}
pub fn clip_start_prefetch_job(sc: &SpaceClip, first: i32, last: i32, cached: &[i32]) -> Option<PrefetchPlan> {
    if !sc.has_clip { return None; }
    Some(do_prefetch_movie(sc.user_frame, 1, first, last, cached, 32))
}

// --- View lock state ---
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewLockState { pub offset: [f32; 2], pub zoom: f32, pub cursor: [f32; 2] }
pub fn ed_clip_view_lock_state_store(sc: &SpaceClip) -> ViewLockState {
    ViewLockState { offset: sc.offset, zoom: sc.zoom, cursor: sc.cursor }
}
pub fn ed_clip_view_lock_state_restore_no_jump(sc: &mut SpaceClip, state: &ViewLockState) {
    sc.offset = state.offset; sc.zoom = state.zoom; sc.cursor = state.cursor;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn polls_and_size() {
        let mut sc = SpaceClip::default();
        assert!(!ed_space_clip_tracking_poll(&sc));
        ed_space_clip_set_clip(&mut sc, [1920, 1080]);
        assert!(ed_space_clip_tracking_poll(&sc));
        assert_eq!(ed_space_clip_get_size(&sc), [1920, 1080]);
        assert!((ed_space_clip_get_aspect_dimension_aware(&sc) - 1920.0 / 1080.0).abs() < 1e-5);
    }
    #[test] fn frame_and_stable_roundtrip() {
        assert_eq!(ed_space_clip_get_clip_frame_number(10, 1, 2, 1), 12);
        let stab = Stabilization { translation: [0.01, -0.02], scale: 1.1, rotation: 0.05 };
        let p = [0.6, 0.4];
        let back = ed_clip_point_stable_pos_reverse(ed_clip_point_stable_pos(p, &stab), &stab);
        assert!((back[0] - p[0]).abs() < 1e-5 && (back[1] - p[1]).abs() < 1e-5);
    }
    #[test] fn prefetch_and_select() {
        assert_eq!(prefetch_find_uncached_frame(5, 1, 1, 10, |f| f == 5 || f == 6), Some(7));
        let mut tracks = vec![TrackSel { flag: 0 }, TrackSel { flag: TRACK_HIDDEN }];
        ed_clip_select_all(&mut tracks, &mut [], SEL_SELECT);
        assert!(ed_clip_view_selection(&tracks));
        assert_eq!(tracks[1].flag & TRACK_SELECT, 0);
    }
}
