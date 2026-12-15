//! Metaball editing: primitives, element selection and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_mball.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: metaball element selection logic over stand-ins; viewport picking recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("MBALLSEL_STIFF", "(1u << 30)"),
    ("MBALLSEL_RADIUS", "(1u << 31)"),
    ("MBALLSEL_ANY", "(MBALLSEL_STIFF | MBALLSEL_RADIUS)"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const MBALLSEL_STIFF: i64 = 1 << 30;
pub const MBALLSEL_RADIUS: i64 = 1 << 31;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Base"),
    ("struct", "MetaElem"),
    ("struct", "Object"),
    ("struct", "SelectPick_Params"),
    ("struct", "UndoType"),
    ("struct", "bContext"),
    ("struct", "wmKeyConfig"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_operatortypes_metaball", signature: "void ED_operatortypes_metaball()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_metaball", signature: "void ED_operatormacros_metaball()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_metaball", signature: "void ED_keymap_metaball(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_mball_add_primitive", signature: "MetaElem * ED_mball_add_primitive(bContext *C, Object *obedit, bool obedit_is_new, float mat[4][4], float dia, int type)", category: "editor" },
    FunctionSpec { name: "ED_mball_base_and_elem_from_select_buffer", signature: "Base * ED_mball_base_and_elem_from_select_buffer(Span<Base *> bases, const uint select_id, MetaElem **r_ml)", category: "selection" },
    FunctionSpec { name: "ED_mball_select_pick", signature: "bool ED_mball_select_pick(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_mball_deselect_all_multi", signature: "bool ED_mball_deselect_all_multi(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_mball_editmball_free", signature: "void ED_mball_editmball_free(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_mball_editmball_make", signature: "void ED_mball_editmball_make(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_mball_editmball_load", signature: "void ED_mball_editmball_load(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_mball_undosys_type", signature: "void ED_mball_undosys_type(UndoType *ut)", category: "undo" },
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
pub enum MetaElemKind { Ball, Tube, Plane, Ellipsoid, Cube }
#[derive(Clone, Debug)]
pub struct MetaElem { pub kind: MetaElemKind, pub co: [f32; 3], pub radius: f32,
    pub stiffness: f32, pub selected: bool, pub radius_selected: bool,
    pub stiffness_selected: bool }
impl MetaElem {
    pub fn select_flag(&self) -> i64 {
        (if self.radius_selected { MBALLSEL_RADIUS } else { 0 })
            | (if self.stiffness_selected { MBALLSEL_STIFF } else { 0 })
    }
    /// Metaball field contribution at a point (inverse-square falloff).
    pub fn field_at(&self, pos: [f32; 3]) -> f32 {
        let d2: f32 = (0..3).map(|i| (pos[i] - self.co[i]).powi(2)).sum();
        if d2 >= self.radius * self.radius { 0.0 }
        else { self.stiffness * (1.0 - d2 / (self.radius * self.radius)) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct EditMball { pub elems: Vec<MetaElem> }
impl EditMball {
    pub fn deselect_all(&mut self) -> bool {
        let any = self.elems.iter().any(|e| e.selected);
        for e in &mut self.elems {
            e.selected = false; e.radius_selected = false; e.stiffness_selected = false;
        }
        any
    }
    pub fn add_primitive(&mut self, kind: MetaElemKind) -> usize {
        self.deselect_all();
        self.elems.push(MetaElem { kind, co: [0.0; 3], radius: 1.0, stiffness: 2.0,
            selected: true, radius_selected: false, stiffness_selected: false });
        self.elems.len() - 1
    }
    pub fn total_field(&self, pos: [f32; 3]) -> f32 {
        self.elems.iter().map(|e| e.field_at(pos)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_operatortypes_metaball").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
