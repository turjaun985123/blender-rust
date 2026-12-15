//! Clip dopesheet operators: select channel, view all.
//! Original: `source/blender/editors/space_clip/clip_dopesheet_ops.cc` (198 lines).
//! STATUS: written-partial — omitted: wmOperator/event plumbing, View2D
//! mutation. Operator table + exec logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_dopesheet_ops.cc";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h SC_VIEW_DOPESHEET=2; DNA_tracking_types.h.
pub const SC_VIEW_DOPESHEET: i16 = 2;
pub const TRACK_DOPE_SEL: i32 = 1 << 10;
pub const TRACKING_DOPE_SELECTED_ONLY: i32 = 1 << 3;
pub const OPERATOR_FINISHED: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPTYPE_REGISTER: i32 = 1 << 0;
pub const OPTYPE_UNDO: i32 = 1 << 1;
pub const EXTRA_SCROLL_PAD: f32 = 100.0;

#[derive(Clone, Debug)]
pub struct DopeTrack { pub name: String, pub flag: i32, pub frames: Vec<i32> }
impl DopeTrack {
    pub fn selected(&self) -> bool { self.flag & TRACK_DOPE_SEL != 0 }
}
#[derive(Clone, Debug)]
pub struct SpaceClipState {
    pub view: i16, pub has_clip: bool, pub tracking_flag: i32,
    pub tracks: Vec<DopeTrack>, pub widget_unit: f32, pub time_scrub_margin_y: f32,
}
impl SpaceClipState {
    pub fn channel_step(&self) -> f32 { 0.9 * self.widget_unit }
    pub fn channel_first(&self) -> f32 { -self.time_scrub_margin_y - 0.5 * self.widget_unit }
    pub fn channel_y(&self, i: usize) -> f32 { self.channel_first() - i as f32 * self.channel_step() }
    pub fn visible_indices(&self) -> Vec<usize> {
        let sel_only = self.tracking_flag & TRACKING_DOPE_SELECTED_ONLY != 0;
        self.tracks.iter().enumerate()
            .filter(|(_, t)| !sel_only || t.selected()).map(|(i, _)| i).collect()
    }
}

pub fn space_clip_dopesheet_poll(sc: &SpaceClipState) -> bool {
    sc.has_clip && sc.view == SC_VIEW_DOPESHEET
}
pub fn dopesheet_select_channel_poll(sc: &SpaceClipState) -> bool { space_clip_dopesheet_poll(sc) }

/// Channel index under a y coordinate, if within a channel band.
pub fn channel_at_y(sc: &SpaceClipState, y: f32) -> Option<usize> {
    let half = 0.4 * sc.widget_unit;
    for (row, idx) in sc.visible_indices().iter().enumerate() {
        let cy = sc.channel_y(row);
        if y >= cy - half && y <= cy + half { return Some(*idx); }
    }
    None
}

/// `dopesheet_select_channel_exec`: plain click selects one channel,
/// extend toggles/adds.
pub fn dopesheet_select_channel_exec(sc: &mut SpaceClipState, y: f32, extend: bool) -> i32 {
    if !dopesheet_select_channel_poll(sc) { return OPERATOR_CANCELLED; }
    let Some(idx) = channel_at_y(sc, y) else { return OPERATOR_CANCELLED };
    if extend {
        sc.tracks[idx].flag ^= TRACK_DOPE_SEL;
    } else {
        for (i, t) in sc.tracks.iter_mut().enumerate() {
            if i == idx { t.flag |= TRACK_DOPE_SEL; } else { t.flag &= !TRACK_DOPE_SEL; }
        }
    }
    OPERATOR_FINISHED
}
pub fn dopesheet_select_channel_invoke(sc: &mut SpaceClipState, mouse_y: f32, extend: bool) -> i32 {
    dopesheet_select_channel_exec(sc, mouse_y, extend)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewRect { pub x_min: f32, pub x_max: f32, pub y_min: f32, pub y_max: f32 }

/// `dopesheet_view_all_exec`: frame range of all markers + channel extent.
pub fn dopesheet_view_all_exec(sc: &SpaceClipState) -> Option<ViewRect> {
    if !space_clip_dopesheet_poll(sc) { return None; }
    let mut f_min = i32::MAX; let mut f_max = i32::MIN;
    for t in &sc.tracks {
        for f in &t.frames { f_min = f_min.min(*f); f_max = f_max.max(*f); }
    }
    if f_min == i32::MAX { return None; }
    let rows = sc.visible_indices().len().max(1);
    Some(ViewRect {
        x_min: f_min as f32, x_max: f_max as f32,
        y_min: sc.channel_y(rows - 1) - 0.4 * sc.widget_unit - EXTRA_SCROLL_PAD,
        y_max: sc.channel_first() + 0.4 * sc.widget_unit,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub flag: i32,
    pub poll: &'static str, pub exec_fn: &'static str, pub invoke_fn: Option<&'static str>,
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "CLIP_OT_dopesheet_select_channel", name: "Select Channel",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, poll: "dopesheet_select_channel_poll",
        exec_fn: "dopesheet_select_channel_exec", invoke_fn: Some("dopesheet_select_channel_invoke") },
    OperatorDef { idname: "CLIP_OT_dopesheet_view_all", name: "View All",
        flag: OPTYPE_REGISTER, poll: "space_clip_dopesheet_poll",
        exec_fn: "dopesheet_view_all_exec", invoke_fn: None },
];
pub fn clip_ot_dopesheet_select_channel() -> &'static OperatorDef { &OPERATORS[0] }
pub fn clip_ot_dopesheet_view_all() -> &'static OperatorDef { &OPERATORS[1] }

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> SpaceClipState {
        SpaceClipState { view: SC_VIEW_DOPESHEET, has_clip: true, tracking_flag: 0,
            widget_unit: 20.0, time_scrub_margin_y: 10.0,
            tracks: vec![
                DopeTrack { name: "A".into(), flag: 0, frames: vec![1, 20] },
                DopeTrack { name: "B".into(), flag: 0, frames: vec![5, 30] },
            ] }
    }
    #[test] fn select_channel() {
        let mut sc = state();
        let y = sc.channel_y(1);
        assert_eq!(dopesheet_select_channel_exec(&mut sc, y, false), OPERATOR_FINISHED);
        assert!(sc.tracks[1].selected() && !sc.tracks[0].selected());
        assert_eq!(dopesheet_select_channel_exec(&mut sc, 10_000.0, false), OPERATOR_CANCELLED);
    }
    #[test] fn view_all() {
        let r = dopesheet_view_all_exec(&state()).unwrap();
        assert_eq!((r.x_min, r.x_max), (1.0, 30.0));
        assert_eq!(OPERATORS.len(), 2);
    }
}
