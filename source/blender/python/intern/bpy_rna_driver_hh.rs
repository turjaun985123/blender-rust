//! Rust port of `source/blender/python/intern/bpy_rna_driver.hh`.
//! Driver-variable exposure to Python: value resolution, `self` wrapping,
//! and identity comparison of a resolved RNA path with a Python object.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_driver.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial";
// Omitted: CPython object creation (C-API runtime); contracts ported over
// stand-in RNA records.
/// Stand-in PointerRNA identity; all three fields must match for equality,
/// exactly the original `pyrna_driver_is_equal_anim_rna` test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointerRnaId { pub owner_id: u64, pub type_name: &'static str, pub data: u64 }
/// Resolution outcomes of `pyrna_driver_get_variable_value`.
#[derive(Clone, Debug, PartialEq)]
pub enum DriverVariableValue {
    Struct(PointerRnaId),
    ArrayElement { ptr: PointerRnaId, property: &'static str, index: i32 },
    /// Enum exposed as integer, not identifier string (deliberate upstream).
    EnumInt(i64),
    Property { ptr: PointerRnaId, property: &'static str },
    Fallback(f64),
    Invalid,
}
pub fn pyrna_driver_is_equal_anim_rna(anim: &PointerRnaId, py: Option<&PointerRnaId>) -> bool {
    py == Some(anim) // a non-struct Python object never compares equal
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity() { let a = PointerRnaId { owner_id: 1, type_name: "Object", data: 7 };
        assert!(pyrna_driver_is_equal_anim_rna(&a, Some(&a)));
        assert!(!pyrna_driver_is_equal_anim_rna(&a, None));
        assert!(!pyrna_driver_is_equal_anim_rna(&a, Some(&PointerRnaId { data: 8, ..a }))); } }
