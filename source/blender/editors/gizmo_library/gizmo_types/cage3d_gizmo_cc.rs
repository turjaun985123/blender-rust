//! Cage 3D gizmo: box/circle transform cage in 3D bound to a 4x4
//! `matrix` target property, with 27 scale parts (min/mid/max per axis).
//! Mirrors `cage3d_gizmo.cc`: view scale/margin, pivot/constrain decode
//! from part index, draw commands, modal translate/scale math (rotate
//! part is a no-op upstream), RNA table. GPU/projection as commands.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/cage3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 689;
pub const STATUS: &str =
    "written-partial: GPU cube/circle handle drawing and gizmo_window_project_3d projection recorded as commands/inputs";

pub const GIZMO_MARGIN_OFFSET_SCALE: f32 = 1.5;
/// Handle size in pixels before view-scale correction.
pub const HANDLE_SIZE_PX: f32 = 9.0;

pub mod xform_flag {
    pub const TRANSLATE: i32 = 1 << 0;
    pub const ROTATE: i32 = 1 << 1;
    pub const SCALE: i32 = 1 << 2;
    pub const SCALE_UNIFORM: i32 = 1 << 3;
    pub const SCALE_SIGNED: i32 = 1 << 4;
}

pub mod draw_flag {
    pub const XFORM_CENTER_HANDLE: i32 = 1 << 0;
    pub const CORNER_HANDLES: i32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Cage3dStyle {
    Box = 0,
    Circle = 1,
}

impl Cage3dStyle {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Box),
            1 => Some(Self::Circle),
            _ => None,
        }
    }
}

/// Part ids: 0..=26 scale parts (x slowest, z fastest; each axis
/// min=0, mid=1, max=2), then translate and rotate.
pub mod part {
    pub const SCALE_FIRST: i32 = 0;
    pub const SCALE_MID_X_MID_Y_MID_Z: i32 = 13;
    pub const SCALE_LAST: i32 = 26;
    pub const TRANSLATE: i32 = 27;
    pub const ROTATE: i32 = 28;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CageAction {
    SetTargetMatrix([[f32; 4]; 4]),
    TagRedrawOverlays,
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CageDraw {
    /// Box style: wire cube of half-extents `r`.
    CubeWire { r: [f32; 3], line_width: f32 },
    /// Highlighted scale handle: filled cube at `co`, radii `rad`.
    HandleCube { co: [f32; 3], rad: [f32; 3], solid: bool },
    /// Circle style wire (three axis circles in the host renderer).
    CircleWire { r: [f32; 3], margin: [f32; 3], line_width: f32, underlay: bool },
    CircleHandles { r: [f32; 3], margin: [f32; 3], highlight_part: i32 },
    CenterHandle { margin: [f32; 3] },
}

/// Decode a scale part into per-axis range indices (0=min,1=mid,2=max).
pub fn part_range(part_id: i32) -> Option<[i32; 3]> {
    if !(part::SCALE_FIRST..=part::SCALE_LAST).contains(&part_id) {
        return None;
    }
    let mut index = part_id - part::SCALE_FIRST;
    let mut range = [0; 3];
    range[2] = index % 3;
    index /= 3;
    range[1] = index % 3;
    index /= 3;
    range[0] = index % 3;
    Some(range)
}

/// `gizmo_rect_pivot_from_scale_part`: pivot sign per axis (min handle
/// pivots at +0.5, max at -0.5) and constrain for mid axes. Without
/// translation the pivot is the centre.
pub fn pivot_from_scale_part(
    part_id: i32,
    has_translation: bool,
) -> Option<([f32; 3], [bool; 3])> {
    let range = part_range(part_id)?;
    let sign = [0.5f32, 0.0, -0.5];
    let mut pivot = [0.0; 3];
    let mut constrain = [false; 3];
    for i in 0..3 {
        pivot[i] = if has_translation {
            sign[range[i] as usize]
        } else {
            0.0
        };
        constrain[i] = range[i] == 1;
    }
    Some((pivot, constrain))
}

/// Handle centre for a highlighted scale part (box interaction draw).
pub fn handle_center(part_id: i32, size: [f32; 3]) -> Option<[f32; 3]> {
    let range = part_range(part_id)?;
    let sign = [-1.0f32, 0.0, 1.0];
    Some([
        size[0] * sign[range[0] as usize],
        size[1] * sign[range[1] as usize],
        size[2] * sign[range[2] as usize],
    ])
}

/// `RectTransformInteraction`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectTransformInteraction {
    pub orig_mouse: [f32; 3],
    pub orig_matrix_offset: [[f32; 4]; 4],
    pub orig_matrix_final_no_offset: [[f32; 4]; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cage3dGizmo {
    pub dimensions: [f32; 3],
    pub transform: i32,
    pub draw_style: Cage3dStyle,
    pub draw_options: i32,
    pub line_width: f32,
    pub highlight_part: i32,
    pub matrix_offset: [[f32; 4]; 4],
    pub draw_no_scale: bool,
    pub interaction: Option<RectTransformInteraction>,
}

impl Default for Cage3dGizmo {
    fn default() -> Self {
        Self {
            dimensions: [1.0, 1.0, 1.0],
            transform: 0,
            draw_style: Cage3dStyle::Circle,
            draw_options: draw_flag::XFORM_CENTER_HANDLE,
            line_width: 1.0,
            highlight_part: -1,
            matrix_offset: identity4(),
            draw_no_scale: false,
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

fn len3(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn mul_m4_m4(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn mul_m4_v3(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = m[3][i] + m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2];
    }
    out
}

fn transform_pivot_set(m: &mut [[f32; 4]; 4], pivot: [f32; 3]) {
    let moved = mul_m4_v3(m, pivot);
    for i in 0..3 {
        m[3][i] += pivot[i] - moved[i];
    }
}

impl Cage3dGizmo {
    /// `gizmo_cage3d_setup` (DRAW_MODAL is a TODO upstream).
    pub fn setup(&mut self) {
        self.draw_no_scale = true;
    }

    /// `gizmo_calc_rect_view_scale`: inverse axis lengths; unlike cage2d
    /// there is no aspect correction and no zero guard upstream.
    pub fn rect_view_scale(
        &self,
        matrix_final_no_offset: &[[f32; 4]; 4],
    ) -> [f32; 3] {
        let mut scale = [0.0; 3];
        for axis in 0..3 {
            let v = [
                self.matrix_offset[axis][0],
                self.matrix_offset[axis][1],
                self.matrix_offset[axis][2],
            ];
            let mut out = [0.0; 3];
            for i in 0..3 {
                out[i] = matrix_final_no_offset[0][i] * v[0]
                    + matrix_final_no_offset[1][i] * v[1]
                    + matrix_final_no_offset[2][i] * v[2];
            }
            scale[axis] = 1.0 / len3(out);
        }
        scale
    }

    /// `gizmo_calc_rect_view_margin`.
    pub fn rect_view_margin(
        &self,
        matrix_final_no_offset: &[[f32; 4]; 4],
    ) -> [f32; 3] {
        let scale = self.rect_view_scale(matrix_final_no_offset);
        [
            HANDLE_SIZE_PX * scale[0],
            HANDLE_SIZE_PX * scale[1],
            HANDLE_SIZE_PX * scale[2],
        ]
    }

    /// `gizmo_cage3d_draw_intern` command assembly. `pixel_size_at` is
    /// the host `ED_view3d_pixel_size` at the handle centre.
    pub fn draw_intern(
        &self,
        margin: [f32; 3],
        select_id: Option<i32>,
        pixel_size_at_handle: f32,
    ) -> Vec<(Option<i32>, CageDraw)> {
        let size = [
            self.dimensions[0] / 2.0,
            self.dimensions[1] / 2.0,
            self.dimensions[2] / 2.0,
        ];
        let mut out: Vec<(Option<i32>, CageDraw)> = Vec::new();
        if let Some(select_id) = select_id {
            if self.transform & xform_flag::SCALE != 0 {
                for p in part::SCALE_FIRST..=part::SCALE_LAST {
                    if p == part::SCALE_MID_X_MID_Y_MID_Z {
                        continue;
                    }
                    if let Some(co) = handle_center(p, size) {
                        out.push((
                            Some(select_id | p),
                            CageDraw::HandleCube {
                                co,
                                rad: [margin[0] / 3.0, margin[1] / 3.0, margin[2] / 3.0],
                                solid: true,
                            },
                        ));
                    }
                }
            }
            if self.transform & xform_flag::TRANSLATE != 0 {
                out.push((
                    Some(select_id | part::TRANSLATE),
                    CageDraw::CenterHandle { margin },
                ));
            }
            return out;
        }

        match self.draw_style {
            Cage3dStyle::Box => {
                out.push((None, CageDraw::CubeWire {
                    r: size,
                    line_width: self.line_width,
                }));
                if self.highlight_part == part::TRANSLATE {
                    if self.draw_options & draw_flag::XFORM_CENTER_HANDLE != 0 {
                        out.push((None, CageDraw::CenterHandle { margin }));
                    }
                } else if let Some(co) = handle_center(self.highlight_part, size) {
                    let rad = [
                        margin[0] / 3.0 * pixel_size_at_handle,
                        margin[1] / 3.0 * pixel_size_at_handle,
                        margin[2] / 3.0 * pixel_size_at_handle,
                    ];
                    out.push((None, CageDraw::HandleCube {
                        co,
                        rad,
                        solid: true,
                    }));
                }
            }
            Cage3dStyle::Circle => {
                out.push((None, CageDraw::CircleWire {
                    r: size,
                    margin,
                    line_width: self.line_width + 3.0,
                    underlay: true,
                }));
                out.push((None, CageDraw::CircleWire {
                    r: size,
                    margin,
                    line_width: self.line_width,
                    underlay: false,
                }));
                out.push((None, CageDraw::CircleHandles {
                    r: size,
                    margin,
                    highlight_part: self.highlight_part,
                }));
                if self.transform & xform_flag::TRANSLATE != 0
                    && self.draw_options & draw_flag::XFORM_CENTER_HANDLE != 0
                {
                    out.push((None, CageDraw::CenterHandle { margin }));
                }
            }
        }
        out
    }

    pub fn cursor_get(&self, in_3d_group: bool) -> &'static str {
        if in_3d_group {
            "WM_CURSOR_NSEW_SCROLL"
        } else {
            "WM_CURSOR_DEFAULT"
        }
    }

    /// `gizmo_cage3d_invoke`.
    pub fn invoke(
        &mut self,
        orig_mouse: Option<[f32; 3]>,
        matrix_final_no_offset: [[f32; 4]; 4],
    ) -> OperatorStatus {
        self.interaction = Some(RectTransformInteraction {
            orig_mouse: orig_mouse.unwrap_or([0.0; 3]),
            orig_matrix_offset: self.matrix_offset,
            orig_matrix_final_no_offset: matrix_final_no_offset,
        });
        OperatorStatus::RunningModal
    }

    /// `gizmo_cage3d_modal` with the mouse projected into cage space.
    pub fn modal(
        &mut self,
        is_mousemove: bool,
        point_local: Option<[f32; 3]>,
        has_target_matrix: bool,
    ) -> (OperatorStatus, Vec<CageAction>) {
        if !is_mousemove {
            return (OperatorStatus::RunningModal, Vec::new());
        }
        let Some(inter) = self.interaction else {
            return (OperatorStatus::RunningModal, Vec::new());
        };
        let Some(point) = point_local else {
            return (OperatorStatus::RunningModal, Vec::new());
        };

        if self.highlight_part == part::TRANSLATE {
            self.matrix_offset = inter.orig_matrix_offset;
            for i in 0..3 {
                self.matrix_offset[3][i] = inter.orig_matrix_offset[3][i]
                    + (point[i] - inter.orig_mouse[i]);
            }
        } else if self.highlight_part == part::ROTATE {
            // Not implemented upstream: matrix left untouched.
        } else {
            self.matrix_offset = inter.orig_matrix_offset;
            let has_translation = self.transform & xform_flag::TRANSLATE != 0;
            let (pivot, constrain) =
                pivot_from_scale_part(self.highlight_part, has_translation)
                    .unwrap_or(([0.0; 3], [false; 3]));
            let mut scale = [1.0f32; 3];
            for i in 0..3 {
                if constrain[i] {
                    continue;
                }
                let axis_len = len3([
                    inter.orig_matrix_offset[i][0],
                    inter.orig_matrix_offset[i][1],
                    inter.orig_matrix_offset[i][2],
                ]);
                let denom = self.dimensions[i] * axis_len;
                let delta_orig =
                    (inter.orig_mouse[i] - inter.orig_matrix_offset[3][i]) / denom
                        - pivot[i];
                let delta_curr =
                    (point[i] - inter.orig_matrix_offset[3][i]) / denom - pivot[i];
                if self.transform & xform_flag::SCALE_SIGNED == 0
                    && delta_orig.signum() != delta_curr.signum()
                    && delta_curr != 0.0
                {
                    scale[i] = 0.0;
                    continue;
                }
                let delta_boundary = delta_orig.signum() * 0.5 - pivot[i];
                if delta_boundary != 0.0 {
                    scale[i] = delta_curr / delta_boundary;
                }
            }
            if self.transform & xform_flag::SCALE_UNIFORM != 0 {
                // Upstream only couples X and Y.
                if !constrain[0] && !constrain[1] {
                    let avg = (scale[0] + scale[1]) / 2.0;
                    scale[0] = avg;
                    scale[1] = avg;
                } else if !constrain[0] {
                    scale[1] = scale[0];
                } else if !constrain[1] {
                    scale[0] = scale[1];
                }
            }
            let mut matrix_scale = identity4();
            for i in 0..3 {
                matrix_scale[i][i] = scale[i];
            }
            transform_pivot_set(
                &mut matrix_scale,
                [
                    pivot[0] * self.dimensions[0],
                    pivot[1] * self.dimensions[1],
                    pivot[2] * self.dimensions[2],
                ],
            );
            self.matrix_offset = mul_m4_m4(&inter.orig_matrix_offset, &matrix_scale);
        }

        let mut actions = Vec::new();
        if has_target_matrix {
            actions.push(CageAction::SetTargetMatrix(self.matrix_offset));
        }
        actions.push(CageAction::TagRedrawOverlays);
        (OperatorStatus::RunningModal, actions)
    }

    /// `gizmo_cage3d_property_update`.
    pub fn property_update(&mut self, idname: &str, values: Option<&[f32]>) -> bool {
        if idname != "matrix" {
            return false;
        }
        match values {
            Some(v) if v.len() == 16 => {
                for col in 0..4 {
                    for row in 0..4 {
                        self.matrix_offset[col][row] = v[col * 4 + row];
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// `gizmo_cage3d_exit`: only cancel does anything (no autokey here).
    pub fn exit(
        &mut self,
        cancel: bool,
        has_target_matrix: bool,
    ) -> Vec<CageAction> {
        let mut actions = Vec::new();
        let Some(inter) = self.interaction.take() else {
            return actions;
        };
        if !cancel {
            return actions;
        }
        if has_target_matrix {
            actions.push(CageAction::SetTargetMatrix(inter.orig_matrix_offset));
        }
        self.matrix_offset = inter.orig_matrix_offset;
        actions
    }
}

/// RNA table of `GIZMO_GT_cage_3d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp { name: "dimensions", label: "Dimensions", kind: "float_array3", default_f32: 1.0 },
    RnaProp {
        name: "transform",
        label: "Transform Options",
        kind: "enum_flag",
        default_f32: 0.0,
    },
    RnaProp {
        name: "draw_style",
        label: "Draw Style",
        kind: "enum",
        default_f32: Cage3dStyle::Circle as i32 as f32,
    },
    RnaProp {
        name: "draw_options",
        label: "Draw Options",
        kind: "enum_flag",
        default_f32: draw_flag::XFORM_CENTER_HANDLE as f32,
    },
];

pub const DRAW_STYLE_ITEMS: &[(i32, &str, &str)] =
    &[(0, "BOX", "Box"), (1, "CIRCLE", "Circle")];
pub const TRANSFORM_ITEMS: &[(i32, &str, &str)] = &[
    (xform_flag::TRANSLATE, "TRANSLATE", "Move"),
    (xform_flag::SCALE, "SCALE", "Scale"),
    (xform_flag::SCALE_UNIFORM, "SCALE_UNIFORM", "Scale Uniform"),
];
pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] =
    &[(draw_flag::XFORM_CENTER_HANDLE, "XFORM_CENTER_HANDLE", "Center Handle")];
pub const TARGET_PROPERTY: (&str, &str, usize) = ("matrix", "float", 16);

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_cage_3d";
pub const CALLBACKS: &[&str] = &[
    "draw",
    "draw_select",
    "setup",
    "invoke",
    "property_update",
    "modal",
    "exit",
    "cursor_get",
];

pub fn ed_gizmotypes_cage_3d() -> Vec<CageAction> {
    vec![CageAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_decode_and_pivot() {
        assert_eq!(part_range(0), Some([0, 0, 0]));
        assert_eq!(part_range(13), Some([1, 1, 1]));
        assert_eq!(part_range(26), Some([2, 2, 2]));
        assert_eq!(part_range(27), None);
        let (pivot, constrain) = pivot_from_scale_part(0, true).unwrap();
        assert_eq!(pivot, [0.5, 0.5, 0.5]);
        assert_eq!(constrain, [false, false, false]);
        let (pivot, constrain) = pivot_from_scale_part(13, true).unwrap();
        assert_eq!(pivot, [0.0, 0.0, 0.0]);
        assert_eq!(constrain, [true, true, true]);
        let (pivot, _) = pivot_from_scale_part(26, false).unwrap();
        assert_eq!(pivot, [0.0, 0.0, 0.0]);
        assert_eq!(
            handle_center(26, [1.0, 2.0, 3.0]),
            Some([1.0, 2.0, 3.0])
        );
    }

    #[test]
    fn modal_translate_scale_rotate_noop() {
        let mut gz = Cage3dGizmo::default();
        gz.setup();
        gz.transform = xform_flag::TRANSLATE | xform_flag::SCALE;
        gz.highlight_part = part::TRANSLATE;
        gz.invoke(Some([0.0; 3]), identity4());
        gz.modal(true, Some([1.0, 2.0, 3.0]), false);
        assert_eq!(gz.matrix_offset[3], [1.0, 2.0, 3.0, 1.0]);
        gz.exit(true, false);
        assert_eq!(gz.matrix_offset[3], [0.0, 0.0, 0.0, 1.0]);

        // Scale max-X face (part: x=max,y=mid,z=mid = 2*9+1*3+1=22).
        gz.highlight_part = 22;
        gz.invoke(Some([0.5, 0.0, 0.0]), identity4());
        gz.modal(true, Some([1.0, 0.0, 0.0]), false);
        assert!(gz.matrix_offset[0][0] > 1.0);
        assert_eq!(gz.matrix_offset[1][1], 1.0); // mid Y constrained

        gz.highlight_part = part::ROTATE;
        let before = gz.matrix_offset;
        gz.modal(true, Some([9.0, 9.0, 9.0]), false);
        assert_eq!(gz.matrix_offset, before);
    }

    #[test]
    fn select_draw_skips_center_part() {
        let mut gz = Cage3dGizmo::default();
        gz.transform = xform_flag::SCALE | xform_flag::TRANSLATE;
        let cmds = gz.draw_intern([0.3; 3], Some(1000), 1.0);
        assert_eq!(cmds.len(), 26 + 1); // 27 parts minus centre, + translate
        assert!(cmds.iter().all(|(id, _)| id.unwrap() != 1000 | 13));
    }

    #[test]
    fn margin_and_property() {
        let gz = Cage3dGizmo::default();
        assert_eq!(gz.rect_view_margin(&identity4()), [9.0, 9.0, 9.0]);
        let mut gz = gz;
        assert!(!gz.property_update("offset", Some(&[0.0; 16])));
        assert!(gz.property_update("matrix", Some(&[0.0; 16])));
    }
}
