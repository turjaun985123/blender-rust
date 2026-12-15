//! Operator/macro/keymap registration for the curve & font editors
//! (`ED_operatortypes_curve`, `ED_operatormacros_curve`,
//! `ED_keymap_curve`). Registration order preserved exactly; the
//! window manager consumes these tables as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/curve_ops.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

/// Operator definition functions appended, in original order (font text,
/// selection/clipboard, cursor/delete, style/spacing, file/textbox,
/// then curve hide/separate/settings/primitives/smoothing/selection/
/// construction/texture-space).
pub const OPERATOR_TYPES: &[&str] = &[
    "FONT_OT_text_insert",
    "FONT_OT_line_break",
    "FONT_OT_case_toggle",
    "FONT_OT_case_set",
    "FONT_OT_style_toggle",
    "FONT_OT_style_set",
    "FONT_OT_select_all",
    "FONT_OT_text_copy",
    "FONT_OT_text_cut",
    "FONT_OT_text_paste",
    "FONT_OT_text_paste_from_file",
    "FONT_OT_text_insert_unicode",
    "FONT_OT_selection_set",
    "FONT_OT_select_word",
    "FONT_OT_move",
    "FONT_OT_move_select",
    "FONT_OT_delete",
    "FONT_OT_change_character",
    "FONT_OT_change_spacing",
    "FONT_OT_open",
    "FONT_OT_unlink",
    "FONT_OT_textbox_add",
    "FONT_OT_textbox_remove",
    "CURVE_OT_hide",
    "CURVE_OT_reveal",
    "CURVE_OT_separate",
    "CURVE_OT_split",
    "CURVE_OT_duplicate",
    "CURVE_OT_delete",
    "CURVE_OT_dissolve_verts",
    "CURVE_OT_spline_type_set",
    "CURVE_OT_radius_set",
    "CURVE_OT_spline_weight_set",
    "CURVE_OT_handle_type_set",
    "CURVE_OT_normals_make_consistent",
    "CURVE_OT_decimate",
    "CURVE_OT_shade_smooth",
    "CURVE_OT_shade_flat",
    "CURVE_OT_tilt_clear",
    "CURVE_OT_primitive_bezier_curve_add",
    "CURVE_OT_primitive_bezier_circle_add",
    "CURVE_OT_primitive_nurbs_curve_add",
    "CURVE_OT_primitive_nurbs_circle_add",
    "CURVE_OT_primitive_nurbs_path_add",
    "SURFACE_OT_primitive_nurbs_surface_curve_add",
    "SURFACE_OT_primitive_nurbs_surface_circle_add",
    "SURFACE_OT_primitive_nurbs_surface_surface_add",
    "SURFACE_OT_primitive_nurbs_surface_cylinder_add",
    "SURFACE_OT_primitive_nurbs_surface_sphere_add",
    "SURFACE_OT_primitive_nurbs_surface_torus_add",
    "CURVE_OT_smooth",
    "CURVE_OT_smooth_weight",
    "CURVE_OT_smooth_radius",
    "CURVE_OT_smooth_tilt",
    "CURVE_OT_de_select_first",
    "CURVE_OT_de_select_last",
    "CURVE_OT_select_all",
    "CURVE_OT_select_linked",
    "CURVE_OT_select_linked_pick",
    "CURVE_OT_select_row",
    "CURVE_OT_select_next",
    "CURVE_OT_select_previous",
    "CURVE_OT_select_more",
    "CURVE_OT_select_less",
    "CURVE_OT_select_random",
    "CURVE_OT_select_nth",
    "CURVE_OT_select_similar",
    "CURVE_OT_shortest_path_pick",
    "CURVE_OT_switch_direction",
    "CURVE_OT_subdivide",
    "CURVE_OT_make_segment",
    "CURVE_OT_spin",
    "CURVE_OT_vertex_add",
    "CURVE_OT_draw",
    "CURVE_OT_pen",
    "CURVE_OT_extrude",
    "CURVE_OT_cyclic_toggle",
    "CURVE_OT_match_texture_space",
];

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
}

/// One macro step, with RNA boolean properties preset on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroStep {
    pub idname: &'static str,
    pub bool_properties: &'static [(&'static str, bool)],
}
/// Translate step shared by both macros: proportional edit/mirror off.
pub const TRANSLATE_STEP: MacroStep = MacroStep {
    idname: "TRANSFORM_OT_translate",
    bool_properties: &[("use_proportional_edit", false), ("mirror", false)],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorMacro {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub steps: &'static [MacroStep],
}
const DUPLICATE_MOVE_STEPS: &[MacroStep] = &[
    MacroStep { idname: "CURVE_OT_duplicate", bool_properties: &[] },
    TRANSLATE_STEP,
];
const EXTRUDE_MOVE_STEPS: &[MacroStep] = &[
    MacroStep { idname: "CURVE_OT_extrude", bool_properties: &[] },
    TRANSLATE_STEP,
];
/// `ED_operatormacros_curve`.
pub const OPERATOR_MACROS: &[OperatorMacro] = &[
    OperatorMacro {
        idname: "CURVE_OT_duplicate_move",
        name: "Add Duplicate",
        description: "Duplicate curve and move",
        flag: optype::UNDO | optype::REGISTER,
        steps: DUPLICATE_MOVE_STEPS,
    },
    OperatorMacro {
        idname: "CURVE_OT_extrude_move",
        name: "Extrude Curve and Move",
        description: "Extrude curve and move result",
        flag: optype::UNDO | optype::REGISTER,
        steps: EXTRUDE_MOVE_STEPS,
    },
];

/// Keymap ensured by `ED_keymap_curve` (`SPACE_EMPTY`/`RGN_TYPE_WINDOW`;
/// activation driven by the space_view3d listener, hence the poll).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapDefinition {
    pub name: &'static str,
    pub space_type: &'static str,
    pub region_type: &'static str,
    pub poll: &'static str,
}
pub const KEYMAPS: &[KeymapDefinition] = &[
    KeymapDefinition { name: "Font", space_type: "SPACE_EMPTY",
        region_type: "RGN_TYPE_WINDOW", poll: "ED_operator_editfont" },
    KeymapDefinition { name: "Curve", space_type: "SPACE_EMPTY",
        region_type: "RGN_TYPE_WINDOW", poll: "ED_operator_editsurfcurve" },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationAction {
    AppendOperatorType(&'static str),
    AppendMacro(&'static OperatorMacro),
    EnsureKeymap(&'static KeymapDefinition),
    CurvePenModalKeymap, // curve_pen_modal_keymap(keyconf)
}
pub fn ed_operatortypes_curve() -> Vec<RegistrationAction> {
    OPERATOR_TYPES.iter().map(|id| RegistrationAction::AppendOperatorType(id)).collect()
}
pub fn ed_operatormacros_curve() -> Vec<RegistrationAction> {
    OPERATOR_MACROS.iter().map(RegistrationAction::AppendMacro).collect()
}
pub fn ed_keymap_curve() -> Vec<RegistrationAction> {
    let mut a: Vec<_> = KEYMAPS.iter().map(RegistrationAction::EnsureKeymap).collect();
    a.push(RegistrationAction::CurvePenModalKeymap);
    a
}
pub fn register_all() -> Vec<RegistrationAction> {
    let mut a = ed_operatortypes_curve();
    a.extend(ed_operatormacros_curve());
    a.extend(ed_keymap_curve());
    a
}
pub fn operator_type_registered(idname: &str) -> bool {
    OPERATOR_TYPES.contains(&idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_order_and_counts() {
        assert_eq!(OPERATOR_TYPES.len(), 78);
        assert_eq!(OPERATOR_TYPES[0], "FONT_OT_text_insert");
        assert_eq!(*OPERATOR_TYPES.last().unwrap(), "CURVE_OT_match_texture_space");
        let mut s = OPERATOR_TYPES.to_vec();
        s.sort_unstable(); s.dedup();
        assert_eq!(s.len(), OPERATOR_TYPES.len());
        assert!(operator_type_registered("CURVE_OT_draw"));
        assert!(!operator_type_registered("CURVE_OT_duplicate_move")); // macro
    }
    #[test]
    fn macros_preset_translate_properties() {
        for m in OPERATOR_MACROS {
            assert_eq!(m.flag, optype::UNDO | optype::REGISTER);
            assert_eq!(m.steps.len(), 2);
            assert_eq!(m.steps[1].bool_properties,
                &[("use_proportional_edit", false), ("mirror", false)]);
        }
        assert_eq!(register_all().len(), OPERATOR_TYPES.len() + 2 + 3);
    }
}
