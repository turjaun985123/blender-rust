//! VR Navigation preferences panel (`USERPREF_PT_vr_navigation`):
//! layout extracted as data, draw logic over stand-ins. Registering
//! with bpy and drawing through `bpy.types.Panel` layout objects is
//! the named omission.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/preferences.py";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: bpy Panel registration and layout drawing (layout rows are data)";

/// Panel class attributes, complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef {
    pub class_name: &'static str,
    pub base: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_label: &'static str,
}

pub const PANEL: PanelDef = PanelDef {
    class_name: "USERPREF_PT_vr_navigation",
    base: "Panel",
    bl_space_type: "PREFERENCES",
    bl_region_type: "WINDOW",
    bl_context: "navigation",
    bl_label: "VR Navigation",
};

/// `classes` tuple, in registration order.
pub const CLASSES: &[&str] = &["USERPREF_PT_vr_navigation"];

/// Imports: (module, names) in source order.
pub const IMPORTS: &[(&str, &[&str])] = &[("bpy", &[]), ("bpy.types", &["Panel"])];

/// Layout constants from `draw`: no horizontal margin when the region
/// is rather small; the centered column is 50 UI units wide.
pub const WIDE_THRESHOLD_UNITS: f64 = 350.0;
pub const COLUMN_UI_UNITS_X: f64 = 50.0;

/// `is_wide = width > (350 * ui_scale)`.
pub fn is_wide(region_width: f64, ui_scale: f64) -> bool {
    region_width > WIDE_THRESHOLD_UNITS * ui_scale
}

/// One row of the centered column: a property of
/// `context.preferences.inputs.xr_navigation` with its label text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropRow {
    pub property: &'static str,
    pub text: &'static str,
}

/// Rows drawn by `draw_centered`, in order. The turn row depends on
/// `snap_turn`: amount when snapping, speed otherwise.
pub fn centered_rows(snap_turn: bool) -> Vec<PropRow> {
    vec![
        PropRow { property: "vignette_intensity", text: "Vignette Intensity" },
        if snap_turn {
            PropRow { property: "turn_amount", text: "Turn Amount" }
        } else {
            PropRow { property: "turn_speed", text: "Turn Speed" }
        },
        PropRow { property: "snap_turn", text: "Snap Turn" },
        PropRow { property: "invert_rotation", text: "Invert Rotation" },
    ]
}

/// The full `draw` structure as data: property split on, decorate off
/// (no animation), optional empty label spacers centering the column
/// when wide.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawPlan {
    pub use_property_split: bool,
    pub use_property_decorate: bool,
    pub leading_spacer: bool,
    pub column_ui_units_x: f64,
    pub rows: Vec<PropRow>,
    pub trailing_spacer: bool,
}

pub fn draw_plan(region_width: f64, ui_scale: f64, snap_turn: bool) -> DrawPlan {
    let wide = is_wide(region_width, ui_scale);
    DrawPlan {
        use_property_split: true,
        use_property_decorate: false,
        leading_spacer: wide,
        column_ui_units_x: COLUMN_UI_UNITS_X,
        rows: centered_rows(snap_turn),
        trailing_spacer: wide,
    }
}

/// Registration order for `register`/`unregister` (same order both ways
/// in the source; it does not reverse on unregister).
pub fn register_order() -> &'static [&'static str] { CLASSES }
pub fn unregister_order() -> &'static [&'static str] { CLASSES }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_threshold_scales_with_ui() {
        assert!(!is_wide(350.0, 1.0));
        assert!(is_wide(351.0, 1.0));
        assert!(!is_wide(700.0, 2.0));
        assert!(is_wide(701.0, 2.0));
    }
    #[test]
    fn snap_turn_switches_turn_row() {
        assert_eq!(centered_rows(true)[1].property, "turn_amount");
        assert_eq!(centered_rows(false)[1].property, "turn_speed");
        assert_eq!(centered_rows(true).len(), 4);
    }
    #[test]
    fn narrow_plan_has_no_spacers() {
        let plan = draw_plan(300.0, 1.0, false);
        assert!(!plan.leading_spacer && !plan.trailing_spacer);
        assert!(plan.use_property_split && !plan.use_property_decorate);
        let wide = draw_plan(800.0, 1.0, true);
        assert!(wide.leading_spacer && wide.trailing_spacer);
    }
}
