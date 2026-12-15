//! Move 3D gizmo: ring/cross handle dragging a vec3 `offset` target
//! property in the view plane, with optional object snapping. Mirrors
//! `move3d_gizmo.cc`; view projection and snap-object queries are
//! recorded as actions / supplied inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/move3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 481;
pub const STATUS: &str =
    "written-partial: GPU submission, view3d win-to-delta projection and snap-object context queries recorded as actions/inputs";

/// Max pixel distance for snap candidate search.
pub const MVAL_MAX_PX_DIST: f32 = 12.0;
pub const RING_2D_RESOLUTION: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MoveStyle {
    Ring2d = 0,
    Cross2d = 1,
}

impl MoveStyle {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Ring2d),
            1 => Some(Self::Cross2d),
            _ => None,
        }
    }
}

/// `ED_GIZMO_MOVE_DRAW_FLAG_*`.
pub mod draw_flag {
    pub const FILL: i32 = 1 << 0;
    pub const FILL_SELECT: i32 = 1 << 1;
    pub const ALIGN_VIEW: i32 = 1 << 2;
}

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
pub enum MoveAction {
    SetTargetProperty([f32; 3]),
    AutokeyTargetProperty,
    TagRedrawOverlays,
    /// Create the view3d snap-object context (invoke, use_snap).
    CreateSnapContext,
    DestroySnapContext,
    /// Snap query: vertex|edge|face, all targets, edit geometry,
    /// occlusion as-seen, within `dist_px` of the mouse.
    SnapQuery { mval: [f32; 2], dist_px: f32 },
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

/// Geometry from `move_geom_draw`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveGeom {
    CircleFill { radius: f32, segments: i32 },
    CircleWire { radius: f32, segments: i32, line_width: f32 },
    /// Diagonal cross lines at +/- radius/sqrt(2).
    CrossLines { radius_diag: f32, line_width: f32 },
}

/// `MoveInteraction`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveInteraction {
    pub init_mval: [f32; 2],
    pub init_prop_co: [f32; 3],
    pub init_matrix_final: [[f32; 4]; 4],
    pub prev_tweak_flag: i32,
    pub has_snap_context: bool,
}

/// `MoveGizmo3D` plus RNA-backed settings and base fields used here.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveGizmo3d {
    pub prop_co: [f32; 3],
    pub draw_style: MoveStyle,
    pub draw_options: i32,
    pub use_snap: bool,
    pub line_width: f32,
    pub scale_final: f32,
    /// `WM_GIZMO_DRAW_NO_SCALE`.
    pub draw_no_scale: bool,
    pub matrix_basis: [[f32; 4]; 4],
    pub interaction: Option<MoveInteraction>,
}

impl Default for MoveGizmo3d {
    fn default() -> Self {
        Self {
            prop_co: [0.0; 3],
            draw_style: MoveStyle::Ring2d,
            draw_options: 0,
            use_snap: false,
            line_width: 1.0,
            scale_final: 1.0,
            draw_no_scale: false,
            matrix_basis: identity4(),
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

impl MoveGizmo3d {
    /// `gizmo_move_matrix_basis_get`: basis origin shifted by prop_co.
    pub fn matrix_basis_get(&self) -> [[f32; 4]; 4] {
        let mut m = self.matrix_basis;
        for i in 0..3 {
            m[3][i] += self.prop_co[i];
        }
        m
    }

    fn radius(&self) -> f32 {
        if self.draw_no_scale {
            self.scale_final
        } else {
            1.0
        }
    }

    /// `move_geom_draw`: cross is never filled; ring fill depends on the
    /// fill flags, with FILL_SELECT only counting in the select pass.
    pub fn geom_draw(
        &self,
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> MoveGeom {
        let fill_bits = if select {
            draw_flag::FILL | draw_flag::FILL_SELECT
        } else {
            draw_flag::FILL
        };
        let filled = self.draw_style != MoveStyle::Cross2d
            && self.draw_options & fill_bits != 0;
        let line_width = self.line_width * pixel_size + select_bias;
        match self.draw_style {
            MoveStyle::Ring2d => {
                if filled {
                    MoveGeom::CircleFill {
                        radius: self.radius(),
                        segments: RING_2D_RESOLUTION,
                    }
                } else {
                    MoveGeom::CircleWire {
                        radius: self.radius(),
                        segments: RING_2D_RESOLUTION,
                        line_width,
                    }
                }
            }
            MoveStyle::Cross2d => MoveGeom::CrossLines {
                radius_diag: std::f32::consts::FRAC_1_SQRT_2 * self.radius(),
                line_width,
            },
        }
    }

    pub fn align_view(&self) -> bool {
        self.draw_options & draw_flag::ALIGN_VIEW != 0
    }

    /// `move3d_draw_intern`: geometry, plus grey ghost at the invoke
    /// matrix while interacting. Returns (current, ghost).
    pub fn draw_intern(
        &self,
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> (MoveGeom, Option<MoveGeom>) {
        let current = self.geom_draw(select, pixel_size, select_bias);
        let ghost = self
            .interaction
            .as_ref()
            .map(|_| self.geom_draw(select, pixel_size, select_bias));
        (current, ghost)
    }

    /// `gizmo_move_test_select`: local projected point inside radius.
    /// Note upstream compares squared length against `radius` itself.
    pub fn test_select(&self, point_local: Option<[f32; 2]>) -> i32 {
        let Some(p) = point_local else {
            return -1;
        };
        if p[0] * p[0] + p[1] * p[1] < self.radius() {
            0
        } else {
            -1
        }
    }

    pub fn cursor_get(&self) -> &'static str {
        "WM_CURSOR_NSEW_SCROLL"
    }

    /// `gizmo_move_invoke`. Snap context only exists in the 3D view;
    /// other spaces assert upstream when use_snap is set.
    pub fn invoke(
        &mut self,
        mval: [i32; 2],
        matrix_final: [[f32; 4]; 4],
        target_value: Option<[f32; 3]>,
        in_view3d: bool,
    ) -> (OperatorStatus, Vec<MoveAction>) {
        let mut actions = Vec::new();
        let mut has_snap_context = false;
        if self.use_snap && in_view3d {
            has_snap_context = true;
            actions.push(MoveAction::CreateSnapContext);
        }
        self.interaction = Some(MoveInteraction {
            init_mval: [mval[0] as f32, mval[1] as f32],
            init_prop_co: target_value.unwrap_or([0.0; 3]),
            init_matrix_final: matrix_final,
            prev_tweak_flag: 0,
            has_snap_context,
        });
        (OperatorStatus::RunningModal, actions)
    }

    /// `gizmo_move_modal` core. `prop_delta` is the host-projected drag
    /// delta (view3d win-to-delta through inverse space matrix, or 2D
    /// projection scaled by scale_final unless DRAW_NO_SCALE).
    /// `snap_result` is the host snap query result in gizmo space.
    pub fn modal(
        &mut self,
        is_mousemove: bool,
        tweak: i32,
        mut prop_delta: [f32; 3],
        mval: [f32; 2],
        pixel_size: f32,
        snap_result: Option<[f32; 3]>,
    ) -> (OperatorStatus, Vec<MoveAction>) {
        let Some(inter) = self.interaction.as_mut() else {
            return (OperatorStatus::RunningModal, Vec::new());
        };
        if !is_mousemove && inter.prev_tweak_flag == tweak {
            return (OperatorStatus::RunningModal, Vec::new());
        }
        if tweak & tweak_flag::PRECISE != 0 {
            for d in &mut prop_delta {
                *d *= 0.1;
            }
        }
        for i in 0..3 {
            self.prop_co[i] = inter.init_prop_co[i] + prop_delta[i];
        }
        let mut actions = Vec::new();
        if tweak & tweak_flag::SNAP != 0 && inter.has_snap_context {
            actions.push(MoveAction::SnapQuery {
                mval,
                dist_px: MVAL_MAX_PX_DIST * pixel_size,
            });
            if let Some(co) = snap_result {
                self.prop_co = co;
            }
        }
        inter.prev_tweak_flag = tweak;
        actions.push(MoveAction::SetTargetProperty(self.prop_co));
        actions.push(MoveAction::TagRedrawOverlays);
        (OperatorStatus::RunningModal, actions)
    }

    /// 2D-space delta branch of modal.
    pub fn delta_2d(&self, proj_init: [f32; 2], proj_curr: [f32; 2]) -> [f32; 3] {
        let mut delta = [proj_curr[0] - proj_init[0], proj_curr[1] - proj_init[1], 0.0];
        if !self.draw_no_scale {
            delta[0] *= self.scale_final;
            delta[1] *= self.scale_final;
        }
        delta
    }

    /// `gizmo_move_exit`: cancel restores the invoke value; confirm
    /// autokeys. Snap context is always destroyed.
    pub fn exit(
        &mut self,
        cancel: bool,
        has_target_property: bool,
    ) -> Vec<MoveAction> {
        let mut actions = Vec::new();
        if let Some(inter) = self.interaction.take() {
            if cancel && has_target_property {
                self.prop_co = inter.init_prop_co;
                actions.push(MoveAction::SetTargetProperty(inter.init_prop_co));
            }
            if inter.has_snap_context {
                actions.push(MoveAction::DestroySnapContext);
            }
        }
        if !cancel && has_target_property {
            actions.push(MoveAction::AutokeyTargetProperty);
        }
        actions
    }

    /// `gizmo_move_property_update`.
    pub fn property_update(&mut self, value: Option<[f32; 3]>) {
        self.prop_co = value.unwrap_or([0.0; 3]);
    }
}

/// RNA table of `GIZMO_GT_move_3d`.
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
        default_f32: 0.0,
    },
    RnaProp { name: "use_snap", label: "Use Snap", kind: "bool", default_f32: 0.0 },
];

pub const DRAW_STYLE_ITEMS: &[(i32, &str, &str)] =
    &[(0, "RING_2D", "Ring"), (1, "CROSS_2D", "Ring")];
pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] = &[
    (draw_flag::FILL, "FILL", "Filled"),
    (draw_flag::FILL_SELECT, "FILL_SELECT", "Use fill for selection test"),
    (draw_flag::ALIGN_VIEW, "ALIGN_VIEW", "Align View"),
];
/// Target property: `offset`, float array of 3.
pub const TARGET_PROPERTY: (&str, &str, usize) = ("offset", "float", 3);

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_move_3d";
pub const CALLBACKS: &[&str] = &[
    "draw",
    "draw_select",
    "test_select",
    "matrix_basis_get",
    "invoke",
    "property_update",
    "modal",
    "exit",
    "cursor_get",
];

pub fn ed_gizmotypes_move_3d() -> Vec<MoveAction> {
    vec![MoveAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geom_fill_rules() {
        let mut gz = MoveGizmo3d::default();
        assert!(matches!(gz.geom_draw(false, 1.0, 0.0), MoveGeom::CircleWire { .. }));
        gz.draw_options = draw_flag::FILL_SELECT;
        assert!(matches!(gz.geom_draw(false, 1.0, 0.0), MoveGeom::CircleWire { .. }));
        assert!(matches!(gz.geom_draw(true, 1.0, 0.0), MoveGeom::CircleFill { .. }));
        gz.draw_style = MoveStyle::Cross2d;
        gz.draw_options = draw_flag::FILL;
        assert!(matches!(gz.geom_draw(false, 1.0, 0.0), MoveGeom::CrossLines { .. }));
    }

    #[test]
    fn modal_precise_snap_and_exit_cancel() {
        let mut gz = MoveGizmo3d::default();
        gz.use_snap = true;
        let (_, actions) = gz.invoke([10, 10], identity4(), Some([1.0, 0.0, 0.0]), true);
        assert_eq!(actions, vec![MoveAction::CreateSnapContext]);
        let (status, actions) = gz.modal(
            true,
            tweak_flag::PRECISE | tweak_flag::SNAP,
            [10.0, 0.0, 0.0],
            [20.0, 10.0],
            1.0,
            Some([5.0, 5.0, 5.0]),
        );
        assert_eq!(status, OperatorStatus::RunningModal);
        assert_eq!(gz.prop_co, [5.0, 5.0, 5.0]); // snap wins
        assert!(actions.iter().any(|a| matches!(a, MoveAction::SnapQuery { .. })));
        let actions = gz.exit(true, true);
        assert_eq!(gz.prop_co, [1.0, 0.0, 0.0]);
        assert!(actions.contains(&MoveAction::DestroySnapContext));
    }

    #[test]
    fn modal_ignores_non_mousemove_without_tweak_change() {
        let mut gz = MoveGizmo3d::default();
        gz.invoke([0, 0], identity4(), Some([0.0; 3]), true);
        let (_, actions) = gz.modal(false, 0, [1.0, 0.0, 0.0], [0.0; 2], 1.0, None);
        assert!(actions.is_empty());
        assert_eq!(gz.prop_co, [0.0; 3]);
    }

    #[test]
    fn test_select_and_delta_2d() {
        let mut gz = MoveGizmo3d::default();
        assert_eq!(gz.test_select(None), -1);
        assert_eq!(gz.test_select(Some([0.5, 0.0])), 0);
        assert_eq!(gz.test_select(Some([2.0, 0.0])), -1);
        gz.scale_final = 2.0;
        assert_eq!(gz.delta_2d([0.0, 0.0], [1.0, 3.0]), [2.0, 6.0, 0.0]);
        gz.draw_no_scale = true;
        assert_eq!(gz.delta_2d([0.0, 0.0], [1.0, 3.0]), [1.0, 3.0, 0.0]);
        gz.property_update(None);
        assert_eq!(gz.prop_co, [0.0; 3]);
    }
}
