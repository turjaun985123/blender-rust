//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/extern/wayland_dynload_API.h`.
//!
//! Public init/exit declarations for the dynamically loaded Wayland
//! libraries: client and cursor always, EGL only with the OpenGL
//! backend. `init(verbose)` dlopens the library and resolves every
//! symbol, returning false (after cleaning up) on any failure;
//! `exit` closes the library. Expressed as the declaration table
//! plus the configuration gating. Implementations live in the
//! counterparts of the `intern/wayland_dynload_*.c` files.
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/extern/wayland_dynload_API.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One dynamically loaded Wayland library and its init/exit pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynloadLibrary {
    /// Short name: client, cursor or egl.
    pub name: &'static str,
    pub init_fn: &'static str,
    pub exit_fn: &'static str,
    /// Whether the pair is only declared with `WITH_OPENGL_BACKEND`.
    pub opengl_only: bool,
}

/// Declared init/exit pairs in declaration order.
pub const LIBRARIES: &[DynloadLibrary] = &[
    DynloadLibrary {
        name: "client",
        init_fn: "wayland_dynload_client_init",
        exit_fn: "wayland_dynload_client_exit",
        opengl_only: false,
    },
    DynloadLibrary {
        name: "cursor",
        init_fn: "wayland_dynload_cursor_init",
        exit_fn: "wayland_dynload_cursor_exit",
        opengl_only: false,
    },
    DynloadLibrary {
        name: "egl",
        init_fn: "wayland_dynload_egl_init",
        exit_fn: "wayland_dynload_egl_exit",
        opengl_only: true,
    },
];

/// Libraries declared for a build configuration.
pub fn libraries(with_opengl_backend: bool) -> Vec<&'static DynloadLibrary> {
    LIBRARIES
        .iter()
        .filter(|lib| with_opengl_backend || !lib.opengl_only)
        .collect()
}

/// Look up a library by short name, honoring the OpenGL gate.
pub fn library(name: &str, with_opengl_backend: bool) -> Option<&'static DynloadLibrary> {
    libraries(with_opengl_backend)
        .into_iter()
        .find(|lib| lib.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opengl_gate() {
        assert_eq!(libraries(false).len(), 2);
        assert_eq!(libraries(true).len(), 3);
        assert!(library("egl", false).is_none());
        assert_eq!(
            library("egl", true).map(|l| l.init_fn),
            Some("wayland_dynload_egl_init")
        );
        assert_eq!(
            library("client", false).map(|l| l.exit_fn),
            Some("wayland_dynload_client_exit")
        );
    }
}
