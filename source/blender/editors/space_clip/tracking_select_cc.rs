//! Rust port of `source/blender/editors/space_clip/tracking_select.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_select.cc";
pub const ORIGINAL_LINES: u32 = 1250;
pub const STATUS: &str = "written-partial: gesture/modal window handling external; picking geometry and all selection operators ported over stand-ins";

// DNA_tracking_types.h, verified.
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_CUSTOMCOLOR: i32 = 1 << 7;
pub const OPERATORS: &[(&str, &str)] = &[("CLIP_OT_select", "Select"),
    ("CLIP_OT_select_box", "Box Select"), ("CLIP_OT_select_lasso", "Lasso Select"),
    ("CLIP_OT_select_circle", "Circle Select"), ("CLIP_OT_select_all", "(De)select All"),
    ("CLIP_OT_select_grouped", "Select Grouped")];
pub const GROUP_ITEMS: &[(i32, &str)] = &[(0,"KEYFRAMED"),(1,"ESTIMATED"),(2,"TRACKED"),
    (3,"LOCKED"),(4,"DISABLED"),(5,"COLOR"),(6,"FAILED")];
pub type Vec2 = [f32; 2];
pub fn dist2(a: Vec2, b: Vec2) -> f32 { (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) }
/// Marker geometry in clip coordinates: centre, pattern/search half-sizes, offset.
#[derive(Clone, Copy, Debug)]
pub struct MarkerGeom { pub pos: Vec2, pub pattern_half: Vec2, pub search_half: Vec2,
    pub offset: Vec2, pub angle: f32 }
impl MarkerGeom {
    pub fn corners(&self, half: Vec2) -> [Vec2; 4] {
        let (s, c) = self.angle.sin_cos();
        [[-half[0],-half[1]],[half[0],-half[1]],[half[0],half[1]],[-half[0],half[1]]]
            .map(|p| [self.pos[0] + p[0]*c - p[1]*s, self.pos[1] + p[0]*s + p[1]*c]) }
    pub fn pattern_corners(&self) -> [Vec2; 4] { self.corners(self.pattern_half) }
    pub fn search_corners(&self) -> [Vec2; 4] { self.corners(self.search_half) }
    /// Tilt/scale handle sits above the pattern centre, rotated with it.
    pub fn tilt_handle(&self) -> Vec2 {
        let (s, c) = self.angle.sin_cos(); let d = self.pattern_half[1] * 1.5;
        [self.pos[0] - d * s, self.pos[1] + d * c] }
}
fn closest_on_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = [b[0]-a[0], b[1]-a[1]]; let t = if dist2(a, b) > 0.0 {
        (((p[0]-a[0])*ab[0] + (p[1]-a[1])*ab[1]) / dist2(a, b)).clamp(0.0, 1.0) } else { 0.0 };
    dist2(p, [a[0] + ab[0]*t, a[1] + ab[1]*t])
}
fn closest_edge(p: Vec2, corners: &[Vec2; 4]) -> f32 {
    (0..4).map(|i| closest_on_segment(p, corners[i], corners[(i+1)%4]))
        .fold(f32::MAX, f32::min) }
pub fn mouse_to_slide_zone_distance_squared(m: &MarkerGeom, mouse: Vec2) -> f32 { dist2(m.pos, mouse) }
pub fn mouse_to_search_corner_distance_squared(m: &MarkerGeom, mouse: Vec2) -> (f32, i32) {
    m.search_corners().iter().enumerate().map(|(i, c)| (dist2(*c, mouse), i as i32))
        .fold((f32::MAX, -1), |a, b| if b.0 < a.0 { b } else { a }) }
pub fn mouse_to_closest_pattern_corner_distance_squared(m: &MarkerGeom, mouse: Vec2) -> (f32, i32) {
    m.pattern_corners().iter().enumerate().map(|(i, c)| (dist2(*c, mouse), i as i32))
        .fold((f32::MAX, -1), |a, b| if b.0 < a.0 { b } else { a }) }
pub fn mouse_to_offset_distance_squared(m: &MarkerGeom, mouse: Vec2) -> f32 {
    dist2([m.pos[0]+m.offset[0], m.pos[1]+m.offset[1]], mouse) }
pub fn mouse_to_tilt_distance_squared(m: &MarkerGeom, mouse: Vec2) -> f32 { dist2(m.tilt_handle(), mouse) }
pub fn mouse_to_closest_pattern_edge_distance_squared(m: &MarkerGeom, mouse: Vec2) -> f32 {
    closest_edge(mouse, &m.pattern_corners()) }
pub fn mouse_to_closest_search_edge_distance_squared(m: &MarkerGeom, mouse: Vec2) -> f32 {
    closest_edge(mouse, &m.search_corners()) }
/// Tilt slider: angle of mouse around marker centre, relative form keeps delta.
pub fn slide_marker_tilt_slider(m: &MarkerGeom, mouse: Vec2) -> f32 {
    (mouse[1]-m.pos[1]).atan2(mouse[0]-m.pos[0]) }
pub fn slide_marker_tilt_slider_relative(m: &MarkerGeom, start: Vec2, mouse: Vec2) -> f32 {
    m.angle + slide_marker_tilt_slider(m, mouse) - slide_marker_tilt_slider(m, start) }
#[derive(Clone, Debug)]
pub struct Track { pub name: String, pub flag: i32, pub marker_flag: i32,
    pub geom: MarkerGeom, pub color: [f32; 3], pub keyframed: bool, pub failed: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectOp { Set, Extend, Subtract, Toggle }
fn apply(track: &mut Track, hit: bool, op: SelectOp) {
    let sel = track.flag & TRACK_SELECT != 0;
    let new = match op { SelectOp::Set => hit, SelectOp::Extend => sel || hit,
        SelectOp::Subtract => sel && !hit, SelectOp::Toggle => sel ^ hit };
    if new { track.flag |= TRACK_SELECT; } else { track.flag &= !TRACK_SELECT; }
}
fn selectable(t: &Track) -> bool { t.flag & TRACK_HIDDEN == 0 }
/// Click select: nearest marker centre within threshold (squared, clip units).
pub fn select_exec(tracks: &mut [Track], mouse: Vec2, threshold2: f32, extend: bool) -> Option<usize> {
    let best = tracks.iter().enumerate().filter(|(_, t)| selectable(t))
        .map(|(i, t)| (i, dist2(t.geom.pos, mouse)))
        .filter(|(_, d)| *d <= threshold2)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    if !extend { for t in tracks.iter_mut() { t.flag &= !TRACK_SELECT; } }
    if let Some((i, _)) = best { tracks[i].flag |= TRACK_SELECT; Some(i) } else { None }
}
pub fn box_select_exec(tracks: &mut [Track], min: Vec2, max: Vec2, op: SelectOp) -> usize {
    let mut n = 0;
    for t in tracks.iter_mut() { if !selectable(t) { continue; }
        let p = t.geom.pos;
        let hit = p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1];
        if hit { n += 1; } apply(t, hit, op); } n
}
pub fn point_in_polygon(p: Vec2, poly: &[Vec2]) -> bool {
    let mut inside = false; let mut j = poly.len().saturating_sub(1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0]-a[0]) * (p[1]-a[1]) / (b[1]-a[1]) + a[0] { inside = !inside; }
        j = i;
    } inside
}
pub fn clip_lasso_select_exec(tracks: &mut [Track], poly: &[Vec2], op: SelectOp) -> usize {
    let mut n = 0;
    for t in tracks.iter_mut() { if !selectable(t) { continue; }
        let hit = point_in_polygon(t.geom.pos, poly);
        if hit { n += 1; } apply(t, hit, op); } n
}
pub fn point_inside_ellipse(p: Vec2, centre: Vec2, radii: Vec2) -> bool {
    ((p[0]-centre[0])/radii[0]).powi(2) + ((p[1]-centre[1])/radii[1]).powi(2) <= 1.0 }
pub fn circle_select_exec(tracks: &mut [Track], centre: Vec2, radius: f32, op: SelectOp) -> usize {
    let mut n = 0;
    for t in tracks.iter_mut() { if !selectable(t) { continue; }
        let hit = point_inside_ellipse(t.geom.pos, centre, [radius, radius]);
        if hit { n += 1; } apply(t, hit, op); } n
}
/// action: 0 toggle-ish select-all/deselect-all by current state, 1 select, 2 deselect, 3 invert.
pub fn select_all_exec(tracks: &mut [Track], action: i32) {
    let any_unselected = tracks.iter().any(|t| selectable(t) && t.flag & TRACK_SELECT == 0);
    for t in tracks.iter_mut() { if !selectable(t) { continue; }
        let sel = match action { 1 => true, 2 => false, 3 => t.flag & TRACK_SELECT == 0,
            _ => any_unselected };
        if sel { t.flag |= TRACK_SELECT; } else { t.flag &= !TRACK_SELECT; } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroupKind { Keyframed = 0, Estimated = 1, Tracked = 2, Locked = 3,
    Disabled = 4, Color = 5, Failed = 6 }
pub fn select_grouped_exec(tracks: &mut [Track], group: GroupKind, extend: bool) -> usize {
    let active_color = tracks.iter().find(|t| t.flag & TRACK_SELECT != 0).map(|t| t.color);
    if !extend { for t in tracks.iter_mut() { t.flag &= !TRACK_SELECT; } }
    let mut n = 0;
    for t in tracks.iter_mut() { if !selectable(t) { continue; }
        let hit = match group {
            GroupKind::Keyframed => t.keyframed,
            GroupKind::Estimated => !t.keyframed && t.marker_flag & MARKER_TRACKED == 0,
            GroupKind::Tracked => t.marker_flag & MARKER_TRACKED != 0,
            GroupKind::Locked => t.flag & TRACK_LOCKED != 0,
            GroupKind::Disabled => t.marker_flag & MARKER_DISABLED != 0,
            GroupKind::Color => t.flag & TRACK_CUSTOMCOLOR != 0
                && active_color.is_some_and(|c| c == t.color),
            GroupKind::Failed => t.failed,
        };
        if hit { t.flag |= TRACK_SELECT; n += 1; } } n
}
pub fn ed_tracking_deselect_all_tracks(tracks: &mut [Track]) {
    for t in tracks.iter_mut() { t.flag &= !TRACK_SELECT; } }
pub fn ed_clip_can_select(has_clip: bool, tracking_mode: bool) -> bool { has_clip && tracking_mode }
#[cfg(test)]
mod tests { use super::*;
    fn t(x: f32, y: f32) -> Track { Track { name: "t".into(), flag: 0, marker_flag: 0,
        geom: MarkerGeom { pos: [x, y], pattern_half: [0.05, 0.05],
            search_half: [0.1, 0.1], offset: [0.0, 0.0], angle: 0.0 },
        color: [1.0, 0.0, 0.0], keyframed: false, failed: false } }
    #[test] fn click_box_lasso_circle_all_grouped() {
        let mut ts = vec![t(0.1, 0.1), t(0.5, 0.5), t(0.9, 0.9)];
        assert_eq!(select_exec(&mut ts, [0.52, 0.5], 0.01, false), Some(1));
        assert_eq!(box_select_exec(&mut ts, [0.0, 0.0], [0.6, 0.6], SelectOp::Set), 2);
        assert_eq!(clip_lasso_select_exec(&mut ts,
            &[[0.8,0.8],[1.0,0.8],[1.0,1.0],[0.8,1.0]], SelectOp::Set), 1);
        assert_eq!(circle_select_exec(&mut ts, [0.1, 0.1], 0.05, SelectOp::Extend), 1);
        select_all_exec(&mut ts, 0);
        assert!(ts.iter().all(|x| x.flag & TRACK_SELECT != 0));
        select_all_exec(&mut ts, 0);
        assert!(ts.iter().all(|x| x.flag & TRACK_SELECT == 0));
        ts[2].flag |= TRACK_LOCKED;
        assert_eq!(select_grouped_exec(&mut ts, GroupKind::Locked, false), 1);
    }
    #[test] fn geometry_distances() {
        let m = t(0.5, 0.5).geom;
        assert!(mouse_to_closest_pattern_edge_distance_squared(&m, [0.5, 0.6]) > 0.0);
        assert_eq!(mouse_to_slide_zone_distance_squared(&m, [0.5, 0.5]), 0.0);
        assert!(point_inside_ellipse([0.5, 0.5], [0.5, 0.5], [0.1, 0.2]));
    }
}
