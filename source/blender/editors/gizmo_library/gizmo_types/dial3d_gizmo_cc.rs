//! Dial 3D gizmo: rotation ring around local Z bound to a float `offset`
//! angle property, with ghost-arc feedback while dragging. Mirrors
//! `dial3d_gizmo.cc`: angle unwrapping across the +/-PI seam, snap and
//! precision tweaks, click value, clip-plane and fill draw options.
//! GPU submission and plane projection recorded as commands/inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/dial3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 728;
pub const STATUS: &str =
    "written-partial: GPU arc/clip-plane submission and view3d plane projection recorded as commands/inputs";

pub const DIAL_WIDTH: f32 = 1.0;
/// Bias for the clip plane; negative would clip more.
pub const DIAL_CLIP_BIAS: f32 = 0.02;

/// `ED_GIZMO_DIAL_DRAW_FLAG_*`.
pub mod draw_flag {
    pub const CLIP: i32 = 1 << 0;
    pub const FILL: i32 = 1 << 1;
    pub const FILL_SELECT: i32 = 1 << 2;
    pub const ANGLE_MIRROR: i32 = 1 << 3;
    pub const ANGLE_START_Y: i32 = 1 << 4;
    pub const ANGLE_VALUE: i32 = 1 << 5;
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
pub enum DialAction {
    SetTargetProperty(f32),
    AutokeyTargetProperty,
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
}

/// Draw commands from `dial_geom_draw` / ghost-arc helpers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialDraw {
    /// Ring outline (or filled annulus when `filled`).
    Ring {
        filled: bool,
        inner_factor: f32,
        partial_angle: f32,
        line_width: f32,
        clip_plane: Option<[f32; 4]>,
    },
    /// Ghost arc showing the dragged angle, grey-blue at 0.2 alpha.
    GhostArc {
        angle_ofs: f32,
        angle_delta: f32,
        inner_factor: f32,
        color: [f32; 4],
    },
    /// Helpline at `angle`, from centre to the ring.
    HelpLine { angle: f32, line_width: f32 },
    /// Incremental snap ticks every `increment` radians.
    IncrementalTicks {
        increment: f32,
        angle_ofs: f32,
        angle_delta: f32,
    },
}

/// `DialInteraction`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialInteraction {
    pub init_mval: [f32; 2],
    pub init_prop_angle: f32,
    pub prev_tweak_flag: i32,
    /// Last raw delta, for seam-crossing detection.
    pub prev_angle: f32,
    pub rotations: i32,
    pub has_drag: bool,
    pub angle_increment: f32,
    pub output_angle_ofs: f32,
    pub output_angle_delta: f32,
}

impl Default for DialInteraction {
    fn default() -> Self {
        Self {
            init_mval: [0.0; 2],
            init_prop_angle: 0.0,
            prev_tweak_flag: 0,
            prev_angle: 0.0,
            rotations: 0,
            has_drag: false,
            angle_increment: 0.0,
            output_angle_ofs: 0.0,
            output_angle_delta: 0.0,
        }
    }
}

/// `Dial3dParams` for the draw utility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dial3dParams {
    pub draw_options: i32,
    pub angle_ofs: f32,
    pub angle_delta: f32,
    pub angle_increment: f32,
    pub arc_partial_angle: f32,
    pub arc_inner_factor: f32,
    pub clip_plane: Option<[f32; 4]>,
}

/// Dial gizmo instance: base gizmo plus RNA-backed settings.
#[derive(Clone, Debug, PartialEq)]
pub struct DialGizmo3d {
    pub draw_options: i32,
    pub wrap_angle: bool,
    pub arc_inner_factor: f32,
    pub arc_partial_angle: f32,
    pub incremental_angle: f32,
    pub click_value: Option<f32>,
    pub line_width: f32,
    /// Local Z axis (setup resets it to +Z).
    pub axis_z: [f32; 3],
    pub highlight: bool,
    pub modal_state: bool,
    pub draw_value: bool,
    pub has_custom_modal: bool,
    pub interaction: Option<DialInteraction>,
}

impl Default for DialGizmo3d {
    fn default() -> Self {
        Self {
            draw_options: 0,
            wrap_angle: true,
            arc_inner_factor: 0.0,
            arc_partial_angle: 0.0,
            incremental_angle: std::f32::consts::FRAC_PI_4,
            click_value: None,
            line_width: 1.0,
            axis_z: [0.0, 0.0, 1.0],
            highlight: false,
            modal_state: false,
            draw_value: false,
            has_custom_modal: false,
            interaction: None,
        }
    }
}

/// Wrap to (-PI, PI], like `angle_wrap_rad`.
pub fn angle_wrap_rad(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut a = angle % tau;
    if a <= -std::f32::consts::PI {
        a += tau;
    } else if a > std::f32::consts::PI {
        a -= tau;
    }
    a
}

/// Signed angle from `a` to `b` around `axis`, like
/// `angle_signed_on_axis_v3v3_v3`.
pub fn angle_signed_on_axis(a: [f32; 3], b: [f32; 3], axis: [f32; 3]) -> f32 {
    let cross = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let sin = cross[0] * axis[0] + cross[1] * axis[1] + cross[2] * axis[2];
    let cos = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    sin.atan2(cos)
}

impl DialGizmo3d {
    /// `gizmo_dial_setup`.
    pub fn setup(&mut self) {
        self.axis_z = [0.0, 0.0, 1.0];
    }

    /// `gizmo_dial_invoke`: a custom modal operator takes over entirely.
    pub fn invoke(
        &mut self,
        mval: [i32; 2],
        target_value: Option<f32>,
    ) -> OperatorStatus {
        if self.has_custom_modal {
            return OperatorStatus::RunningModal;
        }
        self.interaction = Some(DialInteraction {
            init_mval: [mval[0] as f32, mval[1] as f32],
            init_prop_angle: target_value.unwrap_or(0.0),
            ..DialInteraction::default()
        });
        OperatorStatus::RunningModal
    }

    /// `dial_ghostarc_get_angles` core: given the outer reference point,
    /// initial and current mouse points projected onto the dial plane
    /// (all relative to the gizmo origin), and the Y axis for
    /// ANGLE_START_Y, returns (start, delta) with rotation counting.
    pub fn ghostarc_angles(
        &mut self,
        proj_outer_rel: [f32; 3],
        proj_init_rel: [f32; 3],
        proj_new_rel: [f32; 3],
        axis_y: [f32; 3],
    ) -> (f32, f32) {
        let axis = self.axis_z;
        let init_ref = if self.draw_options & draw_flag::ANGLE_START_Y != 0 {
            axis_y
        } else {
            proj_init_rel
        };
        let start = angle_wrap_rad(angle_signed_on_axis(proj_outer_rel, init_ref, axis));
        let delta = angle_wrap_rad(angle_signed_on_axis(proj_init_rel, proj_new_rel, axis));

        let Some(inter) = self.interaction.as_mut() else {
            return (start, delta);
        };
        // Sign change past PI/2 means the drag crossed the +/-PI seam.
        if delta * inter.prev_angle < 0.0
            && inter.prev_angle.abs() > std::f32::consts::FRAC_PI_2
        {
            if inter.prev_angle < 0.0 {
                inter.rotations -= 1;
            } else {
                inter.rotations += 1;
            }
        }
        inter.prev_angle = delta;
        let delta_final =
            delta as f64 + std::f64::consts::TAU * inter.rotations as f64;
        let out = if self.wrap_angle {
            delta_final % std::f64::consts::TAU
        } else {
            delta_final
        };
        (start, out as f32)
    }

    /// `gizmo_dial_modal` after angle extraction.
    pub fn modal(
        &mut self,
        is_mousemove: bool,
        tweak: i32,
        angle_ofs: f32,
        mut angle_delta: f32,
        has_target_property: bool,
    ) -> (OperatorStatus, Vec<DialAction>) {
        let Some(inter) = self.interaction.as_mut() else {
            return (OperatorStatus::Cancelled, Vec::new());
        };
        if !is_mousemove && inter.prev_tweak_flag == tweak {
            return (OperatorStatus::RunningModal, Vec::new());
        }
        let mut angle_increment = 0.0;
        if tweak & tweak_flag::SNAP != 0 {
            angle_increment = self.incremental_angle;
            if angle_increment != 0.0 {
                angle_delta =
                    (angle_delta as f64 / angle_increment as f64).round() as f32
                        * angle_increment;
            }
        }
        if tweak & tweak_flag::PRECISE != 0 {
            angle_increment *= 0.2;
            angle_delta *= 0.2;
        }
        if angle_delta != 0.0 {
            inter.has_drag = true;
        }
        inter.angle_increment = angle_increment;
        inter.output_angle_delta = angle_delta;
        inter.output_angle_ofs = angle_ofs;
        inter.prev_tweak_flag = tweak;

        let mut actions = Vec::new();
        if has_target_property {
            actions.push(DialAction::SetTargetProperty(
                inter.init_prop_angle + angle_delta,
            ));
        }
        (OperatorStatus::RunningModal, actions)
    }

    /// `gizmo_dial_exit`: cancel restores the initial angle; a click
    /// without drag applies `click_value` when set; confirm autokeys.
    pub fn exit(
        &mut self,
        cancel: bool,
        has_target_property: bool,
    ) -> Vec<DialAction> {
        let mut actions = Vec::new();
        if let Some(inter) = self.interaction.take() {
            let reset = if cancel {
                has_target_property.then_some(inter.init_prop_angle)
            } else if !inter.has_drag {
                self.click_value.filter(|_| has_target_property)
            } else {
                None
            };
            if let Some(value) = reset {
                actions.push(DialAction::SetTargetProperty(value));
            }
        }
        if !cancel && has_target_property {
            actions.push(DialAction::AutokeyTargetProperty);
        }
        actions
    }

    fn ring_filled(&self, select: bool) -> bool {
        let bits = if select {
            draw_flag::FILL | draw_flag::FILL_SELECT
        } else {
            draw_flag::FILL
        };
        self.draw_options & bits != 0
    }

    /// Clip plane is used only when not modal (select pass always clips
    /// when the flag is set).
    pub fn use_clip_plane(&self, select: bool) -> bool {
        if select {
            self.draw_options & draw_flag::CLIP != 0
        } else {
            !self.modal_state && self.draw_options & draw_flag::CLIP != 0
        }
    }

    /// `dial_3d_draw_util`: ghost arc + helplines (mirrored on request),
    /// incremental ticks, then the ring itself.
    pub fn draw_util(
        &self,
        params: &Dial3dParams,
        select: bool,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<DialDraw> {
        let mut out = Vec::new();
        if params.draw_options & draw_flag::ANGLE_VALUE != 0 {
            out.extend(self.ghostarc_with_helplines(
                params.angle_ofs,
                params.angle_delta,
                params.arc_inner_factor,
                params.draw_options,
            ));
            if params.draw_options & draw_flag::ANGLE_MIRROR != 0 {
                out.extend(self.ghostarc_with_helplines(
                    params.angle_ofs + std::f32::consts::PI,
                    params.angle_delta,
                    params.arc_inner_factor,
                    params.draw_options,
                ));
            }
        }
        if params.angle_increment != 0.0 {
            out.push(DialDraw::IncrementalTicks {
                increment: params.angle_increment,
                angle_ofs: params.angle_ofs,
                angle_delta: params.angle_delta,
            });
        }
        out.push(DialDraw::Ring {
            filled: self.ring_filled(select),
            inner_factor: params.arc_inner_factor,
            partial_angle: params.arc_partial_angle,
            line_width: self.line_width * pixel_size + select_bias,
            clip_plane: if self.use_clip_plane(select) {
                params.clip_plane
            } else {
                None
            },
        });
        out
    }

    fn ghostarc_with_helplines(
        &self,
        angle_ofs: f32,
        angle_delta: f32,
        inner_factor: f32,
        draw_options: i32,
    ) -> Vec<DialDraw> {
        let end_width = if draw_options & draw_flag::ANGLE_VALUE != 0 {
            3.0
        } else {
            1.0
        };
        vec![
            DialDraw::GhostArc {
                angle_ofs,
                angle_delta,
                inner_factor,
                color: [0.8, 0.8, 0.8, 0.2],
            },
            DialDraw::HelpLine {
                angle: angle_ofs,
                line_width: 1.0,
            },
            DialDraw::HelpLine {
                angle: angle_ofs + angle_delta,
                line_width: end_width,
            },
        ]
    }

    /// `dial_draw_intern` parameter assembly: angle value only shows
    /// while the gizmo draws its value; modal state supplies the angles.
    pub fn draw_params(&self, clip_plane: Option<[f32; 4]>) -> Dial3dParams {
        let mut draw_options = self.draw_options;
        if !(draw_options & draw_flag::ANGLE_VALUE != 0 && self.draw_value) {
            draw_options &= !draw_flag::ANGLE_VALUE;
        }
        let (angle_ofs, angle_delta, angle_increment) = match &self.interaction {
            Some(inter) if self.modal_state => (
                inter.output_angle_ofs,
                inter.output_angle_delta,
                inter.angle_increment,
            ),
            _ => (0.0, 0.0, 0.0),
        };
        Dial3dParams {
            draw_options,
            angle_ofs,
            angle_delta,
            angle_increment,
            arc_partial_angle: self.arc_partial_angle,
            arc_inner_factor: self.arc_inner_factor,
            clip_plane,
        }
    }
}

/// RNA table of `GIZMO_GT_dial_3d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
    pub range: (f32, f32),
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp {
        name: "draw_options",
        label: "Draw Options",
        kind: "enum_flag",
        default_f32: 0.0,
        range: (0.0, 0.0),
    },
    RnaProp {
        name: "wrap_angle",
        label: "Wrap Angle",
        kind: "bool",
        default_f32: 1.0,
        range: (0.0, 1.0),
    },
    RnaProp {
        name: "arc_inner_factor",
        label: "Arc Inner Factor",
        kind: "float_factor",
        default_f32: 0.0,
        range: (0.0, 1.0),
    },
    RnaProp {
        name: "arc_partial_angle",
        label: "Show Partial Dial",
        kind: "float_factor",
        default_f32: 0.0,
        range: (0.0, std::f32::consts::TAU),
    },
    RnaProp {
        name: "incremental_angle",
        label: "Incremental Angle",
        kind: "float_factor",
        default_f32: std::f32::consts::FRAC_PI_4,
        range: (0.0, std::f32::consts::TAU),
    },
    RnaProp {
        name: "click_value",
        label: "Click Value",
        kind: "float",
        default_f32: 0.0,
        range: (-f32::MAX, f32::MAX),
    },
];

pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] = &[
    (draw_flag::CLIP, "CLIP", "Clipped"),
    (draw_flag::FILL, "FILL", "Filled"),
    (draw_flag::FILL_SELECT, "FILL_SELECT", "Use fill for selection test"),
    (draw_flag::ANGLE_MIRROR, "ANGLE_MIRROR", "Angle Mirror"),
    (draw_flag::ANGLE_START_Y, "ANGLE_START_Y", "Angle Start Y"),
    (draw_flag::ANGLE_VALUE, "ANGLE_VALUE", "Show Angle Value"),
];
/// Target property: `offset`, float, length 1.
pub const TARGET_PROPERTY: (&str, &str, usize) = ("offset", "float", 1);

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_dial_3d";
pub const CALLBACKS: &[&str] = &["draw", "draw_select", "setup", "invoke", "modal", "exit"];

pub fn ed_gizmotypes_dial_3d() -> Vec<DialAction> {
    vec![DialAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(angle: f32) -> [f32; 3] {
        [angle.cos(), angle.sin(), 0.0]
    }

    #[test]
    fn wrap_and_signed_angle() {
        assert!((angle_wrap_rad(3.0 * std::f32::consts::PI) - std::f32::consts::PI).abs() < 1e-6);
        let a = angle_signed_on_axis(pt(0.0), pt(std::f32::consts::FRAC_PI_2), [0.0, 0.0, 1.0]);
        assert!((a - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn rotations_counted_across_seam() {
        let mut gz = DialGizmo3d::default();
        gz.wrap_angle = false;
        gz.invoke([0, 0], Some(0.0));
        // Drag from angle 0 to just past PI, then across the seam.
        let (_, d1) = gz.ghostarc_angles(pt(0.0), pt(0.0), pt(3.0), [0.0, 1.0, 0.0]);
        assert!((d1 - 3.0).abs() < 1e-5);
        let (_, d2) = gz.ghostarc_angles(pt(0.0), pt(0.0), pt(-3.0), [0.0, 1.0, 0.0]);
        // One full turn added: -3 + 2PI.
        assert!((d2 - (std::f32::consts::TAU - 3.0)).abs() < 1e-5);
    }

    #[test]
    fn modal_snap_precise_and_click_value() {
        let mut gz = DialGizmo3d::default();
        gz.incremental_angle = 0.5;
        gz.click_value = Some(1.25);
        gz.invoke([0, 0], Some(2.0));
        // Click without drag: exit applies click value.
        let actions = gz.exit(false, true);
        assert_eq!(actions[0], DialAction::SetTargetProperty(1.25));

        gz.invoke([0, 0], Some(2.0));
        let (_, actions) = gz.modal(true, tweak_flag::SNAP, 0.0, 0.8, true);
        assert_eq!(actions[0], DialAction::SetTargetProperty(3.0)); // 2 + 1.0 snapped
        let actions = gz.exit(false, true);
        assert_eq!(actions, vec![DialAction::AutokeyTargetProperty]);
    }

    #[test]
    fn cancel_restores_and_custom_modal_skips_interaction() {
        let mut gz = DialGizmo3d::default();
        gz.has_custom_modal = true;
        gz.invoke([0, 0], Some(1.0));
        assert!(gz.interaction.is_none());
        gz.has_custom_modal = false;
        gz.invoke([0, 0], Some(1.0));
        gz.modal(true, 0, 0.0, 0.5, true);
        let actions = gz.exit(true, true);
        assert_eq!(actions, vec![DialAction::SetTargetProperty(1.0)]);
    }

    #[test]
    fn draw_util_mirror_and_clip() {
        let mut gz = DialGizmo3d::default();
        gz.draw_options =
            draw_flag::ANGLE_VALUE | draw_flag::ANGLE_MIRROR | draw_flag::CLIP;
        gz.draw_value = true;
        let params = gz.draw_params(Some([0.0, 0.0, 1.0, DIAL_CLIP_BIAS]));
        let cmds = gz.draw_util(&params, false, 1.0, 0.0);
        // Two ghost arcs (mirrored) + helplines + ring.
        assert_eq!(
            cmds.iter()
                .filter(|c| matches!(c, DialDraw::GhostArc { .. }))
                .count(),
            2
        );
        assert!(matches!(
            cmds.last(),
            Some(DialDraw::Ring {
                clip_plane: Some(_),
                ..
            })
        ));
        gz.modal_state = true;
        assert!(!gz.use_clip_plane(false));
        assert!(gz.use_clip_plane(true));
    }
}
