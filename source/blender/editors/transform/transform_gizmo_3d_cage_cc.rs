//! Rust equivalent of Blender `transform_gizmo_3d_cage.cc`: 3D cage gizmo
//! group (VIEW3D_GGT_xform_cage) — one cage gizmo whose 27 parts invoke
//! TRANSFORM_OT_resize with per-part constraint axes and center overrides.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo_3d_cage.cc";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written-partial: calc_gizmo_stats selection bounds and wmMsgBus delivery are stand-ins";

pub const V3D_GIZMO_HIDE: u32 = 1 << 0;
pub const V3D_GIZMO_HIDE_TOOL: u32 = 1 << 1;
pub const G_TRANSFORM_OBJ: u32 = 1 << 0;
pub const G_TRANSFORM_EDIT: u32 = 1 << 1;
pub const CAGE_XFORM_TRANSLATE: u32 = 1 << 0;
pub const CAGE_XFORM_SCALE: u32 = 1 << 1;
pub const CAGE_XFORM_ROTATE: u32 = 1 << 2;
pub const PART_SCALE_MIN_X_MIN_Y_MIN_Z: usize = 0;
pub const PART_COUNT: usize = 27;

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

pub fn mul_m3_v3(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub fn mul_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}
pub fn mul_m4_m4m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = a[0][j] * b[i][0] + a[1][j] * b[i][1] + a[2][j] * b[i][2] + a[3][j] * b[i][3];
        }
    }
    r
}

/// Operator binding for one cage part.
#[derive(Clone, Copy, Debug)]
pub struct CagePartOp {
    pub operator: &'static str,
    pub release_confirm: bool,
    pub constraint_axis: [bool; 3],
    pub center_override: Vec3,
}

#[derive(Clone, Debug)]
pub struct CageGizmo {
    pub gizmo_type: &'static str,
    pub transform_flags: u32,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    pub hidden: bool,
    pub move_cursor: bool,
    pub dimensions: Vec3,
    pub matrix_space: Mat4,
    pub matrix_offset: Mat4,
    pub parts: [CagePartOp; PART_COUNT],
}
impl Default for CageGizmo {
    fn default() -> Self {
        Self {
            gizmo_type: "GIZMO_GT_cage_3d",
            transform_flags: CAGE_XFORM_SCALE | CAGE_XFORM_TRANSLATE,
            color: [1.0, 0.0, 0.0, 0.0],
            color_hi: [1.0, 0.0, 0.0, 0.0],
            hidden: true,
            move_cursor: false,
            dimensions: [0.0; 3],
            matrix_space: IDENTITY4,
            matrix_offset: IDENTITY4,
            parts: [CagePartOp {
                operator: "TRANSFORM_OT_resize",
                release_confirm: true,
                constraint_axis: [false; 3],
                center_override: [0.0; 3],
            }; PART_COUNT],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct XFormCageWidgetGroup {
    pub gizmo: CageGizmo,
    pub prev_viewinv_m3: Mat3,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub tool_poll_ok: bool,
    pub gizmo_flag: u32,
    pub moving: u32,
}
pub fn widgetgroup_xform_cage_poll(ctx: &PollContext) -> bool {
    if !ctx.tool_poll_ok {
        return false;
    }
    if ctx.gizmo_flag & (V3D_GIZMO_HIDE | V3D_GIZMO_HIDE_TOOL) != 0 {
        return false;
    }
    if ctx.moving & (G_TRANSFORM_OBJ | G_TRANSFORM_EDIT) != 0 {
        return false;
    }
    true
}

/// Setup: create cage, set transform flags/colors, bind all 27 parts to
/// resize with constraint axes from their (x, y, z) grid position.
pub fn widgetgroup_xform_cage_setup() -> XFormCageWidgetGroup {
    let mut group = XFormCageWidgetGroup { gizmo: CageGizmo::default(), prev_viewinv_m3: IDENTITY3 };
    let mut i = PART_SCALE_MIN_X_MIN_Y_MIN_Z;
    for x in 0..3 {
        for y in 0..3 {
            for z in 0..3 {
                group.gizmo.parts[i].constraint_axis = [x != 1, y != 1, z != 1];
                group.gizmo.parts[i].release_confirm = true;
                i += 1;
            }
        }
    }
    group
}

#[derive(Clone, Copy, Debug)]
pub struct TransformBounds {
    pub use_matrix_space: bool,
    pub matrix_space: Mat4,
    pub axis_min: Vec3,
    pub axis_max: Vec3,
    pub axis_matrix: Mat3,
    pub has_selection: bool,
}
impl Default for TransformBounds {
    fn default() -> Self {
        Self {
            use_matrix_space: false,
            matrix_space: IDENTITY4,
            axis_min: [0.0; 3],
            axis_max: [0.0; 3],
            axis_matrix: IDENTITY3,
            has_selection: false,
        }
    }
}

/// Refresh: hide when nothing selected or bounds are degenerate; otherwise
/// set dimensions, offset matrix and per-part center overrides (opposite
/// corner/edge/face center in global space).
pub fn widgetgroup_xform_cage_refresh(group: &mut XFormCageWidgetGroup, tbounds: &TransformBounds) {
    let gz = &mut group.gizmo;
    if !tbounds.has_selection || tbounds.axis_min == tbounds.axis_max {
        gz.hidden = true;
        return;
    }
    gz.matrix_space = if tbounds.use_matrix_space { tbounds.matrix_space } else { IDENTITY4 };
    gz.hidden = false;
    gz.move_cursor = true;
    let dims = [
        tbounds.axis_max[0] - tbounds.axis_min[0],
        tbounds.axis_max[1] - tbounds.axis_min[1],
        tbounds.axis_max[2] - tbounds.axis_min[2],
    ];
    gz.dimensions = dims;
    let half = [dims[0] * 0.5, dims[1] * 0.5, dims[2] * 0.5];
    // matrix_offset from axis matrix + midpoint rotated into axis space.
    let mut offset = IDENTITY4;
    for c in 0..3 {
        for r in 0..3 {
            offset[c][r] = tbounds.axis_matrix[c][r];
        }
    }
    let mid = [
        (tbounds.axis_max[0] + tbounds.axis_min[0]) * 0.5,
        (tbounds.axis_max[1] + tbounds.axis_min[1]) * 0.5,
        (tbounds.axis_max[2] + tbounds.axis_min[2]) * 0.5,
    ];
    let mid_rot = mul_m3_v3(&tbounds.axis_matrix, mid);
    offset[3] = [mid_rot[0], mid_rot[1], mid_rot[2], 1.0];
    gz.matrix_offset = offset;
    let offset_global = mul_m4_m4m4(&gz.matrix_space, &gz.matrix_offset);
    let mut i = PART_SCALE_MIN_X_MIN_Y_MIN_Z;
    for x in 0..3 {
        for y in 0..3 {
            for z in 0..3 {
                let center = [
                    (1.0 - x as f32) * half[0],
                    (1.0 - y as f32) * half[1],
                    (1.0 - z as f32) * half[2],
                ];
                gz.parts[i].center_override = mul_m4_v3(&offset_global, center);
                i += 1;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    PivotPoint,
    Orientation,
    ToolSettings,
}
pub fn widgetgroup_xform_cage_message_subscribe() -> &'static [Subscription] {
    &[Subscription::PivotPoint, Subscription::Orientation, Subscription::ToolSettings]
}

/// Draw-prepare: in view orientation, a changed view matrix forces refresh.
pub fn widgetgroup_xform_cage_draw_prepare(
    group: &mut XFormCageWidgetGroup,
    orient_is_view: bool,
    viewinv_m3: Mat3,
    tbounds: &TransformBounds,
) -> bool {
    if orient_is_view && viewinv_m3 != group.prev_viewinv_m3 {
        group.prev_viewinv_m3 = viewinv_m3;
        widgetgroup_xform_cage_refresh(group, tbounds);
        return true;
    }
    false
}

pub struct GizmoGroupType {
    pub name: &'static str,
    pub idname: &'static str,
    pub is_3d: bool,
    pub draw_modal_exclude: bool,
    pub space_id: &'static str,
    pub region_id: &'static str,
}
pub const VIEW3D_GGT_XFORM_CAGE: GizmoGroupType = GizmoGroupType {
    name: "Transform Cage",
    idname: "VIEW3D_GGT_xform_cage",
    is_3d: true,
    draw_modal_exclude: true,
    space_id: "SPACE_VIEW3D",
    region_id: "RGN_TYPE_WINDOW",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poll_rules() {
        let ok = PollContext { tool_poll_ok: true, gizmo_flag: 0, moving: 0 };
        assert!(widgetgroup_xform_cage_poll(&ok));
        assert!(!widgetgroup_xform_cage_poll(&PollContext { moving: G_TRANSFORM_OBJ, ..ok }));
        assert!(!widgetgroup_xform_cage_poll(&PollContext { gizmo_flag: V3D_GIZMO_HIDE, ..ok }));
    }
    #[test]
    fn setup_constraints_and_refresh_centers() {
        let mut group = widgetgroup_xform_cage_setup();
        // Corner part constrains all axes; center part none.
        assert_eq!(group.gizmo.parts[0].constraint_axis, [true, true, true]);
        assert_eq!(group.gizmo.parts[13].constraint_axis, [false, false, false]);
        let tb = TransformBounds {
            axis_min: [-1.0, -2.0, -3.0],
            axis_max: [1.0, 2.0, 3.0],
            has_selection: true,
            ..Default::default()
        };
        widgetgroup_xform_cage_refresh(&mut group, &tb);
        assert!(!group.gizmo.hidden);
        assert_eq!(group.gizmo.dimensions, [2.0, 4.0, 6.0]);
        // Min corner part pivots around the max corner.
        assert_eq!(group.gizmo.parts[0].center_override, [1.0, 2.0, 3.0]);
        assert_eq!(group.gizmo.parts[26].center_override, [-1.0, -2.0, -3.0]);
    }
    #[test]
    fn degenerate_bounds_hide() {
        let mut group = widgetgroup_xform_cage_setup();
        let tb = TransformBounds { has_selection: true, ..Default::default() };
        widgetgroup_xform_cage_refresh(&mut group, &tb);
        assert!(group.gizmo.hidden);
    }
}
