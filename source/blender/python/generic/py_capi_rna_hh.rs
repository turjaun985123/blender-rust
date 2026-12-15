//! Python/RNA enum conversion declarations.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/py_capi_rna.hh";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// Stand-in `EnumPropertyItem`: empty identifier marks a category header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub identifier: String,
    pub name: String,
    pub value: i32,
}
impl EnumPropertyItem {
    pub fn new(identifier: &str, value: i32) -> Self {
        Self { identifier: identifier.to_string(), name: String::new(), value }
    }
    pub fn category(name: &str) -> Self {
        Self { identifier: String::new(), name: name.to_string(), value: 0 }
    }
    pub fn is_category(&self) -> bool { self.identifier.is_empty() }
}

/// Data for the `O&` argument-parsing helpers: items to parse against,
/// the original value (kept for error messages), the parsed value and
/// whether parsing set it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BPyEnumPropertyParse {
    pub items: Vec<EnumPropertyItem>,
    pub value_orig: Option<String>,
    pub value: i32,
    pub is_set: bool,
}
impl BPyEnumPropertyParse {
    pub fn new(items: Vec<EnumPropertyItem>) -> Self {
        Self { items, value_orig: None, value: 0, is_set: false }
    }
}
pub const FUNCTIONS: &[&str] = &[
    "pyrna_enum_repr", "pyrna_enum_value_from_id",
    "pyrna_enum_bitmap_from_set", "pyrna_enum_bitfield_from_set",
    "pyrna_enum_bitfield_as_set", "pyrna_enum_value_parse_string",
    "pyrna_enum_bitfield_parse_set",
];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn items() {
        assert!(EnumPropertyItem::category("Cat").is_category());
        assert!(!EnumPropertyItem::new("A", 1).is_category());
        let p = BPyEnumPropertyParse::new(vec![EnumPropertyItem::new("A", 1)]);
        assert!(!p.is_set && p.value == 0);
        assert_eq!(FUNCTIONS.len(), 7);
    }
}
