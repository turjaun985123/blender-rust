//! Rust equivalent of Blender `transform_gizmo_2d.cc`: 2D transform gizmo
//! groups (xform with cage, xform without cage, resize, rotate) for image/
//! clip/sequencer/node editors — bounds/pivot/rotation calculation, operator
//! bindings with constraint axes, modal drag handling and callback tables.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo_2d.cc";
pub const ORIGINAL_LINES: u32 = 1066;
pub const STATUS: &str = "written-partial: editor-specific selection queries and wmMsgBus delivery are stand-ins";

pub const MAN2D_AXIS_TRANS_X: usize = 0;
pub const MAN2D_AXIS_TRANS_Y: usize = 1;
pub const MAN2D_AXIS_LAST: usize = 2;
pub const CAGE_XFORM_TRANSLATE: u32 = 1 << 0;
pub const CAGE_XFORM_SCALE: u32 = 1 << 1;
pub const CAGE_XFORM_ROTATE: u32 = 1 << 2;
pub const CAGE_DRAW_CENTER_HANDLE: u32 = 1 << 0;
pub const CAGE_DRAW_CORNER_HANDLES: u32 = 1 << 1;
pub const AXIS_COLOR_ALPHA: f32 = 0.6;
pub const AXIS_COLOR_ALPHA_HI: f32 = 1.0;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];

pub fn rotate_v2(v: Vec2, angle: f32) -> Vec2 {
    let (c, s) = (angle.cos(), angle.sin());
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}
pub fn rotate_around_center_v2(point: Vec2, center: Vec2, angle: f32) -> Vec2 {
    let rel = [point[0] - center[0], point[1] - center[1]];
    let r = rotate_v2(rel, angle);
    [center[0] + r[0], center[1] + r[1]]
}

#[derive(Clone, Copy, Debug)]
pub struct OpBinding {
    pub operator: &'static str,
    pub release_confirm: bool,
    pub constraint_axis: [bool; 3],
    pub orient_type: i32,
    pub mouse_dir_constraint: bool,
}
impl Default for OpBinding {
    fn default() -> Self {
        Self {
            operator: "TRANSFORM_OT_translate",
            release_confirm: true,
            constraint_axis: [false; 3],
            orient_type: 0,
            mouse_dir_constraint: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Gizmo2d {
    pub gizmo_type: &'static str,
    pub hidden: bool,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    pub location: Vec2,
    pub axis_dir: Vec2,
    pub length: f32,
    pub draw_backdrop: bool,
    pub backdrop_fill_alpha: f32,
    pub op: OpBinding,
}
impl Default for Gizmo2d {
    fn default() -> Self {
        Self {
            gizmo_type: "GIZMO_GT_arrow_3d",
            hidden: true,
            color: [1.0; 4],
            color_hi: [1.0; 4],
            location: [0.0; 2],
            axis_dir: [1.0, 0.0],
            length: 1.0,
            draw_backdrop: false,
            backdrop_fill_alpha: 1.0,
            op: OpBinding::default(),
        }
    }
}

/// Cage parts in upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CagePart {
    Translate = 0,
    ScaleMinX = 1,
    ScaleMaxX = 2,
    ScaleMinY = 3,
    ScaleMaxY = 4,
    ScaleMinXMinY = 5,
    ScaleMinXMaxY = 6,
    ScaleMaxXMinY = 7,
    ScaleMaxXMaxY = 8,
    Rotate = 9,
}
pub const CAGE_PARTS: [CagePart; 10] = [
    CagePart::Translate,
    CagePart::ScaleMinX,
    CagePart::ScaleMaxX,
    CagePart::ScaleMinY,
    CagePart::ScaleMaxY,
    CagePart::ScaleMinXMinY,
    CagePart::ScaleMinXMaxY,
    CagePart::ScaleMaxXMinY,
    CagePart::ScaleMaxXMaxY,
    CagePart::Rotate,
];
pub fn cage_part_binding(part: CagePart) -> OpBinding {
    let mut b = OpBinding::default();
    match part {
        CagePart::Translate => b.operator = "TRANSFORM_OT_translate",
        CagePart::Rotate => b.operator = "TRANSFORM_OT_rotate",
        CagePart::ScaleMinX | CagePart::ScaleMaxX => {
            b.operator = "TRANSFORM_OT_resize";
            b.constraint_axis = [true, false, false];
        }
        CagePart::ScaleMinY | CagePart::ScaleMaxY => {
            b.operator = "TRANSFORM_OT_resize";
            b.constraint_axis = [false, true, false];
        }
        _ => {
            b.operator = "TRANSFORM_OT_resize";
            b.constraint_axis = [true, true, false];
        }
    }
    b
}

#[derive(Clone, Debug)]
pub struct GizmoGroup2d {
    pub translate_xy: [Gizmo2d; 3],
    pub cage: Gizmo2d,
    pub cage_transform_flags: u32,
    pub cage_draw_flags: u32,
    pub cage_parts: [OpBinding; 10],
    pub origin: Vec2,
    pub min: Vec2,
    pub max: Vec2,
    pub rotation: f32,
    pub no_cage: bool,
}

#[derive(Clone, Debug)]
pub struct GizmoGroupResize2d {
    pub gizmo_xy: [Gizmo2d; 3],
    pub origin: Vec2,
    pub rotation: f32,
}
#[derive(Clone, Debug)]
pub struct GizmoGroupRotate2d {
    pub gizmo: Gizmo2d,
    pub origin: Vec2,
    pub rotation: f32,
}

/// Axis color with upstream alphas (theme color supplied by caller).
pub fn gizmo2d_get_axis_color(axis_idx: usize, theme_color: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let _ = axis_idx;
    let mut col = theme_color;
    let mut col_hi = theme_color;
    col[3] *= AXIS_COLOR_ALPHA;
    col_hi[3] *= AXIS_COLOR_ALPHA_HI;
    (col, col_hi)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub tool_poll_ok: bool,
}
pub fn gizmo2d_generic_poll(ctx: &PollContext) -> bool {
    ctx.tool_poll_ok
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    PivotPoint,
    Orientation,
}
pub fn gizmo2d_pivot_point_message_subscribe() -> &'static [Subscription] {
    &[Subscription::PivotPoint, Subscription::Orientation]
}

fn axis_gizmo(axis: usize, operator: &'static str, axis_colors: [[f32; 4]; 2]) -> Gizmo2d {
    let mut gz = Gizmo2d::default();
    if axis < 2 {
        let (col, col_hi) = gizmo2d_get_axis_color(axis, axis_colors[axis]);
        gz.color = col;
        gz.color_hi = col_hi;
        gz.axis_dir = if axis == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
        let mut constraint = [false; 3];
        constraint[axis] = true;
        gz.op.constraint_axis = constraint;
    } else {
        gz.gizmo_type = "GIZMO_GT_button_2d";
        gz.draw_backdrop = true;
        gz.backdrop_fill_alpha = 0.0;
    }
    gz.op.operator = operator;
    gz.op.release_confirm = true;
    gz
}

pub fn gizmogroup2d_init(axis_colors: [[f32; 4]; 2]) -> GizmoGroup2d {
    let mut cage = Gizmo2d::default();
    cage.gizmo_type = "GIZMO_GT_cage_2d";
    GizmoGroup2d {
        translate_xy: [
            axis_gizmo(0, "TRANSFORM_OT_translate", axis_colors),
            axis_gizmo(1, "TRANSFORM_OT_translate", axis_colors),
            axis_gizmo(2, "TRANSFORM_OT_translate", axis_colors),
        ],
        cage,
        cage_transform_flags: CAGE_XFORM_TRANSLATE | CAGE_XFORM_SCALE | CAGE_XFORM_ROTATE,
        cage_draw_flags: CAGE_DRAW_CENTER_HANDLE | CAGE_DRAW_CORNER_HANDLES,
        cage_parts: CAGE_PARTS.map(cage_part_binding),
        origin: [0.0; 2],
        min: [0.0; 2],
        max: [0.0; 2],
        rotation: 0.0,
        no_cage: false,
    }
}

/// Median pivot of selected sequencer strip origins.
pub fn seq_get_strip_pivot_median(strip_origins: &[Vec2]) -> Option<Vec2> {
    if strip_origins.is_empty() {
        return None;
    }
    let mut sum = [0.0; 2];
    for o in strip_origins {
        sum[0] += o[0];
        sum[1] += o[1];
    }
    let n = strip_origins.len() as f32;
    Some([sum[0] / n, sum[1] / n])
}

/// Bounds of selected points; returns (center, min, max).
pub fn gizmo2d_calc_bounds(points: &[Vec2]) -> Option<(Vec2, Vec2, Vec2)> {
    if points.is_empty() {
        return None;
    }
    let mut min = points[0];
    let mut max = points[0];
    for p in points {
        for i in 0..2 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    Some((center, min, max))
}

/// Orientation type for 2D transform (scene orientation slot stand-in).
pub fn gizmo2d_calc_transform_orientation(scene_orient_type: i32, use_local: bool) -> i32 {
    if use_local { scene_orient_type } else { 0 }
}

/// Rotation of the selection (e.g. strip/image rotation), normalized.
pub fn gizmo2d_calc_rotation(rotation: f32) -> f32 {
    let mut r = rotation % std::f32::consts::TAU;
    if r > std::f32::consts::PI {
        r -= std::f32::consts::TAU;
    } else if r < -std::f32::consts::PI {
        r += std::f32::consts::TAU;
    }
    r
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotMode {
    BoundsCenter,
    Median,
    Cursor,
    Active,
}
pub fn gizmo2d_calc_transform_pivot(
    points: &[Vec2],
    mode: PivotMode,
    cursor: Vec2,
    active: Option<Vec2>,
) -> Option<Vec2> {
    match mode {
        PivotMode::BoundsCenter => gizmo2d_calc_bounds(points).map(|(c, _, _)| c),
        PivotMode::Median => seq_get_strip_pivot_median(points),
        PivotMode::Cursor => {
            if points.is_empty() { None } else { Some(cursor) }
        }
        PivotMode::Active => active.or_else(|| gizmo2d_calc_bounds(points).map(|(c, _, _)| c)),
    }
}

/// View-space origin to region coordinates through the view2d mapping.
pub fn gizmo2d_origin_to_region(origin: Vec2, view_to_region: impl Fn(Vec2) -> Vec2) -> Vec2 {
    view_to_region(origin)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalResult {
    Running,
    Finished,
    Cancelled,
}
/// Modal drag: translate origin by mouse delta; confirm/cancel by event.
pub fn gizmo2d_modal(
    group: &mut GizmoGroup2d,
    mouse_delta: Vec2,
    confirm: bool,
    cancel: bool,
) -> ModalResult {
    if cancel {
        return ModalResult::Cancelled;
    }
    group.origin = [group.origin[0] + mouse_delta[0], group.origin[1] + mouse_delta[1]];
    if confirm {
        ModalResult::Finished
    } else {
        ModalResult::Running
    }
}

pub fn gizmo2d_xform_setup(axis_colors: [[f32; 4]; 2]) -> GizmoGroup2d {
    gizmogroup2d_init(axis_colors)
}
pub fn gizmo2d_xform_setup_no_cage(axis_colors: [[f32; 4]; 2]) -> GizmoGroup2d {
    let mut group = gizmo2d_xform_setup(axis_colors);
    group.no_cage = true;
    group.cage.hidden = true;
    group
}

/// Refresh from selection points/pivot/rotation; hides all when empty.
pub fn gizmo2d_xform_refresh(
    group: &mut GizmoGroup2d,
    points: &[Vec2],
    pivot_mode: PivotMode,
    cursor: Vec2,
    rotation: f32,
) {
    let Some((center, min, max)) = gizmo2d_calc_bounds(points) else {
        for gz in group.translate_xy.iter_mut() {
            gz.hidden = true;
        }
        group.cage.hidden = true;
        return;
    };
    group.min = min;
    group.max = max;
    group.rotation = gizmo2d_calc_rotation(rotation);
    group.origin = gizmo2d_calc_transform_pivot(points, pivot_mode, cursor, None).unwrap_or(center);
    for gz in group.translate_xy.iter_mut() {
        gz.hidden = false;
        gz.location = group.origin;
    }
    group.cage.hidden = group.no_cage;
    group.cage.location = center;
}

/// Draw-prepare: rotate axis directions by group rotation, place cage.
pub fn gizmo2d_xform_draw_prepare(group: &mut GizmoGroup2d) {
    for (i, gz) in group.translate_xy.iter_mut().enumerate() {
        if i < 2 {
            let base = if i == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
            gz.axis_dir = rotate_v2(base, group.rotation);
        }
        gz.location = group.origin;
    }
    group.cage.location = [(group.min[0] + group.max[0]) * 0.5, (group.min[1] + group.max[1]) * 0.5];
}

/// Invoke-prepare: stamp orientation (and mouse-dir constraint) on bindings.
pub fn gizmo2d_xform_invoke_prepare(group: &mut GizmoGroup2d, orient_type: i32) {
    for gz in group.translate_xy.iter_mut() {
        gz.op.orient_type = orient_type;
        gz.op.mouse_dir_constraint = true;
    }
    for part in group.cage_parts.iter_mut() {
        part.orient_type = orient_type;
    }
}

pub fn gizmogroup2d_resize_init(axis_colors: [[f32; 4]; 2]) -> GizmoGroupResize2d {
    let mut gizmo_xy = [
        axis_gizmo(0, "TRANSFORM_OT_resize", axis_colors),
        axis_gizmo(1, "TRANSFORM_OT_resize", axis_colors),
        axis_gizmo(2, "TRANSFORM_OT_resize", axis_colors),
    ];
    for gz in gizmo_xy[..2].iter_mut() {
        gz.length = 1.0;
        gz.draw_backdrop = true;
    }
    GizmoGroupResize2d { gizmo_xy, origin: [0.0; 2], rotation: 0.0 }
}
pub fn gizmo2d_resize_setup(axis_colors: [[f32; 4]; 2]) -> GizmoGroupResize2d {
    gizmogroup2d_resize_init(axis_colors)
}
pub fn gizmo2d_resize_refresh(group: &mut GizmoGroupResize2d, pivot: Option<Vec2>, rotation: f32) {
    match pivot {
        Some(origin) => {
            group.origin = origin;
            group.rotation = gizmo2d_calc_rotation(rotation);
            for gz in group.gizmo_xy.iter_mut() {
                gz.hidden = false;
                gz.location = origin;
            }
        }
        None => {
            for gz in group.gizmo_xy.iter_mut() {
                gz.hidden = true;
            }
        }
    }
}
pub fn gizmo2d_resize_draw_prepare(group: &mut GizmoGroupResize2d) {
    for (i, gz) in group.gizmo_xy.iter_mut().enumerate() {
        if i < 2 {
            let base = if i == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
            gz.axis_dir = rotate_v2(base, group.rotation);
        }
        gz.location = group.origin;
    }
}
pub fn gizmo2d_resize_invoke_prepare(group: &mut GizmoGroupResize2d, orient_type: i32) {
    for gz in group.gizmo_xy.iter_mut() {
        gz.op.orient_type = orient_type;
    }
}

pub fn gizmogroup2d_rotate_init() -> GizmoGroupRotate2d {
    let mut gizmo = Gizmo2d::default();
    gizmo.gizmo_type = "GIZMO_GT_dial_3d";
    gizmo.draw_backdrop = true;
    gizmo.op.operator = "TRANSFORM_OT_rotate";
    gizmo.op.release_confirm = true;
    GizmoGroupRotate2d { gizmo, origin: [0.0; 2], rotation: 0.0 }
}
pub fn gizmo2d_rotate_setup() -> GizmoGroupRotate2d {
    gizmogroup2d_rotate_init()
}
pub fn gizmo2d_rotate_refresh(group: &mut GizmoGroupRotate2d, pivot: Option<Vec2>, rotation: f32) {
    match pivot {
        Some(origin) => {
            group.origin = origin;
            group.rotation = gizmo2d_calc_rotation(rotation);
            group.gizmo.hidden = false;
            group.gizmo.location = origin;
        }
        None => group.gizmo.hidden = true,
    }
}
pub fn gizmo2d_rotate_draw_prepare(group: &mut GizmoGroupRotate2d) {
    group.gizmo.location = group.origin;
    group.gizmo.axis_dir = rotate_v2([1.0, 0.0], group.rotation);
}

#[derive(Clone, Copy, Debug)]
pub struct GizmoGroupCallbacks {
    pub has_poll: bool,
    pub has_setup: bool,
    pub has_setup_keymap: bool,
    pub has_refresh: bool,
    pub has_draw_prepare: bool,
    pub has_invoke_prepare: bool,
    pub has_message_subscribe: bool,
}
pub const XFORM_CALLBACKS: GizmoGroupCallbacks = GizmoGroupCallbacks {
    has_poll: true,
    has_setup: true,
    has_setup_keymap: true,
    has_refresh: true,
    has_draw_prepare: true,
    has_invoke_prepare: true,
    has_message_subscribe: false,
};
pub const XFORM_NO_CAGE_CALLBACKS: GizmoGroupCallbacks = GizmoGroupCallbacks {
    has_message_subscribe: true,
    ..XFORM_CALLBACKS
};
pub const RESIZE_CALLBACKS: GizmoGroupCallbacks = GizmoGroupCallbacks {
    has_message_subscribe: true,
    ..XFORM_CALLBACKS
};
pub const ROTATE_CALLBACKS: GizmoGroupCallbacks = GizmoGroupCallbacks {
    has_message_subscribe: true,
    ..XFORM_CALLBACKS
};
pub fn ed_widgetgroup_gizmo2d_xform_callbacks_set() -> GizmoGroupCallbacks { XFORM_CALLBACKS }
pub fn ed_widgetgroup_gizmo2d_xform_no_cage_callbacks_set() -> GizmoGroupCallbacks { XFORM_NO_CAGE_CALLBACKS }
pub fn ed_widgetgroup_gizmo2d_resize_callbacks_set() -> GizmoGroupCallbacks { RESIZE_CALLBACKS }
pub fn ed_widgetgroup_gizmo2d_rotate_callbacks_set() -> GizmoGroupCallbacks { ROTATE_CALLBACKS }

#[cfg(test)]
mod tests {
    use super::*;
    const COLORS: [[f32; 4]; 2] = [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]];
    #[test]
    fn bounds_and_pivot() {
        let pts = [[0.0, 0.0], [2.0, 4.0]];
        let (c, min, max) = gizmo2d_calc_bounds(&pts).unwrap();
        assert_eq!(c, [1.0, 2.0]);
        assert_eq!(min, [0.0, 0.0]);
        assert_eq!(max, [2.0, 4.0]);
        assert_eq!(seq_get_strip_pivot_median(&pts), Some([1.0, 2.0]));
        assert!(gizmo2d_calc_bounds(&[]).is_none());
    }
    #[test]
    fn setup_bindings() {
        let group = gizmo2d_xform_setup(COLORS);
        assert_eq!(group.translate_xy[0].op.constraint_axis, [true, false, false]);
        assert_eq!(group.translate_xy[1].op.constraint_axis, [false, true, false]);
        assert_eq!(group.cage_parts[CagePart::Rotate as usize].operator, "TRANSFORM_OT_rotate");
        assert_eq!(group.cage_parts[CagePart::ScaleMinX as usize].constraint_axis, [true, false, false]);
        assert!((group.translate_xy[0].color[3] - 0.6).abs() < 1e-6);
    }
    #[test]
    fn refresh_and_rotate_axes() {
        let mut group = gizmo2d_xform_setup(COLORS);
        gizmo2d_xform_refresh(&mut group, &[[0.0, 0.0], [2.0, 2.0]], PivotMode::BoundsCenter, [0.0; 2], std::f32::consts::FRAC_PI_2);
        assert!(!group.cage.hidden);
        gizmo2d_xform_draw_prepare(&mut group);
        assert!(group.translate_xy[0].axis_dir[0].abs() < 1e-6);
        assert!((group.translate_xy[0].axis_dir[1] - 1.0).abs() < 1e-6);
        let mut empty = gizmo2d_xform_setup_no_cage(COLORS);
        gizmo2d_xform_refresh(&mut empty, &[], PivotMode::Median, [0.0; 2], 0.0);
        assert!(empty.cage.hidden);
    }
    #[test]
    fn resize_rotate_groups() {
        let mut resize = gizmo2d_resize_setup(COLORS);
        gizmo2d_resize_refresh(&mut resize, Some([1.0, 1.0]), 0.0);
        assert!(resize.gizmo_xy.iter().all(|g| !g.hidden));
        gizmo2d_resize_refresh(&mut resize, None, 0.0);
        assert!(resize.gizmo_xy.iter().all(|g| g.hidden));
        let mut rotate = gizmo2d_rotate_setup();
        gizmo2d_rotate_refresh(&mut rotate, Some([0.0, 0.0]), 0.5);
        assert!(!rotate.gizmo.hidden);
        assert_eq!(rotate.gizmo.op.operator, "TRANSFORM_OT_rotate");
    }
}
