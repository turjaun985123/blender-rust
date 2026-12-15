//! Rust port of `source/blender/python/mathutils/CMakeLists.txt`.
//!
//! Build description for the `bf_python_mathutils` library, expressed as
//! data: include directories, source list and link libraries, in the
//! original order.

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

/// Library target name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_python_mathutils";

/// `INC`: private include directories.
pub const INCLUDE_DIRS: &[&str] = &["."];

/// `INC_SYS`: system include directories (empty upstream).
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// `SRC`: translation units and headers of the library.
pub const SOURCES: &[&str] = &[
    "mathutils.cc",
    "mathutils_Color.cc",
    "mathutils_Euler.cc",
    "mathutils_Matrix.cc",
    "mathutils_Quaternion.cc",
    "mathutils_Vector.cc",
    "mathutils_bvhtree.cc",
    "mathutils_geometry.cc",
    "mathutils_interpolate.cc",
    "mathutils_kdtree.cc",
    "mathutils_noise.cc",
    "mathutils.hh",
    "mathutils_Color.hh",
    "mathutils_Euler.hh",
    "mathutils_Matrix.hh",
    "mathutils_Quaternion.hh",
    "mathutils_Vector.hh",
    "mathutils_bvhtree.hh",
    "mathutils_geometry.hh",
    "mathutils_interpolate.hh",
    "mathutils_kdtree.hh",
    "mathutils_noise.hh",
];

/// One `LIB` entry: a link dependency and its CMake visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkLibrary {
    pub name: &'static str,
    pub private: bool,
}

const fn private(name: &'static str) -> LinkLibrary {
    LinkLibrary { name, private: true }
}

/// `LIB`: link libraries in declaration order. `bf_python_ext` is the only
/// entry without the `PRIVATE` keyword; the Python dependency is optional.
pub const LINK_LIBRARIES: &[LinkLibrary] = &[
    private("bf::blenkernel"),
    private("bf::blenlib"),
    private("bf::bmesh"),
    private("bf::depsgraph"),
    private("bf::dna"),
    private("bf::imbuf"),
    private("bf::intern::guardedalloc"),
    LinkLibrary { name: "bf_python_ext", private: false },
    private("bf::dependencies::optional::python"),
];

/// Source files that are compiled (`.cc`), in order.
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|name| name.ends_with(".cc"))
}

/// Header files listed alongside the sources, in order.
pub fn headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|name| name.ends_with(".hh"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_split_matches_upstream() {
        assert_eq!(translation_units().count(), 11);
        assert_eq!(headers().count(), 11);
        assert_eq!(SOURCES.len(), 22);
    }

    #[test]
    fn only_python_ext_is_public() {
        let public: Vec<_> = LINK_LIBRARIES.iter().filter(|lib| !lib.private).collect();
        assert_eq!(public.len(), 1);
        assert_eq!(public[0].name, "bf_python_ext");
    }
}
