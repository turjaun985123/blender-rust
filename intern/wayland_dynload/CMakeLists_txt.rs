//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/CMakeLists.txt`.
//!
//! Build description for the Wayland dynamic-loading wrappers:
//! client/cursor loaders always, the EGL loader only with the OpenGL
//! backend (`WITH_OPENGL_BACKEND`, which also adds its include dirs
//! and a compile definition). No link dependencies — the Wayland
//! libraries are dlopen'ed at runtime. Expressed as data plus the
//! conditional logic.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_wayland_dynload";

/// Include directories (`INC`): public `extern`, plus `intern` for
/// internal includes.
pub const INCLUDE_DIRS: &[&str] = &["extern", "intern"];

/// System include directories (`INC_SYS`) always present: the
/// wayland-client and wayland-cursor header locations (CMake
/// variables, kept by name).
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[
    "${wayland-client_INCLUDE_DIRS}",
    "${wayland-cursor_INCLUDE_DIRS}",
];

/// Sources always built (`SRC`).
pub const SOURCES: &[&str] = &[
    "intern/wayland_dynload_client.c",
    "intern/wayland_dynload_cursor.c",
    "intern/wayland_dynload_utils.c",
    "extern/wayland_dynload_API.h",
    "extern/wayland_dynload_client.h",
    "extern/wayland_dynload_cursor.h",
    "intern/wayland_dynload_utils.h",
];

/// Sources appended with the OpenGL backend.
pub const OPENGL_SOURCES: &[&str] = &[
    "intern/wayland_dynload_egl.c",
    "extern/wayland_dynload_egl.h",
];

/// System include directories appended with the OpenGL backend.
pub const OPENGL_SYSTEM_INCLUDE_DIRS: &[&str] = &["${wayland-egl_INCLUDE_DIRS}"];

/// Compile definition added with the OpenGL backend.
pub const OPENGL_DEFINITION: &str = "WITH_OPENGL_BACKEND";

/// Link libraries (`LIB`): none — everything is dlopen'ed.
pub const LINK_LIBS: &[&str] = &[];

/// Build configuration the original branches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub with_opengl_backend: bool,
}

/// Resolved build description for a configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub sources: Vec<&'static str>,
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub compile_definitions: Vec<&'static str>,
    pub link_libs: &'static [&'static str],
}

/// Resolve the original's conditional lists for `config`.
pub fn build_description(config: Config) -> BuildDescription {
    let mut sources = SOURCES.to_vec();
    let mut system_include_dirs = SYSTEM_INCLUDE_DIRS.to_vec();
    let mut compile_definitions = Vec::new();
    if config.with_opengl_backend {
        system_include_dirs.extend_from_slice(OPENGL_SYSTEM_INCLUDE_DIRS);
        sources.extend_from_slice(OPENGL_SOURCES);
        compile_definitions.push(OPENGL_DEFINITION);
    }
    BuildDescription {
        target: TARGET_NAME,
        sources,
        include_dirs: INCLUDE_DIRS.to_vec(),
        system_include_dirs,
        compile_definitions,
        link_libs: LINK_LIBS,
    }
}

impl BuildDescription {
    /// Whether `source` is built in this configuration.
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.contains(&source)
    }

    /// Whether `definition` is defined in this configuration.
    pub fn defines(&self, definition: &str) -> bool {
        self.compile_definitions.contains(&definition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_opengl_backend() {
        let build = build_description(Config {
            with_opengl_backend: false,
        });
        assert_eq!(build.target, "bf_intern_wayland_dynload");
        assert_eq!(build.sources.len(), 7);
        assert!(!build.has_source("intern/wayland_dynload_egl.c"));
        assert!(!build.defines("WITH_OPENGL_BACKEND"));
        assert_eq!(build.system_include_dirs.len(), 2);
        assert!(build.link_libs.is_empty());
    }

    #[test]
    fn with_opengl_backend() {
        let build = build_description(Config {
            with_opengl_backend: true,
        });
        assert_eq!(build.sources.len(), 9);
        assert!(build.has_source("extern/wayland_dynload_egl.h"));
        assert!(build.defines("WITH_OPENGL_BACKEND"));
        assert_eq!(build.system_include_dirs.len(), 3);
    }
}
