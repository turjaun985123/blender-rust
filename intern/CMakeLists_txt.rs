//! Rust model of upstream `intern/CMakeLists.txt` (Blender, GPL-2.0-or-later).
//!
//! Selects which internal libraries enter the build, in order, based on
//! `WITH_*` options and platform. Order matters in one recorded place:
//! `wayland_dynload`/`dbus_dynload` come after `ghost` because they use
//! include directories GHOST's own build file defines.

pub const ORIGINAL_PATH: &str = "intern/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subdir {
    pub line: u32,
    pub name: &'static str,
    /// Enclosing condition; empty means unconditional.
    pub guard: &'static str,
}

/// Every subdirectory in original order with its guard. The first eleven
/// (through `openvdb`) are unconditional; note `openvdb` is added here
/// regardless of `WITH_OPENVDB`, which gates its use elsewhere.
pub const SUBDIRECTORIES: &[Subdir] = &[
    Subdir { line: 5, name: "clog", guard: "" },
    Subdir { line: 6, name: "ghost", guard: "" },
    Subdir { line: 7, name: "guardedalloc", guard: "" },
    Subdir { line: 8, name: "libmv", guard: "" },
    Subdir { line: 9, name: "memutil", guard: "" },
    Subdir { line: 10, name: "opensubdiv", guard: "" },
    Subdir { line: 11, name: "profile", guard: "" },
    Subdir { line: 12, name: "mikktspace", guard: "" },
    Subdir { line: 13, name: "eigen", guard: "" },
    Subdir { line: 14, name: "sky", guard: "" },
    Subdir { line: 16, name: "openvdb", guard: "" },
    Subdir { line: 19, name: "dualcon", guard: "WITH_MOD_REMESH" },
    Subdir { line: 23, name: "iksolver", guard: "WITH_IK_SOLVER" },
    Subdir { line: 27, name: "itasc", guard: "WITH_IK_ITASC" },
    Subdir { line: 31, name: "cycles", guard: "WITH_CYCLES" },
    Subdir { line: 35, name: "rigidbody", guard: "WITH_BULLET" },
    Subdir { line: 41, name: "utfconv", guard: "WIN32" },
    Subdir { line: 44, name: "uriconvert", guard: "WIN32" },
    Subdir { line: 48, name: "mantaflow", guard: "WITH_MOD_FLUID" },
    Subdir { line: 52, name: "slim", guard: "WITH_UV_SLIM" },
    Subdir { line: 56, name: "quadriflow", guard: "WITH_QUADRIFLOW" },
    Subdir { line: 60, name: "libc_compat", guard: "UNIX AND NOT APPLE" },
    Subdir { line: 64, name: "renderdoc_dynload", guard: "WITH_RENDERDOC" },
    Subdir { line: 70, name: "wayland_dynload", guard: "UNIX AND NOT APPLE && WITH_GHOST_WAYLAND AND WITH_GHOST_WAYLAND_DYNLOAD" },
    Subdir { line: 73, name: "dbus_dynload", guard: "UNIX AND NOT APPLE && WITH_GHOST_DBUS AND WITH_GHOST_DBUS_DYNLOAD" },
    Subdir { line: 78, name: "draco_bridge", guard: "WITH_DRACO" },
    Subdir { line: 82, name: "meshoptimizer_bridge", guard: "WITH_MESHOPTIMIZER" },
    Subdir { line: 86, name: "ktx_bridge", guard: "WITH_KTX" },
];

/// The switches and platform facts this file consults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_mod_remesh: bool,
    pub with_ik_solver: bool,
    pub with_ik_itasc: bool,
    pub with_cycles: bool,
    pub with_bullet: bool,
    pub win32: bool,
    pub with_mod_fluid: bool,
    pub with_uv_slim: bool,
    pub with_quadriflow: bool,
    /// UNIX and not Apple.
    pub unix_not_apple: bool,
    pub with_renderdoc: bool,
    pub with_ghost_wayland: bool,
    pub with_ghost_wayland_dynload: bool,
    pub with_ghost_dbus: bool,
    pub with_ghost_dbus_dynload: bool,
    pub with_draco: bool,
    pub with_meshoptimizer: bool,
    pub with_ktx: bool,
}

/// Ordered subdirectory selection, mirroring the original top to bottom.
pub fn selected_subdirs(o: &BuildOptions) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = SUBDIRECTORIES
        .iter()
        .filter(|s| s.guard.is_empty())
        .map(|s| s.name)
        .collect();
    if o.with_mod_remesh {
        out.push("dualcon");
    }
    if o.with_ik_solver {
        out.push("iksolver");
    }
    if o.with_ik_itasc {
        out.push("itasc");
    }
    if o.with_cycles {
        out.push("cycles");
    }
    if o.with_bullet {
        out.push("rigidbody");
    }
    if o.win32 {
        // Only Windows needs the UTF-16 converter and URI converter.
        out.push("utfconv");
        out.push("uriconvert");
    }
    if o.with_mod_fluid {
        out.push("mantaflow");
    }
    if o.with_uv_slim {
        out.push("slim");
    }
    if o.with_quadriflow {
        out.push("quadriflow");
    }
    if o.unix_not_apple {
        out.push("libc_compat");
    }
    if o.with_renderdoc {
        out.push("renderdoc_dynload");
    }
    if o.unix_not_apple {
        // After "ghost": these use includes defined by GHOST's build file.
        if o.with_ghost_wayland && o.with_ghost_wayland_dynload {
            out.push("wayland_dynload");
        }
        if o.with_ghost_dbus && o.with_ghost_dbus_dynload {
            out.push("dbus_dynload");
        }
    }
    if o.with_draco {
        out.push("draco_bridge");
    }
    if o.with_meshoptimizer {
        out.push("meshoptimizer_bridge");
    }
    if o.with_ktx {
        out.push("ktx_bridge");
    }
    out
}

/// Whether a named subdirectory is selected under these options.
pub fn is_selected(o: &BuildOptions, name: &str) -> bool {
    selected_subdirs(o).contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconditional_core_always_present() {
        let none = BuildOptions::default();
        let selected = selected_subdirs(&none);
        assert_eq!(selected.len(), 11);
        assert_eq!(selected[0], "clog");
        assert_eq!(selected[10], "openvdb");
        assert!(!is_selected(&none, "cycles"));
    }

    #[test]
    fn full_linux_selection_in_order() {
        let o = BuildOptions {
            with_mod_remesh: true,
            with_ik_solver: true,
            with_ik_itasc: true,
            with_cycles: true,
            with_bullet: true,
            win32: false,
            with_mod_fluid: true,
            with_uv_slim: true,
            with_quadriflow: true,
            unix_not_apple: true,
            with_renderdoc: false,
            with_ghost_wayland: true,
            with_ghost_wayland_dynload: true,
            with_ghost_dbus: true,
            with_ghost_dbus_dynload: true,
            with_draco: true,
            with_meshoptimizer: true,
            with_ktx: true,
        };
        let selected = selected_subdirs(&o);
        assert_eq!(selected.len(), SUBDIRECTORIES.len() - 3);
        let ghost = selected.iter().position(|n| *n == "ghost").unwrap();
        let wayland = selected.iter().position(|n| *n == "wayland_dynload").unwrap();
        assert!(wayland > ghost);
        assert!(!selected.contains(&"utfconv"));
    }

    #[test]
    fn dynload_needs_both_switches_and_unix() {
        let mut o = BuildOptions {
            unix_not_apple: true,
            with_ghost_wayland: true,
            ..Default::default()
        };
        assert!(!is_selected(&o, "wayland_dynload"));
        o.with_ghost_wayland_dynload = true;
        assert!(is_selected(&o, "wayland_dynload"));
        o.unix_not_apple = false;
        assert!(!is_selected(&o, "wayland_dynload"));
    }
}
