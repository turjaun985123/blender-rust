//! Rust equivalent of upstream `wm_gesture.cc`: gesture records,
//! creation/teardown and draw-command generation over stand-in
//! window/region/event records. GPU immediate-mode drawing is returned
//! as recorded draw commands with the exact upstream colours, dash
//! widths and segment counts, not executed.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_gesture.cc";
pub const ORIGINAL_LINES: u32 = 599;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode painting returned as recorded draw commands; lasso bitmap fill rasterisation recorded, geometry/bounds computed";

/// Gesture types (WM_types.hh).
pub const WM_GESTURE_LINES: i32 = 1;
pub const WM_GESTURE_RECT: i32 = 2;
pub const WM_GESTURE_CROSS_RECT: i32 = 3;
pub const WM_GESTURE_LASSO: i32 = 4;
pub const WM_GESTURE_CIRCLE: i32 = 5;
pub const WM_GESTURE_STRAIGHTLINE: i32 = 6;
pub const WM_GESTURE_POLYLINE: i32 = 7;

/// Modal states (wm_event_types.hh); only NOP is set at creation here.
pub const GESTURE_MODAL_CANCEL: i32 = 1;
pub const GESTURE_MODAL_CONFIRM: i32 = 2;
pub const GESTURE_MODAL_SELECT: i32 = 3;
pub const GESTURE_MODAL_DESELECT: i32 = 4;
pub const GESTURE_MODAL_NOP: i32 = 5;
pub const GESTURE_MODAL_CIRCLE_ADD: i32 = 6;
pub const GESTURE_MODAL_CIRCLE_SUB: i32 = 7;
pub const GESTURE_MODAL_BEGIN: i32 = 8;
pub const GESTURE_MODAL_IN: i32 = 9;
pub const GESTURE_MODAL_OUT: i32 = 10;
pub const GESTURE_MODAL_CIRCLE_SIZE: i32 = 11;
pub const GESTURE_MODAL_MOVE: i32 = 12;
pub const GESTURE_MODAL_SNAP: i32 = 13;
pub const GESTURE_MODAL_FLIP: i32 = 14;

/// Reserved capacities at creation.
pub const LASSO_POINTS_RESERVE: usize = 1024;
pub const POLYLINE_POINTS_RESERVE: usize = 64;

/// Draw constants, verified against the upstream draw functions.
pub const FILL_ALPHA: f32 = 0.05;
pub const DASH_COLOR: [f32; 4] = [0.4, 0.4, 0.4, 1.0];
pub const DASH_COLOR2: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const DASH_UFACTOR: f32 = 0.5;
pub const DASH_WIDTH_LINE: f32 = 8.0;
pub const DASH_WIDTH_RECT: f32 = 8.0;
pub const DASH_WIDTH_CIRCLE: f32 = 4.0;
pub const DASH_WIDTH_LASSO: f32 = 2.0;
pub const DASH_WIDTH_CROSS: f32 = 8.0;
pub const CIRCLE_SEGMENTS: u32 = 40;
/// Active-side gradient: length 150 * UI scale, start colour below.
pub const ACTIVE_SIDE_GRADIENT_LENGTH: f32 = 150.0;
pub const ACTIVE_SIDE_GRADIENT_START: [f32; 4] = [0.2, 0.2, 0.2, 0.4];
pub const ACTIVE_SIDE_GRADIENT_END: [f32; 4] = [0.0, 0.0, 0.0, 0.0];
/// Smooth-stroke indicator.
pub const SMOOTH_INDICATOR_COLOR: [f32; 3] = [1.0, 0.39, 0.39];
pub const SMOOTH_INDICATOR_ALPHA: f32 = 0.8;
pub const SMOOTH_INDICATOR_RADIUS: f32 = 4.0;
pub const SMOOTH_INDICATOR_LINE_WIDTH: f32 = 1.25;
pub const SMOOTH_INDICATOR_DARK_FACTOR: f32 = 0.40;
/// Filled-lasso shuffle colour (red channel only, additive premult).
pub const LASSO_FILL_SHUFFLE: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
pub const GESTURE_LINE_WIDTH: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn new(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Self {
        Self { xmin, xmax, ymin, ymax }
    }
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn is_empty(&self) -> bool {
        self.xmin >= self.xmax || self.ymin >= self.ymax
    }
    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.xmin += dx;
        self.xmax += dx;
        self.ymin += dy;
        self.ymax += dy;
    }
    pub fn intersect(&self, other: &RectI) -> RectI {
        RectI::new(
            self.xmin.max(other.xmin),
            self.xmax.min(other.xmax),
            self.ymin.max(other.ymin),
            self.ymax.min(other.ymax),
        )
    }
    pub fn contains(&self, xy: [i32; 2]) -> bool {
        xy[0] >= self.xmin && xy[0] < self.xmax && xy[1] >= self.ymin && xy[1] < self.ymax
    }
}

/// Stand-in for the event fields `WM_gesture_new` reads. `drag_start_xy`
/// is `WM_event_drag_start_xy(event)` resolved by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GestureEvent {
    pub event_type: i32,
    pub modifier: i32,
    pub keymodifier: i32,
    pub drag_start_xy: [i32; 2],
}

/// `wmGesture` stand-in. Rect-based gestures keep the rect in `rect`
/// (upstream `customdata`); circle stores centre in xmin/ymin and the
/// radius in xmax, initialised by the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct Gesture {
    pub gesture_type: i32,
    pub event_type: i32,
    pub event_modifier: i32,
    pub event_keymodifier: i32,
    pub winrct: RectI,
    pub modal_state: i32,
    pub move_: bool,
    pub is_active: bool,
    pub is_active_prev: bool,
    pub wait_for_input: bool,
    pub use_flip: bool,
    pub use_snap: bool,
    pub use_smooth: bool,
    pub draw_active_side: bool,
    pub rect: Option<RectI>,
    pub lasso_points: Vec<[f32; 2]>,
    pub polyline_points: Vec<[i16; 2]>,
    pub mval: [i32; 2],
    pub has_edge_pan: bool,
    pub has_user_data: bool,
}

impl Gesture {
    pub fn is_rect_based(&self) -> bool {
        matches!(
            self.gesture_type,
            WM_GESTURE_RECT | WM_GESTURE_CROSS_RECT | WM_GESTURE_CIRCLE | WM_GESTURE_STRAIGHTLINE
        )
    }
    pub fn is_lasso_based(&self) -> bool {
        matches!(self.gesture_type, WM_GESTURE_LINES | WM_GESTURE_LASSO)
    }
}

/// Window stand-in: the gesture list plus the screen redraw tag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GestureWindow {
    pub gestures: Vec<Gesture>,
    pub has_active_screen: bool,
    pub do_draw_gesture: bool,
    pub native_pixel_size: [i32; 2],
}

/// `WM_gesture_new`: appends to the window list and seeds geometry in
/// region-local coordinates. Returns the index of the new gesture.
pub fn gesture_new(
    win: &mut GestureWindow,
    region_winrct: RectI,
    event: &GestureEvent,
    gesture_type: i32,
) -> usize {
    let local = [
        event.drag_start_xy[0] - region_winrct.xmin,
        event.drag_start_xy[1] - region_winrct.ymin,
    ];
    let mut gesture = Gesture {
        gesture_type,
        event_type: event.event_type,
        event_modifier: event.modifier,
        event_keymodifier: event.keymodifier,
        winrct: region_winrct,
        modal_state: GESTURE_MODAL_NOP,
        move_: false,
        is_active: false,
        is_active_prev: false,
        wait_for_input: false,
        use_flip: false,
        use_snap: false,
        use_smooth: false,
        draw_active_side: false,
        rect: None,
        lasso_points: Vec::new(),
        polyline_points: Vec::new(),
        mval: [0, 0],
        has_edge_pan: false,
        has_user_data: false,
    };
    match gesture_type {
        WM_GESTURE_RECT | WM_GESTURE_CROSS_RECT | WM_GESTURE_STRAIGHTLINE => {
            gesture.rect = Some(RectI::new(local[0], local[0], local[1], local[1]));
        }
        WM_GESTURE_CIRCLE => {
            // xmax (radius) is caller-initialised; start zeroed.
            gesture.rect = Some(RectI::new(local[0], 0, local[1], 0));
        }
        WM_GESTURE_LINES | WM_GESTURE_LASSO => {
            gesture.lasso_points.reserve(LASSO_POINTS_RESERVE);
            gesture.lasso_points.push([local[0] as f32, local[1] as f32]);
        }
        WM_GESTURE_POLYLINE => {
            gesture.polyline_points.reserve(POLYLINE_POINTS_RESERVE);
            let point = [local[0] as i16, local[1] as i16];
            gesture.polyline_points.push(point);
            gesture.mval = [point[0] as i32, point[1] as i32];
        }
        _ => {}
    }
    win.gestures.push(gesture);
    win.gestures.len() - 1
}

/// What `WM_gesture_end` frees, for the caller's bookkeeping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GestureFreeReport {
    pub freed_rect: bool,
    pub freed_user_data: bool,
    pub freed_edge_pan: bool,
}

/// `WM_gesture_end`: remove one gesture by index.
pub fn gesture_end(win: &mut GestureWindow, index: usize) -> Option<GestureFreeReport> {
    if index >= win.gestures.len() {
        return None;
    }
    let gesture = win.gestures.remove(index);
    Some(GestureFreeReport {
        freed_rect: gesture.rect.is_some(),
        freed_user_data: gesture.has_user_data,
        freed_edge_pan: gesture.has_edge_pan,
    })
}

/// `WM_gestures_free_all` and `WM_gestures_remove` are identical upstream:
/// drain the list from the head. Returns how many were freed.
pub fn gestures_free_all(win: &mut GestureWindow) -> usize {
    let count = win.gestures.len();
    win.gestures.clear();
    count
}
pub fn gestures_remove(win: &mut GestureWindow) -> usize {
    gestures_free_all(win)
}

/// `WM_gesture_is_modal_first`: no gesture counts as first.
pub fn gesture_is_modal_first(gesture: Option<&Gesture>) -> bool {
    match gesture {
        None => true,
        Some(g) => !g.is_active_prev,
    }
}

/// `wm_gesture_tag_redraw`.
pub fn gesture_tag_redraw(win: &mut GestureWindow) {
    if win.has_active_screen {
        win.do_draw_gesture = true;
    }
}

/// Recorded draw commands (`wm_gesture_draw` family).
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    SetLineWidth(f32),
    SetViewport(RectI),
    ActiveSideGradient { quad: [[f32; 2]; 4], start: [f32; 4], end: [f32; 4] },
    DashedLine { from: [f32; 2], to: [f32; 2], dash_width: f32 },
    DashedRectWire { rect: RectI, dash_width: f32 },
    FilledRect { rect: RectI, alpha: f32 },
    FilledCircle { center: [f32; 2], radius: f32, segments: u32, alpha: f32 },
    DashedCircleWire { center: [f32; 2], radius: f32, segments: u32, dash_width: f32 },
    /// Filled lasso bitmap over `bounds` (region-local), additive premult.
    FilledLasso { bounds: RectI, point_count: usize },
    DashedPolyline { points: Vec<[f32; 2]>, closed_loop: bool, dash_width: f32 },
    SmoothStrokeIndicator { mval: [i32; 2], last: [f32; 2], radius: f32 },
    StartVertexCircle { center: [f32; 2] },
    CrossLines { horizontal: [[f32; 2]; 2], vertical: [[f32; 2]; 2], dash_width: f32 },
}

fn normalize2(v: [f32; 2]) -> [f32; 2] {
    let len = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if len == 0.0 {
        [0.0, 0.0]
    } else {
        [v[0] / len, v[1] / len]
    }
}

/// `wm_gesture_draw_line_active_side`: gradient quad offset orthogonally
/// from the line; `flip` picks the side, length scales with UI scale.
pub fn draw_line_active_side(rect: &RectI, flip: bool, ui_scale: f32) -> DrawCommand {
    let start = [rect.xmin as f32, rect.ymin as f32];
    let end = [rect.xmax as f32, rect.ymax as f32];
    let dir = normalize2([end[0] - start[0], end[1] - start[1]]);
    // Ortho of (x, y) upstream is (-y, x); negated when not flipped.
    let mut gradient_dir = [-dir[1], dir[0]];
    if !flip {
        gradient_dir = [-gradient_dir[0], -gradient_dir[1]];
    }
    let length = ACTIVE_SIDE_GRADIENT_LENGTH * ui_scale;
    gradient_dir = [gradient_dir[0] * length, gradient_dir[1] * length];
    DrawCommand::ActiveSideGradient {
        quad: [
            start,
            end,
            [end[0] + gradient_dir[0], end[1] + gradient_dir[1]],
            [start[0] + gradient_dir[0], start[1] + gradient_dir[1]],
        ],
        start: ACTIVE_SIDE_GRADIENT_START,
        end: ACTIVE_SIDE_GRADIENT_END,
    }
}

/// `wm_gesture_draw_line`.
pub fn draw_line(gesture: &Gesture, ui_scale: f32) -> Vec<DrawCommand> {
    let mut cmds = Vec::new();
    if let Some(rect) = &gesture.rect {
        if gesture.draw_active_side {
            cmds.push(draw_line_active_side(rect, gesture.use_flip, ui_scale));
        }
        cmds.push(DrawCommand::DashedLine {
            from: [rect.xmin as f32, rect.ymin as f32],
            to: [rect.xmax as f32, rect.ymax as f32],
            dash_width: DASH_WIDTH_LINE,
        });
        cmds.push(DrawCommand::StartVertexCircle {
            center: [rect.xmin as f32, rect.ymin as f32],
        });
    }
    cmds
}

/// `wm_gesture_draw_rect`: translucent fill, then dashed wire.
pub fn draw_rect(gesture: &Gesture) -> Vec<DrawCommand> {
    match &gesture.rect {
        Some(rect) => vec![
            DrawCommand::FilledRect { rect: *rect, alpha: FILL_ALPHA },
            DrawCommand::DashedRectWire { rect: *rect, dash_width: DASH_WIDTH_RECT },
        ],
        None => Vec::new(),
    }
}

/// `wm_gesture_draw_circle`: centre xmin/ymin, radius xmax, 40 segments.
pub fn draw_circle(gesture: &Gesture) -> Vec<DrawCommand> {
    match &gesture.rect {
        Some(rect) => {
            let center = [rect.xmin as f32, rect.ymin as f32];
            let radius = rect.xmax as f32;
            vec![
                DrawCommand::FilledCircle {
                    center,
                    radius,
                    segments: CIRCLE_SEGMENTS,
                    alpha: FILL_ALPHA,
                },
                DrawCommand::DashedCircleWire {
                    center,
                    radius,
                    segments: CIRCLE_SEGMENTS,
                    dash_width: DASH_WIDTH_CIRCLE,
                },
            ]
        }
        None => Vec::new(),
    }
}

/// Bounds of lasso/polyline points (plus optional extra point), clipped
/// to the region exactly as `draw_filled_lasso` does: boundbox, shift to
/// window space, intersect with winrct, shift back. `None` when empty.
pub fn lasso_fill_bounds(gesture: &Gesture, extra: Option<[i32; 2]>) -> Option<RectI> {
    let mut points: Vec<[i32; 2]> = if gesture.gesture_type == WM_GESTURE_POLYLINE {
        gesture.polyline_points.iter().map(|p| [p[0] as i32, p[1] as i32]).collect()
    } else {
        gesture.lasso_points.iter().map(|p| [p[0] as i32, p[1] as i32]).collect()
    };
    if let Some(extra) = extra {
        points.push(extra);
    }
    if points.is_empty() {
        return None;
    }
    let mut rect = RectI::new(points[0][0], points[0][0], points[0][1], points[0][1]);
    for p in &points[1..] {
        rect.xmin = rect.xmin.min(p[0]);
        rect.xmax = rect.xmax.max(p[0]);
        rect.ymin = rect.ymin.min(p[1]);
        rect.ymax = rect.ymax.max(p[1]);
    }
    rect.translate(gesture.winrct.xmin, gesture.winrct.ymin);
    rect = gesture.winrct.intersect(&rect);
    rect.translate(-gesture.winrct.xmin, -gesture.winrct.ymin);
    if rect.is_empty() {
        None
    } else {
        Some(rect)
    }
}

/// `draw_filled_lasso` / `draw_filled_lasso_px_cb` (span callback is
/// rasterisation; recorded as one bounded fill command).
pub fn draw_filled_lasso(gesture: &Gesture, extra: Option<[i32; 2]>) -> Vec<DrawCommand> {
    match lasso_fill_bounds(gesture, extra) {
        Some(bounds) => vec![DrawCommand::FilledLasso {
            bounds,
            point_count: gesture.lasso_points.len() + gesture.polyline_points.len(),
        }],
        None => Vec::new(),
    }
}

/// `draw_lasso_smooth_stroke_indicator`.
pub fn draw_smooth_stroke_indicator(gesture: &Gesture) -> Vec<DrawCommand> {
    match gesture.lasso_points.last() {
        Some(last) => vec![DrawCommand::SmoothStrokeIndicator {
            mval: gesture.mval,
            last: *last,
            radius: SMOOTH_INDICATOR_RADIUS,
        }],
        None => Vec::new(),
    }
}

/// `wm_gesture_draw_lasso`: filled for lasso, outline loop vs strip.
pub fn draw_lasso(gesture: &Gesture, filled: bool) -> Vec<DrawCommand> {
    let mut cmds = Vec::new();
    if filled {
        cmds.extend(draw_filled_lasso(gesture, None));
    }
    if gesture.use_smooth {
        cmds.extend(draw_smooth_stroke_indicator(gesture));
    }
    cmds.push(DrawCommand::DashedPolyline {
        points: gesture.lasso_points.clone(),
        closed_loop: gesture.gesture_type == WM_GESTURE_LASSO,
        dash_width: DASH_WIDTH_LASSO,
    });
    cmds
}

/// `wm_gesture_draw_polyline` (+ start vertex circle).
pub fn draw_polyline(gesture: &Gesture) -> Vec<DrawCommand> {
    let points: Vec<[f32; 2]> =
        gesture.polyline_points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
    let mut cmds = draw_filled_lasso(gesture, Some(gesture.mval));
    if let Some(first) = points.first() {
        cmds.push(DrawCommand::StartVertexCircle { center: *first });
    }
    cmds.push(DrawCommand::DashedPolyline {
        points,
        closed_loop: false,
        dash_width: DASH_WIDTH_LASSO,
    });
    cmds
}

/// `wm_gesture_draw_cross`: full-window dashed cross through rect origin.
pub fn draw_cross(win: &GestureWindow, gesture: &Gesture) -> Vec<DrawCommand> {
    match &gesture.rect {
        Some(rect) => {
            let (w, h) = (win.native_pixel_size[0] as f32, win.native_pixel_size[1] as f32);
            let (x, y) = (rect.xmin as f32, rect.ymin as f32);
            vec![DrawCommand::CrossLines {
                horizontal: [[x - w, y], [x + w, y]],
                vertical: [[x, y - h], [x, y + h]],
                dash_width: DASH_WIDTH_CROSS,
            }]
        }
        None => Vec::new(),
    }
}

/// `wm_gesture_draw`: line width 1, viewport per gesture, dispatch by
/// type; cross-rect draws the cross until active, then the rect.
pub fn gesture_draw(win: &GestureWindow, ui_scale: f32) -> Vec<DrawCommand> {
    let mut cmds = vec![DrawCommand::SetLineWidth(GESTURE_LINE_WIDTH)];
    for gesture in &win.gestures {
        cmds.push(DrawCommand::SetViewport(gesture.winrct));
        match gesture.gesture_type {
            WM_GESTURE_RECT => cmds.extend(draw_rect(gesture)),
            WM_GESTURE_CIRCLE => cmds.extend(draw_circle(gesture)),
            WM_GESTURE_CROSS_RECT => {
                if gesture.is_active {
                    cmds.extend(draw_rect(gesture));
                } else {
                    cmds.extend(draw_cross(win, gesture));
                }
            }
            WM_GESTURE_LINES => cmds.extend(draw_lasso(gesture, false)),
            WM_GESTURE_LASSO => cmds.extend(draw_lasso(gesture, true)),
            WM_GESTURE_STRAIGHTLINE => cmds.extend(draw_line(gesture, ui_scale)),
            WM_GESTURE_POLYLINE => cmds.extend(draw_polyline(gesture)),
            _ => {}
        }
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;
    fn win() -> GestureWindow {
        GestureWindow { has_active_screen: true, native_pixel_size: [800, 600], ..Default::default() }
    }
    fn event() -> GestureEvent {
        GestureEvent { event_type: 1, modifier: 2, keymodifier: 3, drag_start_xy: [110, 220] }
    }
    #[test]
    fn new_seeds_region_local_geometry() {
        let mut w = win();
        let region = RectI::new(100, 500, 200, 600);
        let i = gesture_new(&mut w, region, &event(), WM_GESTURE_RECT);
        assert_eq!(w.gestures[i].rect, Some(RectI::new(10, 10, 20, 20)));
        assert_eq!(w.gestures[i].modal_state, GESTURE_MODAL_NOP);
        let j = gesture_new(&mut w, region, &event(), WM_GESTURE_LASSO);
        assert_eq!(w.gestures[j].lasso_points, vec![[10.0, 20.0]]);
        let k = gesture_new(&mut w, region, &event(), WM_GESTURE_POLYLINE);
        assert_eq!(w.gestures[k].mval, [10, 20]);
        let c = gesture_new(&mut w, region, &event(), WM_GESTURE_CIRCLE);
        assert_eq!(w.gestures[c].rect, Some(RectI::new(10, 0, 20, 0)));
    }
    #[test]
    fn end_free_and_modal_first() {
        let mut w = win();
        gesture_new(&mut w, RectI::new(0, 10, 0, 10), &event(), WM_GESTURE_RECT);
        assert!(gesture_is_modal_first(None));
        assert!(gesture_is_modal_first(w.gestures.first()));
        w.gestures[0].is_active_prev = true;
        assert!(!gesture_is_modal_first(w.gestures.first()));
        assert_eq!(gesture_end(&mut w, 0).map(|r| r.freed_rect), Some(true));
        assert_eq!(gestures_free_all(&mut w), 0);
    }
    #[test]
    fn draw_dispatch_cross_then_rect() {
        let mut w = win();
        let i = gesture_new(&mut w, RectI::new(0, 800, 0, 600), &event(), WM_GESTURE_CROSS_RECT);
        let cmds = gesture_draw(&w, 1.0);
        assert!(cmds.iter().any(|c| matches!(c, DrawCommand::CrossLines { .. })));
        w.gestures[i].is_active = true;
        let cmds = gesture_draw(&w, 1.0);
        assert!(cmds.iter().any(|c| matches!(c, DrawCommand::DashedRectWire { .. })));
        gesture_tag_redraw(&mut w);
        assert!(w.do_draw_gesture);
    }
    #[test]
    fn lasso_bounds_clip_to_region() {
        let mut w = win();
        let i = gesture_new(&mut w, RectI::new(0, 100, 0, 100), &event(), WM_GESTURE_LASSO);
        w.gestures[i].lasso_points = vec![[-10.0, 10.0], [50.0, 90.0]];
        assert_eq!(lasso_fill_bounds(&w.gestures[i], None), Some(RectI::new(0, 50, 10, 90)));
    }
}
