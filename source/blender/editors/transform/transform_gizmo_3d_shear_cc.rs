//! Rust equivalent of Blender `transform_gizmo_3d_shear.cc`: shear gizmo
//! group (VIEW3D_GGT_xform_shear) — 3x2 axis arrows plus 4 view-aligned
//! arrows, all invoking TRANSFORM_OT_shear with orientation properties.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo_3d_shear.cc";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: theme axis colors and wmMsgBus delivery are stand-ins";

pub const V3D_GIZMO_HIDE: u32 = 1 << 0;
pub const V3D_GIZMO_HIDE_TOOL: u32 = 1 << 1;
pub const ARROW_STYLE_BOX: i32 = 1;
pub const ORIENT_VIEW: i32 = 1;

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// Default theme axis colors (X red, Y green, Z blue) as stand-ins.
pub const AXIS_COLORS: [Vec3; 3] = [[1.0, 0.2, 0.2], [0.2, 1.0, 0.2], [0.2, 0.2, 1.0]];

pub fn interp_v3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn scale_v3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn negate_v3(a: Vec3) -> Vec3 { [-a[0], -a[1], -a[2]] }
pub fn dot_v3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

#[derive(Clone, Copy, Debug)]
pub struct ShearOpProps {
    pub operator: &'static str,
    pub release_confirm: bool,
    pub orient_type: i32,
    pub orient_axis: i32,
    pub orient_axis_ortho: i32,
    pub orient_matrix: Mat3,
}
impl Default for ShearOpProps {
    fn default() -> Self {
        Self {
            operator: "TRANSFORM_OT_shear",
            release_confirm: true,
            orient_type: 0,
            orient_axis: 0,
            orient_axis_ortho: 0,
            orient_matrix: IDENTITY3,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShearGizmo {
    pub gizmo_type: &'static str,
    pub draw_style: i32,
    pub draw_options: i32,
    pub color: [f32; 4],
    pub hidden: bool,
    pub draw_offset_scale: bool,
    pub matrix_basis: Mat3,
    pub location: Vec3,
    pub offset_z: f32,
    pub op: ShearOpProps,
    /// Draw-order sort key (`temp.f`).
    pub sort_key: f32,
}
impl Default for ShearGizmo {
    fn default() -> Self {
        Self {
            gizmo_type: "GIZMO_GT_arrow_3d",
            draw_style: ARROW_STYLE_BOX,
            draw_options: 0,
            color: [1.0, 1.0, 1.0, 0.5],
            hidden: false,
            draw_offset_scale: false,
            matrix_basis: IDENTITY3,
            location: [0.0; 3],
            offset_z: 0.0,
            op: ShearOpProps::default(),
            sort_key: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct XFormShearWidgetGroup {
    pub gizmo: [[ShearGizmo; 2]; 3],
    pub gizmo_view: [ShearGizmo; 4],
    pub prev_viewinv_m3: Mat3,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub tool_poll_ok: bool,
    pub gizmo_flag: u32,
}
pub fn widgetgroup_xform_shear_poll(ctx: &PollContext) -> bool {
    ctx.tool_poll_ok && ctx.gizmo_flag & (V3D_GIZMO_HIDE | V3D_GIZMO_HIDE_TOOL) == 0
}

/// Setup with the given axis colors (theme lookup upstream).
pub fn widgetgroup_xform_shear_setup(axis_color: [Vec3; 3]) -> XFormShearWidgetGroup {
    let mut group = XFormShearWidgetGroup {
        gizmo: [[ShearGizmo::default(); 2]; 3],
        gizmo_view: [ShearGizmo::default(); 4],
        prev_viewinv_m3: IDENTITY3,
    };
    for i in 0..3 {
        for j in 0..2 {
            let gz = &mut group.gizmo[i][j];
            let i_ortho_a = (i + j + 1) % 3;
            let i_ortho_b = (i + (1 - j) + 1) % 3;
            let c = interp_v3(axis_color[i_ortho_a], axis_color[i_ortho_b], 0.75);
            gz.color = [c[0], c[1], c[2], 0.5];
            gz.op.release_confirm = true;
        }
    }
    for i in 0..4 {
        let gz = &mut group.gizmo_view[i];
        gz.draw_options = 0; // No stem.
        gz.color = [1.0, 1.0, 1.0, 0.5];
        gz.draw_offset_scale = true;
        gz.op.release_confirm = true;
        gz.op.orient_type = ORIENT_VIEW;
        gz.op.orient_axis = 2;
        gz.op.orient_axis_ortho = if i % 2 != 0 { 0 } else { 1 };
    }
    group
}

#[derive(Clone, Copy, Debug)]
pub struct ShearRefreshInput {
    pub has_selection: bool,
    pub orient_type: i32,
    pub orient_is_view: bool,
    /// Transform widget matrix columns (axes + center in `twmat[3]`).
    pub twmat: [Vec3; 4],
    pub viewinv: Mat3,
    pub axis_matrix: Mat3,
    pub outer_thin: f32,
    pub outer_offset: f32,
}
impl Default for ShearRefreshInput {
    fn default() -> Self {
        Self {
            has_selection: false,
            orient_type: 0,
            orient_is_view: false,
            twmat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]],
            viewinv: IDENTITY3,
            axis_matrix: IDENTITY3,
            outer_thin: 0.1,
            outer_offset: 1.0,
        }
    }
}

/// Refresh axis arrows (hidden in view orientation / no selection) and the
/// view arrows (shown only in view orientation), then sort for drawing.
pub fn widgetgroup_xform_shear_refresh(group: &mut XFormShearWidgetGroup, input: &ShearRefreshInput) {
    group.prev_viewinv_m3 = input.viewinv;
    let show_axis = input.has_selection && !input.orient_is_view;
    for i in 0..3 {
        for j in 0..2 {
            let gz = &mut group.gizmo[i][j];
            gz.hidden = !show_axis;
            if !show_axis {
                continue;
            }
            let i_ortho_a = (i + j + 1) % 3;
            let i_ortho_b = (i + (1 - j) + 1) % 3;
            gz.matrix_basis = [input.twmat[i_ortho_a], input.twmat[i], input.twmat[i_ortho_b]];
            gz.location = input.twmat[3];
            gz.op.orient_matrix = input.axis_matrix;
            gz.op.orient_type = input.orient_type;
            gz.op.orient_axis = i_ortho_b as i32;
            gz.op.orient_axis_ortho = i_ortho_a as i32;
            gz.matrix_basis[0] = scale_v3(gz.matrix_basis[0], 0.5);
            gz.matrix_basis[1] = scale_v3(gz.matrix_basis[1], 6.0);
        }
    }
    let show_view = input.has_selection && input.orient_is_view;
    for i in 0..4 {
        let gz = &mut group.gizmo_view[i];
        gz.hidden = !show_view;
        if !show_view {
            continue;
        }
        gz.matrix_basis = [input.viewinv[(i + 1) % 2], input.viewinv[i % 2], input.viewinv[2]];
        if i >= 2 {
            gz.matrix_basis[1] = negate_v3(gz.matrix_basis[1]);
            gz.matrix_basis[2] = negate_v3(gz.matrix_basis[2]);
        }
        gz.matrix_basis[0] = scale_v3(gz.matrix_basis[0], 0.0);
        gz.matrix_basis[1] = scale_v3(gz.matrix_basis[1], 20.0 + (1.0 / input.outer_thin) * 1.8);
        gz.matrix_basis[2] = scale_v3(gz.matrix_basis[2], input.outer_thin);
        gz.location = input.twmat[3];
        gz.offset_z = input.outer_offset;
    }
    // Draw order: sort visible gizmos by view-depth bias, descending.
    let mut all: Vec<&mut ShearGizmo> = Vec::new();
    for row in group.gizmo.iter_mut() {
        for gz in row.iter_mut() {
            all.push(gz);
        }
    }
    for gz in group.gizmo_view.iter_mut() {
        all.push(gz);
    }
    for gz in all.iter_mut() {
        let axis_bias = gz.matrix_basis[1];
        let sign = if dot_v3(axis_bias, input.viewinv[2]) < 0.0 { -1.0 } else { 1.0 };
        gz.sort_key = dot_v3(input.viewinv[2], scale_v3(axis_bias, sign));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    PivotPoint,
    Orientation,
    ToolSettings,
}
pub fn widgetgroup_xform_shear_message_subscribe() -> &'static [Subscription] {
    &[Subscription::PivotPoint, Subscription::Orientation, Subscription::ToolSettings]
}

pub fn widgetgroup_xform_shear_draw_prepare(
    group: &mut XFormShearWidgetGroup,
    input: &ShearRefreshInput,
) -> bool {
    if input.orient_is_view && input.viewinv != group.prev_viewinv_m3 {
        widgetgroup_xform_shear_refresh(group, input);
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
pub const VIEW3D_GGT_XFORM_SHEAR: GizmoGroupType = GizmoGroupType {
    name: "Transform Shear",
    idname: "VIEW3D_GGT_xform_shear",
    is_3d: true,
    draw_modal_exclude: true,
    space_id: "SPACE_VIEW3D",
    region_id: "RGN_TYPE_WINDOW",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setup_colors_and_view_props() {
        let group = widgetgroup_xform_shear_setup(AXIS_COLORS);
        assert_eq!(group.gizmo[0][0].color[3], 0.5);
        assert_eq!(group.gizmo_view[0].op.orient_axis, 2);
        assert_eq!(group.gizmo_view[0].op.orient_axis_ortho, 1);
        assert_eq!(group.gizmo_view[1].op.orient_axis_ortho, 0);
        assert!(group.gizmo_view.iter().all(|g| g.op.operator == "TRANSFORM_OT_shear"));
    }
    #[test]
    fn refresh_axis_vs_view_visibility() {
        let mut group = widgetgroup_xform_shear_setup(AXIS_COLORS);
        let mut input = ShearRefreshInput { has_selection: true, ..Default::default() };
        widgetgroup_xform_shear_refresh(&mut group, &input);
        assert!(group.gizmo.iter().flatten().all(|g| !g.hidden));
        assert!(group.gizmo_view.iter().all(|g| g.hidden));
        // Basis Y scaled by 6.
        assert_eq!(group.gizmo[0][0].matrix_basis[1], [0.0, 6.0, 0.0]);
        input.orient_is_view = true;
        widgetgroup_xform_shear_refresh(&mut group, &input);
        assert!(group.gizmo.iter().flatten().all(|g| g.hidden));
        assert!(group.gizmo_view.iter().all(|g| !g.hidden));
    }
    #[test]
    fn poll_hides_with_gizmo_flag() {
        assert!(widgetgroup_xform_shear_poll(&PollContext { tool_poll_ok: true, gizmo_flag: 0 }));
        assert!(!widgetgroup_xform_shear_poll(&PollContext { tool_poll_ok: true, gizmo_flag: V3D_GIZMO_HIDE_TOOL }));
    }
}
