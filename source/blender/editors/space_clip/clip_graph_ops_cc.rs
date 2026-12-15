//! Clip graph operators: select/box-select/delete/view/disable.
//! Original: `source/blender/editors/space_clip/clip_graph_ops.cc` (783 lines).
//! STATUS: written-partial — omitted: wmOperator/event plumbing, View2D
//! mutation, undo push. Operator table + exec logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_graph_ops.cc";
pub const ORIGINAL_LINES: u32 = 783;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_tracking_types.h.
pub const SC_VIEW_GRAPH: i16 = 1;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: i32 = 1 << 15;
pub const SC_SHOW_GRAPH_SEL_ONLY: i32 = 1 << 19;
pub const SC_SHOW_GRAPH_HIDDEN: i32 = 1 << 20;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: i32 = 1 << 21;
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_GRAPH_SEL_X: i32 = 1 << 2;
pub const MARKER_GRAPH_SEL_Y: i32 = 1 << 3;
pub const MARKER_GRAPH_SEL: i32 = MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const OPERATOR_FINISHED: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPTYPE_REGISTER: i32 = 1 << 0;
pub const OPTYPE_UNDO: i32 = 1 << 1;
pub const SEL_SELECT: i32 = 1;
pub const SEL_DESELECT: i32 = 2;
pub const SEL_TOGGLE: i32 = 3;
pub const SEL_INVERT: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueSource { SpeedX, SpeedY, ReprojectionError }
impl ValueSource {
    pub fn sel_bit(&self) -> i32 {
        match self { Self::SpeedX => MARKER_GRAPH_SEL_X, Self::SpeedY => MARKER_GRAPH_SEL_Y,
                     Self::ReprojectionError => MARKER_GRAPH_SEL }
    }
    pub fn visible(&self, flag: i32) -> bool {
        match self {
            Self::SpeedX | Self::SpeedY => flag & SC_SHOW_GRAPH_TRACKS_MOTION != 0,
            Self::ReprojectionError => flag & SC_SHOW_GRAPH_TRACKS_ERROR != 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Marker { pub frame: i32, pub pos: [f32; 2], pub flag: i32, pub error: f32 }
impl Marker {
    pub fn value(&self, source: ValueSource, prev: Option<&Marker>) -> Option<f32> {
        match source {
            ValueSource::ReprojectionError => Some(self.error),
            ValueSource::SpeedX => prev.map(|p| (self.pos[0] - p.pos[0]) / (self.frame - p.frame).max(1) as f32),
            ValueSource::SpeedY => prev.map(|p| (self.pos[1] - p.pos[1]) / (self.frame - p.frame).max(1) as f32),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Track { pub name: String, pub flag: i32, pub selected: bool, pub hidden: bool, pub markers: Vec<Marker> }
impl Track { pub fn locked(&self) -> bool { self.flag & TRACK_LOCKED != 0 } }

#[derive(Clone, Debug)]
pub struct GraphState { pub view: i16, pub has_clip: bool, pub space_flag: i32, pub tracks: Vec<Track> }
impl GraphState {
    pub fn track_visible(&self, t: &Track) -> bool {
        if t.hidden && self.space_flag & SC_SHOW_GRAPH_HIDDEN == 0 { return false; }
        if self.space_flag & SC_SHOW_GRAPH_SEL_ONLY != 0 && !t.selected { return false; }
        true
    }
}
pub fn space_clip_graph_poll(sc: &GraphState) -> bool { sc.has_clip && sc.view == SC_VIEW_GRAPH }
pub fn clip_graph_knots_poll(sc: &GraphState) -> bool {
    space_clip_graph_poll(sc)
        && (sc.space_flag & (SC_SHOW_GRAPH_TRACKS_MOTION | SC_SHOW_GRAPH_TRACKS_ERROR) != 0)
}

fn apply_action(flag: &mut i32, bit: i32, action: i32) {
    match action {
        SEL_SELECT => *flag |= bit,
        SEL_DESELECT => *flag &= !bit,
        SEL_TOGGLE | SEL_INVERT => *flag ^= bit,
        _ => {}
    }
}

/// Nearest knot to (frame, value) within threshold, over visible curves.
/// Returns (track index, marker index, source).
pub fn find_nearest_tracking_knot(
    sc: &GraphState, frame: f32, value: f32, threshold: f32,
) -> Option<(usize, usize, ValueSource)> {
    let mut best: Option<(f32, usize, usize, ValueSource)> = None;
    for source in [ValueSource::SpeedX, ValueSource::SpeedY, ValueSource::ReprojectionError] {
        if !source.visible(sc.space_flag) { continue; }
        for (ti, t) in sc.tracks.iter().enumerate() {
            if !sc.track_visible(t) { continue; }
            for (mi, m) in t.markers.iter().enumerate() {
                let prev = if mi > 0 { Some(&t.markers[mi - 1]) } else { None };
                let Some(v) = m.value(source, prev) else { continue };
                let d = ((m.frame as f32 - frame).powi(2) + (v - value).powi(2)).sqrt();
                if d <= threshold && best.as_ref().map(|b| d < b.0).unwrap_or(true) {
                    best = Some((d, ti, mi, source));
                }
            }
        }
    }
    best.map(|(_, ti, mi, s)| (ti, mi, s))
}

/// Nearest curve segment (by knot proximity) for curve selection.
pub fn find_nearest_tracking_segment(
    sc: &GraphState, frame: f32, value: f32, threshold: f32,
) -> Option<(usize, ValueSource)> {
    find_nearest_tracking_knot(sc, frame, value, threshold).map(|(ti, _, s)| (ti, s))
}

#[derive(Clone, Copy, Debug)]
pub struct MouseSelectData { pub frame: f32, pub value: f32, pub extend: bool, pub threshold: f32 }

pub fn mouse_select_knot(sc: &mut GraphState, data: &MouseSelectData) -> bool {
    let Some((ti, mi, source)) = find_nearest_tracking_knot(sc, data.frame, data.value, data.threshold) else { return false };
    if !data.extend {
        for t in sc.tracks.iter_mut() {
            for m in t.markers.iter_mut() { m.flag &= !MARKER_GRAPH_SEL; }
        }
    }
    let bit = source.sel_bit();
    let m = &mut sc.tracks[ti].markers[mi];
    if data.extend && m.flag & bit != 0 { m.flag &= !bit; } else { m.flag |= bit; }
    true
}
pub fn mouse_select_curve(sc: &mut GraphState, data: &MouseSelectData) -> bool {
    let Some((ti, source)) = find_nearest_tracking_segment(sc, data.frame, data.value, data.threshold) else { return false };
    if !data.extend {
        for t in sc.tracks.iter_mut() {
            for m in t.markers.iter_mut() { m.flag &= !MARKER_GRAPH_SEL; }
        }
    }
    let bit = source.sel_bit();
    for m in sc.tracks[ti].markers.iter_mut() { m.flag |= bit; }
    true
}
pub fn mouse_select(sc: &mut GraphState, data: &MouseSelectData, select_curve: bool) -> bool {
    if select_curve { mouse_select_curve(sc, data) } else { mouse_select_knot(sc, data) }
}
pub fn select_exec(sc: &mut GraphState, data: &MouseSelectData, select_curve: bool) -> i32 {
    if !clip_graph_knots_poll(sc) { return OPERATOR_CANCELLED; }
    if mouse_select(sc, data, select_curve) { OPERATOR_FINISHED } else { OPERATOR_CANCELLED }
}
pub fn select_invoke(sc: &mut GraphState, data: &MouseSelectData, select_curve: bool) -> i32 {
    select_exec(sc, data, select_curve)
}

/// Box select over (frame, value) rect for visible sources.
pub fn box_select_graph_exec(
    sc: &mut GraphState, frame_min: f32, frame_max: f32, value_min: f32, value_max: f32, action: i32,
) -> i32 {
    if !clip_graph_knots_poll(sc) { return OPERATOR_CANCELLED; }
    let (f0, f1) = (frame_min.min(frame_max), frame_min.max(frame_max));
    let (v0, v1) = (value_min.min(value_max), value_min.max(value_max));
    // Collect first to avoid borrow issues across sources.
    let mut hits: Vec<(usize, usize, i32)> = Vec::new();
    for source in [ValueSource::SpeedX, ValueSource::SpeedY, ValueSource::ReprojectionError] {
        if !source.visible(sc.space_flag) { continue; }
        for (ti, t) in sc.tracks.iter().enumerate() {
            if !sc.track_visible(t) { continue; }
            for (mi, m) in t.markers.iter().enumerate() {
                let prev = if mi > 0 { Some(&t.markers[mi - 1]) } else { None };
                if let Some(v) = m.value(source, prev) {
                    if (f0..=f1).contains(&(m.frame as f32)) && (v0..=v1).contains(&v) {
                        hits.push((ti, mi, source.sel_bit()));
                    }
                }
            }
        }
    }
    for (ti, mi, bit) in hits {
        apply_action(&mut sc.tracks[ti].markers[mi].flag, bit, action);
    }
    OPERATOR_FINISHED
}

pub fn graph_select_all_markers_exec(sc: &mut GraphState, action: i32) -> i32 {
    if !clip_graph_knots_poll(sc) { return OPERATOR_CANCELLED; }
    let mut bits = 0;
    for s in [ValueSource::SpeedX, ValueSource::SpeedY] {
        if s.visible(sc.space_flag) { bits |= s.sel_bit(); }
    }
    if ValueSource::ReprojectionError.visible(sc.space_flag) { bits |= MARKER_GRAPH_SEL; }
    for ti in 0..sc.tracks.len() {
        if !sc.track_visible(&sc.tracks[ti].clone()) { continue; }
        for m in sc.tracks[ti].markers.iter_mut() { apply_action(&mut m.flag, bits, action); }
    }
    OPERATOR_FINISHED
}

/// Delete selected curve knots: markers whose graph selection is set are
/// removed (curve) — locked tracks skipped.
pub fn delete_curve_exec(sc: &mut GraphState) -> i32 {
    if !clip_graph_knots_poll(sc) { return OPERATOR_CANCELLED; }
    let mut changed = false;
    for t in sc.tracks.iter_mut() {
        if t.locked() { continue; }
        let before = t.markers.len();
        t.markers.retain(|m| m.flag & MARKER_GRAPH_SEL == 0);
        changed |= t.markers.len() != before;
    }
    if changed { OPERATOR_FINISHED } else { OPERATOR_CANCELLED }
}
pub fn delete_curve_invoke(sc: &mut GraphState, confirmed: bool) -> i32 {
    if confirmed { delete_curve_exec(sc) } else { OPERATOR_CANCELLED }
}
pub fn delete_knot_exec(sc: &mut GraphState) -> i32 { delete_curve_exec(sc) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewRect { pub x_min: f32, pub x_max: f32, pub y_min: f32, pub y_max: f32 }
pub fn view_all_exec(sc: &GraphState) -> Option<ViewRect> {
    if !space_clip_graph_poll(sc) { return None; }
    let mut r = ViewRect { x_min: f32::MAX, x_max: f32::MIN, y_min: f32::MAX, y_max: f32::MIN };
    let mut any = false;
    for source in [ValueSource::SpeedX, ValueSource::SpeedY, ValueSource::ReprojectionError] {
        if !source.visible(sc.space_flag) { continue; }
        for t in sc.tracks.iter().filter(|t| sc.track_visible(t)) {
            for (mi, m) in t.markers.iter().enumerate() {
                let prev = if mi > 0 { Some(&t.markers[mi - 1]) } else { None };
                if let Some(v) = m.value(source, prev) {
                    any = true;
                    r.x_min = r.x_min.min(m.frame as f32); r.x_max = r.x_max.max(m.frame as f32);
                    r.y_min = r.y_min.min(v); r.y_max = r.y_max.max(v);
                }
            }
        }
    }
    if any { Some(r) } else { None }
}

/// Centre current frame horizontally: returns new x_min for given width.
pub fn ed_clip_graph_center_current_frame(current_frame: i32, view_width_frames: f32) -> f32 {
    current_frame as f32 - view_width_frames * 0.5
}
pub fn center_current_frame_exec(sc: &GraphState, current_frame: i32, view_width_frames: f32) -> Option<f32> {
    if !space_clip_graph_poll(sc) { return None; }
    Some(ed_clip_graph_center_current_frame(current_frame, view_width_frames))
}

/// Enable/disable/toggle selected markers (`graph_disable_markers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisableAction { Enable, Disable, Toggle }
pub fn graph_disable_markers_exec(sc: &mut GraphState, action: DisableAction) -> i32 {
    if !clip_graph_knots_poll(sc) { return OPERATOR_CANCELLED; }
    let mut changed = false;
    for t in sc.tracks.iter_mut() {
        if t.locked() { continue; }
        for m in t.markers.iter_mut() {
            if m.flag & MARKER_GRAPH_SEL == 0 { continue; }
            match action {
                DisableAction::Enable => m.flag &= !MARKER_DISABLED,
                DisableAction::Disable => m.flag |= MARKER_DISABLED,
                DisableAction::Toggle => m.flag ^= MARKER_DISABLED,
            }
            changed = true;
        }
    }
    if changed { OPERATOR_FINISHED } else { OPERATOR_CANCELLED }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub flag: i32, pub poll: &'static str, pub exec_fn: &'static str }
const fn op(idname: &'static str, name: &'static str, flag: i32, exec_fn: &'static str) -> OperatorDef {
    OperatorDef { idname, name, flag, poll: "clip_graph_knots_poll", exec_fn }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("CLIP_OT_graph_select", "Select", OPTYPE_REGISTER | OPTYPE_UNDO, "select_exec"),
    op("CLIP_OT_graph_select_box", "Box Select", OPTYPE_REGISTER | OPTYPE_UNDO, "box_select_graph_exec"),
    op("CLIP_OT_graph_select_all_markers", "Select All", OPTYPE_REGISTER | OPTYPE_UNDO, "graph_select_all_markers_exec"),
    op("CLIP_OT_graph_delete_curve", "Delete Curve", OPTYPE_REGISTER | OPTYPE_UNDO, "delete_curve_exec"),
    op("CLIP_OT_graph_delete_knot", "Delete Knot", OPTYPE_REGISTER | OPTYPE_UNDO, "delete_knot_exec"),
    op("CLIP_OT_graph_view_all", "View All", OPTYPE_REGISTER, "view_all_exec"),
    op("CLIP_OT_graph_center_current_frame", "Center Current Frame", OPTYPE_REGISTER, "center_current_frame_exec"),
    op("CLIP_OT_graph_disable_markers", "Disable Markers", OPTYPE_REGISTER | OPTYPE_UNDO, "graph_disable_markers_exec"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> GraphState {
        GraphState { view: SC_VIEW_GRAPH, has_clip: true, space_flag: SC_SHOW_GRAPH_TRACKS_MOTION,
            tracks: vec![Track { name: "T".into(), flag: 0, selected: true, hidden: false,
                markers: vec![
                    Marker { frame: 1, pos: [0.0, 0.0], flag: 0, error: 0.1 },
                    Marker { frame: 2, pos: [0.1, 0.0], flag: 0, error: 0.2 },
                    Marker { frame: 3, pos: [0.3, 0.0], flag: 0, error: 0.3 },
                ] }] }
    }
    #[test] fn select_and_disable() {
        let mut sc = state();
        let data = MouseSelectData { frame: 2.0, value: 0.1, extend: false, threshold: 0.5 };
        assert_eq!(select_exec(&mut sc, &data, false), OPERATOR_FINISHED);
        assert!(sc.tracks[0].markers[1].flag & MARKER_GRAPH_SEL_X != 0);
        assert_eq!(graph_disable_markers_exec(&mut sc, DisableAction::Disable), OPERATOR_FINISHED);
        assert!(sc.tracks[0].markers[1].flag & MARKER_DISABLED != 0);
    }
    #[test] fn box_view_delete() {
        let mut sc = state();
        assert_eq!(box_select_graph_exec(&mut sc, 1.0, 3.0, -1.0, 1.0, SEL_SELECT), OPERATOR_FINISHED);
        let r = view_all_exec(&sc).unwrap();
        assert_eq!(r.x_max, 3.0);
        assert_eq!(delete_knot_exec(&mut sc), OPERATOR_FINISHED);
        assert!(sc.tracks[0].markers.len() < 3);
        assert_eq!(OPERATORS.len(), 8);
    }
}
