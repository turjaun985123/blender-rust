// Cage 2D gizmo: rectangular transform cage (translate / rotate /
// scale handles) bound to a 4x4 `matrix` target property. Mirrors
// `cage2d_gizmo.cc`: view scale/margin, box/box-transform/circle draw
// styles as commands, part pick test, pivot/constrain tables, modal
// translate/rotate/scale math, RNA table. GPU submission and window
// projection recorded as commands/inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/cage2d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 1484;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode handle drawing and gizmo_window_project_2d projection recorded as commands/inputs";

pub const GIZMO_MARGIN_OFFSET_SCALE: f32 = 1.5;
pub const CIRCLE_RESOL: i32 = 32;

/// `ED_GIZMO_CAGE_XFORM_FLAG_*`.
pub mod xform_flag {
    pub const TRANSLATE: i32 = 1 << 0;
    pub const ROTATE: i32 = 1 << 1;
    pub const SCALE: i32 = 1 << 2;
    pub const SCALE_UNIFORM: i32 = 1 << 3;
    pub const SCALE_SIGNED: i32 = 1 << 4;
}

/// `ED_GIZMO_CAGE_DRAW_FLAG_*`.
pub mod draw_flag {
    pub const XFORM_CENTER_HANDLE: i32 = 1 << 0;
    pub const CORNER_HANDLES: i32 = 1 << 1;
}

/// `ED_GIZMO_CAGE2D_STYLE_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Cage2dStyle {
    Box = 0,
    BoxTransform = 1,
    Circle = 2,
}

impl Cage2dStyle {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Box),
            1 => Some(Self::BoxTransform),
            2 => Some(Self::Circle),
            _ => None,
        }
    }
}

/// `ED_GIZMO_CAGE2D_PART_*` values, in upstream order.
pub mod part {
    pub const TRANSLATE: i32 = 0;
    pub const SCALE: i32 = 1;
    pub const SCALE_MIN_X: i32 = 2;
    pub const SCALE_MAX_X: i32 = 3;
    pub const SCALE_MIN_Y: i32 = 4;
    pub const SCALE_MAX_Y: i32 = 5;
    pub const SCALE_MIN_X_MIN_Y: i32 = 6;
    pub const SCALE_MIN_X_MAX_Y: i32 = 7;
    pub const SCALE_MAX_X_MIN_Y: i32 = 8;
    pub const SCALE_MAX_X_MAX_Y: i32 = 9;
    pub const ROTATE: i32 = 10;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CageAction {
    SetTargetMatrix([[f32; 4]; 4]),
    AutokeyTargetProperty,
    TagRedrawOverlays,
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

/// Draw commands for the three styles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CageDraw {
    /// Box style corner ticks (16 line verts), black underlay + colour.
    BoxCorners { rect: RectF, margin: [f32; 2], line_width: f32, underlay: bool },
    /// Interaction highlight for one part (box style).
    BoxInteraction { part: i32, size: [f32; 2], margin: [f32; 2], select: bool },
    /// Box-transform / circle outline wire.
    RectWire { rect: RectF, margin: [f32; 2], line_width: f32, underlay: bool },
    CircleWire { size: [f32; 2], margin: [f32; 2], line_width: f32, underlay: bool },
    EdgeHandles { highlight_part: i32, size: [f32; 2], margin: [f32; 2], filled: bool },
    CornerHandles { rect: RectF, margin: [f32; 2], filled: bool },
    RotateHandle { rect: RectF, margin: [f32; 2], filled: bool },
    CenterHandle { margin: [f32; 2] },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn is_valid(&self) -> bool {
        self.xmin <= self.xmax && self.ymin <= self.ymax
    }
    pub fn sanitize(&mut self) {
        if self.xmin > self.xmax {
            std::mem::swap(&mut self.xmin, &mut self.xmax);
        }
        if self.ymin > self.ymax {
            std::mem::swap(&mut self.ymin, &mut self.ymax);
        }
    }
    pub fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.xmin && p[0] <= self.xmax && p[1] >= self.ymin && p[1] <= self.ymax
    }
}

/// `RectTransformInteraction`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectTransformInteraction {
    pub orig_mouse: [f32; 2],
    pub orig_matrix_offset: [[f32; 4]; 4],
    pub orig_matrix_final_no_offset: [[f32; 4]; 4],
    /// Dial state for rotate drags: centre + last angle.
    pub dial: Option<DialState>,
    pub use_temp_uniform: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialState {
    pub center: [f32; 3],
    pub prev_angle: f32,
    /// Accumulated signed angle since the drag started (`BLI_dial_angle`).
    pub total_angle: f32,
}

/// Cage instance: RNA settings plus base fields used here.
#[derive(Clone, Debug, PartialEq)]
pub struct Cage2dGizmo {
    pub dimensions: [f32; 2],
    pub pivot: [f32; 2],
    pub transform: i32,
    pub draw_style: Cage2dStyle,
    pub draw_options: i32,
    pub line_width: f32,
    pub scale_final: f32,
    pub highlight_part: i32,
    pub matrix_offset: [[f32; 4]; 4],
    pub matrix_space: [[f32; 4]; 4],
    pub draw_modal: bool,
    pub draw_no_scale: bool,
    pub interaction: Option<RectTransformInteraction>,
}

impl Default for Cage2dGizmo {
    fn default() -> Self {
        Self {
            dimensions: [1.0, 1.0],
            pivot: [0.0, 0.0],
            transform: 0,
            draw_style: Cage2dStyle::BoxTransform,
            draw_options: draw_flag::XFORM_CENTER_HANDLE,
            line_width: 1.0,
            scale_final: 1.0,
            highlight_part: -1,
            matrix_offset: identity4(),
            matrix_space: identity4(),
            draw_modal: false,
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

fn safe_divide(a: f32, b: f32) -> f32 {
    if b == 0.0 {
        0.0
    } else {
        a / b
    }
}

/// Multiply matrix (column-major basis vectors) by a point.
pub fn mul_m4_v3(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = m[3][i] + m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2];
    }
    out
}

fn mul_m4_m4(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    // result = a * b (apply b first), column-vector convention.
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// `transform_pivot_set_m4`: bake pivot translation into a transform.
fn transform_pivot_set(m: &mut [[f32; 4]; 4], pivot: [f32; 3]) {
    let moved = mul_m4_v3(m, pivot);
    for i in 0..3 {
        m[3][i] += pivot[i] - moved[i];
    }
}

pub fn is_corner_highlighted(highlighted: i32) -> bool {
    matches!(
        highlighted,
        part::SCALE_MIN_X_MIN_Y
            | part::SCALE_MIN_X_MAX_Y
            | part::SCALE_MAX_X_MIN_Y
            | part::SCALE_MAX_X_MAX_Y
    )
}

/// `gizmo_constrain_from_scale_part`: which axes stay fixed for a part.
pub fn constrain_from_scale_part(part_id: i32) -> [bool; 2] {
    [
        part_id > part::SCALE_MAX_X && part_id < part::SCALE_MIN_X_MIN_Y,
        part_id > part::SCALE && part_id < part::SCALE_MIN_Y,
    ]
}

/// `gizmo_pivot_from_scale_part`: pivot in unit-cage coordinates.
pub fn pivot_from_scale_part(part_id: i32) -> Option<[f32; 2]> {
    Some(match part_id {
        part::SCALE => [0.0, 0.0],
        part::SCALE_MIN_X => [0.5, 0.0],
        part::SCALE_MAX_X => [-0.5, 0.0],
        part::SCALE_MIN_Y => [0.0, 0.5],
        part::SCALE_MAX_Y => [0.0, -0.5],
        part::SCALE_MIN_X_MIN_Y => [0.5, 0.5],
        part::SCALE_MIN_X_MAX_Y => [0.5, -0.5],
        part::SCALE_MAX_X_MIN_Y => [-0.5, 0.5],
        part::SCALE_MAX_X_MAX_Y => [-0.5, -0.5],
        _ => return None,
    })
}

impl Cage2dGizmo {
    /// `gizmo_cage2d_setup`.
    pub fn setup(&mut self) {
        self.draw_modal = true;
        self.draw_no_scale = true;
    }

    /// `gizmo_cage2d_transform_flag_get`: Shift during a drag adds
    /// temporary uniform scaling.
    pub fn transform_flag_get(&self) -> i32 {
        let mut flag = self.transform;
        if let Some(inter) = &self.interaction {
            if inter.use_temp_uniform {
                flag |= xform_flag::SCALE_UNIFORM;
            }
        }
        flag
    }

    /// `gizmo_calc_rect_view_scale`: inverse axis lengths of the offset
    /// axes in final space (zero axis gives zero scale).
    pub fn rect_view_scale(
        &self,
        matrix_final_no_offset: &[[f32; 4]; 4],
    ) -> [f32; 2] {
        let mut scale = [0.0; 2];
        for axis in 0..2 {
            let v = [
                self.matrix_offset[axis][0],
                self.matrix_offset[axis][1],
                self.matrix_offset[axis][2],
            ];
            // mul_v3_mat3_m4v3: direction transform, no translation.
            let mut out = [0.0; 3];
            for i in 0..3 {
                out[i] = matrix_final_no_offset[0][i] * v[0]
                    + matrix_final_no_offset[1][i] * v[1]
                    + matrix_final_no_offset[2][i] * v[2];
            }
            scale[axis] = safe_divide(1.0, len3(out));
        }
        scale
    }

    /// `gizmo_calc_rect_view_margin`: handle size 0.15 * scale_final.
    pub fn rect_view_margin(
        &self,
        matrix_final_no_offset: &[[f32; 4]; 4],
    ) -> [f32; 2] {
        let handle_size = 0.15 * self.scale_final;
        let scale = self.rect_view_scale(matrix_final_no_offset);
        [handle_size * scale[0], handle_size * scale[1]]
    }

    fn size_real(&self) -> [f32; 2] {
        [self.dimensions[0] / 2.0, self.dimensions[1] / 2.0]
    }

    /// `gizmo_cage2d_draw_intern` command assembly.
    pub fn draw_intern(
        &self,
        margin: [f32; 2],
        select_id: Option<i32>,
    ) -> Vec<(Option<i32>, CageDraw)> {
        let transform_flag = self.transform_flag_get();
        let size_real = self.size_real();
        let size = [size_real[0] + margin[0] / 2.0, size_real[1] + margin[1] / 2.0];
        let rect = RectF {
            xmin: -size_real[0],
            ymin: -size_real[1],
            xmax: size_real[0],
            ymax: size_real[1],
        };
        let mut out: Vec<(Option<i32>, CageDraw)> = Vec::new();
        if let Some(select_id) = select_id {
            if self.draw_style == Cage2dStyle::Circle {
                out.push((
                    Some(select_id | part::SCALE),
                    CageDraw::CircleWire {
                        size: size_real,
                        margin,
                        line_width: self.line_width,
                        underlay: false,
                    },
                ));
            } else {
                if transform_flag & xform_flag::SCALE != 0 {
                    for p in [
                        part::SCALE_MIN_X_MIN_Y,
                        part::SCALE_MIN_X_MAX_Y,
                        part::SCALE_MAX_X_MIN_Y,
                        part::SCALE_MAX_X_MAX_Y,
                        part::SCALE_MIN_X,
                        part::SCALE_MAX_X,
                        part::SCALE_MIN_Y,
                        part::SCALE_MAX_Y,
                    ] {
                        out.push((
                            Some(select_id | p),
                            CageDraw::BoxInteraction {
                                part: p,
                                size,
                                margin,
                                select: true,
                            },
                        ));
                    }
                }
                if transform_flag & xform_flag::TRANSLATE != 0 {
                    out.push((
                        Some(select_id | part::TRANSLATE),
                        CageDraw::BoxInteraction {
                            part: part::TRANSLATE,
                            size,
                            margin,
                            select: true,
                        },
                    ));
                }
                if transform_flag & xform_flag::ROTATE != 0 {
                    out.push((
                        Some(select_id | part::ROTATE),
                        CageDraw::BoxInteraction {
                            part: part::ROTATE,
                            size,
                            margin,
                            select: true,
                        },
                    ));
                }
            }
            return out;
        }

        let outline_width = self.line_width + 3.0;
        match self.draw_style {
            Cage2dStyle::Box => {
                out.push((None, CageDraw::BoxCorners {
                    rect,
                    margin,
                    line_width: outline_width,
                    underlay: true,
                }));
                out.push((None, CageDraw::BoxCorners {
                    rect,
                    margin,
                    line_width: self.line_width,
                    underlay: false,
                }));
                if self.highlight_part == part::TRANSLATE
                    && self.draw_options & draw_flag::XFORM_CENTER_HANDLE != 0
                {
                    out.push((None, CageDraw::CenterHandle { margin }));
                } else if self.highlight_part >= 0 {
                    out.push((None, CageDraw::BoxInteraction {
                        part: self.highlight_part,
                        size: size_real,
                        margin,
                        select: false,
                    }));
                }
                if transform_flag & xform_flag::ROTATE != 0 {
                    out.push((None, CageDraw::BoxInteraction {
                        part: part::ROTATE,
                        size: size_real,
                        margin,
                        select: false,
                    }));
                }
            }
            Cage2dStyle::BoxTransform | Cage2dStyle::Circle => {
                if self.draw_style == Cage2dStyle::BoxTransform {
                    out.push((None, CageDraw::RectWire {
                        rect,
                        margin,
                        line_width: outline_width,
                        underlay: true,
                    }));
                    out.push((None, CageDraw::RectWire {
                        rect,
                        margin,
                        line_width: self.line_width,
                        underlay: false,
                    }));
                } else {
                    out.push((None, CageDraw::CircleWire {
                        size: size_real,
                        margin,
                        line_width: outline_width,
                        underlay: true,
                    }));
                    out.push((None, CageDraw::CircleWire {
                        size: size_real,
                        margin,
                        line_width: self.line_width,
                        underlay: false,
                    }));
                }
                out.push((None, CageDraw::EdgeHandles {
                    highlight_part: self.highlight_part,
                    size: size_real,
                    margin,
                    filled: true,
                }));
                out.push((None, CageDraw::EdgeHandles {
                    highlight_part: self.highlight_part,
                    size: size_real,
                    margin,
                    filled: false,
                }));
                if is_corner_highlighted(self.highlight_part)
                    || self.draw_options & draw_flag::CORNER_HANDLES != 0
                {
                    out.push((None, CageDraw::CornerHandles {
                        rect,
                        margin,
                        filled: true,
                    }));
                    out.push((None, CageDraw::CornerHandles {
                        rect,
                        margin,
                        filled: false,
                    }));
                }
                if transform_flag & xform_flag::ROTATE != 0 {
                    out.push((None, CageDraw::RotateHandle {
                        rect,
                        margin,
                        filled: true,
                    }));
                    out.push((None, CageDraw::RotateHandle {
                        rect,
                        margin,
                        filled: false,
                    }));
                }
            }
        }
        out
    }

    pub fn cursor_get(&self, in_3d_group: bool) -> &'static str {
        if in_3d_group {
            return "WM_CURSOR_NSEW_SCROLL";
        }
        match self.highlight_part {
            part::TRANSLATE
            | part::SCALE_MIN_X
            | part::SCALE_MAX_X
            | part::SCALE_MIN_Y
            | part::SCALE_MAX_Y
            | part::SCALE_MIN_X_MIN_Y
            | part::SCALE_MAX_X_MIN_Y
            | part::SCALE_MIN_X_MAX_Y
            | part::SCALE_MAX_X_MAX_Y => "WM_CURSOR_NSEW_SCROLL",
            part::ROTATE => "WM_CURSOR_CROSS",
            _ => "WM_CURSOR_DEFAULT",
        }
    }

    /// `gizmo_cage2d_test_select` with the mouse already projected into
    /// cage space.
    pub fn test_select(&self, point_local: Option<[f32; 2]>, margin: [f32; 2]) -> i32 {
        let Some(point) = point_local else {
            return -1;
        };
        let size_real = self.size_real();
        let size = [size_real[0] + margin[0] / 2.0, size_real[1] + margin[1] / 2.0];
        let transform_flag = self.transform_flag_get();

        if transform_flag & xform_flag::TRANSLATE != 0 {
            let mut r = if self.draw_options & draw_flag::XFORM_CENTER_HANDLE != 0 {
                RectF {
                    xmin: -margin[0] / 2.0,
                    ymin: -margin[1] / 2.0,
                    xmax: margin[0] / 2.0,
                    ymax: margin[1] / 2.0,
                }
            } else {
                RectF {
                    xmin: -size[0] + margin[0],
                    ymin: -size[1] + margin[1],
                    xmax: size[0] - margin[0],
                    ymax: size[1] - margin[1],
                }
            };
            if !r.is_valid() {
                r.sanitize();
            }
            if r.contains(point) {
                return part::TRANSLATE;
            }
        }

        if transform_flag & (xform_flag::SCALE | xform_flag::SCALE_UNIFORM) != 0 {
            let r_xmin = RectF {
                xmin: -size[0],
                ymin: -size[1],
                xmax: -size[0] + margin[0],
                ymax: size[1],
            };
            let r_xmax = RectF {
                xmin: size[0] - margin[0],
                ymin: -size[1],
                xmax: size[0],
                ymax: size[1],
            };
            let r_ymin = RectF {
                xmin: -size[0],
                ymin: -size[1],
                xmax: size[0],
                ymax: -size[1] + margin[1],
            };
            let r_ymax = RectF {
                xmin: -size[0],
                ymin: size[1] - margin[1],
                xmax: size[0],
                ymax: size[1],
            };
            let draw_corners =
                self.draw_options & draw_flag::CORNER_HANDLES != 0;
            if r_xmin.contains(point) {
                if draw_corners {
                    if r_ymin.contains(point) {
                        return part::SCALE_MIN_X_MIN_Y;
                    }
                    if r_ymax.contains(point) {
                        return part::SCALE_MIN_X_MAX_Y;
                    }
                }
                return part::SCALE_MIN_X;
            }
            if r_xmax.contains(point) {
                if draw_corners {
                    if r_ymin.contains(point) {
                        return part::SCALE_MAX_X_MIN_Y;
                    }
                    if r_ymax.contains(point) {
                        return part::SCALE_MAX_X_MAX_Y;
                    }
                }
                return part::SCALE_MAX_X;
            }
            if r_ymin.contains(point) {
                return part::SCALE_MIN_Y;
            }
            if r_ymax.contains(point) {
                return part::SCALE_MAX_Y;
            }
        }

        if transform_flag & xform_flag::ROTATE != 0 {
            let center = [0.0, size_real[1] + margin[1] * GIZMO_MARGIN_OFFSET_SCALE];
            let r_rotate = RectF {
                xmin: center[0] - margin[0] / 2.0,
                xmax: center[0] + margin[0] / 2.0,
                ymin: center[1] - margin[1] / 2.0,
                ymax: center[1] + margin[1] / 2.0,
            };
            if r_rotate.contains(point) {
                return part::ROTATE;
            }
        }
        -1
    }

    /// `gizmo_cage2d_invoke`.
    pub fn invoke(
        &mut self,
        orig_mouse: Option<[f32; 2]>,
        matrix_final_no_offset: [[f32; 4]; 4],
    ) -> OperatorStatus {
        self.interaction = Some(RectTransformInteraction {
            orig_mouse: orig_mouse.unwrap_or([0.0, 0.0]),
            orig_matrix_offset: self.matrix_offset,
            orig_matrix_final_no_offset: matrix_final_no_offset,
            dial: None,
            use_temp_uniform: false,
        });
        OperatorStatus::RunningModal
    }

    /// `gizmo_cage2d_modal`. `point_local` is the mouse projected with
    /// the original offset matrix; `shift` is the Shift modifier;
    /// `matrix_space_inv` inverts the gizmo space for rotate.
    pub fn modal(
        &mut self,
        is_mousemove: bool,
        shift: bool,
        point_local: Option<[f32; 2]>,
        matrix_space_inv: [[f32; 4]; 4],
        has_target_matrix: bool,
    ) -> (OperatorStatus, Vec<CageAction>) {
        let Some(inter) = self.interaction.as_mut() else {
            return (OperatorStatus::RunningModal, Vec::new());
        };
        let mut transform_flag = self.transform;
        if transform_flag & xform_flag::SCALE_UNIFORM == 0 {
            let changed = inter.use_temp_uniform != shift;
            inter.use_temp_uniform = shift;
            if shift {
                transform_flag |= xform_flag::SCALE_UNIFORM;
            }
            if !changed && !is_mousemove {
                return (OperatorStatus::RunningModal, Vec::new());
            }
        } else if !is_mousemove {
            // Uniform already set: upstream still processes the event.
        }
        let Some(point_local) = point_local else {
            return (OperatorStatus::RunningModal, Vec::new());
        };
        let orig = *inter;

        if self.highlight_part == part::TRANSLATE {
            self.matrix_offset = orig.orig_matrix_offset;
            self.matrix_offset[3][0] =
                orig.orig_matrix_offset[3][0] + (point_local[0] - orig.orig_mouse[0]);
            self.matrix_offset[3][1] =
                orig.orig_matrix_offset[3][1] + (point_local[1] - orig.orig_mouse[1]);
        } else if self.highlight_part == part::ROTATE {
            let to_final = |co: [f32; 2]| {
                mul_m4_v3(&orig.orig_matrix_final_no_offset, [co[0], co[1], 0.0])
            };
            let inter = self.interaction.as_mut().unwrap();
            if inter.dial.is_none() {
                let center = to_final([
                    orig.orig_matrix_offset[3][0],
                    orig.orig_matrix_offset[3][1],
                ]);
                let start = to_final(orig.orig_mouse);
                inter.dial = Some(DialState {
                    center,
                    prev_angle: (start[1] - center[1]).atan2(start[0] - center[0]),
                    total_angle: 0.0,
                });
            }
            let dial = inter.dial.as_mut().unwrap();
            let curr = to_final(point_local);
            let angle_now = (curr[1] - dial.center[1]).atan2(curr[0] - dial.center[0]);
            let mut delta = angle_now - dial.prev_angle;
            if delta > std::f32::consts::PI {
                delta -= std::f32::consts::TAU;
            } else if delta < -std::f32::consts::PI {
                delta += std::f32::consts::TAU;
            }
            dial.total_angle += delta;
            dial.prev_angle = angle_now;
            let total = dial.total_angle;
            let mut matrix_rotate = identity4();
            matrix_rotate = mul_m4_m4(&matrix_rotate, &matrix_space_inv);
            // rotate_m4 Z by -total.
            let (sin, cos) = (-total).sin_cos();
            let rot_z = [
                [cos, sin, 0.0, 0.0],
                [-sin, cos, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            matrix_rotate = mul_m4_m4(&rot_z, &matrix_rotate);
            matrix_rotate = mul_m4_m4(&self.matrix_space, &matrix_rotate);
            matrix_rotate[3] = [0.0, 0.0, 0.0, 1.0];
            let pivot = [
                orig.orig_matrix_offset[3][0],
                orig.orig_matrix_offset[3][1],
                orig.orig_matrix_offset[3][2],
            ];
            transform_pivot_set(&mut matrix_rotate, pivot);
            self.matrix_offset = mul_m4_m4(&matrix_rotate, &orig.orig_matrix_offset);
        } else {
            self.matrix_offset = orig.orig_matrix_offset;
            let pivot = if transform_flag & xform_flag::TRANSLATE != 0 {
                let p = pivot_from_scale_part(self.highlight_part).unwrap_or([0.0, 0.0]);
                [p[0] * self.dimensions[0], p[1] * self.dimensions[1]]
            } else {
                self.pivot
            };
            let mut curr_mouse = orig.orig_mouse;
            let mut point = point_local;
            if transform_flag & xform_flag::ROTATE != 0 {
                // Un-rotate mouse points by the cage rotation so scale
                // axes line up (host supplies loc/rot decomposition via
                // matrix_offset basis here).
                let loc = [
                    self.matrix_offset[3][0],
                    self.matrix_offset[3][1],
                ];
                let x_axis = [
                    self.matrix_offset[0][0],
                    self.matrix_offset[0][1],
                ];
                let x_len = (x_axis[0] * x_axis[0] + x_axis[1] * x_axis[1]).sqrt();
                if x_len > 0.0 {
                    let (c, s) = (x_axis[0] / x_len, x_axis[1] / x_len);
                    let unrotate = |p: [f32; 2]| {
                        let d = [p[0] - loc[0], p[1] - loc[1]];
                        [loc[0] + d[0] * c + d[1] * s, loc[1] - d[0] * s + d[1] * c]
                    };
                    point = unrotate(point);
                    curr_mouse = unrotate(curr_mouse);
                }
            }
            let constrain = constrain_from_scale_part(self.highlight_part);
            let mut size_orig = [0.0f32; 2];
            let mut size_new = [0.0f32; 2];
            for i in 0..2 {
                size_orig[i] = len3([
                    orig.orig_matrix_offset[i][0],
                    orig.orig_matrix_offset[i][1],
                    orig.orig_matrix_offset[i][2],
                ]);
                size_new[i] = size_orig[i];
                if !constrain[i] {
                    let delta_orig =
                        curr_mouse[i] - orig.orig_matrix_offset[3][i] - pivot[i] * size_orig[i];
                    let delta_curr =
                        point[i] - orig.orig_matrix_offset[3][i] - pivot[i] * size_orig[i];
                    if transform_flag & xform_flag::SCALE_SIGNED == 0
                        && delta_orig.signum() != delta_curr.signum()
                        && delta_curr != 0.0
                    {
                        size_new[i] = 0.0;
                        continue;
                    }
                    if self.draw_style == Cage2dStyle::Circle {
                        size_new[i] = delta_curr
                            / (delta_orig.signum() * 0.5 * self.dimensions[i] - pivot[i]);
                    } else if delta_orig != 0.0 {
                        size_new[i] = size_orig[i] * (delta_curr / delta_orig);
                    }
                }
            }
            let mut scale = [1.0f32; 2];
            for i in 0..2 {
                if size_orig[i] == 0.0 {
                    size_orig[i] = 1.0;
                    self.matrix_offset[i][i] = 1.0;
                }
                scale[i] = size_new[i] / size_orig[i];
            }
            if transform_flag & xform_flag::SCALE_UNIFORM != 0 {
                if !constrain[0] && !constrain[1] {
                    if self.draw_style == Cage2dStyle::Circle
                        && !is_corner_highlighted(self.highlight_part)
                    {
                        let l = (scale[0] * scale[0] + scale[1] * scale[1]).sqrt();
                        scale = [l, l];
                    } else {
                        let avg = (scale[0] + scale[1]) / 2.0;
                        scale = [avg, avg];
                    }
                } else if !constrain[0] {
                    scale[1] = scale[0];
                } else if !constrain[1] {
                    scale[0] = scale[1];
                }
            }
            let mut matrix_scale = identity4();
            matrix_scale[0][0] = scale[0];
            matrix_scale[1][1] = scale[1];
            transform_pivot_set(&mut matrix_scale, [pivot[0], pivot[1], 0.0]);
            self.matrix_offset = mul_m4_m4(&self.matrix_offset, &matrix_scale);
        }

        let mut actions = Vec::new();
        if has_target_matrix {
            actions.push(CageAction::SetTargetMatrix(self.matrix_offset));
        }
        actions.push(CageAction::TagRedrawOverlays);
        (OperatorStatus::RunningModal, actions)
    }

    /// `gizmo_cage2d_property_update`: only the 16-float matrix property.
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

    /// `gizmo_cage2d_exit`.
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
            if has_target_matrix {
                actions.push(CageAction::AutokeyTargetProperty);
            }
            return actions;
        }
        if has_target_matrix {
            actions.push(CageAction::SetTargetMatrix(inter.orig_matrix_offset));
        }
        self.matrix_offset = inter.orig_matrix_offset;
        actions
    }
}

/// RNA table of `GIZMO_GT_cage_2d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp { name: "dimensions", label: "Dimensions", kind: "float_array2", default_f32: 1.0 },
    RnaProp { name: "pivot", label: "Pivot", kind: "float_array2", default_f32: 0.0 },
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
        default_f32: Cage2dStyle::BoxTransform as i32 as f32,
    },
    RnaProp {
        name: "draw_options",
        label: "Draw Options",
        kind: "enum_flag",
        default_f32: draw_flag::XFORM_CENTER_HANDLE as f32,
    },
];

pub const DRAW_STYLE_ITEMS: &[(i32, &str, &str)] = &[
    (0, "BOX", "Box"),
    (1, "BOX_TRANSFORM", "Box Transform"),
    (2, "CIRCLE", "Circle"),
];
pub const TRANSFORM_ITEMS: &[(i32, &str, &str)] = &[
    (xform_flag::TRANSLATE, "TRANSLATE", "Move"),
    (xform_flag::ROTATE, "ROTATE", "Rotate"),
    (xform_flag::SCALE, "SCALE", "Scale"),
    (xform_flag::SCALE_UNIFORM, "SCALE_UNIFORM", "Scale Uniform"),
];
pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] = &[
    (draw_flag::XFORM_CENTER_HANDLE, "XFORM_CENTER_HANDLE", "Center Handle"),
    (draw_flag::CORNER_HANDLES, "CORNER_HANDLES", "Corner Handles"),
];
/// Target property: `matrix`, float array of 16.
pub const TARGET_PROPERTY: (&str, &str, usize) = ("matrix", "float", 16);

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_cage_2d";
pub const CALLBACKS: &[&str] = &[
    "draw",
    "draw_select",
    "test_select",
    "setup",
    "invoke",
    "property_update",
    "modal",
    "exit",
    "cursor_get",
];

pub fn ed_gizmotypes_cage_2d() -> Vec<CageAction> {
    vec![CageAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cage() -> Cage2dGizmo {
        let mut gz = Cage2dGizmo::default();
        gz.setup();
        gz.dimensions = [2.0, 2.0];
        gz.transform = xform_flag::TRANSLATE
            | xform_flag::SCALE
            | xform_flag::ROTATE;
        gz.draw_options =
            draw_flag::XFORM_CENTER_HANDLE | draw_flag::CORNER_HANDLES;
        gz
    }

    #[test]
    fn pivot_and_constrain_tables() {
        assert_eq!(pivot_from_scale_part(part::SCALE_MIN_X), Some([0.5, 0.0]));
        assert_eq!(
            pivot_from_scale_part(part::SCALE_MAX_X_MAX_Y),
            Some([-0.5, -0.5])
        );
        assert_eq!(pivot_from_scale_part(part::ROTATE), None);
        assert_eq!(constrain_from_scale_part(part::SCALE_MIN_X), [false, true]);
        assert_eq!(constrain_from_scale_part(part::SCALE_MIN_Y), [true, false]);
        assert_eq!(
            constrain_from_scale_part(part::SCALE_MIN_X_MIN_Y),
            [false, false]
        );
        assert!(is_corner_highlighted(part::SCALE_MAX_X_MIN_Y));
    }

    #[test]
    fn test_select_parts() {
        let gz = cage();
        let margin = [0.2, 0.2];
        assert_eq!(gz.test_select(Some([0.0, 0.0]), margin), part::TRANSLATE);
        assert_eq!(
            gz.test_select(Some([-1.05, -1.05]), margin),
            part::SCALE_MIN_X_MIN_Y
        );
        assert_eq!(gz.test_select(Some([-1.05, 0.0]), margin), part::SCALE_MIN_X);
        assert_eq!(
            gz.test_select(Some([0.0, 1.0 + 0.2 * GIZMO_MARGIN_OFFSET_SCALE]), margin),
            part::ROTATE
        );
        assert_eq!(gz.test_select(Some([5.0, 5.0]), margin), -1);
        assert_eq!(gz.test_select(None, margin), -1);
    }

    #[test]
    fn modal_translate_and_cancel() {
        let mut gz = cage();
        gz.highlight_part = part::TRANSLATE;
        gz.invoke(Some([0.0, 0.0]), identity4());
        let (status, actions) =
            gz.modal(true, false, Some([0.5, -0.25]), identity4(), true);
        assert_eq!(status, OperatorStatus::RunningModal);
        assert_eq!(gz.matrix_offset[3][0], 0.5);
        assert_eq!(gz.matrix_offset[3][1], -0.25);
        assert!(matches!(actions[0], CageAction::SetTargetMatrix(_)));
        gz.exit(true, true);
        assert_eq!(gz.matrix_offset[3], [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn modal_scale_edge_and_sign_flip_clamp() {
        let mut gz = cage();
        gz.highlight_part = part::SCALE_MAX_X;
        gz.invoke(Some([1.0, 0.0]), identity4());
        // Pivot at -0.5*dims = -1: delta_orig = 1-(-1)=2 (scaled by
        // size_orig=1 in the formula), drag to x=2 gives factor 1.5.
        gz.modal(true, false, Some([2.0, 0.0]), identity4(), false);
        assert!((gz.matrix_offset[0][0] - 1.5).abs() < 1e-6);
        // Crossing the pivot without SCALE_SIGNED zeroes the axis.
        let mut gz = cage();
        gz.highlight_part = part::SCALE_MAX_X;
        gz.invoke(Some([1.0, 0.0]), identity4());
        gz.modal(true, false, Some([-2.0, 0.0]), identity4(), false);
        assert_eq!(gz.matrix_offset[0][0], 0.0);
    }

    #[test]
    fn temp_uniform_via_shift() {
        let mut gz = cage();
        gz.highlight_part = part::SCALE_MAX_X_MAX_Y;
        gz.invoke(Some([1.0, 1.0]), identity4());
        gz.modal(true, true, Some([2.0, 1.5]), identity4(), false);
        assert_eq!(gz.transform_flag_get() & xform_flag::SCALE_UNIFORM, xform_flag::SCALE_UNIFORM);
        assert!((gz.matrix_offset[0][0] - gz.matrix_offset[1][1]).abs() < 1e-6);
    }

    #[test]
    fn property_update_matrix_only() {
        let mut gz = cage();
        let mut values = [0.0f32; 16];
        values[0] = 3.0;
        assert!(gz.property_update("matrix", Some(&values)));
        assert_eq!(gz.matrix_offset[0][0], 3.0);
        assert!(!gz.property_update("offset", Some(&values)));
        assert!(!gz.property_update("matrix", Some(&values[..4])));
    }
}
