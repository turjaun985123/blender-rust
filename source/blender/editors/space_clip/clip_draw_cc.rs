//! Clip main-view drawing: footage, markers, paths, plane tracks,
//! bundles, distortion grid, cache/notes, grease pencil overlay.
//! Original: `source/blender/editors/space_clip/clip_draw.cc` (2046 lines).
//! STATUS: written-partial — omitted: GPU texture/imm drawing, font
//! rendering, ImBuf display transforms. Draw-plan computed from stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_draw.cc";
pub const ORIGINAL_LINES: u32 = 2046;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_tracking_types.h, DNA_movieclip_types.h.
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
pub const SC_SHOW_METADATA: i32 = 1 << 22;
pub const SC_MODE_MASKEDIT: i16 = 3;
pub const SC_GPENCIL_SRC_TRACK: i16 = 1;
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_CUSTOMCOLOR: i32 = 1 << 7;
pub const PLANE_MARKER_TRACKED: i32 = 1 << 1;
pub const PLANE_TRACK_HIDDEN: i32 = 1 << 1;
pub const MCLIP_USE_PROXY: i32 = 1 << 0;
pub const MCLIP_PROXY_RENDER_SIZE_FULL: i32 = 0;
pub const MCLIP_PROXY_RENDER_SIZE_100: i32 = 4;
pub const MCLIP_PROXY_RENDER_UNDISTORT: i32 = 1;
pub const MAX_STATIC_PATH: usize = 1024;

#[derive(Clone, Debug)]
pub struct Marker {
    pub frame: i32, pub pos: [f32; 2], pub flag: i32,
    pub pattern_corners: [[f32; 2]; 4], pub search_min: [f32; 2], pub search_max: [f32; 2],
    pub bundle_pos: Option<[f32; 2]>,
}
impl Marker {
    pub fn enabled(&self) -> bool { self.flag & MARKER_DISABLED == 0 }
    pub fn keyframed(&self) -> bool { self.flag & MARKER_TRACKED == 0 }
}
#[derive(Clone, Debug)]
pub struct Track {
    pub name: String, pub flag: i32, pub color: [f32; 3], pub markers: Vec<Marker>,
    pub offset: [f32; 2], pub path_length: i32,
}
impl Track {
    pub fn selected(&self) -> bool { self.flag & TRACK_SELECT != 0 }
    pub fn hidden(&self) -> bool { self.flag & TRACK_HIDDEN != 0 }
    pub fn locked(&self) -> bool { self.flag & TRACK_LOCKED != 0 }
    pub fn marker_at(&self, frame: i32) -> Option<&Marker> { self.markers.iter().find(|m| m.frame == frame) }
    pub fn markers_nr(&self) -> usize { self.markers.len() }
}
#[derive(Clone, Debug)]
pub struct PlaneTrack {
    pub name: String, pub flag: i32, pub corners: [[f32; 2]; 4], pub frame: i32, pub marker_flag: i32,
}
impl PlaneTrack { pub fn hidden(&self) -> bool { self.flag & PLANE_TRACK_HIDDEN != 0 } }

// Generic-track accessors (`generic_track_*`).
pub fn generic_track_get_markersnr(t: &Track) -> usize { t.markers_nr() }
pub fn generic_track_get_marker_framenr(t: &Track, index: usize) -> Option<i32> {
    t.markers.get(index).map(|m| m.frame)
}
pub fn generic_track_is_marker_enabled(t: &Track, index: usize) -> bool {
    t.markers.get(index).map(|m| m.enabled()).unwrap_or(false)
}
pub fn generic_track_is_marker_keyframed(t: &Track, index: usize) -> bool {
    t.markers.get(index).map(|m| m.keyframed()).unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawPrim {
    ImageQuad { rect: [f32; 4], muted: bool, undistorted: bool },
    QuadOutline { corners: [[f32; 2]; 4], color: &'static str, dashed: bool },
    RectOutline { min: [f32; 2], max: [f32; 2], color: &'static str },
    Line { from: [f32; 2], to: [f32; 2], color: &'static str },
    Polyline { points: Vec<[f32; 2]>, color: &'static str },
    Points { points: Vec<[f32; 2]>, color: &'static str, size: f32 },
    Cross { centre: [f32; 2], size: f32, color: &'static str },
    Text { pos: [f32; 2], text: String, color: &'static str },
    Triangle { points: [[f32; 2]; 3], color: &'static str },
}

#[derive(Clone, Copy, Debug)]
pub struct ClipView {
    pub space_flag: i32, pub mode: i16, pub show_overlays: bool,
    pub clip_size: [f32; 2], pub zoom: f32, pub offset: [f32; 2],
    pub region: [f32; 2], pub current_frame: i32, pub aspx: f32, pub aspy: f32,
}
impl ClipView {
    /// Clip-normalised (0..1) to region pixel coordinates.
    pub fn to_region(&self, p: [f32; 2]) -> [f32; 2] {
        [self.region[0] * 0.5 + self.offset[0] + (p[0] - 0.5) * self.clip_size[0] * self.zoom * self.aspx,
         self.region[1] * 0.5 + self.offset[1] + (p[1] - 0.5) * self.clip_size[1] * self.zoom * self.aspy]
    }
    pub fn image_rect(&self) -> [f32; 4] {
        let a = self.to_region([0.0, 0.0]); let b = self.to_region([1.0, 1.0]);
        [a[0], a[1], b[0], b[1]]
    }
    pub fn marker_visible(&self, t: &Track, m: &Marker) -> bool {
        if !self.show_overlays || t.hidden() { return false; }
        if self.space_flag & SC_HIDE_DISABLED != 0 && !m.enabled() { return false; }
        true
    }
}

/// Marker colour theme slot (`track_colors` / `set_draw_marker_area_color`).
pub fn track_colors(t: &Track, active: bool) -> &'static str {
    if t.locked() { "TH_LOCK_MARKER" }
    else if active { "TH_ACT_MARKER" }
    else if t.selected() { "TH_SEL_MARKER" }
    else { "TH_MARKER" }
}
pub fn marker_area_color(t: &Track, m: &Marker, active: bool) -> &'static str {
    if !m.enabled() { "TH_DIS_MARKER" } else { track_colors(t, active) }
}
pub fn plane_track_colors(selected: bool, active: bool) -> &'static str {
    if active { "TH_ACT_MARKER" } else if selected { "TH_SEL_MARKER" } else { "TH_MARKER" }
}

// --- Footage / cache / notes ---
pub fn draw_movieclip_buffer(view: &ClipView, undistorted: bool) -> DrawPrim {
    DrawPrim::ImageQuad { rect: view.image_rect(),
        muted: view.space_flag & SC_MUTE_FOOTAGE != 0, undistorted }
}
pub fn draw_movieclip_muted(view: &ClipView) -> Option<DrawPrim> {
    if view.space_flag & SC_MUTE_FOOTAGE != 0 {
        Some(DrawPrim::Text { pos: view.to_region([0.5, 0.5]), text: "Footage Muted".into(), color: "TH_TEXT" })
    } else { None }
}
#[derive(Clone, Debug)]
pub struct CacheInfo { pub cached_frames: Vec<i32>, pub first: i32, pub last: i32 }
pub fn draw_movieclip_cache(view: &ClipView, cache: &CacheInfo) -> Vec<DrawPrim> {
    // Cache strip segments as lines under the image.
    let rect = view.image_rect();
    let span = (cache.last - cache.first).max(1) as f32;
    cache.cached_frames.iter().map(|f| {
        let x = rect[0] + (rect[2] - rect[0]) * (*f - cache.first) as f32 / span;
        DrawPrim::Line { from: [x, rect[1] - 4.0], to: [x, rect[1]], color: "TH_CACHE" }
    }).collect()
}
pub fn draw_movieclip_notes(view: &ClipView, notes: &[String]) -> Vec<DrawPrim> {
    notes.iter().enumerate().map(|(i, n)| DrawPrim::Text {
        pos: [8.0, view.region[1] - 16.0 - i as f32 * 14.0], text: n.clone(), color: "TH_TEXT",
    }).collect()
}
pub fn draw_stabilization_border(view: &ClipView, border: [f32; 4]) -> DrawPrim {
    DrawPrim::RectOutline {
        min: view.to_region([border[0], border[1]]),
        max: view.to_region([border[2], border[3]]),
        color: "TH_STABLE_BORDER",
    }
}

// --- Track path ---
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint { pub pos: [f32; 2], pub frame: i32, pub keyframe: bool }
pub fn marker_to_path_point(t: &Track, m: &Marker) -> PathPoint {
    PathPoint { pos: [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]],
                frame: m.frame, keyframe: m.keyframed() }
}
pub fn track_to_path_segment(t: &Track, current: i32) -> Vec<PathPoint> {
    let half = if t.path_length > 0 { t.path_length } else { MAX_STATIC_PATH as i32 };
    t.markers.iter()
        .filter(|m| m.enabled() && (m.frame - current).abs() <= half)
        .map(|m| marker_to_path_point(t, m)).collect()
}
pub fn draw_track_path_lines(view: &ClipView, points: &[PathPoint], current: i32) -> Vec<DrawPrim> {
    let before: Vec<[f32; 2]> = points.iter().filter(|p| p.frame <= current).map(|p| view.to_region(p.pos)).collect();
    let after: Vec<[f32; 2]> = points.iter().filter(|p| p.frame >= current).map(|p| view.to_region(p.pos)).collect();
    let mut out = Vec::new();
    if before.len() > 1 { out.push(DrawPrim::Polyline { points: before, color: "TH_PATH_BEFORE" }); }
    if after.len() > 1 { out.push(DrawPrim::Polyline { points: after, color: "TH_PATH_AFTER" }); }
    out
}
pub fn draw_track_path_points(view: &ClipView, points: &[PathPoint], current: i32) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    for (color, pred) in [("TH_PATH_KEYFRAME_BEFORE", true), ("TH_PATH_KEYFRAME_AFTER", false)] {
        let pts: Vec<[f32; 2]> = points.iter()
            .filter(|p| if pred { p.frame < current } else { p.frame > current })
            .map(|p| view.to_region(p.pos)).collect();
        if !pts.is_empty() { out.push(DrawPrim::Points { points: pts, color, size: 3.0 }); }
    }
    out
}
pub fn draw_track_path_keyframe_points(view: &ClipView, points: &[PathPoint]) -> Vec<DrawPrim> {
    let pts: Vec<[f32; 2]> = points.iter().filter(|p| p.keyframe).map(|p| view.to_region(p.pos)).collect();
    if pts.is_empty() { Vec::new() } else { vec![DrawPrim::Points { points: pts, color: "TH_PATH_KEYFRAME", size: 5.0 }] }
}
pub fn draw_track_path(view: &ClipView, t: &Track) -> Vec<DrawPrim> {
    if view.space_flag & SC_SHOW_TRACK_PATH == 0 { return Vec::new(); }
    let points = track_to_path_segment(t, view.current_frame);
    let mut out = draw_track_path_lines(view, &points, view.current_frame);
    out.extend(draw_track_path_points(view, &points, view.current_frame));
    out.extend(draw_track_path_keyframe_points(view, &points));
    out
}

// --- Marker areas / slide zones / texts ---
pub fn get_shortest_pattern_side(m: &Marker) -> f32 {
    let mut best = f32::MAX;
    for i in 0..4 {
        let a = m.pattern_corners[i]; let b = m.pattern_corners[(i + 1) % 4];
        best = best.min(((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt());
    }
    best
}
pub fn draw_marker_areas(view: &ClipView, t: &Track, m: &Marker, active: bool) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    let centre = [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]];
    let color = marker_area_color(t, m, active);
    if view.space_flag & SC_SHOW_TINY_MARKER != 0 {
        out.push(DrawPrim::Cross { centre: view.to_region(centre), size: 4.0, color });
        return out;
    }
    if view.space_flag & SC_SHOW_MARKER_PATTERN != 0 {
        let corners = m.pattern_corners.map(|c| view.to_region([centre[0] + c[0], centre[1] + c[1]]));
        out.push(DrawPrim::QuadOutline { corners, color, dashed: false });
    }
    if view.space_flag & SC_SHOW_MARKER_SEARCH != 0 {
        out.push(DrawPrim::RectOutline {
            min: view.to_region([centre[0] + m.search_min[0], centre[1] + m.search_min[1]]),
            max: view.to_region([centre[0] + m.search_max[0], centre[1] + m.search_max[1]]),
            color, });
    }
    out.push(DrawPrim::Cross { centre: view.to_region(centre), size: 6.0, color });
    if view.space_flag & SC_SHOW_BUNDLES != 0 {
        if let Some(b) = m.bundle_pos {
            out.push(DrawPrim::Cross { centre: view.to_region(b), size: 5.0, color: "TH_BUNDLE" });
            out.push(DrawPrim::Line { from: view.to_region(centre), to: view.to_region(b), color: "TH_BUNDLE" });
        }
    }
    out
}
pub fn draw_marker_outline(view: &ClipView, t: &Track, m: &Marker) -> DrawPrim {
    let centre = [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]];
    DrawPrim::QuadOutline {
        corners: m.pattern_corners.map(|c| view.to_region([centre[0] + c[0], centre[1] + c[1]])),
        color: "TH_MARKER_OUTLINE", dashed: true,
    }
}
/// Slide-zone triangles at pattern corners (for slide-marker interaction).
pub fn draw_marker_slide_triangle(view: &ClipView, t: &Track, m: &Marker, corner: usize) -> DrawPrim {
    let centre = [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]];
    let c = m.pattern_corners[corner % 4];
    let p = view.to_region([centre[0] + c[0], centre[1] + c[1]]);
    let s = 8.0;
    DrawPrim::Triangle { points: [p, [p[0] + s * c[0].signum(), p[1]], [p[0], p[1] + s * c[1].signum()]],
                         color: "TH_MARKER_OUTLINE" }
}
pub fn draw_marker_slide_square(view: &ClipView, t: &Track, m: &Marker) -> DrawPrim {
    draw_marker_outline(view, t, m)
}
pub fn draw_marker_slide_zones(view: &ClipView, t: &Track, m: &Marker) -> Vec<DrawPrim> {
    (0..4).map(|i| draw_marker_slide_triangle(view, t, m, i)).collect()
}
pub fn draw_marker_texts(view: &ClipView, t: &Track, m: &Marker) -> Vec<DrawPrim> {
    if view.space_flag & SC_SHOW_NAMES == 0 { return Vec::new(); }
    let centre = [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]];
    let mut p = view.to_region(centre); p[0] += 8.0; p[1] += 8.0;
    vec![DrawPrim::Text { pos: p, text: t.name.clone(), color: "TH_TEXT" }]
}
pub fn draw_keyframe(view: &ClipView, t: &Track, m: &Marker) -> Option<DrawPrim> {
    if m.keyframed() && m.enabled() {
        Some(DrawPrim::Points { points: vec![view.to_region([m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]])],
                                color: "TH_KEYFRAME", size: 5.0 })
    } else { None }
}

// --- Plane tracks ---
pub fn get_arrow_end_point(from: [f32; 2], to: [f32; 2], length: f32) -> [f32; 2] {
    let d = [to[0] - from[0], to[1] - from[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(f32::EPSILON);
    [from[0] + d[0] / len * length, from[1] + d[1] / len * length]
}
/// Homography stand-in: affine map from unit square to plane corners.
pub fn homogeneous_2d_to_gl_matrix(corners: &[[f32; 2]; 4]) -> [f32; 9] {
    // Column-major 3x3 affine approximation using corners 0,1,3.
    let (o, x, y) = (corners[0], corners[1], corners[3]);
    [x[0] - o[0], x[1] - o[1], 0.0,
     y[0] - o[0], y[1] - o[1], 0.0,
     o[0], o[1], 1.0]
}
pub fn draw_plane_marker_outline(view: &ClipView, p: &PlaneTrack, selected: bool, active: bool) -> DrawPrim {
    DrawPrim::QuadOutline { corners: p.corners.map(|c| view.to_region(c)),
        color: plane_track_colors(selected, active), dashed: false }
}
pub fn draw_plane_marker_image(view: &ClipView, p: &PlaneTrack) -> DrawPrim {
    let min = view.to_region(p.corners[0]); let max = view.to_region(p.corners[2]);
    DrawPrim::ImageQuad { rect: [min[0], min[1], max[0], max[1]], muted: false, undistorted: false }
}
pub fn draw_plane_marker(view: &ClipView, p: &PlaneTrack, selected: bool, active: bool) -> Vec<DrawPrim> {
    vec![draw_plane_marker_image(view, p), draw_plane_marker_outline(view, p, selected, active)]
}
pub fn draw_plane_track(view: &ClipView, p: &PlaneTrack, selected: bool, active: bool) -> Vec<DrawPrim> {
    if p.hidden() || !view.show_overlays { return Vec::new(); }
    let mut out = draw_plane_marker(view, p, selected, active);
    if view.space_flag & SC_SHOW_NAMES != 0 {
        out.push(DrawPrim::Text { pos: view.to_region(p.corners[0]), text: p.name.clone(), color: "TH_TEXT" });
    }
    out
}

// --- Distortion grid / main ---
pub fn draw_distortion(view: &ClipView, divisions: usize, k1: f32) -> Vec<DrawPrim> {
    if view.space_flag & SC_SHOW_GRID == 0 && view.space_flag & SC_MANUAL_CALIBRATION == 0 {
        return Vec::new();
    }
    let distort = |p: [f32; 2]| {
        let d = [p[0] - 0.5, p[1] - 0.5];
        let s = 1.0 + k1 * (d[0] * d[0] + d[1] * d[1]);
        view.to_region([0.5 + d[0] * s, 0.5 + d[1] * s])
    };
    let mut out = Vec::new();
    let n = divisions.max(1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let vert: Vec<[f32; 2]> = (0..=n).map(|j| distort([t, j as f32 / n as f32])).collect();
        let horiz: Vec<[f32; 2]> = (0..=n).map(|j| distort([j as f32 / n as f32, t])).collect();
        out.push(DrawPrim::Polyline { points: vert, color: "TH_GRID" });
        out.push(DrawPrim::Polyline { points: horiz, color: "TH_GRID" });
    }
    out
}

pub fn draw_tracking_tracks(
    view: &ClipView, tracks: &[Track], planes: &[PlaneTrack], active_track: Option<&str>,
) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    if !view.show_overlays || view.mode == SC_MODE_MASKEDIT { return out; }
    for t in tracks {
        if t.hidden() { continue; }
        out.extend(draw_track_path(view, t));
        if let Some(m) = t.marker_at(view.current_frame) {
            if view.marker_visible(t, m) {
                let active = active_track == Some(t.name.as_str());
                out.extend(draw_marker_areas(view, t, m, active));
                out.extend(draw_marker_texts(view, t, m));
                if active { out.extend(draw_marker_slide_zones(view, t, m)); }
            }
        }
    }
    for p in planes {
        out.extend(draw_plane_track(view, p, false, active_track == Some(p.name.as_str())));
    }
    out
}

pub fn clip_draw_cache_and_notes(
    view: &ClipView, cache: Option<&CacheInfo>, notes: &[String],
) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    if let Some(c) = cache { out.extend(draw_movieclip_cache(view, c)); }
    if view.space_flag & SC_SHOW_METADATA != 0 { out.extend(draw_movieclip_notes(view, notes)); }
    out
}

pub fn clip_draw_grease_pencil(strokes: &[Vec<[f32; 2]>], view: &ClipView, only_v2d: bool) -> Vec<DrawPrim> {
    strokes.iter().filter(|s| s.len() > 1).map(|s| DrawPrim::Polyline {
        points: if only_v2d { s.clone() } else { s.iter().map(|p| view.to_region(*p)).collect() },
        color: "TH_GPENCIL",
    }).collect()
}

/// `clip_draw_main`
pub fn clip_draw_main(
    view: &ClipView, tracks: &[Track], planes: &[PlaneTrack],
    active_track: Option<&str>, undistorted: bool, k1: f32,
) -> Vec<DrawPrim> {
    let mut out = vec![draw_movieclip_buffer(view, undistorted)];
    if let Some(m) = draw_movieclip_muted(view) { out.push(m); }
    if view.space_flag & SC_SHOW_STABLE != 0 {
        out.push(draw_stabilization_border(view, [0.05, 0.05, 0.95, 0.95]));
    }
    out.extend(draw_distortion(view, 8, k1));
    out.extend(draw_tracking_tracks(view, tracks, planes, active_track));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> ClipView {
        ClipView { space_flag: SC_SHOW_MARKER_PATTERN | SC_SHOW_MARKER_SEARCH | SC_SHOW_TRACK_PATH | SC_SHOW_NAMES,
            mode: 0, show_overlays: true, clip_size: [1920.0, 1080.0], zoom: 0.5,
            offset: [0.0, 0.0], region: [960.0, 540.0], current_frame: 2, aspx: 1.0, aspy: 1.0 }
    }
    fn track() -> Track {
        let mk = |frame, x| Marker { frame, pos: [x, 0.5], flag: 0,
            pattern_corners: [[-0.01, -0.01], [0.01, -0.01], [0.01, 0.01], [-0.01, 0.01]],
            search_min: [-0.03, -0.03], search_max: [0.03, 0.03], bundle_pos: None };
        Track { name: "T".into(), flag: TRACK_SELECT, color: [1.0, 0.0, 0.0],
                markers: vec![mk(1, 0.4), mk(2, 0.5), mk(3, 0.6)], offset: [0.0, 0.0], path_length: 0 }
    }
    #[test] fn main_plan() {
        let plan = clip_draw_main(&view(), &[track()], &[], Some("T"), false, 0.0);
        assert!(matches!(plan[0], DrawPrim::ImageQuad { .. }));
        assert!(plan.iter().any(|p| matches!(p, DrawPrim::QuadOutline { .. })));
        assert!(plan.iter().any(|p| matches!(p, DrawPrim::Text { .. })));
    }
    #[test] fn helpers() {
        let t = track();
        assert_eq!(generic_track_get_markersnr(&t), 3);
        assert!(generic_track_is_marker_keyframed(&t, 0));
        assert!((get_shortest_pattern_side(&t.markers[0]) - 0.02).abs() < 1e-6);
        assert_eq!(track_colors(&t, false), "TH_SEL_MARKER");
        let m = homogeneous_2d_to_gl_matrix(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        assert_eq!(m[8], 1.0);
    }
}
