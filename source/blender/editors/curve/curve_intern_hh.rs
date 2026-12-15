//! Internal declarations shared by the curve/font editor files
//! (`curve_intern.hh`): editfont enums, visibility/endpoint/element
//! types, selection helpers, operator definition tables grouped by
//! defining file, and the cross-file helper signatures as descriptors.

pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/curve_intern.hh";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written";

/// Forward-declared types in the original.
pub const FORWARD_DECLARED: &[&str] = &[
    "BPoint", "Base", "BezTriple", "Curve", "EditNurb", "Nurb", "Object",
    "View3D", "ViewContext", "wmKeyConfig", "wmKeyMap", "wmOperatorType",
];

/// Font delete modes (anonymous enum, values in declaration order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FontDeleteMode {
    NextChar = 0,
    PrevChar,
    NextWord,
    PrevWord,
    Selection,
    NextSel,
    PrevSel,
}
/// Font case modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FontCaseMode { Lower = 0, Upper }
/// Font cursor movement modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FontMoveMode {
    LineBegin = 0,
    LineEnd,
    TextBegin,
    TextEnd,
    PrevChar,
    NextChar,
    PrevWord,
    NextWord,
    PrevLine,
    NextLine,
    PrevPage,
    NextPage,
}

/// `eVisible_Types`: note the inverted bool values in the original
/// (`HIDDEN = true`, `VISIBLE = false`) — "include hidden" semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibleTypes { Hidden, Visible }
impl VisibleTypes {
    pub fn as_bool(self) -> bool { matches!(self, Self::Hidden) }
    pub fn includes_hidden(self) -> bool { self.as_bool() }
}
/// `eEndPoint_Types` (`FIRST = true`, `LAST = false`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndPointTypes { First, Last }
impl EndPointTypes {
    pub fn as_bool(self) -> bool { matches!(self, Self::First) }
    pub fn is_first(self) -> bool { self.as_bool() }
}
/// `eCurveElem_Types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CurveElemTypes { Vertex = 0, Segment }

pub const SELECT: u8 = 1; // BEZT_FLAG_SELECT / SELECT

/// Minimal BezTriple stand-in for the selection helpers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub flags: [u8; 3], // f1, f2, f3
    pub hide: u8,
}
/// Minimal BPoint stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub flag: u8, // f1
    pub hide: u8,
}

/// `select_beztriple`: (de)select all three handles unless hidden and
/// hidden points are excluded. Returns success.
pub fn select_beztriple(
    bezt: &mut BezTriple,
    selstatus: bool,
    flag: u8,
    hidden: VisibleTypes,
) -> bool {
    if bezt.hide == 0 || hidden.includes_hidden() {
        for f in &mut bezt.flags {
            if selstatus { *f |= flag; } else { *f &= !flag; }
        }
        return true;
    }
    false
}
/// `select_bpoint`: same rule for a single BPoint flag.
pub fn select_bpoint(bp: &mut BPoint, selstatus: bool, flag: u8, hidden: bool) -> bool {
    if bp.hide == 0 || hidden {
        if selstatus { bp.flag |= flag; } else { bp.flag &= !flag; }
        return true;
    }
    false
}

/// Operators defined in `editfont.cc`.
pub const OPERATORS_EDITFONT: &[&str] = &[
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
];

/// Operators defined in `editcurve.cc`.
pub const OPERATORS_EDITCURVE: &[&str] = &[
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
    "CURVE_OT_smooth",
    "CURVE_OT_smooth_weight",
    "CURVE_OT_smooth_radius",
    "CURVE_OT_smooth_tilt",
    "CURVE_OT_switch_direction",
    "CURVE_OT_subdivide",
    "CURVE_OT_make_segment",
    "CURVE_OT_spin",
    "CURVE_OT_vertex_add",
    "CURVE_OT_extrude",
    "CURVE_OT_cyclic_toggle",
    "CURVE_OT_match_texture_space",
];

/// Operators defined in `editcurve_select.cc`.
pub const OPERATORS_EDITCURVE_SELECT: &[&str] = &[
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
];

/// Operators defined in `editcurve_add.cc`.
pub const OPERATORS_EDITCURVE_ADD: &[&str] = &[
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
];

/// Operators defined in `editcurve_paint.cc`.
pub const OPERATORS_EDITCURVE_PAINT: &[&str] = &[
    "CURVE_OT_draw",
];

/// Operators defined in `editcurve_pen.cc`.
pub const OPERATORS_EDITCURVE_PEN: &[&str] = &[
    "CURVE_OT_pen",
];

/// Every operator declared in the header (78 total).
pub fn all_declared_operators() -> Vec<&'static str> {
    let mut v = Vec::new();
    v.extend_from_slice(OPERATORS_EDITFONT);
    v.extend_from_slice(OPERATORS_EDITCURVE);
    v.extend_from_slice(OPERATORS_EDITCURVE_SELECT);
    v.extend_from_slice(OPERATORS_EDITCURVE_ADD);
    v.extend_from_slice(OPERATORS_EDITCURVE_PAINT);
    v.extend_from_slice(OPERATORS_EDITCURVE_PEN);
    v
}
/// Which file defines an operator, if declared here.
pub fn operator_defining_file(idname: &str) -> Option<&'static str> {
    if OPERATORS_EDITFONT.contains(&idname) { return Some("editfont.cc"); }
    if OPERATORS_EDITCURVE.contains(&idname) { return Some("editcurve.cc"); }
    if OPERATORS_EDITCURVE_SELECT.contains(&idname) { return Some("editcurve_select.cc"); }
    if OPERATORS_EDITCURVE_ADD.contains(&idname) { return Some("editcurve_add.cc"); }
    if OPERATORS_EDITCURVE_PAINT.contains(&idname) { return Some("editcurve_paint.cc"); }
    if OPERATORS_EDITCURVE_PEN.contains(&idname) { return Some("editcurve_pen.cc"); }
    None
}

/// Cross-file helper declarations (non-operator), with the file that
/// exports / consumes them as noted in the header comments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HelperDeclaration {
    pub name: &'static str,
    pub signature: &'static str,
    pub note: &'static str,
}
pub const HELPERS: &[HelperDeclaration] = &[
    HelperDeclaration { name: "ED_curve_keyindex_hash_duplicate",
        signature: "CVKeyIndexMap* (CVKeyIndexMap*)",
        note: "exported for editcurve_undo.cc" },
    HelperDeclaration { name: "ED_curve_keyindex_update_nurb",
        signature: "void (EditNurb*, Nurb*, Nurb*)",
        note: "exported for editcurve_undo.cc" },
    HelperDeclaration { name: "ed_editcurve_addvert",
        signature: "int (Curve*, EditNurb*, View3D*, const float[3])",
        note: "exported for editcurve_pen.cc" },
    HelperDeclaration { name: "curve_toggle_cyclic",
        signature: "bool (View3D*, ListBaseT<Nurb>*, int direction)",
        note: "exported for editcurve_pen.cc" },
    HelperDeclaration { name: "ed_dissolve_bez_segment",
        signature: "void (BezTriple*, BezTriple*, const Nurb*, const Curve*, uint, const uint[2])",
        note: "exported for editcurve_pen.cc" },
    HelperDeclaration { name: "ed_editnurb_translate_flag",
        signature: "void (ListBaseT<Nurb>*, eBezTriple_Flag, const float[3], bool is_2d)",
        note: "helper" },
    HelperDeclaration { name: "ed_editnurb_extrude_flag",
        signature: "bool (EditNurb*, eBezTriple_Flag)",
        note: "only for OB_SURF" },
    HelperDeclaration { name: "ed_editnurb_spin",
        signature: "bool (float[4][4], View3D*, Object*, const float axis[3], const float cent[3])",
        note: "axis world-space, cent object-space" },
    HelperDeclaration { name: "ED_curve_pick_vert",
        signature: "bool (ViewContext*, short, Nurb**, BezTriple**, BPoint**, short*, Base**)",
        note: "editcurve_query.cc" },
    HelperDeclaration { name: "ED_curve_pick_vert_ex",
        signature: "bool (ViewContext*, bool select, int dist_px, Nurb**, BezTriple**, BPoint**, short*, Base**)",
        note: "nearest vert; selected verts disadvantaged; handle in [0,1,2]" },
    HelperDeclaration { name: "ED_curve_nurb_vert_selected_find",
        signature: "void (Curve*, View3D*, Nurb**, BezTriple**, BPoint**)",
        note: "editcurve_query.cc" },
    HelperDeclaration { name: "curve_pen_modal_keymap",
        signature: "wmKeyMap* (wmKeyConfig*)",
        note: "editcurve_pen.cc" },
];
pub fn helper(name: &str) -> Option<&'static HelperDeclaration> {
    HELPERS.iter().find(|h| h.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_values_match_original() {
        assert_eq!(FontDeleteMode::NextSel as i32, 5);
        assert_eq!(FontCaseMode::Upper as i32, 1);
        assert_eq!(FontMoveMode::NextPage as i32, 11);
        assert!(VisibleTypes::Hidden.as_bool());
        assert!(!VisibleTypes::Visible.as_bool());
        assert!(EndPointTypes::First.as_bool());
        assert_eq!(CurveElemTypes::Segment as i32, 1);
    }
    #[test]
    fn selection_respects_hidden() {
        let mut bezt = BezTriple { hide: 1, ..Default::default() };
        assert!(!select_beztriple(&mut bezt, true, SELECT, VisibleTypes::Visible));
        assert_eq!(bezt.flags, [0, 0, 0]);
        assert!(select_beztriple(&mut bezt, true, SELECT, VisibleTypes::Hidden));
        assert_eq!(bezt.flags, [SELECT; 3]);
        assert!(select_beztriple(&mut bezt, false, SELECT, VisibleTypes::Hidden));
        assert_eq!(bezt.flags, [0; 3]);
        let mut bp = BPoint::default();
        assert!(select_bpoint(&mut bp, true, SELECT, false));
        assert_eq!(bp.flag, SELECT);
    }
    #[test]
    fn operator_tables_cover_header() {
        let all = all_declared_operators();
        assert_eq!(all.len(), 78);
        assert_eq!(operator_defining_file("CURVE_OT_draw"), Some("editcurve_paint.cc"));
        assert_eq!(operator_defining_file("FONT_OT_move"), Some("editfont.cc"));
        assert_eq!(operator_defining_file("MESH_OT_delete"), None);
        assert!(helper("ed_editnurb_spin").is_some());
    }
}
