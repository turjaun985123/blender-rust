//! Clip dopesheet drawing: channels, keyframe strips, coverage.
//! Original: `source/blender/editors/space_clip/clip_dopesheet_draw.cc` (418 lines).
//! STATUS: written-partial — omitted: GPU immediate-mode drawing, theme
//! colour lookup, font rendering. Modelled as a draw-plan (quads/points/
//! text) computed from track/marker stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_dopesheet_draw.cc";
pub const ORIGINAL_LINES: u32 = 418;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_tracking_types.h.
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_CUSTOMCOLOR: i32 = 1 << 7;
pub const TRACK_DOPE_SEL: i32 = 1 << 10;
pub const CHANNEL_PAD: f32 = 4.0;
pub const EXTRA_SCROLL_PAD: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage { Bad, Ok }
/// Coverage classification used for strip colouring.
pub fn tracking_coverage(enabled_frames: i32, total_frames: i32) -> Coverage {
    if total_frames <= 0 || enabled_frames * 2 < total_frames { Coverage::Bad } else { Coverage::Ok }
}

#[derive(Clone, Debug)]
pub struct DopeMarker { pub frame: i32, pub flag: i32 }
impl DopeMarker {
    pub fn enabled(&self) -> bool { self.flag & MARKER_DISABLED == 0 }
    pub fn is_keyframe(&self) -> bool { self.flag & MARKER_TRACKED == 0 && self.enabled() }
}
#[derive(Clone, Debug)]
pub struct DopeTrack {
    pub name: String, pub flag: i32, pub color: [f32; 3], pub markers: Vec<DopeMarker>,
}
impl DopeTrack {
    pub fn locked(&self) -> bool { self.flag & TRACK_LOCKED != 0 }
    pub fn dope_selected(&self) -> bool { self.flag & TRACK_DOPE_SEL != 0 }
    pub fn enabled_count(&self) -> i32 { self.markers.iter().filter(|m| m.enabled()).count() as i32 }
    pub fn frame_range(&self) -> Option<(i32, i32)> {
        let frames: Vec<i32> = self.markers.iter().filter(|m| m.enabled()).map(|m| m.frame).collect();
        match (frames.iter().min(), frames.iter().max()) {
            (Some(a), Some(b)) => Some((*a, *b)), _ => None,
        }
    }
}

/// `track_channel_color` — theme slot names as data.
pub fn track_channel_color(track: &DopeTrack, selected_only: bool) -> &'static str {
    if track.dope_selected() { "TH_CHANNEL_SELECT" }
    else if selected_only { "TH_CHANNEL" }
    else { "TH_CHANNEL" }
}
pub fn keyframe_color(selected: bool, long_key: bool) -> &'static str {
    match (selected, long_key) {
        (true, true) => "TH_LONGKEY_SELECT", (true, false) => "TH_KEYTYPE_KEYFRAME_SELECT",
        (false, true) => "TH_LONGKEY", (false, false) => "TH_KEYTYPE_KEYFRAME",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawPrim {
    Quad { x0: f32, y0: f32, x1: f32, y1: f32, color: &'static str },
    KeyframeShape { x: f32, y: f32, size: f32, color: &'static str, selected: bool },
    Text { x: f32, y: f32, text: String, color: &'static str },
    Icon { x: f32, y: f32, icon: &'static str },
    Line { x0: f32, y0: f32, x1: f32, y1: f32, color: &'static str },
}

#[derive(Clone, Copy, Debug)]
pub struct DopeView {
    pub widget_unit: f32, pub time_scrub_margin_y: f32,
    /// View2D: x = (frame - x_min) * x_scale.
    pub x_min: f32, pub x_scale: f32, pub width: f32, pub height: f32,
    pub current_frame: i32, pub selected_only: bool,
}
impl DopeView {
    pub fn frame_to_x(&self, frame: f32) -> f32 { (frame - self.x_min) * self.x_scale }
    pub fn channel_height(&self) -> f32 { 0.8 * self.widget_unit }
    pub fn channel_step(&self) -> f32 { self.channel_height() + 0.1 * self.widget_unit }
    pub fn channel_first(&self) -> f32 {
        -self.time_scrub_margin_y - 0.4 * self.widget_unit - 0.1 * self.widget_unit
    }
    pub fn channel_y(&self, index: usize) -> f32 {
        self.channel_first() - index as f32 * self.channel_step()
    }
    pub fn visible_tracks<'a>(&self, tracks: &'a [DopeTrack]) -> Vec<&'a DopeTrack> {
        tracks.iter().filter(|t| !self.selected_only || t.dope_selected()).collect()
    }
}

/// `draw_keyframe_shape` as a plan primitive; long keys span to next key.
pub fn draw_keyframe_shape(view: &DopeView, x: f32, y: f32, selected: bool, long_key: bool) -> DrawPrim {
    DrawPrim::KeyframeShape { x, y, size: view.channel_height() * 0.5,
        color: keyframe_color(selected, long_key), selected }
}

pub fn clip_draw_dopesheet_background(view: &DopeView, track_count: usize) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    for i in 0..track_count {
        let y = view.channel_y(i);
        let half = view.channel_height() * 0.5;
        out.push(DrawPrim::Quad { x0: 0.0, y0: y - half, x1: view.width, y1: y + half,
            color: if i % 2 == 0 { "TH_CHANNEL" } else { "TH_HEADER" } });
    }
    // Current-frame line.
    let cx = view.frame_to_x(view.current_frame as f32);
    out.push(DrawPrim::Line { x0: cx, y0: -view.height, x1: cx, y1: 0.0, color: "TH_CFRAME" });
    out
}

/// Main strip/keyframe drawing (`clip_draw_dopesheet_main`).
pub fn clip_draw_dopesheet_main(view: &DopeView, tracks: &[DopeTrack], scene_frames: i32) -> Vec<DrawPrim> {
    let mut out = clip_draw_dopesheet_background(view, view.visible_tracks(tracks).len());
    for (i, track) in view.visible_tracks(tracks).iter().enumerate() {
        let y = view.channel_y(i);
        let half = 0.25 * view.widget_unit; // STRIP_HEIGHT_HALF analogue
        if let Some((f0, f1)) = track.frame_range() {
            let cov = tracking_coverage(track.enabled_count(), scene_frames.max(1));
            out.push(DrawPrim::Quad {
                x0: view.frame_to_x(f0 as f32), y0: y - half,
                x1: view.frame_to_x(f1 as f32), y1: y + half,
                color: match cov { Coverage::Ok => "TRACKING_COVERAGE_OK", Coverage::Bad => "TRACKING_COVERAGE_BAD" },
            });
        }
        let keys: Vec<&DopeMarker> = track.markers.iter().filter(|m| m.is_keyframe()).collect();
        for (k, m) in keys.iter().enumerate() {
            let long = keys.get(k + 1).map(|n| n.frame - m.frame > 1).unwrap_or(false);
            out.push(draw_keyframe_shape(view, view.frame_to_x(m.frame as f32), y, track.dope_selected(), long));
        }
    }
    out
}

/// Channel name column (`clip_draw_dopesheet_channels`).
pub fn clip_draw_dopesheet_channels(view: &DopeView, tracks: &[DopeTrack], channel_width: f32) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    for (i, track) in view.visible_tracks(tracks).iter().enumerate() {
        let y = view.channel_y(i);
        let half = view.channel_height() * 0.5;
        out.push(DrawPrim::Quad { x0: 0.0, y0: y - half, x1: channel_width, y1: y + half,
            color: track_channel_color(track, view.selected_only) });
        out.push(DrawPrim::Text { x: CHANNEL_PAD, y, text: track.name.clone(),
            color: if track.dope_selected() { "TH_TEXT_HI" } else { "TH_TEXT" } });
        out.push(DrawPrim::Icon { x: channel_width - view.widget_unit, y,
            icon: if track.locked() { "LOCKED" } else { "UNLOCKED" } });
    }
    out
}

/// Total content height for View2D tot rect (incl. extra scroll pad).
pub fn dopesheet_content_height(view: &DopeView, track_count: usize) -> f32 {
    track_count as f32 * view.channel_step() + EXTRA_SCROLL_PAD
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> DopeView {
        DopeView { widget_unit: 20.0, time_scrub_margin_y: 10.0, x_min: 0.0, x_scale: 2.0,
                   width: 800.0, height: 400.0, current_frame: 10, selected_only: false }
    }
    fn track() -> DopeTrack {
        DopeTrack { name: "T".into(), flag: TRACK_DOPE_SEL, color: [1.0, 0.0, 0.0],
            markers: vec![DopeMarker { frame: 1, flag: 0 },
                          DopeMarker { frame: 5, flag: MARKER_TRACKED },
                          DopeMarker { frame: 9, flag: MARKER_DISABLED }] }
    }
    #[test] fn strips_and_keys() {
        let plan = clip_draw_dopesheet_main(&view(), &[track()], 10);
        assert!(plan.iter().any(|p| matches!(p, DrawPrim::KeyframeShape { .. })));
        assert_eq!(track().frame_range(), Some((1, 5)));
        assert_eq!(tracking_coverage(1, 10), Coverage::Bad);
        assert_eq!(tracking_coverage(9, 10), Coverage::Ok);
    }
    #[test] fn channels() {
        let plan = clip_draw_dopesheet_channels(&view(), &[track()], 200.0);
        assert_eq!(plan.len(), 3);
        assert_eq!(keyframe_color(true, true), "TH_LONGKEY_SELECT");
    }
}
