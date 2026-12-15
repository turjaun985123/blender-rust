//! Rust equivalent of Blender `transform_gizmo_extrude_3d.cc`: extrude gizmo
//! group (VIEW3D_GGT_xform_extrude) — XYZ/normal invoke buttons, view dial,
//! and adjust arrow/dial that redo the last extrude with stored settings.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo_extrude_3d.cc";
pub const ORIGINAL_LINES: u32 = 521;
pub const STATUS: &str = "written-partial: calc_gizmo_stats, tool-system properties and wmMsgBus delivery are stand-ins";

pub const EXTRUDE_AXIS_NORMAL: i32 = 0;
pub const EXTRUDE_AXIS_XYZ: i32 = 1;
pub const EXTRUDE_BUTTON_SCALE: f32 = 0.15;
pub const EXTRUDE_BUTTON_OFFSET_SCALE: f32 = 1.5;
pub const EXTRUDE_OUTER_SCALE: f32 = 1.2;
pub const EXTRUDE_ARROW_SCALE: f32 = 0.7;
pub const EXTRUDE_ARROW_XYZ_AXIS_SCALE: f32 = 0.6666;
pub const EXTRUDE_ARROW_NORMAL_AXIS_SCALE: f32 = 0.6666;
pub const EXTRUDE_DIAL_SCALE: f32 = 0.2;
pub const ORIENT_NORMAL: i32 = 4;
/// Plus-sign shape bytes for the normal button (data, not code).
pub const SHAPE_PLUS: [u8; 26] = [
    0x73, 0x73, 0x73, 0x36, 0x8c, 0x36, 0x8c, 0x73, 0xc9, 0x73, 0xc9, 0x8c, 0x8c,
    0x8c, 0x8c, 0xc9, 0x73, 0xc9, 0x73, 0x8c, 0x36, 0x8c, 0x36, 0x73, 0x36, 0x73,
];

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn scale_v3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn negate_v3(a: Vec3) -> Vec3 { [-a[0], -a[1], -a[2]] }
pub fn dot_v3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn normalize_v3(a: Vec3) -> Vec3 {
    let l = dot_v3(a, a).sqrt();
    if l > f32::EPSILON { scale_v3(a, 1.0 / l) } else { a }
}
pub fn normalize_m3(m: &Mat3) -> Mat3 {
    [normalize_v3(m[0]), normalize_v3(m[1]), normalize_v3(m[2])]
}

/// Extrude operator chosen by object type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Mesh,
    Curve,
    Other,
}
pub fn extrude_operator(kind: ObjectKind) -> (&'static str, usize) {
    // (operator idname, normal axis)
    match kind {
        ObjectKind::Mesh => ("MESH_OT_extrude_region_move", 2),
        ObjectKind::Curve => ("CURVE_OT_extrude_move", 1),
        ObjectKind::Other => ("MESH_OT_extrude_region_move", 2),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExtrudeOpProps {
    pub operator: &'static str,
    pub macro_translate: &'static str,
    pub release_confirm: bool,
    pub constraint_axis: [bool; 3],
}
impl Default for ExtrudeOpProps {
    fn default() -> Self {
        Self {
            operator: "MESH_OT_extrude_region_move",
            macro_translate: "TRANSFORM_OT_translate",
            release_confirm: true,
            constraint_axis: [false; 3],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExtrudeGizmo {
    pub gizmo_type: &'static str,
    pub hidden: bool,
    pub draw_offset_scale: bool,
    pub scale: f32,
    pub line_width: f32,
    pub select_bias: f32,
    pub color: [f32; 4],
    pub matrix_basis: Mat3,
    pub matrix_offset_translation: Vec3,
    pub location: Vec3,
    pub draw_backdrop: bool,
    pub op: ExtrudeOpProps,
    pub sort_key: f32,
}
impl Default for ExtrudeGizmo {
    fn default() -> Self {
        Self {
            gizmo_type: "GIZMO_GT_button_2d",
            hidden: true,
            draw_offset_scale: false,
            scale: 1.0,
            line_width: 1.0,
            select_bias: 0.0,
            color: [1.0, 1.0, 1.0, 1.0],
            matrix_basis: IDENTITY3,
            matrix_offset_translation: [0.0; 3],
            location: [0.0; 3],
            draw_backdrop: false,
            op: ExtrudeOpProps::default(),
            sort_key: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RedoXform {
    pub orient_matrix: Mat3,
    pub constraint_axis: [bool; 3],
    pub value: [f32; 4],
    pub orient_type: i32,
}

#[derive(Clone, Debug)]
pub struct GizmoExtrudeGroup {
    pub invoke_xyz_no: [ExtrudeGizmo; 4],
    pub invoke_view: ExtrudeGizmo,
    pub adjust: [ExtrudeGizmo; 2],
    pub adjust_axis: usize,
    pub redo_xform: RedoXform,
    pub normal_axis: usize,
    pub normal_mat3: Mat3,
    pub orientation_index: i32,
    pub ot_extrude: &'static str,
}

/// Offset invoke buttons along the orientation axes.
pub fn gizmo_mesh_extrude_orientation_matrix_set(group: &mut GizmoExtrudeGroup, mat: &Mat3) {
    let fac = (EXTRUDE_ARROW_XYZ_AXIS_SCALE * EXTRUDE_BUTTON_OFFSET_SCALE) / EXTRUDE_BUTTON_SCALE;
    for i in 0..3 {
        group.invoke_xyz_no[i].matrix_offset_translation = scale_v3(mat[i], fac);
    }
}

/// Set adjust-arrow orientation, swapping the adjust axis into Z.
pub fn gizmo_mesh_extrude_orientation_matrix_set_for_adjust(group: &mut GizmoExtrudeGroup, mat: &Mat3) {
    group.adjust[0].matrix_basis = *mat;
    let axis = group.adjust_axis.min(2);
    group.adjust[0].matrix_basis.swap(axis, 2);
}

pub fn gizmo_mesh_extrude_setup(kind: ObjectKind, axis_colors: [Vec3; 3], primary: Vec3) -> GizmoExtrudeGroup {
    let (ot, normal_axis) = extrude_operator(kind);
    let mut group = GizmoExtrudeGroup {
        invoke_xyz_no: [ExtrudeGizmo::default(); 4],
        invoke_view: ExtrudeGizmo::default(),
        adjust: [ExtrudeGizmo::default(); 2],
        adjust_axis: 2,
        redo_xform: RedoXform { orient_matrix: IDENTITY3, ..Default::default() },
        normal_axis,
        normal_mat3: IDENTITY3,
        orientation_index: 0,
        ot_extrude: ot,
    };
    group.adjust[0].gizmo_type = "GIZMO_GT_arrow_3d";
    group.adjust[1].gizmo_type = "GIZMO_GT_dial_3d";
    group.invoke_view.gizmo_type = "GIZMO_GT_dial_3d";
    group.invoke_view.select_bias = -2.0;
    group.invoke_view.color[3] = 0.5;
    for i in 0..4 {
        let gz = &mut group.invoke_xyz_no[i];
        gz.draw_offset_scale = true;
        gz.scale = EXTRUDE_BUTTON_SCALE;
        gz.op.operator = ot;
        let mut constraint = [false; 3];
        constraint[if i < 3 { i } else { normal_axis }] = true;
        gz.op.constraint_axis = constraint;
        let c = if i < 3 { axis_colors[i] } else { primary };
        gz.color = [c[0], c[1], c[2], 1.0];
    }
    group.invoke_view.scale = EXTRUDE_OUTER_SCALE;
    group.invoke_view.line_width = 2.0;
    group.invoke_view.op.operator = ot;
    group.invoke_view.op.constraint_axis = [false; 3];
    for gz in group.adjust.iter_mut() {
        gz.color = [primary[0], primary[1], primary[2], 1.0];
        gz.op.operator = ot;
    }
    group.adjust[0].scale = EXTRUDE_ARROW_SCALE;
    group.adjust[1].scale = EXTRUDE_DIAL_SCALE;
    group.adjust[1].line_width = 2.0;
    group
}

#[derive(Clone, Copy, Debug)]
pub struct ExtrudeRefreshInput {
    pub has_selection: bool,
    pub axis_type: i32,
    pub orientation_index: i32,
    pub center: Vec3,
    pub axis: Mat3,
    pub normal_axis_matrix: Option<Mat3>,
    pub drag_tool_fallback: bool,
    /// Last operator redo state, if it was this extrude operator.
    pub redo: Option<RedoXform>,
}
impl Default for ExtrudeRefreshInput {
    fn default() -> Self {
        Self {
            has_selection: false,
            axis_type: EXTRUDE_AXIS_NORMAL,
            orientation_index: 0,
            center: [0.0; 3],
            axis: IDENTITY3,
            normal_axis_matrix: None,
            drag_tool_fallback: false,
            redo: None,
        }
    }
}

pub fn gizmo_mesh_extrude_refresh(group: &mut GizmoExtrudeGroup, input: &ExtrudeRefreshInput) {
    for gz in group.invoke_xyz_no.iter_mut() {
        gz.hidden = true;
    }
    group.invoke_view.hidden = true;
    for gz in group.adjust.iter_mut() {
        gz.hidden = true;
    }
    if !input.has_selection {
        return;
    }
    group.orientation_index = input.orientation_index;
    let use_normal = input.orientation_index != ORIENT_NORMAL || input.axis_type == EXTRUDE_AXIS_NORMAL;
    let axis_len_used = if use_normal { 4 } else { 3 };
    if use_normal {
        group.normal_mat3 = input.normal_axis_matrix.unwrap_or(IDENTITY3);
    } else {
        group.normal_mat3 = input.axis;
    }
    let fac = (EXTRUDE_ARROW_NORMAL_AXIS_SCALE * EXTRUDE_BUTTON_OFFSET_SCALE) / EXTRUDE_BUTTON_SCALE;
    group.invoke_xyz_no[3].matrix_offset_translation =
        scale_v3(group.normal_mat3[group.normal_axis], fac);

    // Adjust gizmo from redo state: constrained axis -> arrow, else dial.
    let mut adjust_index: Option<usize> = None;
    let mut adjust_is_flip = false;
    if let Some(redo) = input.redo {
        group.redo_xform = redo;
        adjust_index = Some(1);
        for i in 0..3 {
            if redo.constraint_axis[i] {
                adjust_is_flip = redo.value[i] < 0.0;
                group.adjust_axis = i;
                adjust_index = Some(0);
            }
        }
    }

    gizmo_mesh_extrude_orientation_matrix_set(group, &input.axis);
    for i in 0..axis_len_used {
        group.invoke_xyz_no[i].location = input.center;
        group.invoke_xyz_no[i].hidden = false;
    }
    group.invoke_view.location = input.center;
    if let Some(ai) = adjust_index {
        if ai == 0 {
            let orient = group.redo_xform.orient_matrix;
            gizmo_mesh_extrude_orientation_matrix_set_for_adjust(group, &orient);
            if adjust_is_flip {
                group.adjust[0].matrix_basis[2] = negate_v3(group.adjust[0].matrix_basis[2]);
            }
        }
        group.adjust[ai].location = input.center;
        group.adjust[ai].hidden = false;
    }
    // Backdrop highlight when an invoke button aligns with adjust arrow.
    for i in 0..axis_len_used {
        let aligned = adjust_index == Some(0)
            && dot_v3(group.adjust[0].matrix_basis[2], normalize_v3(group.invoke_xyz_no[i].matrix_offset_translation)) > 0.98;
        group.invoke_xyz_no[i].draw_backdrop = aligned;
    }
    match input.axis_type {
        EXTRUDE_AXIS_NORMAL => {
            for i in 0..3 {
                group.invoke_xyz_no[i].hidden = true;
            }
        }
        EXTRUDE_AXIS_XYZ => {
            if use_normal {
                // Normal button stays only when orientation is not normal.
            } else {
                group.invoke_xyz_no[3].hidden = true;
            }
        }
        _ => {}
    }
    group.invoke_view.hidden = !input.drag_tool_fallback;
}

/// Draw-prepare: view-orientation matrix refresh + draw ordering keys.
pub fn gizmo_mesh_extrude_draw_prepare(
    group: &mut GizmoExtrudeGroup,
    orient_is_view: bool,
    viewinv: &Mat3,
) {
    if orient_is_view {
        let mat = normalize_m3(viewinv);
        gizmo_mesh_extrude_orientation_matrix_set(group, &mat);
    }
    for gz in group.invoke_xyz_no.iter_mut() {
        gz.sort_key = dot_v3(viewinv[2], gz.matrix_offset_translation);
    }
    if !group.adjust[1].hidden {
        group.adjust[1].matrix_basis[0] = viewinv[0];
        group.adjust[1].matrix_basis[1] = viewinv[1];
    }
}

/// Invoke-prepare: record redo settings from the operator being invoked.
pub fn gizmo_mesh_extrude_invoke_prepare(group: &mut GizmoExtrudeGroup, redo: RedoXform) {
    group.redo_xform = redo;
    for i in 0..3 {
        if redo.constraint_axis[i] {
            group.adjust_axis = i;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    PivotPoint,
    Orientation,
    ToolSettings,
}
pub fn gizmo_mesh_extrude_message_subscribe() -> &'static [Subscription] {
    &[Subscription::PivotPoint, Subscription::Orientation, Subscription::ToolSettings]
}

pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
pub const AXIS_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: EXTRUDE_AXIS_NORMAL, identifier: "NORMAL", name: "Normal", description: "Only show normal axis" },
    EnumItem { value: EXTRUDE_AXIS_XYZ, identifier: "XYZ", name: "XYZ", description: "Follow scene orientation" },
];

pub struct GizmoGroupType {
    pub name: &'static str,
    pub idname: &'static str,
    pub space_id: &'static str,
    pub region_id: &'static str,
    pub axis_type_property: &'static str,
}
pub const VIEW3D_GGT_XFORM_EXTRUDE: GizmoGroupType = GizmoGroupType {
    name: "3D View Extrude",
    idname: "VIEW3D_GGT_xform_extrude",
    space_id: "SPACE_VIEW3D",
    region_id: "RGN_TYPE_WINDOW",
    axis_type_property: "axis_type",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setup_constraints_and_scales() {
        let group = gizmo_mesh_extrude_setup(ObjectKind::Mesh, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [1.0; 3]);
        assert_eq!(group.invoke_xyz_no[0].op.constraint_axis, [true, false, false]);
        assert_eq!(group.invoke_xyz_no[3].op.constraint_axis, [false, false, true]);
        assert_eq!(group.invoke_xyz_no[0].scale, EXTRUDE_BUTTON_SCALE);
        assert_eq!(group.invoke_view.select_bias, -2.0);
    }
    #[test]
    fn refresh_normal_axis_type_hides_xyz() {
        let mut group = gizmo_mesh_extrude_setup(ObjectKind::Mesh, [[0.0; 3]; 3], [1.0; 3]);
        let input = ExtrudeRefreshInput { has_selection: true, axis_type: EXTRUDE_AXIS_NORMAL, ..Default::default() };
        gizmo_mesh_extrude_refresh(&mut group, &input);
        assert!(group.invoke_xyz_no[..3].iter().all(|g| g.hidden));
        assert!(!group.invoke_xyz_no[3].hidden);
        assert!(group.invoke_view.hidden);
    }
    #[test]
    fn refresh_redo_constrained_shows_arrow_flipped() {
        let mut group = gizmo_mesh_extrude_setup(ObjectKind::Mesh, [[0.0; 3]; 3], [1.0; 3]);
        let redo = RedoXform {
            orient_matrix: IDENTITY3,
            constraint_axis: [false, false, true],
            value: [0.0, 0.0, -1.0, 0.0],
            orient_type: 0,
        };
        let input = ExtrudeRefreshInput {
            has_selection: true,
            axis_type: EXTRUDE_AXIS_XYZ,
            redo: Some(redo),
            ..Default::default()
        };
        gizmo_mesh_extrude_refresh(&mut group, &input);
        assert!(!group.adjust[0].hidden);
        assert!(group.adjust[1].hidden);
        assert_eq!(group.adjust[0].matrix_basis[2], [0.0, 0.0, -1.0]);
    }
}
