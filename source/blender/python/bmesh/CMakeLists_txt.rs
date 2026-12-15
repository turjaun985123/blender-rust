//! Conversion of upstream Blender file `source/blender/python/bmesh/CMakeLists.txt` (commit 7d892b4e).
//! Build-description data only; no CPython C-API surface.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_python_bmesh";

/// Include directories (`INC`); `INC_SYS` is empty upstream.
pub const INCLUDE_DIRS: &[&str] = &["."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// Sources (`SRC`), implementation files then headers, upstream order.
pub const SOURCES: &[&str] = &[
    "bmesh_py_api.cc",
    "bmesh_py_geometry.cc",
    "bmesh_py_ops.cc",
    "bmesh_py_ops_call.cc",
    "bmesh_py_types.cc",
    "bmesh_py_types_customdata.cc",
    "bmesh_py_types_meshdata.cc",
    "bmesh_py_types_select.cc",
    "bmesh_py_utils.cc",
    "bmesh_py_api.hh",
    "bmesh_py_geometry.hh",
    "bmesh_py_ops.hh",
    "bmesh_py_ops_call.hh",
    "bmesh_py_types.hh",
    "bmesh_py_types_customdata.hh",
    "bmesh_py_types_meshdata.hh",
    "bmesh_py_types_select.hh",
    "bmesh_py_utils.hh",
];

/// Link libraries (`LIB`) with visibility (`true` = PRIVATE);
/// `bf_python_mathutils` is the only public entry upstream.
pub const LIBRARIES: &[(&str, bool)] = &[
    ("bf::blenkernel", true),
    ("bf::blenlib", true),
    ("bf::bmesh", true),
    ("bf::depsgraph", true),
    ("bf::dna", true),
    ("bf::intern::guardedalloc", true),
    ("bf_python_mathutils", false),
    ("bf::dependencies::optional::python", true),
];

/// Feature-gated compile definitions.
pub fn compile_definitions(with_freestyle: bool, with_gmp: bool) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if with_freestyle {
        defs.push("WITH_FREESTYLE");
    }
    if with_gmp {
        defs.push("WITH_GMP");
    }
    defs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_shape() {
        assert_eq!(SOURCES.len(), 18);
        assert_eq!(SOURCES.iter().filter(|s| s.ends_with(".cc")).count(), 9);
        assert_eq!(LIBRARIES.iter().filter(|(_, private)| !private).count(), 1);
        assert_eq!(compile_definitions(true, false), vec!["WITH_FREESTYLE"]);
        assert_eq!(compile_definitions(false, true), vec!["WITH_GMP"]);
        assert!(compile_definitions(false, false).is_empty());
    }
}
