//! Primitive 3D gizmo: plane / circle / annulus shape drawn in gizmo
//! space, driven by an operator. Mirrors `primitive3d_gizmo.cc`: RNA
//! accessors over the instance fields, geometry generation for the inner
//! fill and outline (GPU submission recorded as draw commands), setup
//! defaults, invoke capturing the initial matrix, and registration.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/primitive3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 302;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode submission and RNA property lookup by IDProperty recorded as actions";

/// `ED_GIZMO_PRIMITIVE_STYLE_*` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PrimitiveStyle {
    Plane = 0,
    Circle = 1,
    Annulus = 2,
}

impl PrimitiveStyle {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Plane),
            1 => Some(Self::Circle),
            2 => Some(Self::Annulus),
            _ => None,
        }
    }
}

/// Unit plane corners, `verts_plane`.
pub const VERTS_PLANE: [[f32; 3]; 4] = [
    [-1.0, -1.0, 0.0],
    [1.0, -1.0, 0.0],
    [1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
];

/// Segment count for the non-select pass (`DIAL_RESOLUTION`).
pub const DIAL_RESOLUTION: i32 = 48;
/// Segment count for the select pass.
pub const SELECT_SEGMENTS: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawCommand {
    /// Filled triangle fan over explicit verts (plane inner).
    TriFan { verts: [[f32; 3]; 4], color: [f32; 4] },
    /// Line loop over explicit verts (plane outline).
    LineLoop {
        verts: [[f32; 3]; 4],
        color: [f32; 4],
        line_width: f32,
        polyline_shader: bool,
    },
    CircleFill {
        radius: f32,
        segments: i32,
        color: [f32; 4],
    },
    /// Annulus fill between inner factor and unit radius, full 360 sweep.
    DiskPartialFill {
        inner_radius: f32,
        outer_radius: f32,
        segments: i32,
        start_deg: f32,
        sweep_deg: f32,
        color: [f32; 4],
    },
    CircleWire {
        radius: f32,
        segments: i32,
        color: [f32; 4],
        line_width: f32,
        polyline_shader: bool,
    },
    /// Ghost of the shape at the invoke-time matrix (grey 0.5).
    Ghost { matrix_final: [[f32; 4]; 4] },
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

/// `PrimitiveGizmo3D` plus the base-gizmo fields this file reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimitiveGizmo3d {
    pub draw_style: PrimitiveStyle,
    pub arc_inner_factor: f32,
    pub draw_inner: bool,
    pub line_width: f32,
    pub highlight: bool,
    /// `WM_GIZMO_DRAW_MODAL`, set by setup.
    pub draw_modal: bool,
    /// Interaction ghost matrix captured on invoke, if modal.
    pub interaction_init_matrix: Option<[[f32; 4]; 4]>,
}

impl Default for PrimitiveGizmo3d {
    fn default() -> Self {
        // `gizmo_primitive_setup` defaults.
        Self {
            draw_style: PrimitiveStyle::Plane,
            arc_inner_factor: 1.0,
            draw_inner: true,
            line_width: 1.0,
            highlight: false,
            draw_modal: true,
            interaction_init_matrix: None,
        }
    }
}

impl PrimitiveGizmo3d {
    pub fn setup() -> Self {
        Self::default()
    }

    // RNA accessors (`gizmo_primitive_rna__*_get/set_fn`).
    pub fn rna_draw_style_get(&self) -> i32 {
        self.draw_style as i32
    }
    pub fn rna_draw_style_set(&mut self, value: i32) {
        if let Some(style) = PrimitiveStyle::from_i32(value) {
            self.draw_style = style;
        }
    }
    pub fn rna_arc_inner_factor_get(&self) -> f32 {
        self.arc_inner_factor
    }
    pub fn rna_arc_inner_factor_set(&mut self, value: f32) {
        self.arc_inner_factor = value;
    }
    pub fn rna_draw_inner_get(&self) -> bool {
        self.draw_inner
    }
    pub fn rna_draw_inner_set(&mut self, value: bool) {
        self.draw_inner = value;
    }

    /// `gizmo_primitive_invoke`: remember the final matrix for the ghost
    /// and enter modal state.
    pub fn invoke(&mut self, matrix_final: [[f32; 4]; 4]) -> &'static str {
        self.interaction_init_matrix = Some(matrix_final);
        "OPERATOR_RUNNING_MODAL"
    }

    /// `gizmo_primitive_draw_geom`: inner fill (when enabled) then
    /// outline. `select_bias` is `WM_gizmo_select_bias(select)`,
    /// `pixel_size` is `U.pixelsize`.
    pub fn draw_geom(
        &self,
        color_inner: [f32; 4],
        color_outer: [f32; 4],
        nsegments: i32,
        draw_inner: bool,
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<DrawCommand> {
        let use_polyline = self.line_width > 1.0;
        let line_width = self.line_width * pixel_size + select_bias;
        let mut cmds = Vec::new();
        if draw_inner {
            match self.draw_style {
                PrimitiveStyle::Plane => cmds.push(DrawCommand::TriFan {
                    verts: VERTS_PLANE,
                    color: color_inner,
                }),
                PrimitiveStyle::Circle => cmds.push(DrawCommand::CircleFill {
                    radius: 1.0,
                    segments: nsegments,
                    color: color_inner,
                }),
                PrimitiveStyle::Annulus => cmds.push(DrawCommand::DiskPartialFill {
                    inner_radius: self.arc_inner_factor,
                    outer_radius: 1.0,
                    segments: nsegments,
                    start_deg: 0.0,
                    sweep_deg: 360.0,
                    color: color_inner,
                }),
            }
        }
        let _ = select;
        match self.draw_style {
            PrimitiveStyle::Plane => cmds.push(DrawCommand::LineLoop {
                verts: VERTS_PLANE,
                color: color_outer,
                line_width,
                polyline_shader: use_polyline,
            }),
            PrimitiveStyle::Circle => cmds.push(DrawCommand::CircleWire {
                radius: 1.0,
                segments: nsegments,
                color: color_outer,
                line_width,
                polyline_shader: use_polyline,
            }),
            PrimitiveStyle::Annulus => {
                for radius in [self.arc_inner_factor, 1.0] {
                    cmds.push(DrawCommand::CircleWire {
                        radius,
                        segments: nsegments,
                        color: color_outer,
                        line_width,
                        polyline_shader: use_polyline,
                    });
                }
            }
        }
        cmds
    }

    /// `gizmo_primitive_draw_intern`: inner colour is the outer colour at
    /// half alpha; select pass forces the inner fill and fewer segments;
    /// a modal interaction also draws the grey ghost at the init matrix.
    pub fn draw_intern(
        &self,
        color_outer: [f32; 4],
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<DrawCommand> {
        let mut color_inner = color_outer;
        color_inner[3] *= 0.5;
        let nsegments = if select {
            SELECT_SEGMENTS
        } else {
            DIAL_RESOLUTION
        };
        let mut cmds = self.draw_geom(
            color_inner,
            color_outer,
            nsegments,
            self.draw_inner || select,
            select,
            pixel_size,
            select_bias,
        );
        if let Some(init) = self.interaction_init_matrix {
            cmds.push(DrawCommand::Ghost {
                matrix_final: init,
            });
            // Ghost colours: inner all-0.5, outer rgb 0.5 alpha 0.8.
            cmds.extend(self.draw_geom(
                [0.5, 0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5, 0.8],
                DIAL_RESOLUTION,
                self.draw_inner,
                select,
                pixel_size,
                select_bias,
            ));
        }
        cmds
    }

    pub fn draw(&self, color: [f32; 4], pixel_size: f32) -> Vec<DrawCommand> {
        self.draw_intern(color, false, pixel_size, 0.0)
    }

    pub fn draw_select(
        &self,
        color: [f32; 4],
        select_id: i32,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<DrawCommand> {
        let mut cmds = vec![DrawCommand::SelectLoadId(select_id)];
        cmds.extend(self.draw_intern(color, true, pixel_size, select_bias));
        cmds
    }
}

/// RNA property table of `GIZMO_GT_primitive_3d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
    pub range: (f32, f32),
    pub soft_range: Option<(f32, f32)>,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp {
        name: "draw_style",
        label: "Draw Style",
        kind: "enum",
        default_f32: 0.0,
        range: (0.0, 2.0),
        soft_range: None,
    },
    RnaProp {
        name: "arc_inner_factor",
        label: "Arc Inner Factor",
        kind: "float_factor",
        default_f32: 1.0,
        range: (0.0, f32::MAX),
        soft_range: Some((0.0, 1.0)),
    },
    RnaProp {
        name: "draw_inner",
        label: "Draw Inner",
        kind: "bool",
        default_f32: 1.0,
        range: (0.0, 1.0),
        soft_range: None,
    },
];

pub const DRAW_STYLE_ITEMS: &[(i32, &str, &str)] = &[
    (0, "PLANE", "Plane"),
    (1, "CIRCLE", "Circle"),
    (2, "ANNULUS", "Annulus"),
];

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_primitive_3d";
/// Callbacks installed: draw, draw_select, setup, invoke.
pub const CALLBACKS: &[&str] = &["draw", "draw_select", "setup", "invoke"];

pub fn ed_gizmotypes_primitive_3d() -> Vec<DrawCommand> {
    vec![DrawCommand::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_defaults() {
        let gz = PrimitiveGizmo3d::setup();
        assert_eq!(gz.draw_style, PrimitiveStyle::Plane);
        assert_eq!(gz.arc_inner_factor, 1.0);
        assert!(gz.draw_inner && gz.draw_modal);
    }

    #[test]
    fn rna_roundtrip() {
        let mut gz = PrimitiveGizmo3d::setup();
        gz.rna_draw_style_set(2);
        assert_eq!(gz.rna_draw_style_get(), 2);
        gz.rna_draw_style_set(99); // ignored, not a valid style
        assert_eq!(gz.rna_draw_style_get(), 2);
        gz.rna_arc_inner_factor_set(0.25);
        assert_eq!(gz.rna_arc_inner_factor_get(), 0.25);
        gz.rna_draw_inner_set(false);
        assert!(!gz.rna_draw_inner_get());
    }

    #[test]
    fn plane_draw_and_select_forces_inner() {
        let mut gz = PrimitiveGizmo3d::setup();
        gz.draw_inner = false;
        let cmds = gz.draw([1.0, 0.0, 0.0, 1.0], 1.0);
        assert_eq!(cmds.len(), 1); // outline only
        let sel = gz.draw_select([1.0, 0.0, 0.0, 1.0], 7, 1.0, 2.0);
        assert_eq!(sel[0], DrawCommand::SelectLoadId(7));
        assert!(matches!(sel[1], DrawCommand::TriFan { .. }));
    }

    #[test]
    fn annulus_has_two_wires_and_ghost_after_invoke() {
        let mut gz = PrimitiveGizmo3d::setup();
        gz.draw_style = PrimitiveStyle::Annulus;
        gz.arc_inner_factor = 0.5;
        let cmds = gz.draw([0.0, 1.0, 0.0, 0.8], 1.0);
        assert_eq!(cmds.len(), 3); // fill + inner wire + outer wire
        gz.invoke([[0.0; 4]; 4]);
        let cmds = gz.draw([0.0, 1.0, 0.0, 0.8], 1.0);
        assert!(cmds.iter().any(|c| matches!(c, DrawCommand::Ghost { .. })));
    }
}
