//! Button 2D gizmo: circular backdrop with an icon or encoded shape,
//! used for on-screen tool buttons. Mirrors `button2d_gizmo.cc`: group
//! background plate, backdrop tessellation, lazy icon/shape init, draw
//! decision tree, pick test, screen bounds, RNA table. GPU/icon drawing
//! recorded as commands.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/button2d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 505;
pub const STATUS: &str =
    "written-partial: GPU batch/icon drawing and theme colour lookup recorded as commands/inputs";

/// `ED_GIZMO_BUTTON_SHOW_*`.
pub mod show_flag {
    pub const OUTLINE: i32 = 1 << 0;
    pub const BACKDROP: i32 = 1 << 1;
    pub const HELPLINE: i32 = 1 << 2;
}

/// Diameter reference for 3D-group bounds (`CIRCLE_RESOLUTION_3D`).
pub const CIRCLE_RESOLUTION_3D: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectI {
    pub xmin: i32,
    pub ymin: i32,
    pub xmax: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn is_empty(&self) -> bool {
        self.xmax <= self.xmin || self.ymax <= self.ymin
    }
    pub fn union(&mut self, other: &RectI) {
        self.xmin = self.xmin.min(other.xmin);
        self.ymin = self.ymin.min(other.ymin);
        self.xmax = self.xmax.max(other.xmax);
        self.ymax = self.ymax.max(other.ymax);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn pad(&mut self, x: f32, y: f32) {
        self.xmin -= x;
        self.xmax += x;
        self.ymin -= y;
        self.ymax += y;
    }
    pub fn translate(&mut self, x: f32, y: f32) {
        self.xmin += x;
        self.xmax += x;
        self.ymin += y;
        self.ymax += y;
    }
}

/// One gizmo's contribution to the group background calculation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupMember {
    pub hidden: bool,
    pub no_grouping: bool,
    pub bounds: Option<RectI>,
}

/// Draw command for the group background plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupBackground {
    pub rect: RectF,
    pub radius: f32,
    pub background_color: [f32; 4],
    pub outline_color: [f32; 4],
    pub outline_width: f32,
}

/// `ED_gizmo_button2d_group_background`: union of visible grouped gizmo
/// bounds, padded vertically by 20% of the radius, header theme colour
/// with minimum alphas 0.3 (fill) / 0.5 (outline).
pub fn group_background(
    members: &[GroupMember],
    area_min: [i32; 2],
    header_color: [f32; 4],
    pixel_size: f32,
) -> GroupBackground {
    let mut group_bounds = RectI {
        xmin: 0,
        ymin: 0,
        xmax: 0,
        ymax: 0,
    };
    for member in members {
        if member.hidden || member.no_grouping {
            continue;
        }
        let Some(bounds) = member.bounds else {
            continue;
        };
        if group_bounds.is_empty() {
            group_bounds = bounds;
        } else {
            group_bounds.union(&bounds);
        }
    }
    let mut rect = RectF {
        xmin: group_bounds.xmin as f32,
        ymin: group_bounds.ymin as f32,
        xmax: group_bounds.xmax as f32,
        ymax: group_bounds.ymax as f32,
    };
    let rad = rect.size_x() / 2.0;
    rect.translate(-area_min[0] as f32, -area_min[1] as f32);
    let mut background = header_color;
    background[3] = background[3].max(0.3);
    let mut outline = background;
    outline[3] = outline[3].max(0.5);
    rect.pad(0.0, rad * 0.2);
    GroupBackground {
        rect,
        radius: rad,
        background_color: background,
        outline_color: outline,
        outline_width: pixel_size,
    }
}

/// Backdrop tessellation: segment count from a 0.25px max chord error,
/// clamped to [8, 1000].
pub fn backdrop_segments(screen_scale: f32) -> i32 {
    let max_pixel_error = 0.25f32;
    let arg = (1.0 - max_pixel_error / screen_scale).clamp(-1.0, 1.0);
    let n = (std::f32::consts::PI / arg.acos()).ceil() as i32;
    n.clamp(8, 1000)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonDraw {
    /// Helpline from final origin to no-offset origin.
    HelpLine { from: [f32; 3], to: [f32; 3], line_width: f32 },
    BackdropFill { segments: i32, color: [f32; 4] },
    BackdropWire { segments: i32, color: [f32; 4], line_width: f32 },
    /// Encoded shape fill batch (index 0) / wire batch (index 1).
    ShapeBatch { index: usize, color: [f32; 4], line_width: f32 },
    Icon {
        icon: i32,
        pos: [f32; 2],
        alpha: f32,
        highlighted: bool,
    },
    SelectLoadId(i32),
    AppendGizmoType(&'static str),
    /// `GPU_batch_tris/wire_from_poly_2d_encoded` for the shape string.
    BuildShapeBatches { encoded_len: usize },
    /// `ui::icon_ensure_deferred` for an icon_value.
    EnsureIconDeferred(i32),
}

/// What the RNA properties say on first draw (lazy init inputs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonInitProps {
    pub icon: Option<i32>,
    pub icon_value: Option<i32>,
    pub shape_len: Option<usize>,
}

/// `ButtonGizmo2D` plus RNA-backed settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ButtonGizmo2d {
    pub is_init: bool,
    pub icon: i32,
    /// Shape batches present: [fill, wire].
    pub shape_batch: [bool; 2],
    pub draw_options: i32,
    pub show_drag: bool,
    pub backdrop_fill_alpha: f32,
    pub line_width: f32,
    pub scale_final: f32,
    pub matrix_basis_origin: [f32; 3],
}

impl Default for ButtonGizmo2d {
    fn default() -> Self {
        Self {
            is_init: false,
            icon: -1,
            shape_batch: [false, false],
            draw_options: 0,
            show_drag: true,
            backdrop_fill_alpha: 1.0,
            line_width: 1.0,
            scale_final: 1.0,
            matrix_basis_origin: [0.0; 3],
        }
    }
}

fn srgb_to_grayscale(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

impl ButtonGizmo2d {
    /// Lazy first-draw init: `icon` wins over `icon_value`, which wins
    /// over an encoded `shape` string.
    pub fn ensure_init(&mut self, props: &ButtonInitProps) -> Vec<ButtonDraw> {
        let mut actions = Vec::new();
        if self.is_init {
            return actions;
        }
        self.is_init = true;
        self.icon = -1;
        if let Some(icon) = props.icon {
            self.icon = icon;
        } else if let Some(icon_value) = props.icon_value {
            self.icon = icon_value;
            actions.push(ButtonDraw::EnsureIconDeferred(icon_value));
        } else if let Some(len) = props.shape_len {
            if len > 0 {
                self.shape_batch = [true, true];
                actions.push(ButtonDraw::BuildShapeBatches { encoded_len: len });
            }
        }
        actions
    }

    /// `button2d_geom_draw_backdrop` decision tree.
    pub fn backdrop(
        &self,
        color: [f32; 4],
        fill_alpha: f32,
        select: bool,
        screen_scale: f32,
        pixel_size: f32,
        select_bias: f32,
    ) -> Vec<ButtonDraw> {
        let segments = backdrop_segments(screen_scale);
        let line_width = self.line_width * pixel_size + select_bias;
        let mut out = Vec::new();
        if color[3] == 1.0 && fill_alpha == 1.0 && !select {
            out.push(ButtonDraw::BackdropFill { segments, color });
            out.push(ButtonDraw::BackdropWire {
                segments,
                color,
                line_width,
            });
        } else {
            if fill_alpha != 0.0 || select {
                let mut fill = color;
                fill[3] = fill_alpha * color[3];
                out.push(ButtonDraw::BackdropFill {
                    segments,
                    color: fill,
                });
            }
            if fill_alpha != 1.0 && !select {
                out.push(ButtonDraw::BackdropWire {
                    segments,
                    color,
                    line_width,
                });
            }
        }
        out
    }

    /// `button2d_draw_intern`. `matrix_final_origin` /
    /// `matrix_final_no_offset_origin` feed the helpline; `screen_scale`
    /// is 200 for 3D groups, matrix scale otherwise (host-computed).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_intern(
        &mut self,
        props: &ButtonInitProps,
        color: [f32; 4],
        select: bool,
        highlight: bool,
        is_3d_group: bool,
        matrix_final_origin: [f32; 3],
        matrix_final_no_offset_origin: [f32; 3],
        screen_scale: f32,
        pixel_size: f32,
        select_bias: f32,
        ui_scale: f32,
        icon_size: [f32; 2],
    ) -> Vec<ButtonDraw> {
        let mut out = self.ensure_init(props);
        if !select && self.draw_options & show_flag::HELPLINE != 0 {
            out.push(ButtonDraw::HelpLine {
                from: matrix_final_origin,
                to: matrix_final_no_offset_origin,
                line_width: self.line_width * pixel_size + select_bias,
            });
        }
        if select {
            debug_assert!(is_3d_group);
            out.extend(self.backdrop(color, 1.0, true, screen_scale, pixel_size, select_bias));
            return out;
        }
        if self.draw_options & show_flag::BACKDROP != 0 {
            out.extend(self.backdrop(
                color,
                self.backdrop_fill_alpha,
                false,
                screen_scale,
                pixel_size,
                select_bias,
            ));
        }
        if self.shape_batch[0] {
            let mut batch_color = color;
            for index in 0..2 {
                if !self.shape_batch[index] {
                    break;
                }
                let draw_color = if self.draw_options & show_flag::BACKDROP != 0 {
                    // Contrasting shape over the backdrop.
                    let v = if srgb_to_grayscale(batch_color) < 0.2 {
                        1.0
                    } else {
                        0.0
                    };
                    [v, v, v, batch_color[3]]
                } else {
                    batch_color
                };
                out.push(ButtonDraw::ShapeBatch {
                    index,
                    color: draw_color,
                    line_width: self.line_width * pixel_size,
                });
                if self.draw_options & show_flag::OUTLINE != 0 {
                    for c in &mut batch_color[..3] {
                        *c = 1.0 - *c;
                    }
                }
            }
        } else if self.icon != -1 {
            let pos = if is_3d_group {
                [1.0, 1.0]
            } else {
                [
                    self.matrix_basis_origin[0] - icon_size[0] / 2.0 * ui_scale,
                    self.matrix_basis_origin[1] - icon_size[1] / 2.0 * ui_scale,
                ]
            };
            out.push(ButtonDraw::Icon {
                icon: self.icon,
                pos,
                alpha: if highlight { 1.0 } else { 0.6 },
                highlighted: highlight,
            });
        }
        out
    }

    pub fn draw_select(&mut self, select_id: i32) -> Vec<ButtonDraw> {
        vec![ButtonDraw::SelectLoadId(select_id)]
    }

    /// `gizmo_button2d_test_select`: mouse in unit circle around origin.
    pub fn test_select(&self, mval: [i32; 2]) -> i32 {
        let local = [
            (mval[0] as f32 - self.matrix_basis_origin[0]) / self.scale_final,
            (mval[1] as f32 - self.matrix_basis_origin[1]) / self.scale_final,
        ];
        if local[0] * local[0] + local[1] * local[1] < 1.0 {
            0
        } else {
            -1
        }
    }

    pub fn cursor_get(&self) -> &'static str {
        if self.show_drag {
            "WM_CURSOR_NSEW_SCROLL"
        } else {
            "WM_CURSOR_DEFAULT"
        }
    }

    /// `gizmo_button2d_bounds`. For 3D groups `projected` is the final
    /// origin in region space and `pixel_factor` the no-offset/final
    /// pixel-size ratio; for 2D groups radius is the matrix scale and
    /// `projected` the final origin.
    pub fn bounds(
        &self,
        is_3d_group: bool,
        projected: Option<[f32; 3]>,
        pixel_factor: f32,
        matrix_scale: f32,
        area_min: [i32; 2],
        ui_scale: f32,
    ) -> Option<RectI> {
        let mut rad = CIRCLE_RESOLUTION_3D * ui_scale / 2.0;
        let co = if is_3d_group {
            let co = projected?;
            if pixel_factor > 0.0 {
                rad *= pixel_factor;
            }
            co
        } else {
            rad = matrix_scale;
            projected?
        };
        Some(RectI {
            xmin: (co[0] + area_min[0] as f32 - rad) as i32,
            ymin: (co[1] + area_min[1] as f32 - rad) as i32,
            xmax: (co[0] + area_min[0] as f32 + rad) as i32,
            ymax: (co[1] + area_min[1] as f32 + rad) as i32,
        })
    }

    /// `gizmo_button2d_free`: discard shape batches.
    pub fn free(&mut self) {
        self.shape_batch = [false, false];
    }
}

/// RNA table of `GIZMO_GT_button_2d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp { name: "draw_options", label: "Draw Options", kind: "enum_flag", default_f32: 0.0 },
    RnaProp { name: "icon", label: "", kind: "enum_icon_items", default_f32: 0.0 },
    RnaProp { name: "icon_value", label: "", kind: "int_unsigned", default_f32: 0.0 },
    RnaProp { name: "shape", label: "", kind: "string_bytestring", default_f32: 0.0 },
    RnaProp { name: "show_drag", label: "Show Drag", kind: "bool", default_f32: 1.0 },
    RnaProp {
        name: "backdrop_fill_alpha",
        label: "When below 1.0, draw the interior with a reduced alpha compared to the outline",
        kind: "float",
        default_f32: 1.0,
    },
];

pub const DRAW_OPTION_ITEMS: &[(i32, &str, &str)] = &[
    (show_flag::OUTLINE, "OUTLINE", "Outline"),
    (show_flag::BACKDROP, "BACKDROP", "Backdrop"),
    (show_flag::HELPLINE, "HELPLINE", "Help Line"),
];

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_button_2d";
pub const CALLBACKS: &[&str] = &[
    "draw",
    "draw_select",
    "test_select",
    "cursor_get",
    "screen_bounds_get",
    "free",
];

pub fn ed_gizmotypes_button_2d() -> Vec<ButtonDraw> {
    vec![ButtonDraw::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_background_union_and_alphas() {
        let members = [
            GroupMember {
                hidden: false,
                no_grouping: false,
                bounds: Some(RectI { xmin: 10, ymin: 10, xmax: 50, ymax: 50 }),
            },
            GroupMember {
                hidden: true,
                no_grouping: false,
                bounds: Some(RectI { xmin: 0, ymin: 0, xmax: 500, ymax: 500 }),
            },
            GroupMember {
                hidden: false,
                no_grouping: false,
                bounds: Some(RectI { xmin: 50, ymin: 10, xmax: 90, ymax: 50 }),
            },
        ];
        let bg = group_background(&members, [10, 10], [0.2, 0.2, 0.2, 0.1], 1.0);
        assert_eq!(bg.radius, 40.0);
        assert_eq!(bg.background_color[3], 0.3);
        assert_eq!(bg.outline_color[3], 0.5);
        assert_eq!(bg.rect.ymin, -8.0); // padded by rad * 0.2
    }

    #[test]
    fn backdrop_segments_clamped() {
        assert_eq!(backdrop_segments(1.0), 8);
        assert!(backdrop_segments(200.0) > 8);
        assert_eq!(backdrop_segments(1.0e9), 1000);
    }

    #[test]
    fn init_priority_and_pick() {
        let mut gz = ButtonGizmo2d::default();
        let props = ButtonInitProps {
            icon: None,
            icon_value: Some(42),
            shape_len: Some(10),
        };
        let actions = gz.ensure_init(&props);
        assert_eq!(gz.icon, 42);
        assert_eq!(actions, vec![ButtonDraw::EnsureIconDeferred(42)]);
        gz.matrix_basis_origin = [100.0, 100.0, 0.0];
        gz.scale_final = 20.0;
        assert_eq!(gz.test_select([110, 100]), 0);
        assert_eq!(gz.test_select([130, 100]), -1);
        assert_eq!(gz.cursor_get(), "WM_CURSOR_NSEW_SCROLL");
    }

    #[test]
    fn backdrop_alpha_branches() {
        let gz = ButtonGizmo2d::default();
        // Opaque: fill + wire.
        assert_eq!(gz.backdrop([1.0; 4], 1.0, false, 200.0, 1.0, 0.0).len(), 2);
        // Zero fill alpha, not select: wire only.
        let cmds = gz.backdrop([1.0, 1.0, 1.0, 0.5], 0.0, false, 200.0, 1.0, 0.0);
        assert!(matches!(cmds[0], ButtonDraw::BackdropWire { .. }));
        // Select always fills.
        let cmds = gz.backdrop([1.0, 1.0, 1.0, 0.5], 0.0, true, 200.0, 1.0, 0.0);
        assert!(matches!(cmds[0], ButtonDraw::BackdropFill { .. }));
    }

    #[test]
    fn bounds_2d_and_3d() {
        let gz = ButtonGizmo2d::default();
        let b = gz
            .bounds(false, Some([100.0, 100.0, 0.0]), 0.0, 20.0, [0, 0], 1.0)
            .unwrap();
        assert_eq!((b.xmin, b.xmax), (80, 120));
        assert!(gz.bounds(true, None, 1.0, 0.0, [0, 0], 1.0).is_none());
    }
}
