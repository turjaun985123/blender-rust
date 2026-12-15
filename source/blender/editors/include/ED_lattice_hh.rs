//! Lattice editing: operators, keymap, shape keys, flags and selection picking.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_lattice.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: lattice flag/selection logic over stand-ins; viewport picking recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "KeyBlock"),
    ("struct", "Lattice"),
    ("struct", "Object"),
    ("struct", "SelectPick_Params"),
    ("struct", "UndoType"),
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
    FunctionSpec { name: "ED_operatortypes_lattice", signature: "void ED_operatortypes_lattice()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_lattice", signature: "void ED_keymap_lattice(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_lattice_get_edit_shape_key", signature: "KeyBlock * ED_lattice_get_edit_shape_key(const Lattice *latt)", category: "editor" },
    FunctionSpec { name: "ED_lattice_flags_set", signature: "bool ED_lattice_flags_set(Object *obedit, int flag)", category: "editor" },
    FunctionSpec { name: "ED_lattice_select_pick", signature: "bool ED_lattice_select_pick(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_lattice_deselect_all_multi", signature: "bool ED_lattice_deselect_all_multi(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_lattice_undosys_type", signature: "void ED_lattice_undosys_type(UndoType *ut)", category: "undo" },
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

#[derive(Clone, Debug)]
pub struct LatticeEdit { pub points: Vec<[f32; 3]>, pub selected: Vec<bool>,
    pub resolution: [i32; 3], pub flag: i32 }
impl LatticeEdit {
    pub fn point_count(&self) -> usize {
        (self.resolution[0].max(1) * self.resolution[1].max(1)
            * self.resolution[2].max(1)) as usize
    }
    pub fn flags_set(&mut self, flag: i32) -> bool {
        if self.flag == flag { return false; }
        self.flag = flag; true
    }
    pub fn deselect_all(&mut self) -> bool {
        let any = self.selected.iter().any(|s| *s);
        for s in &mut self.selected { *s = false; }
        any
    }
    pub fn select_pick(&mut self, index: usize, extend: bool) -> bool {
        if index >= self.selected.len() { return false; }
        if !extend { self.deselect_all(); }
        self.selected[index] = true;
        true
    }
    pub fn index_of(&self, u: i32, v: i32, w: i32) -> Option<usize> {
        let [ru, rv, rw] = self.resolution;
        if u < 0 || v < 0 || w < 0 || u >= ru || v >= rv || w >= rw { return None; }
        Some(((w * rv + v) * ru + u) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_operatortypes_lattice").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
