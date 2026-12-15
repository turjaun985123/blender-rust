//! Rust equivalent of upstream `wm_gesture_ops.cc`: default modal
//! operator callbacks for box/circle/lasso/lines/polyline/straight-line
//! gestures over stand-in gesture/operator/event records. The wrapped
//! operator's exec, modal-handler registration, cursor modal set/restore,
//! edge-pan view updates and area redraws are recorded actions; all
//! modal state transitions, geometry updates and property writes are
//! real logic.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_gesture_ops.cc";
pub const ORIGINAL_LINES: u32 = 1287;
pub const STATUS: &str =
    "written-partial: wrapped operator exec, modal handler/cursor registration, edge-pan view2d updates and redraws recorded, not executed";

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;

pub const WM_GESTURE_LINES: i32 = 1;
pub const WM_GESTURE_RECT: i32 = 2;
pub const WM_GESTURE_CROSS_RECT: i32 = 3;
pub const WM_GESTURE_LASSO: i32 = 4;
pub const WM_GESTURE_CIRCLE: i32 = 5;
pub const WM_GESTURE_STRAIGHTLINE: i32 = 6;
pub const WM_GESTURE_POLYLINE: i32 = 7;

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

/// Edge-pan constants passed to `view2d_edge_pan_init` for box gestures.
pub const GESTURE_EDGE_PAN_INSIDE_PAD: i32 = 2;
pub const GESTURE_EDGE_PAN_OUTSIDE_PAD: i32 = 0;
pub const GESTURE_EDGE_PAN_SPEED_RAMP: f32 = 1.0;
pub const GESTURE_EDGE_PAN_MAX_SPEED: f32 = 26.0;
pub const GESTURE_EDGE_PAN_DELAY: f32 = 0.5;
pub const GESTURE_EDGE_PAN_ZOOM_INFLUENCE: f32 = 0.0;
/// `wm::gesture::POLYLINE_CLICK_RADIUS` (WM_types.hh).
pub const POLYLINE_CLICK_RADIUS: f32 = 15.0;
/// Lasso points are only appended past this distance (x UI scale).
pub const LASSO_MIN_POINT_DISTANCE: f32 = 2.0;
/// Circle size drag factor per pixel of vertical motion.
pub const CIRCLE_SIZE_DRAG_FACTOR: f32 = 0.3;
/// Selection mode enum values written to the `mode` property.
pub const SEL_OP_ADD: i32 = 1;
pub const SEL_OP_SUB: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.xmin += dx;
        self.xmax += dx;
        self.ymin += dy;
        self.ymax += dy;
    }
}

/// Event stand-in. `kind` classifies the upstream `event->type` tests
/// this file makes; `val` carries the modal-map value / KM_* value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    ModalMap,
    MouseMove,
    InbetweenMouseMove,
    LeftMouse,
    MiddleMouse,
    RightMouse,
    EscKey,
    NdofMotion,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GestureEvent {
    pub kind: EventKind,
    pub val: i32,
    pub xy: [i32; 2],
    pub prev_xy: [i32; 2],
    pub is_mouse_drag_or_press: bool,
    pub is_release: bool,
}
impl GestureEvent {
    pub fn modal(val: i32) -> Self {
        Self {
            kind: EventKind::ModalMap,
            val,
            xy: [0, 0],
            prev_xy: [0, 0],
            is_mouse_drag_or_press: false,
            is_release: false,
        }
    }
    pub fn mouse_move(xy: [i32; 2]) -> Self {
        Self {
            kind: EventKind::MouseMove,
            val: 0,
            xy,
            prev_xy: xy,
            is_mouse_drag_or_press: false,
            is_release: false,
        }
    }
}

/// Gesture record (subset of `wmGesture` this file mutates).
#[derive(Clone, Debug, PartialEq)]
pub struct Gesture {
    pub gesture_type: i32,
    pub winrct: RectI,
    pub rect: RectI,
    pub modal_state: i32,
    pub move_: bool,
    pub is_active: bool,
    pub is_active_prev: bool,
    pub wait_for_input: bool,
    pub use_flip: bool,
    pub use_snap: bool,
    pub use_smooth: bool,
    pub draw_active_side: bool,
    pub lasso_points: Vec<[f32; 2]>,
    pub polyline_points: Vec<[i16; 2]>,
    pub mval: [i32; 2],
    pub init_mval_view: [f32; 2],
    pub has_edge_pan: bool,
}
impl Gesture {
    pub fn new(gesture_type: i32, winrct: RectI, start_xy: [i32; 2]) -> Self {
        let local = [start_xy[0] - winrct.xmin, start_xy[1] - winrct.ymin];
        let mut g = Self {
            gesture_type,
            winrct,
            rect: RectI { xmin: local[0], xmax: local[0], ymin: local[1], ymax: local[1] },
            modal_state: GESTURE_MODAL_NOP,
            move_: false,
            is_active: false,
            is_active_prev: false,
            wait_for_input: false,
            use_flip: false,
            use_snap: false,
            use_smooth: false,
            draw_active_side: false,
            lasso_points: Vec::new(),
            polyline_points: Vec::new(),
            mval: local,
            init_mval_view: [0.0, 0.0],
            has_edge_pan: false,
        };
        match gesture_type {
            WM_GESTURE_LINES | WM_GESTURE_LASSO => {
                g.lasso_points.push([local[0] as f32, local[1] as f32]);
            }
            WM_GESTURE_POLYLINE => {
                g.polyline_points.push([local[0] as i16, local[1] as i16]);
            }
            WM_GESTURE_CIRCLE => {
                g.rect.xmax = 0;
                g.rect.ymax = 0;
            }
            _ => {}
        }
        g
    }
    fn local_xy(&self, event: &GestureEvent) -> [i32; 2] {
        [event.xy[0] - self.winrct.xmin, event.xy[1] - self.winrct.ymin]
    }
}

/// Operator properties this file reads/writes (RNA stand-in). `None`
/// means the property does not exist on the operator type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GestureOperator {
    pub wait_for_input: bool,
    pub radius: i32,
    pub xmin: i32,
    pub ymin: i32,
    pub xmax: i32,
    pub ymax: i32,
    pub x: i32,
    pub y: i32,
    pub xstart: i32,
    pub ystart: i32,
    pub xend: i32,
    pub yend: i32,
    pub flip: bool,
    pub deselect: Option<bool>,
    pub mode: Option<i32>,
    pub zoom_out: Option<bool>,
    pub cursor: Option<i32>,
    pub use_smooth_stroke: Option<bool>,
    pub smooth_stroke_factor: f32,
    pub smooth_stroke_radius: i32,
    pub path: Vec<[f32; 2]>,
    /// Status the wrapped exec returns when invoked (recorded action).
    pub exec_status: u32,
    pub has_exec: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GestureAction {
    AddModalHandler,
    TagRedraw,
    AreaTagRedraw,
    CursorModalSet(i32),
    CursorModalRestore,
    GestureEnd,
    EdgePanInit { inside_pad: i32, outside_pad: i32, speed_ramp: f32, max_speed: f32, delay: f32, zoom_influence: f32 },
    EdgePanApplyEvent,
    /// Wrapped operator exec called with the current properties.
    ExecCalled,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GestureOutcome {
    pub status: u32,
    pub actions: Vec<GestureAction>,
}
impl GestureOutcome {
    fn new(status: u32) -> Self {
        Self { status, actions: Vec::new() }
    }
}

/// `gesture_modal_end`: free gesture, redraw area, restore cursor when
/// the operator has a `cursor` property.
pub fn gesture_modal_end(op: &GestureOperator, actions: &mut Vec<GestureAction>) {
    actions.push(GestureAction::GestureEnd);
    actions.push(GestureAction::AreaTagRedraw);
    if op.cursor.is_some() {
        actions.push(GestureAction::CursorModalRestore);
    }
}

/// `gesture_modal_state_to_operator`.
pub fn gesture_modal_state_to_operator(op: &mut GestureOperator, modal_state: i32) {
    match modal_state {
        GESTURE_MODAL_SELECT | GESTURE_MODAL_DESELECT => {
            if op.deselect.is_some() {
                op.deselect = Some(modal_state == GESTURE_MODAL_DESELECT);
            }
            if op.mode.is_some() {
                op.mode = Some(if modal_state == GESTURE_MODAL_DESELECT { SEL_OP_SUB } else { SEL_OP_ADD });
            }
        }
        GESTURE_MODAL_IN | GESTURE_MODAL_OUT => {
            if op.zoom_out.is_some() {
                op.zoom_out = Some(modal_state == GESTURE_MODAL_OUT);
            }
        }
        _ => {}
    }
}

/// `gesture_modal_state_from_operator` (unused upstream, kept for parity).
/// The `*_is_set` flags mirror `RNA_property_is_set`.
pub fn gesture_modal_state_from_operator(
    op: &GestureOperator,
    deselect_is_set: bool,
    mode_is_set: bool,
    zoom_out_is_set: bool,
) -> i32 {
    if let Some(deselect) = op.deselect {
        if deselect_is_set {
            return if deselect { GESTURE_MODAL_DESELECT } else { GESTURE_MODAL_SELECT };
        }
    }
    if let Some(mode) = op.mode {
        if mode_is_set {
            return if mode == SEL_OP_SUB { GESTURE_MODAL_DESELECT } else { GESTURE_MODAL_SELECT };
        }
    }
    if let Some(zoom_out) = op.zoom_out {
        if zoom_out_is_set {
            return if zoom_out { GESTURE_MODAL_OUT } else { GESTURE_MODAL_IN };
        }
    }
    GESTURE_MODAL_NOP
}

/// `gesture_init_mval_set`: region->view conversion supplied by caller.
pub fn gesture_init_mval_set(gesture: &mut Gesture, mval: [i32; 2], region_to_view: impl Fn([i32; 2]) -> [f32; 2]) {
    if !gesture.has_edge_pan {
        return;
    }
    gesture.init_mval_view = region_to_view(mval);
}

fn invoke_common(op: &GestureOperator, actions: &mut Vec<GestureAction>) {
    actions.push(GestureAction::AddModalHandler);
    actions.push(GestureAction::TagRedraw);
    if let Some(cursor) = op.cursor {
        actions.push(GestureAction::CursorModalSet(cursor));
    }
}

/* ---------------- Border (box) gesture ---------------- */

/// `gesture_box_apply_rect`: degenerate rects do not apply; otherwise
/// the normalised bounds are written to the operator properties.
pub fn gesture_box_apply_rect(gesture: &Gesture, op: &mut GestureOperator) -> bool {
    let rect = &gesture.rect;
    if rect.xmin == rect.xmax || rect.ymin == rect.ymax {
        return false;
    }
    op.xmin = rect.xmin.min(rect.xmax);
    op.ymin = rect.ymin.min(rect.ymax);
    op.xmax = rect.xmin.max(rect.xmax);
    op.ymax = rect.ymin.max(rect.ymax);
    true
}

/// `gesture_box_apply`.
pub fn gesture_box_apply(gesture: &Gesture, op: &mut GestureOperator, actions: &mut Vec<GestureAction>) -> bool {
    if !gesture_box_apply_rect(gesture, op) {
        return false;
    }
    if gesture.wait_for_input {
        gesture_modal_state_to_operator(op, gesture.modal_state);
    }
    actions.push(GestureAction::ExecCalled);
    op.exec_status & OPERATOR_FINISHED != 0
}

/// `WM_gesture_box_invoke`: wait-for-input starts as a cross, otherwise
/// an immediate rect. `edge_pan_poll` is `view2d_edge_pan_poll(C)`.
pub fn gesture_box_invoke(
    op: &GestureOperator,
    event: &GestureEvent,
    winrct: RectI,
    edge_pan_poll: bool,
) -> (Gesture, GestureOutcome) {
    let wait_for_input = !event.is_mouse_drag_or_press && op.wait_for_input;
    let gesture_type = if wait_for_input { WM_GESTURE_CROSS_RECT } else { WM_GESTURE_RECT };
    let mut gesture = Gesture::new(gesture_type, winrct, event.xy);
    gesture.wait_for_input = wait_for_input;
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if edge_pan_poll {
        gesture.has_edge_pan = true;
        out.actions.push(GestureAction::EdgePanInit {
            inside_pad: GESTURE_EDGE_PAN_INSIDE_PAD,
            outside_pad: GESTURE_EDGE_PAN_OUTSIDE_PAD,
            speed_ramp: GESTURE_EDGE_PAN_SPEED_RAMP,
            max_speed: GESTURE_EDGE_PAN_MAX_SPEED,
            delay: GESTURE_EDGE_PAN_DELAY,
            zoom_influence: GESTURE_EDGE_PAN_ZOOM_INFLUENCE,
        });
    }
    out.actions.push(GestureAction::AddModalHandler);
    out.actions.push(GestureAction::TagRedraw);
    (gesture, out)
}

/// `WM_gesture_box_modal`. `view_to_region_init` resolves the edge-pan
/// anchor back to region coords when not moving.
pub fn gesture_box_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
    view_to_region_init: Option<[i32; 2]>,
) -> GestureOutcome {
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::ModalMap {
        match event.val {
            GESTURE_MODAL_MOVE => gesture.move_ = !gesture.move_,
            GESTURE_MODAL_BEGIN => {
                if gesture.gesture_type == WM_GESTURE_CROSS_RECT && !gesture.is_active {
                    gesture.is_active = true;
                    out.actions.push(GestureAction::TagRedraw);
                }
            }
            GESTURE_MODAL_SELECT | GESTURE_MODAL_DESELECT | GESTURE_MODAL_IN | GESTURE_MODAL_OUT => {
                if gesture.wait_for_input {
                    gesture.modal_state = event.val;
                }
                let applied = gesture_box_apply(gesture, op, &mut out.actions);
                gesture_modal_end(op, &mut out.actions);
                out.status = if applied { OPERATOR_FINISHED } else { OPERATOR_CANCELLED };
                return out;
            }
            GESTURE_MODAL_CANCEL => {
                gesture_modal_end(op, &mut out.actions);
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            _ => {}
        }
    } else {
        match event.kind {
            EventKind::MouseMove => {
                if gesture.has_edge_pan {
                    out.actions.push(GestureAction::EdgePanApplyEvent);
                    if !gesture.move_ {
                        if let Some(anchor) = view_to_region_init {
                            gesture.rect.xmin = anchor[0];
                            gesture.rect.ymin = anchor[1];
                        }
                    }
                }
                let local = gesture.local_xy(event);
                if gesture.gesture_type == WM_GESTURE_CROSS_RECT && !gesture.is_active {
                    gesture.rect.xmin = local[0];
                    gesture.rect.xmax = local[0];
                    gesture.rect.ymin = local[1];
                    gesture.rect.ymax = local[1];
                } else if gesture.move_ {
                    let dx = local[0] - gesture.rect.xmax;
                    let dy = local[1] - gesture.rect.ymax;
                    gesture.rect.translate(dx, dy);
                } else {
                    gesture.rect.xmax = local[0];
                    gesture.rect.ymax = local[1];
                }
                gesture_box_apply_rect(gesture, op);
                out.actions.push(GestureAction::TagRedraw);
            }
            EventKind::NdofMotion => {
                out.status = OPERATOR_PASS_THROUGH;
                return out;
            }
            _ => {}
        }
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_box_cancel`.
pub fn gesture_box_cancel(op: &GestureOperator) -> GestureOutcome {
    let mut out = GestureOutcome::default();
    gesture_modal_end(op, &mut out.actions);
    out
}

/* ---------------- Circle gesture ---------------- */

/// `gesture_circle_apply`.
pub fn gesture_circle_apply(gesture: &Gesture, op: &mut GestureOperator, actions: &mut Vec<GestureAction>) {
    if gesture.wait_for_input && gesture.modal_state == GESTURE_MODAL_NOP {
        return;
    }
    op.x = gesture.rect.xmin;
    op.y = gesture.rect.ymin;
    op.radius = gesture.rect.xmax;
    if gesture.wait_for_input {
        gesture_modal_state_to_operator(op, gesture.modal_state);
    }
    if op.has_exec {
        actions.push(GestureAction::ExecCalled);
    }
}

/// `WM_gesture_circle_invoke`: radius seeded from the operator property;
/// without wait-for-input it applies immediately.
pub fn gesture_circle_invoke(
    op: &mut GestureOperator,
    event: &GestureEvent,
    winrct: RectI,
) -> (Gesture, GestureOutcome) {
    let wait_for_input = !event.is_mouse_drag_or_press && op.wait_for_input;
    let mut gesture = Gesture::new(WM_GESTURE_CIRCLE, winrct, event.xy);
    gesture.rect.xmax = op.radius;
    gesture.wait_for_input = wait_for_input;
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if !gesture.wait_for_input {
        gesture.is_active = true;
        gesture_circle_apply(&gesture, op, &mut out.actions);
        gesture.is_active_prev = true;
    }
    out.actions.push(GestureAction::AddModalHandler);
    out.actions.push(GestureAction::TagRedraw);
    (gesture, out)
}

/// `WM_gesture_circle_modal`.
pub fn gesture_circle_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
) -> GestureOutcome {
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::MouseMove {
        let local = gesture.local_xy(event);
        gesture.rect.xmin = local[0];
        gesture.rect.ymin = local[1];
        out.actions.push(GestureAction::TagRedraw);
        if gesture.is_active {
            gesture_circle_apply(gesture, op, &mut out.actions);
        }
    } else if event.kind == EventKind::ModalMap {
        let mut is_circle_size = false;
        let mut is_finished = false;
        match event.val {
            GESTURE_MODAL_CIRCLE_SIZE => {
                let fac = CIRCLE_SIZE_DRAG_FACTOR * (event.xy[1] - event.prev_xy[1]) as f32;
                gesture.rect.xmax += if fac > 0.0 { fac.ceil() as i32 } else { fac.floor() as i32 };
                gesture.rect.xmax = gesture.rect.xmax.max(1);
                is_circle_size = true;
            }
            GESTURE_MODAL_CIRCLE_ADD => {
                gesture.rect.xmax += 2 + gesture.rect.xmax / 10;
                is_circle_size = true;
            }
            GESTURE_MODAL_CIRCLE_SUB => {
                gesture.rect.xmax -= 2 + gesture.rect.xmax / 10;
                gesture.rect.xmax = gesture.rect.xmax.max(1);
                is_circle_size = true;
            }
            GESTURE_MODAL_SELECT | GESTURE_MODAL_DESELECT | GESTURE_MODAL_NOP => {
                if gesture.wait_for_input {
                    gesture.modal_state = event.val;
                }
                if event.val == GESTURE_MODAL_NOP {
                    if !gesture.wait_for_input {
                        is_finished = true;
                    }
                } else {
                    gesture.is_active = true;
                    gesture_circle_apply(gesture, op, &mut out.actions);
                    out.actions.push(GestureAction::TagRedraw);
                }
            }
            GESTURE_MODAL_CANCEL | GESTURE_MODAL_CONFIRM => is_finished = true,
            _ => {}
        }
        if is_finished {
            gesture_modal_end(op, &mut out.actions);
            // Finish (not cancel) so the undo step is kept.
            out.status = OPERATOR_FINISHED;
            return out;
        }
        if is_circle_size {
            out.actions.push(GestureAction::TagRedraw);
            op.radius = gesture.rect.xmax;
        }
    } else if event.kind == EventKind::NdofMotion {
        out.status = OPERATOR_PASS_THROUGH;
        return out;
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_circle_cancel`.
pub fn gesture_circle_cancel(op: &GestureOperator) -> GestureOutcome {
    let mut out = GestureOutcome::default();
    gesture_modal_end(op, &mut out.actions);
    out
}

/* ---------------- Lasso / lines gesture ---------------- */

/// `WM_gesture_lasso_invoke` / `WM_gesture_lines_invoke`.
pub fn gesture_lasso_invoke(
    op: &GestureOperator,
    event: &GestureEvent,
    winrct: RectI,
    lines: bool,
) -> (Gesture, GestureOutcome) {
    let gesture_type = if lines { WM_GESTURE_LINES } else { WM_GESTURE_LASSO };
    let mut gesture = Gesture::new(gesture_type, winrct, event.xy);
    if let Some(use_smooth) = op.use_smooth_stroke {
        gesture.use_smooth = use_smooth;
    }
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    invoke_common(op, &mut out.actions);
    (gesture, out)
}

/// `gesture_lasso_apply`: path property is filled, gesture ends, then
/// the wrapped exec runs.
pub fn gesture_lasso_apply(
    gesture: &Gesture,
    op: &mut GestureOperator,
    actions: &mut Vec<GestureAction>,
) -> u32 {
    op.path = gesture.lasso_points.clone();
    gesture_modal_end(op, actions);
    if op.has_exec {
        actions.push(GestureAction::ExecCalled);
        op.exec_status
    } else {
        OPERATOR_FINISHED
    }
}

/// `WM_gesture_lasso_modal` (also `WM_gesture_lines_modal`).
pub fn gesture_lasso_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
    ui_scale: f32,
) -> GestureOutcome {
    let factor = if gesture.use_smooth { op.smooth_stroke_factor } else { 0.0 };
    let radius = if gesture.use_smooth { op.smooth_stroke_radius } else { 0 };
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::ModalMap {
        if event.val == GESTURE_MODAL_MOVE {
            gesture.move_ = !gesture.move_;
        }
    } else {
        match event.kind {
            EventKind::MouseMove | EventKind::InbetweenMouseMove => {
                out.actions.push(GestureAction::TagRedraw);
                gesture.mval = gesture.local_xy(event);
                if let Some(last) = gesture.lasso_points.last().copied() {
                    let current = [gesture.mval[0] as f32, gesture.mval[1] as f32];
                    let delta = [current[0] - last[0], current[1] - last[1]];
                    let dist_squared = delta[0] * delta[0] + delta[1] * delta[1];
                    if gesture.move_ {
                        for point in &mut gesture.lasso_points {
                            point[0] += delta[0];
                            point[1] += delta[1];
                        }
                    } else if gesture.use_smooth {
                        if dist_squared > (radius * radius) as f32 {
                            gesture.lasso_points.push([
                                current[0] + (last[0] - current[0]) * factor,
                                current[1] + (last[1] - current[1]) * factor,
                            ]);
                        }
                    } else if dist_squared > (LASSO_MIN_POINT_DISTANCE * ui_scale).powi(2) {
                        gesture.lasso_points.push(current);
                    }
                }
            }
            EventKind::LeftMouse | EventKind::MiddleMouse | EventKind::RightMouse => {
                if event.is_release {
                    out.status = gesture_lasso_apply(gesture, op, &mut out.actions);
                    return out;
                }
            }
            EventKind::EscKey => {
                gesture_modal_end(op, &mut out.actions);
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            _ => {}
        }
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_lasso_cancel` / `WM_gesture_lines_cancel`.
pub fn gesture_lasso_cancel(op: &GestureOperator) -> GestureOutcome {
    let mut out = GestureOutcome::default();
    gesture_modal_end(op, &mut out.actions);
    out
}

/// `WM_gesture_lasso_path_to_array`: float path truncated to int coords.
pub fn gesture_lasso_path_to_array(op: &GestureOperator) -> Vec<[i32; 2]> {
    op.path.iter().map(|p| [p[0] as i32, p[1] as i32]).collect()
}

/* ---------------- Polyline gesture ---------------- */

/// `WM_gesture_polyline_invoke`.
pub fn gesture_polyline_invoke(
    op: &GestureOperator,
    event: &GestureEvent,
    winrct: RectI,
) -> (Gesture, GestureOutcome) {
    let gesture = Gesture::new(WM_GESTURE_POLYLINE, winrct, event.xy);
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    invoke_common(op, &mut out.actions);
    (gesture, out)
}

/// `gesture_polyline_valid_points`: a click submission adds the current
/// mouse position unless it duplicates the last point.
pub fn gesture_polyline_valid_points(gesture: &Gesture, is_click_submitted: bool) -> usize {
    let num_points = gesture.polyline_points.len();
    if !is_click_submitted {
        return num_points;
    }
    match gesture.polyline_points.last() {
        Some(prev) => {
            if gesture.mval[0] == prev[0] as i32 && gesture.mval[1] == prev[1] as i32 {
                num_points
            } else {
                num_points + 1
            }
        }
        None => num_points,
    }
}

/// `gesture_polyline_can_apply`: needs at least three valid points.
pub fn gesture_polyline_can_apply(gesture: &Gesture, is_click_submitted: bool) -> bool {
    if gesture.polyline_points.len() < 2 {
        return false;
    }
    gesture_polyline_valid_points(gesture, is_click_submitted) > 2
}

/// `gesture_polyline_apply`.
pub fn gesture_polyline_apply(
    gesture: &Gesture,
    op: &mut GestureOperator,
    is_click_submitted: bool,
    actions: &mut Vec<GestureAction>,
) -> u32 {
    let valid_points = gesture_polyline_valid_points(gesture, is_click_submitted);
    op.path = gesture.polyline_points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
    if valid_points > gesture.polyline_points.len() {
        op.path.push([gesture.mval[0] as f32, gesture.mval[1] as f32]);
    }
    gesture_modal_end(op, actions);
    if op.has_exec {
        actions.push(GestureAction::ExecCalled);
        op.exec_status
    } else {
        OPERATOR_FINISHED
    }
}

/// `WM_gesture_polyline_modal`: clicking near the first point closes
/// and applies; confirm applies when valid; cancel discards.
pub fn gesture_polyline_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
    ui_scale: f32,
) -> GestureOutcome {
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::ModalMap {
        match event.val {
            GESTURE_MODAL_MOVE => gesture.move_ = !gesture.move_,
            GESTURE_MODAL_SELECT => {
                out.actions.push(GestureAction::TagRedraw);
                if let Some(prev) = gesture.polyline_points.last().copied() {
                    if gesture.mval[0] == prev[0] as i32 && gesture.mval[1] == prev[1] as i32 {
                        // Duplicate point: ignore.
                    } else {
                        let orig = gesture.polyline_points[0];
                        let dx = gesture.mval[0] as f32 - orig[0] as f32;
                        let dy = gesture.mval[1] as f32 - orig[1] as f32;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist < POLYLINE_CLICK_RADIUS * ui_scale
                            && gesture_polyline_can_apply(gesture, true)
                        {
                            out.status = gesture_polyline_apply(gesture, op, true, &mut out.actions);
                            return out;
                        }
                        gesture.polyline_points.push([gesture.mval[0] as i16, gesture.mval[1] as i16]);
                    }
                }
            }
            GESTURE_MODAL_CONFIRM => {
                if gesture_polyline_can_apply(gesture, false) {
                    out.status = gesture_polyline_apply(gesture, op, false, &mut out.actions);
                    return out;
                }
            }
            GESTURE_MODAL_CANCEL => {
                gesture_modal_end(op, &mut out.actions);
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            _ => {}
        }
    } else if matches!(event.kind, EventKind::MouseMove | EventKind::InbetweenMouseMove) {
        out.actions.push(GestureAction::TagRedraw);
        gesture.mval = gesture.local_xy(event);
        if gesture.move_ {
            if let Some(last) = gesture.polyline_points.last().copied() {
                let dx = (gesture.mval[0] - last[0] as i32) as i16;
                let dy = (gesture.mval[1] - last[1] as i32) as i16;
                for point in &mut gesture.polyline_points {
                    point[0] += dx;
                    point[1] += dy;
                }
            }
        }
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_polyline_cancel`.
pub fn gesture_polyline_cancel(op: &GestureOperator) -> GestureOutcome {
    let mut out = GestureOutcome::default();
    gesture_modal_end(op, &mut out.actions);
    out
}

/* ---------------- Straight-line gesture ---------------- */

/// `SnapAngle` + `get_snap_angle`: 3D view uses the 3D increments,
/// every other space the 2D ones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnapAngle {
    pub increment: f32,
    pub precise_increment: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToolSettingsSnap {
    pub snap_angle_increment_3d: f32,
    pub snap_angle_increment_3d_precision: f32,
    pub snap_angle_increment_2d: f32,
    pub snap_angle_increment_2d_precision: f32,
}
pub fn get_snap_angle(is_view3d: bool, settings: &ToolSettingsSnap) -> SnapAngle {
    if is_view3d {
        SnapAngle {
            increment: settings.snap_angle_increment_3d,
            precise_increment: settings.snap_angle_increment_3d_precision,
        }
    } else {
        SnapAngle {
            increment: settings.snap_angle_increment_2d,
            precise_increment: settings.snap_angle_increment_2d_precision,
        }
    }
}

/// `gesture_straightline_apply`: a zero-length line does not apply.
pub fn gesture_straightline_apply(
    gesture: &Gesture,
    op: &mut GestureOperator,
    actions: &mut Vec<GestureAction>,
) -> bool {
    let rect = &gesture.rect;
    if rect.xmin == rect.xmax && rect.ymin == rect.ymax {
        return false;
    }
    op.xstart = rect.xmin;
    op.ystart = rect.ymin;
    op.xend = rect.xmax;
    op.yend = rect.ymax;
    op.flip = gesture.use_flip;
    if op.has_exec {
        actions.push(GestureAction::ExecCalled);
    }
    true
}

/// `WM_gesture_straightline_invoke` (+ active-side variant sets
/// `draw_active_side`).
pub fn gesture_straightline_invoke(
    op: &GestureOperator,
    event: &GestureEvent,
    winrct: RectI,
    active_side: bool,
) -> (Gesture, GestureOutcome) {
    let mut gesture = Gesture::new(WM_GESTURE_STRAIGHTLINE, winrct, event.xy);
    if event.is_mouse_drag_or_press {
        gesture.is_active = true;
    }
    gesture.draw_active_side = active_side;
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    invoke_common(op, &mut out.actions);
    (gesture, out)
}

/// `wm_gesture_straightline_do_angle_snap`: snap the line direction to
/// the nearest increment, preserving length; multiples of 45 degrees
/// get exact axis/diagonal endpoints.
pub fn straightline_do_angle_snap(rect: &mut RectI, snap_angle: f32) {
    if snap_angle == 0.0 {
        return;
    }
    let start = [rect.xmin as f32, rect.ymin as f32];
    let dir = [rect.xmax as f32 - start[0], rect.ymax as f32 - start[1]];
    let length = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if length == 0.0 {
        return;
    }
    // Signed angle from +X axis; upstream rounds via floor of the
    // half-increment-shifted angle, negated.
    let current_angle = dir[1].atan2(dir[0]);
    let adjusted = current_angle + snap_angle / 2.0;
    let angle_snapped = -(adjusted / snap_angle).floor() * snap_angle;
    let end = [
        start[0] + angle_snapped.cos() * length,
        start[1] + angle_snapped.sin() * length,
    ];
    rect.xmax = end[0] as i32;
    rect.ymax = end[1] as i32;
    let deg45 = std::f32::consts::FRAC_PI_4;
    let fract45 = (angle_snapped / deg45).fract().abs();
    let fract90 = (angle_snapped / (deg45 * 2.0)).fract().abs();
    let near = |f: f32| f < 0.001 || f > 0.999;
    if near(fract45) && !near(fract90) {
        // Diagonal: equalise |dx| and |dy|.
        let xlen = (rect.xmax - rect.xmin).abs();
        let ysign = if rect.ymax >= rect.ymin { 1 } else { -1 };
        rect.ymax = rect.ymin + ysign * xlen;
    } else if near(fract90) {
        // Axis-aligned: zero the smaller component.
        if (rect.xmax - rect.xmin).abs() >= (rect.ymax - rect.ymin).abs() {
            rect.ymax = rect.ymin;
        } else {
            rect.xmax = rect.xmin;
        }
    }
}

fn straightline_mouse_move(gesture: &mut Gesture, event: &GestureEvent, snap_increment: f32) {
    let local = gesture.local_xy(event);
    if !gesture.is_active {
        gesture.rect.xmin = local[0];
        gesture.rect.xmax = local[0];
        gesture.rect.ymin = local[1];
        gesture.rect.ymax = local[1];
    } else if gesture.move_ {
        let dx = local[0] - gesture.rect.xmax;
        let dy = local[1] - gesture.rect.ymax;
        gesture.rect.translate(dx, dy);
    } else {
        gesture.rect.xmax = local[0];
        gesture.rect.ymax = local[1];
    }
    if gesture.use_snap {
        straightline_do_angle_snap(&mut gesture.rect, snap_increment);
    }
}

/// `WM_gesture_straightline_modal`: applies live on select.
pub fn gesture_straightline_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
    snap: &SnapAngle,
) -> GestureOutcome {
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::ModalMap {
        match event.val {
            GESTURE_MODAL_MOVE => gesture.move_ = !gesture.move_,
            GESTURE_MODAL_BEGIN => {
                if !gesture.is_active {
                    gesture.is_active = true;
                    out.actions.push(GestureAction::TagRedraw);
                }
            }
            GESTURE_MODAL_SNAP => gesture.use_snap = !gesture.use_snap,
            GESTURE_MODAL_FLIP => gesture.use_flip = !gesture.use_flip,
            GESTURE_MODAL_SELECT => {
                let applied = gesture_straightline_apply(gesture, op, &mut out.actions);
                gesture_modal_end(op, &mut out.actions);
                out.status = if applied { OPERATOR_FINISHED } else { OPERATOR_CANCELLED };
                return out;
            }
            GESTURE_MODAL_CANCEL => {
                gesture_modal_end(op, &mut out.actions);
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            _ => {}
        }
    } else if event.kind == EventKind::MouseMove {
        straightline_mouse_move(gesture, event, snap.increment);
        out.actions.push(GestureAction::TagRedraw);
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_straightline_oneshot_modal`: like the regular modal but
/// select/deselect/in/out all finish, recording modal state when
/// waiting for input.
pub fn gesture_straightline_oneshot_modal(
    gesture: &mut Gesture,
    op: &mut GestureOperator,
    event: &GestureEvent,
    snap: &SnapAngle,
) -> GestureOutcome {
    let mut out = GestureOutcome::new(OPERATOR_RUNNING_MODAL);
    if event.kind == EventKind::ModalMap {
        match event.val {
            GESTURE_MODAL_MOVE => gesture.move_ = !gesture.move_,
            GESTURE_MODAL_BEGIN => {
                if !gesture.is_active {
                    gesture.is_active = true;
                    out.actions.push(GestureAction::TagRedraw);
                }
            }
            GESTURE_MODAL_SNAP => gesture.use_snap = !gesture.use_snap,
            GESTURE_MODAL_FLIP => gesture.use_flip = !gesture.use_flip,
            GESTURE_MODAL_SELECT | GESTURE_MODAL_DESELECT | GESTURE_MODAL_IN | GESTURE_MODAL_OUT => {
                if gesture.wait_for_input {
                    gesture.modal_state = event.val;
                    gesture_modal_state_to_operator(op, gesture.modal_state);
                }
                let applied = gesture_straightline_apply(gesture, op, &mut out.actions);
                gesture_modal_end(op, &mut out.actions);
                out.status = if applied { OPERATOR_FINISHED } else { OPERATOR_CANCELLED };
                return out;
            }
            GESTURE_MODAL_CANCEL => {
                gesture_modal_end(op, &mut out.actions);
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            _ => {}
        }
    } else if event.kind == EventKind::MouseMove {
        straightline_mouse_move(gesture, event, snap.increment);
        out.actions.push(GestureAction::TagRedraw);
    }
    gesture.is_active_prev = gesture.is_active;
    out
}

/// `WM_gesture_straightline_cancel`.
pub fn gesture_straightline_cancel(op: &GestureOperator) -> GestureOutcome {
    let mut out = GestureOutcome::default();
    gesture_modal_end(op, &mut out.actions);
    out
}

/// Template operator types (`#if 0` blocks upstream, kept as tables).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub poll_winactive: bool,
}
pub const TEMPLATE_OPERATOR_TYPES: [OperatorType; 4] = [
    OperatorType {
        name: "Circle Gesture",
        idname: "WM_OT_circle_gesture",
        description: "Enter rotate mode with a circular gesture",
        flag: 0,
        poll_winactive: true,
    },
    OperatorType {
        name: "Lasso Gesture",
        idname: "WM_OT_lasso_gesture",
        description: "Draw a shape defined by the cursor",
        flag: OPTYPE_DEPENDS_ON_CURSOR,
        poll_winactive: true,
    },
    OperatorType {
        name: "Polyline Gesture",
        idname: "WM_OT_polyline_gesture",
        description: "Outline a selection area with each mouse click",
        flag: 0,
        poll_winactive: true,
    },
    OperatorType {
        name: "Straight Line Gesture",
        idname: "WM_OT_straightline_gesture",
        description: "Draw a straight line defined by the cursor",
        flag: 0,
        poll_winactive: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn op() -> GestureOperator {
        GestureOperator { exec_status: OPERATOR_FINISHED, has_exec: true, ..Default::default() }
    }
    fn winrct() -> RectI {
        RectI { xmin: 0, xmax: 800, ymin: 0, ymax: 600 }
    }
    #[test]
    fn box_wait_for_input_cross_then_apply() {
        let mut o = op();
        o.wait_for_input = true;
        o.deselect = Some(false);
        let event = GestureEvent::mouse_move([10, 10]);
        let (mut g, out) = gesture_box_invoke(&o, &event, winrct(), false);
        assert_eq!(g.gesture_type, WM_GESTURE_CROSS_RECT);
        assert_eq!(out.status, OPERATOR_RUNNING_MODAL);
        gesture_box_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_BEGIN), None);
        gesture_box_modal(&mut g, &mut o, &GestureEvent::mouse_move([50, 40]), None);
        let out = gesture_box_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_DESELECT), None);
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert_eq!((o.xmin, o.ymin, o.xmax, o.ymax), (10, 10, 50, 40));
        assert_eq!(o.deselect, Some(true));
    }
    #[test]
    fn circle_size_steps_and_finish() {
        let mut o = op();
        o.radius = 20;
        o.wait_for_input = true;
        let event = GestureEvent::mouse_move([5, 5]);
        let (mut g, _) = gesture_circle_invoke(&mut o, &event, winrct());
        assert_eq!(g.rect.xmax, 20);
        gesture_circle_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_CIRCLE_ADD));
        assert_eq!(g.rect.xmax, 24);
        assert_eq!(o.radius, 24);
        gesture_circle_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_CIRCLE_SUB));
        assert_eq!(g.rect.xmax, 20);
        let out = gesture_circle_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_CANCEL));
        assert_eq!(out.status, OPERATOR_FINISHED);
    }
    #[test]
    fn lasso_distance_gate_and_release_apply() {
        let mut o = op();
        let event = GestureEvent::mouse_move([0, 0]);
        let (mut g, _) = gesture_lasso_invoke(&o, &event, winrct(), false);
        gesture_lasso_modal(&mut g, &mut o, &GestureEvent::mouse_move([1, 0]), 1.0);
        assert_eq!(g.lasso_points.len(), 1);
        gesture_lasso_modal(&mut g, &mut o, &GestureEvent::mouse_move([10, 0]), 1.0);
        assert_eq!(g.lasso_points.len(), 2);
        let mut release = GestureEvent::mouse_move([10, 0]);
        release.kind = EventKind::LeftMouse;
        release.is_release = true;
        let out = gesture_lasso_modal(&mut g, &mut o, &release, 1.0);
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert_eq!(o.path.len(), 2);
    }
    #[test]
    fn polyline_close_click_applies() {
        let mut o = op();
        let event = GestureEvent::mouse_move([100, 100]);
        let (mut g, _) = gesture_polyline_invoke(&o, &event, winrct());
        for xy in [[200, 100], [200, 200]] {
            gesture_polyline_modal(&mut g, &mut o, &GestureEvent::mouse_move(xy), 1.0);
            gesture_polyline_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_SELECT), 1.0);
        }
        gesture_polyline_modal(&mut g, &mut o, &GestureEvent::mouse_move([105, 105]), 1.0);
        let out = gesture_polyline_modal(&mut g, &mut o, &GestureEvent::modal(GESTURE_MODAL_SELECT), 1.0);
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert_eq!(o.path.len(), 4);
    }
    #[test]
    fn straightline_snap_and_zero_length() {
        let mut rect = RectI { xmin: 0, xmax: 100, ymin: 0, ymax: 10 };
        straightline_do_angle_snap(&mut rect, std::f32::consts::FRAC_PI_4);
        assert_eq!(rect.ymax, 0);
        let mut o = op();
        let event = GestureEvent::mouse_move([3, 3]);
        let (mut g, _) = gesture_straightline_invoke(&o, &event, winrct(), false);
        g.is_active = true;
        let out = gesture_straightline_modal(
            &mut g,
            &mut o,
            &GestureEvent::modal(GESTURE_MODAL_SELECT),
            &SnapAngle::default(),
        );
        assert_eq!(out.status, OPERATOR_CANCELLED);
    }
}
