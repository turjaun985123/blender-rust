//! Rust counterpart of upstream Blender file `intern/libc_compat/CMakeLists.txt`.
//!
//! Build description for the libc compatibility target: one C source,
//! its own directory as the only include path, no link libraries, the
//! `-ffast-math` C flag the finite-math symbols rely on, and the
//! optional malloc-hook workaround definition. Expressed as data plus
//! small query helpers, since there is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libc_compat/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of an include directory or link dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Private,
}

/// One include directory entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncludeDir {
    pub path: &'static str,
    pub visibility: Visibility,
    /// System include directories (`INC_SYS`) are searched with
    /// `-isystem` semantics and their warnings suppressed.
    pub system: bool,
}

/// One linked library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLib {
    pub name: &'static str,
    pub visibility: Visibility,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_libc_compat";

/// Sources (`SRC`): the single compatibility translation unit.
pub const SOURCES: &[&str] = &["libc_compat.c"];

/// Include directories (`INC`): the module's own directory.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Public,
    system: false,
}];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): none; the symbols wrap libm/libc directly.
pub const LINK_LIBS: &[LinkLib] = &[];

/// C flags added with `add_c_flag` before the target is declared.
/// `-ffast-math` is what makes the `__*_finite` entry points in
/// `libc_compat.c` the ones precompiled libraries may reference.
pub const C_FLAGS: &[&str] = &["-ffast-math"];

/// CMake option gating the malloc-hook workaround definition.
pub const MALLOC_HOOK_WORKAROUND_OPTION: &str = "WITH_LIBC_MALLOC_HOOK_WORKAROUND";

/// Definition added privately to the target when
/// [`MALLOC_HOOK_WORKAROUND_OPTION`] is on. It has the same name as
/// the option, as in the original.
pub const MALLOC_HOOK_WORKAROUND_DEFINITION: &str = "WITH_LIBC_MALLOC_HOOK_WORKAROUND";

/// The complete build description of the target, assembled from the
/// constants above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [IncludeDir],
    pub system_include_dirs: &'static [IncludeDir],
    pub link_libs: &'static [LinkLib],
    pub c_flags: &'static [&'static str],
}

/// The build description declared by the original file.
pub const BUILD: BuildDescription = BuildDescription {
    target: TARGET_NAME,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    link_libs: LINK_LIBS,
    c_flags: C_FLAGS,
};

impl BuildDescription {
    /// Whether `source` is one of the target's sources.
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.contains(&source)
    }

    /// Whether the target links `lib` (at any visibility).
    pub fn links(&self, lib: &str) -> bool {
        self.link_libs.iter().any(|entry| entry.name == lib)
    }

    /// Whether C flag `flag` is added for this target.
    pub fn has_c_flag(&self, flag: &str) -> bool {
        self.c_flags.contains(&flag)
    }

    /// Compile definitions in effect for a given value of the
    /// `WITH_LIBC_MALLOC_HOOK_WORKAROUND` option: the definition is
    /// private to the target and present only when the option is on.
    pub fn compile_definitions(
        &self,
        with_libc_malloc_hook_workaround: bool,
    ) -> &'static [&'static str] {
        if with_libc_malloc_hook_workaround {
            &[MALLOC_HOOK_WORKAROUND_DEFINITION]
        } else {
            &[]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_sources() {
        assert_eq!(BUILD.target, "bf_intern_libc_compat");
        assert!(BUILD.has_source("libc_compat.c"));
        assert_eq!(BUILD.sources.len(), 1);
    }

    #[test]
    fn includes_and_no_link_libs() {
        assert_eq!(BUILD.include_dirs.len(), 1);
        assert_eq!(BUILD.include_dirs[0].path, ".");
        assert!(!BUILD.include_dirs[0].system);
        assert!(BUILD.system_include_dirs.is_empty());
        assert!(BUILD.link_libs.is_empty());
        assert!(!BUILD.links("m"));
    }

    #[test]
    fn fast_math_flag() {
        assert!(BUILD.has_c_flag("-ffast-math"));
        assert_eq!(BUILD.c_flags.len(), 1);
    }

    #[test]
    fn malloc_hook_definition_is_conditional() {
        assert_eq!(
            BUILD.compile_definitions(true),
            &["WITH_LIBC_MALLOC_HOOK_WORKAROUND"]
        );
        assert!(BUILD.compile_definitions(false).is_empty());
        assert_eq!(
            MALLOC_HOOK_WORKAROUND_OPTION,
            MALLOC_HOOK_WORKAROUND_DEFINITION
        );
    }
}
