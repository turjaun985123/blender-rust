//! `IDPropertyUIManager` type declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/idprop_py_ui_api.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "IDPropertyUIManager";
pub const METHODS: &[&str] = &["update", "as_dict", "clear", "update_from"];

/// Stand-in for the wrapper struct: a Python object head plus a borrowed
/// pointer to the property whose UI data it manages. The property itself
/// is identified here by name and type tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BPyIdPropertyUiManager {
    pub property_name: String,
    pub property_type: i32,
    pub property_subtype: i32,
    pub has_ui_data: bool,
}
impl BPyIdPropertyUiManager {
    pub fn new(property_name: impl Into<String>, property_type: i32, subtype: i32) -> Self {
        Self { property_name: property_name.into(), property_type,
               property_subtype: subtype, has_ui_data: false }
    }
    /// `IDPropertyUIData_Init_Types()` readies the type; modelled as a
    /// check that the declared method table is complete.
    pub fn init_types() -> bool { METHODS.len() == 4 }
    pub fn repr(&self, address: usize) -> String {
        format!("<bpy id prop ui manager: name=\"{}\", address={:#x}>",
                self.property_name, address)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn manager() {
        let m = BPyIdPropertyUiManager::new("gain", 1, 0);
        assert!(!m.has_ui_data && BPyIdPropertyUiManager::init_types());
        assert!(m.repr(0x10).contains("name=\"gain\""));
    }
}
