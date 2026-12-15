//! Clip graph drawing: motion/error curves, frame lines.
//! Original: `source/blender/editors/space_clip/clip_graph_draw.cc` (292 lines).
//! STATUS: written-partial — omitted: GPU batch drawing, theme lookup.
//! Draw-plan (polylines/points) computed from curve stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_graph_draw.cc";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_tracking_types.h.
pub const SC_SHOW_GRAPH_FRAMES: i32 = 1 << 14;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: i32 = 1 << 15;
pub const SC_SHOW_GRAPH_SEL_ONLY: i32 = 1 << 19;
pub const SC_SHOW_GRAPH_HIDDEN: i32 = 1 << 20;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: i32 = 1 << 21;
pub const MARKER_GRAPH_SEL_X: i32 = 1 << 2;
pub const MARKER_GRAPH_SEL_Y: i32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueSource { SpeedX = 0, SpeedY = 1, ReprojectionError = 2 }
impl ValueSource {
    pub fn axis_color(&self) -> &'static str {
        match self { Self::SpeedX => "TH_AXIS_X", Self::SpeedY => "TH_AXIS_Y", Self::ReprojectionError => "TH_AXIS_Z" }
    }
    pub fn visible(&self, space_flag: i32) -> bool {
        match self {
            Self::SpeedX | Self::SpeedY => space_flag & SC_SHOW_GRAPH_TRACKS_MOTION != 0,
            Self::ReprojectionError => space_flag & SC_SHOW_GRAPH_TRACKS_ERROR != 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Knot { pub frame: i32, pub value: f32, pub flag: i32 }
impl Knot {
    pub fn selected_for(&self, source: ValueSource) -> bool {
        match source {
            ValueSource::SpeedX => self.flag & MARKER_GRAPH_SEL_X != 0,
            ValueSource::SpeedY => self.flag & MARKER_GRAPH_SEL_Y != 0,
            ValueSource::ReprojectionError => self.flag & (MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y) != 0,
        }
    }
}
#[derive(Clone, Debug)]
pub struct CurveSegment { pub knots: Vec<Knot>, pub is_point: bool }
#[derive(Clone, Debug)]
pub struct TrackCurves {
    pub name: String, pub selected: bool, pub hidden: bool,
    pub speed_x: Vec<CurveSegment>, pub speed_y: Vec<CurveSegment>, pub error: Vec<CurveSegment>,
}
impl TrackCurves {
    pub fn segments(&self, source: ValueSource) -> &[CurveSegment] {
        match source {
            ValueSource::SpeedX => &self.speed_x,
            ValueSource::SpeedY => &self.speed_y,
            ValueSource::ReprojectionError => &self.error,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawPrim {
    Polyline { points: Vec<[f32; 2]>, color: &'static str },
    Points { points: Vec<[f32; 2]>, color: &'static str, size: f32 },
    VerticalLine { x: f32, color: &'static str },
    HorizontalLine { y: f32, color: &'static str },
}

#[derive(Clone, Copy, Debug)]
pub struct GraphView {
    pub space_flag: i32,
    /// View2D mapping: screen = (frame - x_min)*x_scale, (value - y_min)*y_scale.
    pub x_min: f32, pub x_scale: f32, pub y_min: f32, pub y_scale: f32,
    pub current_frame: i32, pub frame_start: i32, pub frame_end: i32,
}
impl GraphView {
    pub fn to_screen(&self, frame: f32, value: f32) -> [f32; 2] {
        [(frame - self.x_min) * self.x_scale, (value - self.y_min) * self.y_scale]
    }
    pub fn track_visible(&self, t: &TrackCurves) -> bool {
        if t.hidden && self.space_flag & SC_SHOW_GRAPH_HIDDEN == 0 { return false; }
        if self.space_flag & SC_SHOW_GRAPH_SEL_ONLY != 0 && !t.selected { return false; }
        true
    }
}

/// Segment callbacks (`tracking_segment_*_cb`) folded into plan building.
pub fn draw_segment(view: &GraphView, seg: &CurveSegment, source: ValueSource, out: &mut Vec<DrawPrim>) {
    if seg.knots.is_empty() { return; }
    let pts: Vec<[f32; 2]> = seg.knots.iter().map(|k| view.to_screen(k.frame as f32, k.value)).collect();
    if seg.is_point || pts.len() == 1 {
        out.push(DrawPrim::Points { points: pts.clone(), color: source.axis_color(), size: 5.0 });
    } else {
        out.push(DrawPrim::Polyline { points: pts, color: source.axis_color() });
    }
    // Knot handles, selected highlighted.
    for k in &seg.knots {
        out.push(DrawPrim::Points {
            points: vec![view.to_screen(k.frame as f32, k.value)],
            color: if k.selected_for(source) { "TH_HANDLE_VERTEX_SELECT" } else { "TH_HANDLE_VERTEX" },
            size: 3.0,
        });
    }
}

pub fn draw_tracks_motion_and_error_curves(view: &GraphView, tracks: &[TrackCurves]) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    for source in [ValueSource::SpeedX, ValueSource::SpeedY, ValueSource::ReprojectionError] {
        if !source.visible(view.space_flag) { continue; }
        for t in tracks.iter().filter(|t| view.track_visible(t)) {
            for seg in t.segments(source) {
                draw_segment(view, seg, source, &mut out);
            }
        }
    }
    out
}

/// Frame gridlines + current frame (`draw_frame_curves`).
pub fn draw_frame_curves(view: &GraphView) -> Vec<DrawPrim> {
    let mut out = Vec::new();
    if view.space_flag & SC_SHOW_GRAPH_FRAMES != 0 {
        for f in view.frame_start..=view.frame_end {
            out.push(DrawPrim::VerticalLine { x: view.to_screen(f as f32, 0.0)[0], color: "TH_GRID" });
        }
    }
    out.push(DrawPrim::HorizontalLine { y: view.to_screen(0.0, 0.0)[1], color: "TH_AXIS" });
    out.push(DrawPrim::VerticalLine { x: view.to_screen(view.current_frame as f32, 0.0)[0], color: "TH_CFRAME" });
    out
}

/// `clip_draw_graph`
pub fn clip_draw_graph(view: &GraphView, tracks: &[TrackCurves]) -> Vec<DrawPrim> {
    let mut out = draw_frame_curves(view);
    out.extend(draw_tracks_motion_and_error_curves(view, tracks));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> GraphView {
        GraphView { space_flag: SC_SHOW_GRAPH_TRACKS_MOTION | SC_SHOW_GRAPH_FRAMES,
            x_min: 0.0, x_scale: 10.0, y_min: -1.0, y_scale: 100.0,
            current_frame: 5, frame_start: 1, frame_end: 10 }
    }
    fn track() -> TrackCurves {
        TrackCurves { name: "T".into(), selected: true, hidden: false,
            speed_x: vec![CurveSegment { is_point: false, knots: vec![
                Knot { frame: 1, value: 0.0, flag: MARKER_GRAPH_SEL_X },
                Knot { frame: 2, value: 0.5, flag: 0 }] }],
            speed_y: vec![], error: vec![CurveSegment { is_point: true,
                knots: vec![Knot { frame: 1, value: 0.2, flag: 0 }] }] }
    }
    #[test] fn curves_respect_flags() {
        let plan = clip_draw_graph(&view(), &[track()]);
        // Error curve hidden (flag off), speed_x polyline present.
        assert!(plan.iter().any(|p| matches!(p, DrawPrim::Polyline { color: "TH_AXIS_X", .. })));
        assert!(!plan.iter().any(|p| matches!(p, DrawPrim::Polyline { color: "TH_AXIS_Z", .. })));
        let mut v = view(); v.space_flag |= SC_SHOW_GRAPH_SEL_ONLY;
        let mut t = track(); t.selected = false;
        assert!(!draw_tracks_motion_and_error_curves(&v, &[t]).iter()
            .any(|p| matches!(p, DrawPrim::Polyline { .. })));
    }
    #[test] fn frame_lines() {
        let plan = draw_frame_curves(&view());
        assert_eq!(plan.iter().filter(|p| matches!(p, DrawPrim::VerticalLine { .. })).count(), 11);
    }
}
