//! Rust equivalent of Blender `transform_gizmo_3d.cc`: 3D transform gizmo
//! groups (VIEW3D_GGT_xform_gizmo / _context) — 19 axis gizmos for
//! translate/rotate/scale, visibility by twtype/draw-flags/view alignment,
//! axis colors and alpha fading, center/stats calculation, matrix setup,
//! modal rotation handling, polls, drag-action property, and the modal
//! model-from-constraint/mode hooks. Stand-in types throughout.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo_3d.cc";
pub const ORIGINAL_LINES: u32 = 2602;
pub const STATUS: &str = "written-partial: selection stats, theme colors, GPU draw and wmMsgBus delivery are stand-ins";

pub const MAN_TRANS_X: u32 = 1 << 0;
pub const MAN_TRANS_Y: u32 = 1 << 1;
pub const MAN_TRANS_Z: u32 = 1 << 2;
pub const MAN_TRANS_C: u32 = MAN_TRANS_X | MAN_TRANS_Y | MAN_TRANS_Z;
pub const MAN_ROT_X: u32 = 1 << 3;
pub const MAN_ROT_Y: u32 = 1 << 4;
pub const MAN_ROT_Z: u32 = 1 << 5;
pub const MAN_ROT_C: u32 = MAN_ROT_X | MAN_ROT_Y | MAN_ROT_Z;
pub const MAN_SCALE_X: u32 = 1 << 8;
pub const MAN_SCALE_Y: u32 = 1 << 9;
pub const MAN_SCALE_Z: u32 = 1 << 10;
pub const MAN_SCALE_C: u32 = MAN_SCALE_X | MAN_SCALE_Y | MAN_SCALE_Z;
pub const MAN_AXIS_SCALE_PLANE_SCALE: f32 = 0.7;
pub const GIZMO_AXIS_LINE_WIDTH: f32 = 2.0;

pub const V3D_GIZMO_SHOW_OBJECT_TRANSLATE: i32 = 1 << 0;
pub const V3D_GIZMO_SHOW_OBJECT_ROTATE: i32 = 1 << 1;
pub const V3D_GIZMO_SHOW_OBJECT_SCALE: i32 = 1 << 2;
pub const V3D_GIZMO_HIDE: u32 = 1 << 0;
pub const V3D_GIZMO_HIDE_TOOL: u32 = 1 << 1;
pub const V3D_GIZMO_HIDE_CONTEXT: u32 = 1 << 2;

/// View-alignment fade ranges: (min, max) for axes, then planes.
pub const TW_AXIS_RANGE: [(f32, f32); 2] = [(0.02, 0.1), (0.175, 0.25)];

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const IDENTITY4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn scale3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = dot3(a, a).sqrt();
    if l > f32::EPSILON { scale3(a, 1.0 / l) } else { a }
}
pub fn mul_m3_v3(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

/// Axis indices in upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum ManAxis {
    TransX = 0,
    TransY,
    TransZ,
    TransC,
    TransXy,
    TransYz,
    TransZx,
    RotX,
    RotY,
    RotZ,
    RotC,
    RotT,
    ScaleX,
    ScaleY,
    ScaleZ,
    ScaleC,
    ScaleXy,
    ScaleYz,
    ScaleZx,
}
pub const MAN_AXIS_LAST: usize = 19;
pub const MAN_AXIS_RANGE_TRANS: (usize, usize) = (0, 7);
pub const MAN_AXIS_RANGE_ROT: (usize, usize) = (7, 12);
pub const MAN_AXIS_RANGE_SCALE: (usize, usize) = (12, 19);
pub const ALL_AXES: [ManAxis; MAN_AXIS_LAST] = [
    ManAxis::TransX, ManAxis::TransY, ManAxis::TransZ, ManAxis::TransC,
    ManAxis::TransXy, ManAxis::TransYz, ManAxis::TransZx,
    ManAxis::RotX, ManAxis::RotY, ManAxis::RotZ, ManAxis::RotC, ManAxis::RotT,
    ManAxis::ScaleX, ManAxis::ScaleY, ManAxis::ScaleZ, ManAxis::ScaleC,
    ManAxis::ScaleXy, ManAxis::ScaleYz, ManAxis::ScaleZx,
];
impl ManAxis {
    pub fn from_index(i: usize) -> Option<Self> {
        ALL_AXES.get(i).copied()
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManAxesType {
    All,
    Translate,
    Rotate,
    Scale,
}
pub fn gizmo_get_axis_type(axis_idx: usize) -> Option<ManAxesType> {
    if (MAN_AXIS_RANGE_TRANS.0..MAN_AXIS_RANGE_TRANS.1).contains(&axis_idx) {
        Some(ManAxesType::Translate)
    } else if (MAN_AXIS_RANGE_ROT.0..MAN_AXIS_RANGE_ROT.1).contains(&axis_idx) {
        Some(ManAxesType::Rotate)
    } else if (MAN_AXIS_RANGE_SCALE.0..MAN_AXIS_RANGE_SCALE.1).contains(&axis_idx) {
        Some(ManAxesType::Scale)
    } else {
        None
    }
}

/// Orientation axis (0/1/2, or 3 for center/trackball) and plane flag.
pub fn gizmo_orientation_axis(axis: ManAxis) -> (usize, bool) {
    use ManAxis::*;
    match axis {
        TransX | RotX | ScaleX => (0, false),
        TransYz | ScaleYz => (0, true),
        TransY | RotY | ScaleY => (1, false),
        TransZx | ScaleZx => (1, true),
        TransZ | RotZ | ScaleZ => (2, false),
        TransXy | ScaleXy => (2, true),
        TransC | RotC | RotT | ScaleC => (3, false),
    }
}
pub fn gizmo_is_plane(axis: ManAxis) -> bool {
    gizmo_orientation_axis(axis).1
}

/// Constraint axis booleans an axis gizmo passes to its operator.
pub fn gizmo_get_axis_constraint(axis: ManAxis) -> [bool; 3] {
    let (orient, plane) = gizmo_orientation_axis(axis);
    if orient >= 3 {
        return [false; 3];
    }
    if plane {
        let mut c = [true; 3];
        c[orient] = false;
        c
    } else {
        let mut c = [false; 3];
        c[orient] = true;
        c
    }
}

/// Visibility: twtype gate, draw-flag gate (with upstream cross-mode
/// exclusions for planes/centers), and view-alignment fade threshold.
pub fn gizmo_is_axis_visible(axis: ManAxis, twtype: i32, twdrawflag: u32, idot: [f32; 3]) -> bool {
    use ManAxis::*;
    let axis_type = gizmo_get_axis_type(axis.index()).unwrap_or(ManAxesType::All);
    if (axis_type == ManAxesType::Translate && twtype & V3D_GIZMO_SHOW_OBJECT_TRANSLATE == 0)
        || (axis_type == ManAxesType::Rotate && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0)
        || (axis_type == ManAxesType::Scale && twtype & V3D_GIZMO_SHOW_OBJECT_SCALE == 0)
    {
        return false;
    }
    let draw_ok = match axis {
        TransX => twdrawflag & MAN_TRANS_X != 0,
        TransY => twdrawflag & MAN_TRANS_Y != 0,
        TransZ => twdrawflag & MAN_TRANS_Z != 0,
        TransC => twdrawflag & MAN_TRANS_C != 0,
        RotX => twdrawflag & MAN_ROT_X != 0,
        RotY => twdrawflag & MAN_ROT_Y != 0,
        RotZ => twdrawflag & MAN_ROT_Z != 0,
        RotC | RotT => twdrawflag & MAN_ROT_C != 0,
        ScaleX => twdrawflag & MAN_SCALE_X != 0,
        ScaleY => twdrawflag & MAN_SCALE_Y != 0,
        ScaleZ => twdrawflag & MAN_SCALE_Z != 0,
        ScaleC => {
            twdrawflag & MAN_SCALE_C != 0 && twtype & V3D_GIZMO_SHOW_OBJECT_TRANSLATE == 0
        }
        TransXy => {
            twdrawflag & MAN_TRANS_X != 0
                && twdrawflag & MAN_TRANS_Y != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
        TransYz => {
            twdrawflag & MAN_TRANS_Y != 0
                && twdrawflag & MAN_TRANS_Z != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
        TransZx => {
            twdrawflag & MAN_TRANS_Z != 0
                && twdrawflag & MAN_TRANS_X != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
        ScaleXy => {
            twdrawflag & MAN_SCALE_X != 0
                && twdrawflag & MAN_SCALE_Y != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_TRANSLATE == 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
        ScaleYz => {
            twdrawflag & MAN_SCALE_Y != 0
                && twdrawflag & MAN_SCALE_Z != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_TRANSLATE == 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
        ScaleZx => {
            twdrawflag & MAN_SCALE_Z != 0
                && twdrawflag & MAN_SCALE_X != 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_TRANSLATE == 0
                && twtype & V3D_GIZMO_SHOW_OBJECT_ROTATE == 0
        }
    };
    if !draw_ok {
        return false;
    }
    let (orient, plane) = gizmo_orientation_axis(axis);
    if orient < 3 {
        let mut idot_axis = idot[orient];
        if plane {
            idot_axis = 1.0 - idot_axis;
        }
        if idot_axis < TW_AXIS_RANGE[plane as usize].0 {
            return false;
        }
    }
    true
}

/// Alpha fade factor from view alignment.
pub fn gizmo_axis_alpha_factor(axis: ManAxis, idot: [f32; 3]) -> f32 {
    let (orient, plane) = gizmo_orientation_axis(axis);
    if orient >= 3 {
        return 1.0;
    }
    let (min, max) = TW_AXIS_RANGE[plane as usize];
    let mut idot_axis = idot[orient];
    if plane {
        idot_axis = 1.0 - idot_axis;
    }
    if idot_axis > max {
        1.0
    } else if idot_axis < min {
        0.0
    } else {
        (idot_axis - min) / (max - min)
    }
}

/// Axis color: theme axis color (or white for center/trackball) with fade.
pub fn gizmo_get_axis_color(
    axis: ManAxis,
    axis_colors: [Vec3; 3],
    idot: [f32; 3],
    highlighted: bool,
) -> [f32; 4] {
    let (orient, _) = gizmo_orientation_axis(axis);
    let base = if orient < 3 { axis_colors[orient] } else { [1.0; 3] };
    let alpha = gizmo_axis_alpha_factor(axis, idot) * if highlighted { 1.0 } else { 0.6 };
    [base[0], base[1], base[2], alpha]
}

/// Protect flags (loc/rot/scale locks) to draw flags: locked channels
/// remove their axes.
pub fn protectflag_to_drawflags(protectflag: u32) -> u32 {
    // Bits: 0..2 loc, 3..5 rot, 6..8 scale (stand-in encoding).
    let mut flags = MAN_TRANS_C | MAN_ROT_C | MAN_SCALE_C;
    for i in 0..3 {
        if protectflag & (1 << i) != 0 {
            flags &= !(MAN_TRANS_X << i);
        }
        if protectflag & (1 << (3 + i)) != 0 {
            flags &= !(MAN_ROT_X << i);
        }
        if protectflag & (1 << (6 + i)) != 0 {
            flags &= !(MAN_SCALE_X << i);
        }
    }
    flags
}

#[derive(Clone, Copy, Debug)]
pub struct OpBinding {
    pub operator: &'static str,
    pub release_confirm: bool,
    pub constraint_axis: [bool; 3],
    pub orient_type: i32,
}
impl Default for OpBinding {
    fn default() -> Self {
        Self {
            operator: "TRANSFORM_OT_translate",
            release_confirm: true,
            constraint_axis: [false; 3],
            orient_type: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoKind {
    Arrow,
    Dial,
    PrimitiveCircle,
    PrimitiveAnnulus,
    Button,
}
#[derive(Clone, Copy, Debug)]
pub struct AxisGizmo {
    pub axis: ManAxis,
    pub kind: GizmoKind,
    pub hidden: bool,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    pub matrix_basis: Mat3,
    pub location: Vec3,
    pub scale: f32,
    pub line_width: f32,
    pub draw_stem: bool,
    pub draw_inner: bool,
    pub op: OpBinding,
}
impl AxisGizmo {
    fn new(axis: ManAxis) -> Self {
        let (kind, operator) = match gizmo_get_axis_type(axis.index()) {
            Some(ManAxesType::Translate) => (
                if axis == ManAxis::TransC { GizmoKind::Button } else { GizmoKind::Arrow },
                "TRANSFORM_OT_translate",
            ),
            Some(ManAxesType::Rotate) => (
                if matches!(axis, ManAxis::RotC | ManAxis::RotT) {
                    GizmoKind::PrimitiveAnnulus
                } else {
                    GizmoKind::Dial
                },
                "TRANSFORM_OT_rotate",
            ),
            _ => (
                if axis == ManAxis::ScaleC { GizmoKind::Button } else { GizmoKind::Arrow },
                "TRANSFORM_OT_resize",
            ),
        };
        Self {
            axis,
            kind,
            hidden: true,
            color: [1.0; 4],
            color_hi: [1.0; 4],
            matrix_basis: IDENTITY3,
            location: [0.0; 3],
            scale: if gizmo_is_plane(axis) && matches!(axis, ManAxis::ScaleXy | ManAxis::ScaleYz | ManAxis::ScaleZx) {
                MAN_AXIS_SCALE_PLANE_SCALE
            } else {
                1.0
            },
            line_width: GIZMO_AXIS_LINE_WIDTH,
            draw_stem: gizmo_get_axis_type(axis.index()) != Some(ManAxesType::Rotate),
            draw_inner: false,
            op: OpBinding {
                operator,
                constraint_axis: gizmo_get_axis_constraint(axis),
                ..Default::default()
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct GizmoGroup {
    pub all_hidden: bool,
    pub twtype: i32,
    pub twtype_init: i32,
    pub twtype_prev: i32,
    pub use_twtype_refresh: bool,
    pub prev_viewinv_m3: Mat3,
    pub rotation: f32,
    pub gizmos: [AxisGizmo; MAN_AXIS_LAST],
    pub center: Vec3,
}
impl GizmoGroup {
    pub fn gizmo_get_axis_from_index(&self, axis_idx: usize) -> Option<&AxisGizmo> {
        self.gizmos.get(axis_idx)
    }
    pub fn hide_all(&mut self) {
        self.all_hidden = true;
        for gz in self.gizmos.iter_mut() {
            gz.hidden = true;
        }
    }
}

pub fn gizmogroup_init(twtype: i32) -> GizmoGroup {
    GizmoGroup {
        all_hidden: true,
        twtype,
        twtype_init: twtype,
        twtype_prev: twtype,
        use_twtype_refresh: false,
        prev_viewinv_m3: IDENTITY3,
        rotation: 0.0,
        gizmos: ALL_AXES.map(AxisGizmo::new),
        center: [0.0; 3],
    }
}

/// twtype from tool idname.
pub fn gizmo_3d_twtype_from_tool(tool_idname: &str) -> Option<i32> {
    match tool_idname {
        "builtin.move" => Some(V3D_GIZMO_SHOW_OBJECT_TRANSLATE),
        "builtin.rotate" => Some(V3D_GIZMO_SHOW_OBJECT_ROTATE),
        "builtin.scale" => Some(V3D_GIZMO_SHOW_OBJECT_SCALE),
        "builtin.transform" => Some(
            V3D_GIZMO_SHOW_OBJECT_TRANSLATE
                | V3D_GIZMO_SHOW_OBJECT_ROTATE
                | V3D_GIZMO_SHOW_OBJECT_SCALE,
        ),
        _ => None,
    }
}
pub fn gizmogroup_init_properties_from_twtype(group: &mut GizmoGroup, twtype: i32) {
    group.twtype = twtype;
    group.twtype_init = twtype;
    group.twtype_prev = twtype;
    group.use_twtype_refresh = true;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransformBounds {
    pub center: Vec3,
    pub axis: Mat3,
    pub min: Vec3,
    pub max: Vec3,
    pub use_matrix_space: bool,
    pub matrix_space: Mat4,
}
impl TransformBounds {
    pub fn new() -> Self {
        Self { axis: IDENTITY3, matrix_space: IDENTITY4, ..Default::default() }
    }
}

/// Center from selected points per pivot mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotMode {
    Bounds,
    Median,
    Cursor,
    Active,
    LocalOrigins,
}
pub fn calc_tw_center(points: &[Vec3], mode: PivotMode, cursor: Vec3, active: Option<Vec3>) -> Option<Vec3> {
    if points.is_empty() && mode != PivotMode::Cursor {
        return None;
    }
    match mode {
        PivotMode::Cursor => Some(cursor),
        PivotMode::Active => active.or_else(|| calc_tw_center(points, PivotMode::Bounds, cursor, None)),
        PivotMode::Median | PivotMode::LocalOrigins => {
            let mut sum = [0.0; 3];
            for p in points {
                sum = [sum[0] + p[0], sum[1] + p[1], sum[2] + p[2]];
            }
            let n = points.len() as f32;
            Some([sum[0] / n, sum[1] / n, sum[2] / n])
        }
        PivotMode::Bounds => {
            let mut min = points[0];
            let mut max = points[0];
            for p in points {
                for i in 0..3 {
                    min[i] = min[i].min(p[i]);
                    max[i] = max[i].max(p[i]);
                }
            }
            Some([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5])
        }
    }
}
pub fn reset_tw_center(group: &mut GizmoGroup) {
    group.center = [0.0; 3];
    group.hide_all();
}
pub fn calc_pivot_pos(points: &[Vec3], mode: PivotMode, cursor: Vec3, active: Option<Vec3>) -> Option<Vec3> {
    calc_tw_center(points, mode, cursor, active)
}

/// Stats over selected objects/elements for gizmo placement.
#[derive(Clone, Copy, Debug, Default)]
pub struct GizmoStats {
    pub center: Vec3,
    pub axis: Mat3,
    pub drawflag: u32,
    pub has_selection: bool,
}
pub fn calc_gizmo_stats(
    points: &[Vec3],
    mode: PivotMode,
    cursor: Vec3,
    active: Option<Vec3>,
    axis: Mat3,
    protectflag: u32,
) -> GizmoStats {
    match calc_tw_center(points, mode, cursor, active) {
        Some(center) => GizmoStats {
            center,
            axis,
            drawflag: protectflag_to_drawflags(protectflag),
            has_selection: true,
        },
        None => GizmoStats { axis, ..Default::default() },
    }
}

/// |dot| of each orientation axis with the view direction.
pub fn gizmo_get_idot(axis: &Mat3, view_dir: Vec3) -> [f32; 3] {
    let v = normalize3(view_dir);
    [
        dot3(normalize3(axis[0]), v).abs(),
        dot3(normalize3(axis[1]), v).abs(),
        dot3(normalize3(axis[2]), v).abs(),
    ]
}

/// Gizmo position: bounds center, optionally offset along an axis.
pub fn gizmo_3d_calc_pos(bounds: &TransformBounds, offset_axis: Option<usize>, offset: f32) -> Vec3 {
    match offset_axis {
        Some(i) if i < 3 => {
            let d = scale3(normalize3(bounds.axis[i]), offset);
            [bounds.center[0] + d[0], bounds.center[1] + d[1], bounds.center[2] + d[2]]
        }
        _ => bounds.center,
    }
}

/// Prepare gizmo basis matrix from bounds (column-major 4x4).
pub fn gizmo_prepare_mat(bounds: &TransformBounds) -> Mat4 {
    let mut m = IDENTITY4;
    for c in 0..3 {
        for r in 0..3 {
            m[c][r] = bounds.axis[c][r];
        }
    }
    m[3] = [bounds.center[0], bounds.center[1], bounds.center[2], 1.0];
    m
}

/// Visible line range for an axis gizmo at a given scale.
pub fn gizmo_line_range(axis: ManAxis, scale: f32) -> (f32, f32) {
    if gizmo_is_plane(axis) {
        (0.0, scale * MAN_AXIS_SCALE_PLANE_SCALE)
    } else {
        (0.0, scale)
    }
}

/// Dial basis: rotate orientation so the dial axis becomes Z.
pub fn gizmo_3d_dial_matrixbasis_calc(axis: &Mat3, orient: usize) -> Mat3 {
    let mut basis = *axis;
    if orient < 3 {
        basis.swap(orient, 2);
    }
    basis
}

pub fn rotation_get_fn(group: &GizmoGroup) -> f32 {
    group.rotation
}
pub fn rotation_set_fn(group: &mut GizmoGroup, value: f32) {
    group.rotation = value;
}

/// Default matrix setup for all axis gizmos from bounds + visibility.
pub fn gizmo_3d_setup_default_matrix(
    group: &mut GizmoGroup,
    bounds: &TransformBounds,
    twdrawflag: u32,
    view_dir: Vec3,
    axis_colors: [Vec3; 3],
) {
    let idot = gizmo_get_idot(&bounds.axis, view_dir);
    group.center = bounds.center;
    group.all_hidden = true;
    for gz in group.gizmos.iter_mut() {
        let visible = gizmo_is_axis_visible(gz.axis, group.twtype, twdrawflag, idot);
        gz.hidden = !visible;
        if visible {
            group.all_hidden = false;
        }
        let (orient, _) = gizmo_orientation_axis(gz.axis);
        gz.matrix_basis = if gizmo_get_axis_type(gz.axis.index()) == Some(ManAxesType::Rotate) && orient < 3 {
            gizmo_3d_dial_matrixbasis_calc(&bounds.axis, orient)
        } else {
            bounds.axis
        };
        gz.location = bounds.center;
        gz.color = gizmo_get_axis_color(gz.axis, axis_colors, idot, false);
        gz.color_hi = gizmo_get_axis_color(gz.axis, axis_colors, idot, true);
    }
}
pub fn gizmo_3d_setup_draw_default(
    group: &mut GizmoGroup,
    bounds: &TransformBounds,
    twdrawflag: u32,
    view_dir: Vec3,
    axis_colors: [Vec3; 3],
) {
    gizmo_3d_setup_default_matrix(group, bounds, twdrawflag, view_dir, axis_colors);
}
pub fn gizmo_3d_setup_draw_from_twtype(
    group: &mut GizmoGroup,
    twtype: i32,
    bounds: &TransformBounds,
    twdrawflag: u32,
    view_dir: Vec3,
    axis_colors: [Vec3; 3],
) {
    group.twtype = twtype;
    gizmo_3d_setup_default_matrix(group, bounds, twdrawflag, view_dir, axis_colors);
}
/// Modal draw setup: only the dragged axis family stays visible.
pub fn gizmo_3d_setup_draw_modal(group: &mut GizmoGroup, active_axis: ManAxis) {
    let active_type = gizmo_get_axis_type(active_axis.index());
    for gz in group.gizmos.iter_mut() {
        gz.hidden = gizmo_get_axis_type(gz.axis.index()) != active_type;
    }
    group.all_hidden = false;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalResult {
    Running,
    Finished,
    Cancelled,
}
/// Modal handling for rotation gizmos: accumulate angle delta.
pub fn gizmo_modal(
    group: &mut GizmoGroup,
    axis: ManAxis,
    angle_delta: f32,
    confirm: bool,
    cancel: bool,
) -> ModalResult {
    if cancel {
        group.rotation = 0.0;
        return ModalResult::Cancelled;
    }
    if gizmo_get_axis_type(axis.index()) == Some(ManAxesType::Rotate) {
        group.rotation += angle_delta;
    }
    if confirm {
        ModalResult::Finished
    } else {
        ModalResult::Running
    }
}

pub fn widgetgroup_gizmo_setup(twtype: i32) -> GizmoGroup {
    gizmogroup_init(twtype)
}
pub fn gizmo_refresh_from_matrix(
    group: &mut GizmoGroup,
    twmat: &Mat4,
    scale: Vec3,
    ignore_hidden: bool,
    axis_colors: [Vec3; 3],
    view_dir: Vec3,
) {
    let mut axis = IDENTITY3;
    for c in 0..3 {
        for r in 0..3 {
            axis[c][r] = twmat[c][r];
        }
    }
    let bounds = TransformBounds {
        center: [twmat[3][0], twmat[3][1], twmat[3][2]],
        axis,
        ..TransformBounds::new()
    };
    let drawflag = MAN_TRANS_C | MAN_ROT_C | MAN_SCALE_C;
    gizmo_3d_setup_default_matrix(group, &bounds, drawflag, view_dir, axis_colors);
    for gz in group.gizmos.iter_mut() {
        let (orient, _) = gizmo_orientation_axis(gz.axis);
        if orient < 3 {
            gz.scale = scale[orient];
        }
        if ignore_hidden {
            gz.hidden = false;
        }
    }
}
pub fn gizmogroup_refresh_from_matrix(
    group: &mut GizmoGroup,
    twmat: &Mat4,
    scale: Vec3,
    ignore_hidden: bool,
    axis_colors: [Vec3; 3],
    view_dir: Vec3,
) {
    gizmo_refresh_from_matrix(group, twmat, scale, ignore_hidden, axis_colors, view_dir);
}

pub fn widgetgroup_gizmo_refresh(
    group: &mut GizmoGroup,
    stats: &GizmoStats,
    view_dir: Vec3,
    axis_colors: [Vec3; 3],
) {
    if !stats.has_selection {
        group.hide_all();
        return;
    }
    if group.twtype != group.twtype_prev {
        group.twtype_prev = group.twtype;
        group.use_twtype_refresh = true;
    }
    let bounds = TransformBounds { center: stats.center, axis: stats.axis, ..TransformBounds::new() };
    gizmo_3d_setup_default_matrix(group, &bounds, stats.drawflag, view_dir, axis_colors);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    PivotPoint,
    Orientation,
    ToolSettings,
    SpaceData,
}
pub fn gizmo_xform_message_subscribe() -> &'static [Subscription] {
    &[
        Subscription::PivotPoint,
        Subscription::Orientation,
        Subscription::ToolSettings,
        Subscription::SpaceData,
    ]
}
pub fn widgetgroup_gizmo_message_subscribe() -> &'static [Subscription] {
    gizmo_xform_message_subscribe()
}
pub fn gizmogroup_hide_all(group: &mut GizmoGroup) {
    group.hide_all();
}

/// Draw-prepare: view-orientation change forces matrix refresh.
pub fn widgetgroup_gizmo_draw_prepare(
    group: &mut GizmoGroup,
    orient_is_view: bool,
    viewinv_m3: Mat3,
    bounds: &TransformBounds,
    twdrawflag: u32,
    view_dir: Vec3,
    axis_colors: [Vec3; 3],
) -> bool {
    if orient_is_view && viewinv_m3 != group.prev_viewinv_m3 {
        group.prev_viewinv_m3 = viewinv_m3;
        let view_bounds = TransformBounds { axis: viewinv_m3, ..*bounds };
        gizmo_3d_setup_default_matrix(group, &view_bounds, twdrawflag, view_dir, axis_colors);
        return true;
    }
    false
}

/// Invoke-prepare / draw-invoke: stamp orientation type on the binding.
pub fn widgetgroup_gizmo_invoke_prepare(group: &mut GizmoGroup, axis: ManAxis, orient_type: i32) {
    if let Some(gz) = group.gizmos.get_mut(axis.index()) {
        gz.op.orient_type = orient_type;
    }
}
pub fn gizmo_3d_draw_invoke(group: &GizmoGroup, axis: ManAxis) -> Option<OpBinding> {
    group.gizmo_get_axis_from_index(axis.index()).map(|gz| gz.op)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub tool_poll_ok: bool,
    pub gizmo_flag: u32,
    pub tool_idname: &'static str,
    pub has_active_tool_gizmo: bool,
}
pub fn widgetgroup_gizmo_poll_generic(ctx: &PollContext) -> bool {
    ctx.tool_poll_ok && ctx.gizmo_flag & (V3D_GIZMO_HIDE | V3D_GIZMO_HIDE_TOOL) == 0
}
pub fn widgetgroup_gizmo_poll_context(ctx: &PollContext) -> bool {
    ctx.tool_poll_ok && ctx.gizmo_flag & (V3D_GIZMO_HIDE | V3D_GIZMO_HIDE_CONTEXT) == 0
}
pub fn widgetgroup_gizmo_poll_tool(ctx: &PollContext) -> bool {
    widgetgroup_gizmo_poll_generic(ctx) && gizmo_3d_twtype_from_tool(ctx.tool_idname).is_some()
}

/// Transform space object for the gizmo (active object stand-in).
pub fn gizmo_3d_transform_space_object_get(active_object: Option<u64>) -> Option<u64> {
    active_object
}
/// Iterate selected object ids (stand-in for edit-object iteration).
pub fn gizmo_3d_foreach_selected<F: FnMut(u64)>(selected: &[u64], mut f: F) {
    for id in selected {
        f(*id);
    }
}

pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}
pub const DRAG_ACTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: V3D_GIZMO_SHOW_OBJECT_TRANSLATE, identifier: "TRANSLATE", name: "Move" },
    EnumItem { value: V3D_GIZMO_SHOW_OBJECT_ROTATE, identifier: "ROTATE", name: "Rotate" },
    EnumItem { value: V3D_GIZMO_SHOW_OBJECT_SCALE, identifier: "SCALE", name: "Scale" },
    EnumItem { value: 0, identifier: "NONE", name: "None" },
];
pub const DRAG_ACTION_DEFAULT: i32 = V3D_GIZMO_SHOW_OBJECT_TRANSLATE;

pub struct GizmoGroupType {
    pub name: &'static str,
    pub idname: &'static str,
    pub is_3d: bool,
    pub tool_fallback_keymap: bool,
    pub delay_refresh_for_tweak: bool,
    pub persistent: bool,
    pub space_id: &'static str,
    pub region_id: &'static str,
    pub drag_action_property: Option<&'static str>,
}
pub const VIEW3D_GGT_XFORM_GIZMO: GizmoGroupType = GizmoGroupType {
    name: "3D View: Transform Gizmo",
    idname: "VIEW3D_GGT_xform_gizmo",
    is_3d: true,
    tool_fallback_keymap: true,
    delay_refresh_for_tweak: true,
    persistent: false,
    space_id: "SPACE_VIEW3D",
    region_id: "RGN_TYPE_WINDOW",
    drag_action_property: Some("drag_action"),
};
pub const VIEW3D_GGT_XFORM_GIZMO_CONTEXT: GizmoGroupType = GizmoGroupType {
    name: "3D View: Transform Gizmo Context",
    idname: "VIEW3D_GGT_xform_gizmo_context",
    is_3d: true,
    tool_fallback_keymap: true,
    delay_refresh_for_tweak: true,
    persistent: true,
    space_id: "SPACE_VIEW3D",
    region_id: "RGN_TYPE_WINDOW",
    drag_action_property: None,
};

/// Modal model-from-constraint/mode state (see transform_gizmo.hh hooks).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TfmMode {
    #[default]
    None,
    Translate,
    Rotate,
    Resize,
    Trackball,
}
#[derive(Clone, Debug, Default)]
pub struct ModalGizmoModel {
    pub mode: TfmMode,
    pub constraint_axis: [bool; 3],
    pub constraint_plane: bool,
    pub no_gizmo: bool,
    pub twtype: i32,
    saved_twtype: Option<i32>,
}
pub fn gizmogroup_xform_find(has_gizmo_map: bool) -> bool {
    has_gizmo_map
}
pub fn transform_gizmo_3d_model_from_constraint_and_mode_init(
    model: &mut ModalGizmoModel,
    via_gizmo_drag: bool,
) {
    model.saved_twtype = Some(model.twtype);
    model.no_gizmo = !via_gizmo_drag;
    if model.no_gizmo {
        model.twtype = 0;
    }
}
pub fn transform_gizmo_3d_model_from_constraint_and_mode_set(model: &mut ModalGizmoModel) {
    if model.no_gizmo {
        model.twtype = 0;
        return;
    }
    model.twtype = match model.mode {
        TfmMode::Translate => V3D_GIZMO_SHOW_OBJECT_TRANSLATE,
        TfmMode::Rotate | TfmMode::Trackball => V3D_GIZMO_SHOW_OBJECT_ROTATE,
        TfmMode::Resize => V3D_GIZMO_SHOW_OBJECT_SCALE,
        TfmMode::None => {
            V3D_GIZMO_SHOW_OBJECT_TRANSLATE
                | V3D_GIZMO_SHOW_OBJECT_ROTATE
                | V3D_GIZMO_SHOW_OBJECT_SCALE
        }
    };
}
pub fn transform_gizmo_3d_model_from_constraint_and_mode_restore(model: &mut ModalGizmoModel) {
    if let Some(saved) = model.saved_twtype.take() {
        model.twtype = saved;
    }
    model.no_gizmo = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    const COLORS: [Vec3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    #[test]
    fn axis_types_and_constraints() {
        assert_eq!(gizmo_get_axis_type(0), Some(ManAxesType::Translate));
        assert_eq!(gizmo_get_axis_type(7), Some(ManAxesType::Rotate));
        assert_eq!(gizmo_get_axis_type(18), Some(ManAxesType::Scale));
        assert_eq!(gizmo_get_axis_type(19), None);
        assert_eq!(gizmo_get_axis_constraint(ManAxis::TransX), [true, false, false]);
        assert_eq!(gizmo_get_axis_constraint(ManAxis::TransXy), [true, true, false]);
        assert_eq!(gizmo_get_axis_constraint(ManAxis::RotT), [false; 3]);
    }
    #[test]
    fn visibility_twtype_and_planes() {
        let all = MAN_TRANS_C | MAN_ROT_C | MAN_SCALE_C;
        let idot = [0.5, 0.5, 0.5];
        let translate_only = V3D_GIZMO_SHOW_OBJECT_TRANSLATE;
        assert!(gizmo_is_axis_visible(ManAxis::TransX, translate_only, all, idot));
        assert!(!gizmo_is_axis_visible(ManAxis::RotX, translate_only, all, idot));
        // Plane hidden when rotate also shown.
        let both = translate_only | V3D_GIZMO_SHOW_OBJECT_ROTATE;
        assert!(!gizmo_is_axis_visible(ManAxis::TransXy, both, all, idot));
        assert!(gizmo_is_axis_visible(ManAxis::TransXy, translate_only, all, idot));
        // View-aligned axis fades out.
        assert!(!gizmo_is_axis_visible(ManAxis::TransX, translate_only, all, [0.0, 0.5, 0.5]));
    }
    #[test]
    fn setup_and_refresh() {
        let mut group = widgetgroup_gizmo_setup(V3D_GIZMO_SHOW_OBJECT_TRANSLATE);
        let bounds = TransformBounds { center: [1.0, 2.0, 3.0], ..TransformBounds::new() };
        gizmo_3d_setup_default_matrix(&mut group, &bounds, MAN_TRANS_C, [0.0, 0.0, 1.0], COLORS);
        assert!(!group.all_hidden);
        assert_eq!(group.center, [1.0, 2.0, 3.0]);
        let stats = calc_gizmo_stats(&[[0.0; 3], [2.0, 2.0, 2.0]], PivotMode::Bounds, [0.0; 3], None, IDENTITY3, 0);
        assert!(stats.has_selection);
        assert_eq!(stats.center, [1.0, 1.0, 1.0]);
        widgetgroup_gizmo_refresh(&mut group, &GizmoStats::default(), [0.0, 0.0, 1.0], COLORS);
        assert!(group.all_hidden);
    }
    #[test]
    fn protectflags_and_tool_twtype() {
        let flags = protectflag_to_drawflags(1 << 0);
        assert_eq!(flags & MAN_TRANS_X, 0);
        assert_ne!(flags & MAN_TRANS_Y, 0);
        assert_eq!(gizmo_3d_twtype_from_tool("builtin.move"), Some(V3D_GIZMO_SHOW_OBJECT_TRANSLATE));
        assert_eq!(gizmo_3d_twtype_from_tool("builtin.select_box"), None);
    }
    #[test]
    fn modal_model_hooks() {
        let mut model = ModalGizmoModel {
            mode: TfmMode::Rotate,
            twtype: V3D_GIZMO_SHOW_OBJECT_TRANSLATE,
            ..Default::default()
        };
        transform_gizmo_3d_model_from_constraint_and_mode_init(&mut model, true);
        transform_gizmo_3d_model_from_constraint_and_mode_set(&mut model);
        assert_eq!(model.twtype, V3D_GIZMO_SHOW_OBJECT_ROTATE);
        transform_gizmo_3d_model_from_constraint_and_mode_restore(&mut model);
        assert_eq!(model.twtype, V3D_GIZMO_SHOW_OBJECT_TRANSLATE);
    }
}
