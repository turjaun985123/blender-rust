//! Rust port of `source/blender/python/intern/bpy_utils_units.hh`.
//!
//! Declares the factory for the `bpy.utils.units` module object, which
//! exposes unit-system/category tables plus string conversion helpers.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_utils_units.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Name under which the module object is created and registered in the
/// interpreter's module dictionary.
pub const MODULE_NAME: &str = "bpy.utils.units";

/// Stand-in for the CPython module object returned by the factory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UtilsUnitsModule {
    pub name: &'static str,
    pub methods: &'static [&'static str],
    /// Struct-sequence attributes attached to the module.
    pub attributes: &'static [&'static str],
}

/// Signature of the ported factory (implemented in the `.cc` port).
pub type BpyUtilsUnitsFn = fn() -> UtilsUnitsModule;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_name_is_public_units_path() {
        assert_eq!(MODULE_NAME, "bpy.utils.units");
    }
}
