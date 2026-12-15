//! ID management: datablock rename with uniqueness and dynamic-override operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_id_management.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ID"),
    ("struct", "Main"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_id_rename", signature: "bool ED_id_rename(Main &bmain, ID &id, StringRefNull name)", category: "editor" },
    FunctionSpec { name: "operatortypes_dynamic_override", signature: "void operatortypes_dynamic_override()", category: "operator-registration" },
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
pub struct IdBlock { pub name: String, pub id_type: String, pub users: i32, pub library: bool }
/// Rename an ID keeping names unique within its type; returns the final name.
/// Library IDs cannot be renamed. Truncates to the 63-byte ID name limit.
pub fn ed_id_rename(ids: &mut [IdBlock], index: usize, wanted: &str) -> Option<String> {
    let target = ids.get(index)?;
    if target.library || wanted.is_empty() { return None; }
    let id_type = target.id_type.clone();
    let mut base: String = wanted.chars().take(63).collect();
    if base.is_empty() { return None; }
    let taken = |ids: &[IdBlock], name: &str| ids.iter().enumerate()
        .any(|(i, id)| i != index && id.id_type == id_type && id.name == name);
    if taken(ids, &base) {
        for i in 1..1000 {
            let suffix = format!(".{i:03}");
            let stem: String = base.chars().take(63 - suffix.len()).collect();
            let candidate = format!("{stem}{suffix}");
            if !taken(ids, &candidate) { base = candidate; break; }
        }
    }
    ids[index].name = base.clone();
    Some(base)
}
pub fn operatortypes_dynamic_override() -> Vec<HostAction> {
    vec![HostAction::Register("DYNAMIC_OVERRIDE_OT_add"),
         HostAction::Register("DYNAMIC_OVERRIDE_OT_remove")]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_id_rename").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
