//! Rust port of `source/blender/python/intern/bpy_rna_driver.cc`.
//!
//! Converts a resolved driver variable to a Python value: whole struct,
//! array element, enum-as-int, generic property, float fallback, or
//! invalid (no value). Also `self` wrapping and RNA identity comparison.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_driver.cc";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial";
// Omitted: CPython object creation and live driver evaluation (C-API
// runtime / animation system); conversion logic ported over stand-ins.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointerRnaId { pub owner_id: u64, pub type_name: &'static str, pub data: u64 }

/// Mirror of the driver property resolution result classes.
#[derive(Clone, Debug, PartialEq)]
pub enum DriverResolution {
    Success { ptr: PointerRnaId, property: Option<PropertyValue>, index: i32 },
    Fallback { fallback_value: f64 },
    Invalid,
    InvalidIndex,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Enum(i64),
    Float(f64),
    Int(i64),
    Bool(bool),
    Str(String),
    Array(Vec<f64>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum DriverPyValue {
    Struct(PointerRnaId),
    Float(f64),
    Int(i64),
    Bool(bool),
    Str(String),
    None,
}

/// `pyrna_driver_get_variable_value` conversion logic.
pub fn pyrna_driver_get_variable_value(res: &DriverResolution) -> DriverPyValue {
    match res {
        DriverResolution::Success { ptr, property, index } => {
            let Some(prop) = property else { return DriverPyValue::Struct(*ptr) };
            if *index >= 0 {
                return match prop {
                    PropertyValue::Array(v) => v.get(*index as usize)
                        .map(|f| DriverPyValue::Float(*f)).unwrap_or(DriverPyValue::None),
                    _ => DriverPyValue::None,
                };
            }
            match prop {
                // Enums become ints here, not identifier strings.
                PropertyValue::Enum(v) => DriverPyValue::Int(*v),
                PropertyValue::Float(v) => DriverPyValue::Float(*v),
                PropertyValue::Int(v) => DriverPyValue::Int(*v),
                PropertyValue::Bool(v) => DriverPyValue::Bool(*v),
                PropertyValue::Str(s) => DriverPyValue::Str(s.clone()),
                PropertyValue::Array(v) => DriverPyValue::Float(v.first().copied().unwrap_or(0.0)),
            }
        }
        DriverResolution::Fallback { fallback_value } => DriverPyValue::Float(*fallback_value),
        DriverResolution::Invalid | DriverResolution::InvalidIndex => DriverPyValue::None,
    }
}

/// `pyrna_driver_self_from_anim_rna`: wrap the driven struct itself.
pub fn pyrna_driver_self_from_anim_rna(ptr: PointerRnaId) -> DriverPyValue {
    DriverPyValue::Struct(ptr)
}

/// `pyrna_driver_is_equal_anim_rna`: owner, type and data must all match;
/// a non-struct Python object never matches.
pub fn pyrna_driver_is_equal_anim_rna(anim: &PointerRnaId, py: Option<&PointerRnaId>) -> bool {
    py == Some(anim)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ptr() -> PointerRnaId { PointerRnaId { owner_id: 1, type_name: "Object", data: 2 } }
    #[test]
    fn conversion_classes() {
        let s = DriverResolution::Success { ptr: ptr(), property: None, index: -1 };
        assert_eq!(pyrna_driver_get_variable_value(&s), DriverPyValue::Struct(ptr()));
        let e = DriverResolution::Success { ptr: ptr(),
            property: Some(PropertyValue::Enum(4)), index: -1 };
        assert_eq!(pyrna_driver_get_variable_value(&e), DriverPyValue::Int(4));
        let a = DriverResolution::Success { ptr: ptr(),
            property: Some(PropertyValue::Array(vec![1.0, 2.5])), index: 1 };
        assert_eq!(pyrna_driver_get_variable_value(&a), DriverPyValue::Float(2.5));
        assert_eq!(pyrna_driver_get_variable_value(
            &DriverResolution::Fallback { fallback_value: 0.5 }), DriverPyValue::Float(0.5));
        assert_eq!(pyrna_driver_get_variable_value(&DriverResolution::InvalidIndex),
                   DriverPyValue::None);
    }
}
