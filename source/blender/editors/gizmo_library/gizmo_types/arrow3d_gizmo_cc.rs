//! Arrow 3D gizmo: draggable arrow along local +Z bound to a float
//! `offset` target property. Mirrors `arrow3d_gizmo.cc`: per-style
//! geometry generation, 2D-view pick test, ray/plane modal dragging with
//! precision/snap tweaks, property sync, exit/cancel handling, RNA table.
//! GPU submission and view ray casting are recorded as actions/inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/arrow3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 619;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode submission, view3d ray casting and GizmoCommonData value/offset conversion internals recorded as actions/inputs";

/// Margin added when selecting the arrow, in pixels.
pub const ARROW_SELECT_THRESHOLD_PX: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ArrowStyle {
    Normal = 0,
    Cross = 1,
    Box = 2,
    Cone = 3,
    Plane = 4,
}

impl ArrowStyle {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Normal),
            1 => Some(Self::Cross),
            2 => Some(Self::Box),
            3 => Some(Self::Cone),
            4 => Some(Self::Plane),
            _ => None,
        }
    }
}

/// `ED_GIZMO_ARROW_XFORM_FLAG_*`.
pub mod xform_flag {
    pub const INVERTED: i32 = 1 << 3;
    pub const CONSTRAINED: i32 = 1 << 4;
}

/// `ED_GIZMO_ARROW_DRAW_FLAG_*`.
pub mod draw_flag {
    pub const STEM: i32 = 1 << 0;
    pub const ORIGIN: i32 = 1 << 1;
}

/// `WM_GIZMO_TWEAK_*` bits used here.
pub mod tweak_flag {
    pub const PRECISE: i32 = 1 << 0;
    pub const SNAP: i32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArrowAction {
    /// Set the bound `offset` target property (host clamps to its range).
    SetTargetProperty(f32),
    /// Restore the invoke-time property value on cancel.
    ResetTargetProperty,
    /// `WM_gizmo_target_property_anim_autokey`.
    AutokeyTargetProperty,
    /// `ED_region_tag_redraw_editor_overlays`.
    TagRedrawOverlays,
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

/// Geometry emitted by `arrow_draw_geom` for one style.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrowGeom {
    /// Cross: two unit lines through the origin in XY.
    CrossLines { verts: [[f32; 3]; 4], line_width: f32 },
    /// Cone style: aspect-scaled rectangle outline in XY.
    ConeRect { verts: [[f32; 3]; 4], line_width: f32 },
    /// Plane style: diamond at the arrow tip, outline + half-alpha fill.
    PlaneDiamond {
        verts: [[f32; 3]; 4],
        translate_z: f32,
        line_width: f32,
        fill_alpha_factor: f32,
    },
    /// Normal/Box: optional stem line plus head at the tip.
    StemAndHead {
        stem: Option<[[f32; 3]; 2]>,
        line_width: f32,
        head: ArrowHead,
    },
    /// Origin dot (`DRAW_FLAG_ORIGIN`), point size 10 * pixelsize.
    OriginPoint { point_size: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArrowHead {
    /// Cube of `size`, translated to `arrow_length + size`.
    Box { size: f32, translate_z: f32 },
    /// Cone: base circle radius `width`, cylinder tapering over `len`.
    Cone { len: f32, width: f32, segments: i32, translate_z: f32 },
}

/// `GizmoCommonData` fields this file reads/writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoCommonData {
    pub offset: f32,
    pub range: f32,
    pub min: f32,
    pub max: f32,
    pub range_fac: f32,
    pub is_custom_range_set: bool,
}

impl Default for GizmoCommonData {
    fn default() -> Self {
        Self {
            offset: 0.0,
            range: 0.0,
            min: 0.0,
            max: 0.0,
            range_fac: 1.0,
            is_custom_range_set: false,
        }
    }
}

/// `ArrowGizmoInteraction` plus the base interaction fields used here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowInteraction {
    pub init_value: f32,
    pub init_offset: f32,
    pub init_mval: [i32; 2],
    pub init_matrix_basis: [[f32; 4]; 4],
    pub init_matrix_final: [[f32; 4]; 4],
    pub init_arrow_length: f32,
}

/// `ArrowGizmo3D` with its RNA-backed settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrowGizmo3d {
    pub data: GizmoCommonData,
    pub draw_style: ArrowStyle,
    pub draw_options: i32,
    pub transform: i32,
    pub length: f32,
    pub aspect: [f32; 2],
    pub incremental_snap_step: f32,
    pub line_width: f32,
    pub matrix_basis: [[f32; 4]; 4],
    pub draw_modal: bool,
    pub interaction: Option<ArrowInteraction>,
}

impl Default for ArrowGizmo3d {
    fn default() -> Self {
        Self {
            data: GizmoCommonData::default(),
            draw_style: ArrowStyle::Normal,
            draw_options: draw_flag::STEM,
            transform: 0,
            length: 1.0,
            aspect: [0.0, 0.0],
            incremental_snap_step: 0.1,
            line_width: 1.0,
            matrix_basis: identity4(),
            draw_modal: false,
            interaction: None,
        }
    }
}

pub fn identity4() -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len3(a: [f32; 3]) -> f32 {
    dot3(a, a).sqrt()
}

fn normalize3(a: [f32; 3]) -> [f32; 3] {
    let l = len3(a);
    if l == 0.0 {
        a
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}

impl ArrowGizmo3d {
    /// `gizmo_arrow_setup`.
    pub fn setup(&mut self) {
        self.draw_modal = true;
        self.data.range_fac = 1.0;
    }

    pub fn constrained(&self) -> bool {
        self.transform & xform_flag::CONSTRAINED != 0
    }
    pub fn inverted(&self) -> bool {
        self.transform & xform_flag::INVERTED != 0
    }

    /// `gizmo_arrow_matrix_basis_get`: basis translated along its own Z
    /// axis by the current offset.
    pub fn matrix_basis_get(&self) -> [[f32; 4]; 4] {
        let mut m = self.matrix_basis;
        for i in 0..3 {
            m[3][i] += self.matrix_basis[2][i] * self.data.offset;
        }
        m
    }

    /// `arrow_draw_geom` geometry for the current style.
    pub fn draw_geom(
        &self,
        select: bool,
        arrow_length: f32,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<ArrowGeom> {
        let line_width = self.line_width * pixel_size + select_bias;
        let mut out = Vec::new();
        match self.draw_style {
            ArrowStyle::Cross => out.push(ArrowGeom::CrossLines {
                verts: [
                    [-1.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, -1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                line_width: pixel_size + select_bias,
            }),
            ArrowStyle::Cone => {
                let (ux, uy) = (self.aspect[0], self.aspect[1]);
                out.push(ArrowGeom::ConeRect {
                    verts: [
                        [-ux, -uy, 0.0],
                        [ux, -uy, 0.0],
                        [ux, uy, 0.0],
                        [-ux, uy, 0.0],
                    ],
                    line_width,
                });
            }
            ArrowStyle::Plane => {
                // Slightly larger in the select pass; easy to hit anyway.
                let s = if select { 0.15 } else { 0.1 };
                out.push(ArrowGeom::PlaneDiamond {
                    verts: [
                        [0.0, 0.0, 0.0],
                        [s, 0.0, s],
                        [0.0, 0.0, 2.0 * s],
                        [-s, 0.0, s],
                    ],
                    translate_z: arrow_length,
                    line_width,
                    fill_alpha_factor: 0.5,
                });
            }
            ArrowStyle::Normal | ArrowStyle::Box => {
                let stem = if self.draw_options & draw_flag::STEM != 0 {
                    Some([[0.0, 0.0, 0.0], [0.0, 0.0, arrow_length]])
                } else {
                    None
                };
                let head = if self.draw_style == ArrowStyle::Box {
                    let size = if select { 0.11 } else { 0.05 };
                    ArrowHead::Box {
                        size,
                        translate_z: arrow_length + size,
                    }
                } else {
                    ArrowHead::Cone {
                        len: if select { 0.35 } else { 0.25 },
                        width: if select { 0.12 } else { 0.06 },
                        segments: 8,
                        translate_z: arrow_length,
                    }
                };
                out.push(ArrowGeom::StemAndHead {
                    stem,
                    line_width,
                    head,
                });
            }
        }
        if self.draw_options & draw_flag::ORIGIN != 0 {
            out.push(ArrowGeom::OriginPoint {
                point_size: 10.0 * pixel_size,
            });
        }
        out
    }

    /// `arrow_draw_intern`: current geometry, plus the grey ghost at the
    /// invoke-time matrix/length while interacting.
    pub fn draw_intern(
        &self,
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<ArrowGeom> {
        let mut out = self.draw_geom(select, self.length, pixel_size, select_bias);
        if let Some(inter) = &self.interaction {
            out.extend(self.draw_geom(
                select,
                inter.init_arrow_length,
                pixel_size,
                select_bias,
            ));
        }
        out
    }

    /// `gizmo_arrow_test_select` (2D views): distance to the projected
    /// head centre, else to the stem segment, with pixel thresholds
    /// scaled by the final matrix scale.
    pub fn test_select(
        &self,
        mval: [i32; 2],
        matrix_final: &[[f32; 4]; 4],
        pixel_size: f32,
    ) -> i32 {
        // Head geometry constants from manual inspection upstream.
        let head_center_z = (0.974306f32 + 1.268098) / 2.0;
        let head_geo_x = 0.051304f32;
        let stem_geo_x = 0.012320f32;
        let arrow_length = self.length * head_center_z;

        let start = [matrix_final[3][0], matrix_final[3][1]];
        let co = [0.0, 0.0, arrow_length];
        let mut end = [0.0f32; 2];
        for i in 0..2 {
            end[i] = matrix_final[3][i]
                + matrix_final[0][i] * co[0]
                + matrix_final[1][i] * co[1]
                + matrix_final[2][i] * co[2];
        }
        // mat4_to_scale: average axis length.
        let scale_final = (len3([matrix_final[0][0], matrix_final[0][1], matrix_final[0][2]])
            + len3([matrix_final[1][0], matrix_final[1][1], matrix_final[1][2]])
            + len3([matrix_final[2][0], matrix_final[2][1], matrix_final[2][2]]))
            / 3.0;
        let head_width = ARROW_SELECT_THRESHOLD_PX as f32 * scale_final * head_geo_x;
        let stem_width = ARROW_SELECT_THRESHOLD_PX as f32 * scale_final * stem_geo_x;
        let threshold_base = self.line_width * pixel_size;
        let m = [mval[0] as f32, mval[1] as f32];

        let dist2 = |a: [f32; 2], b: [f32; 2]| {
            let d = [a[0] - b[0], a[1] - b[1]];
            d[0] * d[0] + d[1] * d[1]
        };
        if dist2(m, end) < (threshold_base + head_width).powi(2) {
            return 0;
        }
        // Closest point on the stem segment; lambda must stay inside so
        // the arrow base does not steal hits from neighbouring gizmos.
        let seg = [end[0] - start[0], end[1] - start[1]];
        let seg_len2 = seg[0] * seg[0] + seg[1] * seg[1];
        if seg_len2 > 0.0 {
            let lambda =
                ((m[0] - start[0]) * seg[0] + (m[1] - start[1]) * seg[1]) / seg_len2;
            if (0.0..=1.0).contains(&lambda) {
                let closest = [start[0] + seg[0] * lambda, start[1] + seg[1] * lambda];
                if dist2(m, closest) < (threshold_base + stem_width).powi(2) {
                    return 0;
                }
            }
        }
        -1
    }

    /// `gizmo_arrow_invoke`.
    pub fn invoke(
        &mut self,
        mval: [i32; 2],
        matrix_final: [[f32; 4]; 4],
        target_value: Option<f32>,
    ) -> OperatorStatus {
        self.interaction = Some(ArrowInteraction {
            init_value: target_value.unwrap_or(0.0),
            init_offset: self.data.offset,
            init_mval: mval,
            init_matrix_basis: self.matrix_basis_get(),
            init_matrix_final: matrix_final,
            init_arrow_length: self.length,
        });
        OperatorStatus::RunningModal
    }

    /// Core of `gizmo_arrow_modal` after ray/plane projection: signed
    /// offset along the arrow axis from the two projected locations.
    /// `value_from_offset` / `offset_from_value` are the GizmoCommonData
    /// conversions supplied by the host; `clamp_value` mimics reading the
    /// property back after the host clamped it.
    pub fn modal_offset(
        &mut self,
        arrow_no: [f32; 3],
        proj_init: [f32; 3],
        proj_curr: [f32; 3],
        tweak: i32,
        value_from_offset: impl Fn(f32, bool, bool, bool) -> f32,
        offset_from_value: impl Fn(f32, bool, bool) -> f32,
        clamp_value: impl Fn(f32) -> f32,
        has_target_property: bool,
    ) -> (OperatorStatus, Vec<ArrowAction>) {
        if self.interaction.is_none() {
            // Another modal operator may have finished first (#151241).
            return (OperatorStatus::Cancelled, Vec::new());
        }
        let offset = [
            proj_curr[0] - proj_init[0],
            proj_curr[1] - proj_init[1],
            proj_curr[2] - proj_init[2],
        ];
        let facdir = if dot3(arrow_no, offset) < 0.0 { -1.0 } else { 1.0 };
        let ofs_new = facdir * len3(offset);

        let mut actions = Vec::new();
        if has_target_property {
            let use_precision = tweak & tweak_flag::PRECISE != 0;
            let mut value = value_from_offset(
                ofs_new,
                self.constrained(),
                self.inverted(),
                use_precision,
            );
            if tweak & tweak_flag::SNAP != 0 && self.incremental_snap_step != 0.0 {
                value = (value / self.incremental_snap_step).round()
                    * self.incremental_snap_step;
            }
            actions.push(ArrowAction::SetTargetProperty(value));
            let clamped = clamp_value(value);
            self.data.offset =
                offset_from_value(clamped, self.constrained(), self.inverted());
        } else {
            self.data.offset = ofs_new;
        }
        actions.push(ArrowAction::TagRedrawOverlays);
        (OperatorStatus::RunningModal, actions)
    }

    /// View-aligned check from modal: when the view ray is within 5
    /// degrees of the arrow axis, drag along the view Y axis instead.
    pub fn drag_axis(
        &self,
        ray_direction: [f32; 3],
        view_y_axis: [f32; 3],
    ) -> [f32; 3] {
        let axis = [
            self.matrix_basis[2][0],
            self.matrix_basis[2][1],
            self.matrix_basis[2][2],
        ];
        let angle_deg = dot3(normalize3(ray_direction), normalize3(axis))
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        if angle_deg < 5.0 {
            normalize3(view_y_axis)
        } else {
            normalize3(axis)
        }
    }

    /// `gizmo_arrow_property_update`: re-derive offset from the property.
    pub fn property_update(
        &mut self,
        value: f32,
        offset_from_value: impl Fn(f32, bool, bool) -> f32,
    ) {
        self.data.offset = offset_from_value(value, self.constrained(), self.inverted());
    }

    /// `gizmo_arrow_exit`.
    pub fn exit(
        &mut self,
        cancel: bool,
        has_target_property: bool,
        current_value: Option<f32>,
        offset_from_value: impl Fn(f32, bool, bool) -> f32,
    ) -> Vec<ArrowAction> {
        let mut actions = Vec::new();
        if cancel {
            let Some(inter) = self.interaction else {
                return actions;
            };
            if has_target_property {
                actions.push(ArrowAction::ResetTargetProperty);
            }
            self.data.offset = inter.init_offset;
        } else if has_target_property {
            if let Some(value) = current_value {
                self.data.offset =
                    offset_from_value(value, self.constrained(), self.inverted());
            }
            actions.push(ArrowAction::AutokeyTargetProperty);
        }
        actions
    }

    /// `ED_gizmo_arrow3d_set_ui_range` (call before defining the target
    /// property; `min < max` asserted upstream).
    pub fn set_ui_range(&mut self, min: f32, max: f32) {
        debug_assert!(min < max);
        self.data.range = max - min;
        self.data.min = min;
        self.data.max = max;
        self.data.is_custom_range_set = true;
    }

    /// `ED_gizmo_arrow3d_set_range_fac`.
    pub fn set_range_fac(&mut self, range_fac: f32) {
        self.data.range_fac = range_fac;
    }

    /// `ED_gizmo_arrow3d_reset_offset`.
    pub fn reset_offset(&mut self) {
        self.data.offset = 0.0;
    }
}

/// RNA table of `GIZMO_GT_arrow_3d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp { name: "draw_style", label: "Draw Style", kind: "enum", default_f32: 0.0 },
    RnaProp {
        name: "draw_options",
        label: "Draw Options",
        kind: "enum_flag",
        default_f32: draw_flag::STEM as f32,
    },
    RnaProp { name: "transform", label: "Transform", kind: "enum_flag", default_f32: 0.0 },
    RnaProp {
        name: "length",
        label: "Arrow Line Length",
        kind: "float",
        default_f32: 1.0,
    },
    RnaProp { name: "aspect", label: "Aspect", kind: "float_array2", default_f32: 0.0 },
    RnaProp {
        name: "incremental_snap_step",
        label: "Incremental snap step",
        kind: "float",
        default_f32: 0.1,
    },
];

pub const DRAW_STYLE_ITEMS: &[(i32, &str, &str)] = &[
    (0, "NORMAL", "Normal"),
    (1, "CROSS", "Cross"),
    (2, "BOX", "Box"),
    (3, "CONE", "Cone"),
    (4, "PLANE", "Plane"),
];
pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] =
    &[(draw_flag::STEM, "STEM", "Stem"), (draw_flag::ORIGIN, "ORIGIN", "Origin")];
pub const TRANSFORM_ITEMS: &[(i32, &str, &str)] = &[
    (xform_flag::INVERTED, "INVERT", "Inverted"),
    (xform_flag::CONSTRAINED, "CONSTRAIN", "Constrained"),
];
/// Target property: `offset`, float, length 1.
pub const TARGET_PROPERTY: (&str, &str, usize) = ("offset", "float", 1);

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_arrow_3d";
pub const CALLBACKS: &[&str] = &[
    "draw",
    "draw_select",
    "test_select",
    "matrix_basis_get",
    "modal",
    "setup",
    "invoke",
    "property_update",
    "exit",
];

pub fn ed_gizmotypes_arrow_3d() -> Vec<ArrowAction> {
    vec![ArrowAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_translated_by_offset_along_z() {
        let mut gz = ArrowGizmo3d::default();
        gz.setup();
        assert!(gz.draw_modal);
        gz.data.offset = 2.0;
        assert_eq!(gz.matrix_basis_get()[3], [0.0, 0.0, 2.0, 1.0]);
        gz.reset_offset();
        assert_eq!(gz.data.offset, 0.0);
        gz.set_ui_range(-1.0, 3.0);
        assert_eq!(gz.data.range, 4.0);
        assert!(gz.data.is_custom_range_set);
    }

    #[test]
    fn geometry_per_style() {
        let mut gz = ArrowGizmo3d::default();
        let geom = gz.draw_geom(false, 1.0, 1.0, 0.0);
        assert!(matches!(
            geom[0],
            ArrowGeom::StemAndHead {
                stem: Some(_),
                head: ArrowHead::Cone { len: 0.25, .. },
                ..
            }
        ));
        gz.draw_options |= draw_flag::ORIGIN;
        assert!(matches!(
            gz.draw_geom(true, 1.0, 2.0, 0.0)[1],
            ArrowGeom::OriginPoint { point_size: 20.0 }
        ));
        gz.draw_style = ArrowStyle::Plane;
        assert!(matches!(
            gz.draw_geom(true, 1.0, 1.0, 0.0)[0],
            ArrowGeom::PlaneDiamond { .. }
        ));
    }

    #[test]
    fn test_select_head_and_stem() {
        let gz = ArrowGizmo3d::default();
        let mut m = identity4();
        m[3] = [100.0, 100.0, 0.0, 1.0];
        // Scale axes so the arrow is 100px long in Y.
        m[2] = [0.0, 100.0, 0.0, 0.0];
        assert_eq!(gz.test_select([100, 150], &m, 1.0), 0);
        assert_eq!(gz.test_select([200, 150], &m, 1.0), -1);
        assert_eq!(gz.test_select([100, 50], &m, 1.0), -1);
    }

    #[test]
    fn modal_snap_and_cancel() {
        let mut gz = ArrowGizmo3d::default();
        gz.setup();
        gz.invoke([0, 0], identity4(), Some(0.5));
        let (status, actions) = gz.modal_offset(
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.26],
            tweak_flag::SNAP,
            |ofs, _, _, _| ofs,
            |v, _, _| v,
            |v| v,
            true,
        );
        assert_eq!(status, OperatorStatus::RunningModal);
        assert_eq!(actions[0], ArrowAction::SetTargetProperty(0.3));
        let actions = gz.exit(true, true, None, |v, _, _| v);
        assert_eq!(actions, vec![ArrowAction::ResetTargetProperty]);
        assert_eq!(gz.data.offset, 0.0);
    }

    #[test]
    fn modal_without_interaction_cancels() {
        let mut gz = ArrowGizmo3d::default();
        let (status, _) = gz.modal_offset(
            [0.0, 0.0, 1.0],
            [0.0; 3],
            [0.0; 3],
            0,
            |o, _, _, _| o,
            |v, _, _| v,
            |v| v,
            false,
        );
        assert_eq!(status, OperatorStatus::Cancelled);
    }
}
