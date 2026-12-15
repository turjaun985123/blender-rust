//! Build description for the extern_xdnd static library (CMakeLists.txt as data).
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/xdnd/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";


pub const LIBRARY_NAME: &str = "extern_xdnd";
pub const INCLUDE_DIRS: &[&str] = &["."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &["${X11_X11_INCLUDE_PATH}"];
pub const SOURCES: &[&str] = &["xdnd.c", "xdnd.h"];
pub const LIBRARIES: &[&str] = &[];
pub const COMPILE_DEFINITIONS: &[&str] = &["HAVE_SYS_TIME_H"];
pub const ALIAS_TARGET: Option<&str> = None;

/// The `blender_add_lib(...)` call, as a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlenderLib {
    pub name: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub libraries: &'static [&'static str],
    pub compile_definitions: &'static [&'static str],
    pub alias: Option<&'static str>,
}

pub const LIB: BlenderLib = BlenderLib {
    name: LIBRARY_NAME,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    libraries: LIBRARIES,
    compile_definitions: COMPILE_DEFINITIONS,
    alias: ALIAS_TARGET,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lib_shape() {
        assert_eq!(LIB.name, LIBRARY_NAME);
        assert!(!LIB.sources.is_empty());
        assert!(LIB.libraries.is_empty());
    }
}
