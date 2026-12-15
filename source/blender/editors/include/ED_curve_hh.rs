//! Curve and text object editing: edit-nurb lifecycle, selection, primitives and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_curve.hh";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: nurb selection logic over stand-ins; edit-curve storage and viewport picking recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "BPoint"),
    ("struct", "Base"),
    ("struct", "BezTriple"),
    ("struct", "Curve"),
    ("struct", "EditNurb"),
    ("struct", "KeyBlock"),
    ("struct", "Main"),
    ("struct", "Nurb"),
    ("struct", "Object"),
    ("struct", "SelectPick_Params"),
    ("struct", "Text"),
    ("struct", "UndoType"),
    ("struct", "View3D"),
    ("struct", "bContext"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_operatortypes_curve", signature: "void ED_operatortypes_curve()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_curve", signature: "void ED_operatormacros_curve()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_curve", signature: "void ED_keymap_curve(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "object_editcurve_get", signature: "ListBaseT<Nurb> * object_editcurve_get(Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_curve_get_edit_shape_key", signature: "KeyBlock * ED_curve_get_edit_shape_key(const Curve *cu)", category: "editor" },
    FunctionSpec { name: "ED_curve_editnurb_load", signature: "void ED_curve_editnurb_load(Main *bmain, Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_curve_editnurb_make", signature: "void ED_curve_editnurb_make(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_curve_editnurb_free", signature: "void ED_curve_editnurb_free(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_curve_editnurb_select_pick", signature: "bool ED_curve_editnurb_select_pick(bContext *C, const int mval[2], int dist_px, const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_curve_add_nurbs_primitive", signature: "Nurb * ED_curve_add_nurbs_primitive(bContext *C, Object *obedit, float mat[4][4], int type, int newob)", category: "editor" },
    FunctionSpec { name: "ED_curve_nurb_select_check", signature: "bool ED_curve_nurb_select_check(const View3D *v3d, const Nurb *nu)", category: "selection" },
    FunctionSpec { name: "ED_curve_nurb_select_count", signature: "int ED_curve_nurb_select_count(const View3D *v3d, const Nurb *nu)", category: "selection" },
    FunctionSpec { name: "ED_curve_nurb_select_all", signature: "bool ED_curve_nurb_select_all(const Nurb *nu)", category: "selection" },
    FunctionSpec { name: "ED_curve_nurb_deselect_all", signature: "bool ED_curve_nurb_deselect_all(const Nurb *nu)", category: "selection" },
    FunctionSpec { name: "ED_curve_join_objects_exec", signature: "wmOperatorStatus ED_curve_join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
    FunctionSpec { name: "ED_curve_select_check", signature: "bool ED_curve_select_check(const View3D *v3d, const EditNurb *editnurb)", category: "selection" },
    FunctionSpec { name: "ED_curve_deselect_all", signature: "bool ED_curve_deselect_all(EditNurb *editnurb)", category: "selection" },
    FunctionSpec { name: "ED_curve_deselect_all_multi_ex", signature: "bool ED_curve_deselect_all_multi_ex(Span<Base *> bases)", category: "selection" },
    FunctionSpec { name: "ED_curve_deselect_all_multi", signature: "bool ED_curve_deselect_all_multi(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_curve_select_all", signature: "bool ED_curve_select_all(EditNurb *editnurb)", category: "selection" },
    FunctionSpec { name: "ED_curve_select_swap", signature: "bool ED_curve_select_swap(EditNurb *editnurb, bool hide_handles)", category: "selection" },
    FunctionSpec { name: "ED_curve_select_count", signature: "int ED_curve_select_count(const View3D *v3d, const EditNurb *editnurb)", category: "selection" },
    FunctionSpec { name: "ED_curve_undosys_type", signature: "void ED_curve_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "ED_curve_editfont_load", signature: "void ED_curve_editfont_load(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_curve_editfont_make", signature: "void ED_curve_editfont_make(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_curve_editfont_free", signature: "void ED_curve_editfont_free(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_text_to_object", signature: "void ED_text_to_object(bContext *C, const Text *text, bool split_lines)", category: "editor" },
    FunctionSpec { name: "ED_curve_beztcpy", signature: "void ED_curve_beztcpy(EditNurb *editnurb, BezTriple *dst, BezTriple *src, int count)", category: "editor" },
    FunctionSpec { name: "ED_curve_bpcpy", signature: "void ED_curve_bpcpy(EditNurb *editnurb, BPoint *dst, BPoint *src, int count)", category: "editor" },
    FunctionSpec { name: "ED_curve_updateAnimPaths", signature: "int ED_curve_updateAnimPaths(Main *bmain, Curve *cu)", category: "editor" },
    FunctionSpec { name: "ED_curve_active_center", signature: "bool ED_curve_active_center(Curve *cu, float center[3])", category: "editor" },
    FunctionSpec { name: "ED_curve_editfont_select_pick", signature: "bool ED_curve_editfont_select_pick(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_font_undosys_type", signature: "void ED_font_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "printknots", signature: "void printknots(Object *obedit)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbKind { Poly, Bezier, Nurbs }
#[derive(Clone, Debug)]
pub struct CurvePoint { pub co: [f32; 3], pub selected: bool, pub radius: f32, pub tilt: f32 }
#[derive(Clone, Debug)]
pub struct Nurb { pub kind: NurbKind, pub points: Vec<CurvePoint>, pub cyclic: bool,
    pub order: i32, pub resolution: i32 }
impl Nurb {
    pub fn select_count(&self) -> usize { self.points.iter().filter(|p| p.selected).count() }
    pub fn select_all(&mut self, action: i32) {
        for p in &mut self.points {
            p.selected = match action { 0 => false, 1 => true, _ => !p.selected };
        }
    }
    pub fn active_center(&self) -> Option<[f32; 3]> {
        let sel: Vec<&CurvePoint> = self.points.iter().filter(|p| p.selected).collect();
        if sel.is_empty() { return None; }
        let mut c = [0.0; 3];
        for p in &sel { for i in 0..3 { c[i] += p.co[i]; } }
        Some(c.map(|v| v / sel.len() as f32))
    }
    /// Knot count for a NURBS spline of this order.
    pub fn knot_count(&self) -> usize {
        if self.kind != NurbKind::Nurbs { return 0; }
        self.points.len() + self.order.max(1) as usize - 1
            + if self.cyclic { self.order.max(1) as usize - 1 } else { 0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct EditCurve { pub nurbs: Vec<Nurb> }
impl EditCurve {
    pub fn select_count(&self) -> usize { self.nurbs.iter().map(|n| n.select_count()).sum() }
    pub fn deselect_all(&mut self) { for n in &mut self.nurbs { n.select_all(0); } }
    pub fn add_primitive(&mut self, kind: NurbKind, points: usize) {
        let pts = (0..points).map(|i| {
            let a = i as f32 / points.max(1) as f32 * std::f32::consts::TAU;
            CurvePoint { co: [a.cos(), a.sin(), 0.0], selected: true, radius: 1.0, tilt: 0.0 }
        }).collect();
        self.nurbs.push(Nurb { kind, points: pts, cyclic: true, order: 4, resolution: 12 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_operatortypes_curve").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
