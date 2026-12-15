//! Rust port of `source/blender/python/intern/bpy_utils_previews.hh`.
//!
//! Declares the factory for the low-level `bpy._utils_previews` module
//! object (custom preview/icon cache access), later wrapped by the
//! higher-level Python `bpy.utils.previews` API.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_utils_previews.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Name under which the module object is created.
pub const MODULE_NAME: &str = "bpy._utils_previews";

/// Stand-in for the CPython module object returned by the factory: just
/// its name and the method names it exposes (no CPython FFI in this port).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UtilsPreviewsModule {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}

/// Signature of the ported factory (implemented in the `.cc` port).
pub type BpyUtilsPreviewsModuleFn = fn() -> UtilsPreviewsModule;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_name_is_the_internal_one() {
        assert_eq!(MODULE_NAME, "bpy._utils_previews");
    }
}
