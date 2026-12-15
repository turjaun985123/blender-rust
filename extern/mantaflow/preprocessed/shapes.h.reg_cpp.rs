//! Rust port of `extern/mantaflow/preprocessed/shapes.h.reg.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL (see shapes.cpp
//! header). Generated registration glue: registers the Shape class hierarchy
//! (Box, Cylinder, NullShape, Shape, Slope, Sphere) and their Python-callable
//! methods with the Pb registry; `PbRegister_file_12` keeps them alive.
//! Ported as a static registration table.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/shapes.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

/// One Pb::Register entry: a class, or a method/constructor of a class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    pub class_name: &'static str,
    /// Class name for class entries, method name otherwise.
    pub name: &'static str,
    /// Base class for class entries; `None` for method entries.
    pub base: Option<&'static str>,
    /// Index of the generated `_W_<n>` wrapper, for method entries.
    pub wrapper: Option<u32>,
}

const fn class(class_name: &'static str, base: &'static str) -> Registration {
    Registration { class_name, name: class_name, base: Some(base), wrapper: None }
}
const fn method(class_name: &'static str, name: &'static str, wrapper: u32) -> Registration {
    Registration { class_name, name, base: None, wrapper: Some(wrapper) }
}

/// All registrations in original order (_R_12 ..= _R_32). Each was guarded by
/// `#ifdef _C_<Class>` in C++; here all classes exist, so all register.
pub const REGISTRATIONS: &[Registration] = &[
    class("Box", "Shape"), method("Box", "Box", 9),
    class("Cylinder", "Shape"), method("Cylinder", "Cylinder", 11),
    method("Cylinder", "setRadius", 12), method("Cylinder", "setZ", 13),
    class("NullShape", "Shape"), method("NullShape", "NullShape", 8),
    class("Shape", "PbClass"), method("Shape", "Shape", 0),
    method("Shape", "applyToGrid", 1), method("Shape", "applyToGridSmooth", 2),
    method("Shape", "computeLevelset", 3), method("Shape", "collideMesh", 4),
    method("Shape", "getCenter", 5), method("Shape", "setCenter", 6),
    method("Shape", "getExtent", 7),
    class("Slope", "Shape"), method("Slope", "Slope", 14),
    class("Sphere", "Shape"), method("Sphere", "Sphere", 10),
];

/// Namify<T>::S values: class name strings, in registration order.
pub const CLASS_NAMES: &[&str] = &["Box", "Cylinder", "NullShape", "Shape", "Slope", "Sphere"];

/// Methods registered for `class_name` (excluding the class entry itself).
pub fn methods_of(class_name: &str) -> impl Iterator<Item = &'static Registration> {
    REGISTRATIONS.iter().filter(move |r| r.class_name == class_name && r.base.is_none())
}

/// Base class registered for `class_name`, if it is a registered class.
pub fn base_of(class_name: &str) -> Option<&'static str> {
    REGISTRATIONS.iter().find(|r| r.class_name == class_name && r.base.is_some())
        .and_then(|r| r.base)
}

/// Port of `PbRegister_file_12`: keeps every registration alive; returns
/// the table for the caller's registry.
pub fn pb_register_file_12() -> &'static [Registration] { REGISTRATIONS }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_table() {
        assert_eq!(REGISTRATIONS.len(), 21);
        assert_eq!(base_of("Sphere"), Some("Shape"));
        assert_eq!(base_of("Shape"), Some("PbClass"));
        assert_eq!(methods_of("Shape").count(), 8);
        assert_eq!(methods_of("Cylinder").count(), 3);
    }
}
