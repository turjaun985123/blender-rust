//! Build description of the window-manager library as data: include
//! directories, sources, link libraries and the conditional additions
//! driven by build options. Mirrors the upstream CMake target
//! `bf_windowmanager` (alias `bf::windowmanager`), which depends on the
//! RNA target for the generated `RNA_prototypes.hh`.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_windowmanager";
pub const LIBRARY_ALIAS: &str = "bf::windowmanager";
pub const DEPENDS_ON: &[&str] = &["bf_rna"];
pub const TEST_SUITE: &str = "windowmanager";
pub const TEST_SOURCES: &[&str] = &["intern/wm_dragdrop_test.cc"];

pub const INCLUDE_DIRS: &[&str] = &[
    ".",
    "gizmo",
    "gizmo/intern",
    "../compositor",
    "../editors/include",
    "../editors/interface",
    "../gpu",
    "../makesrna",
    "../../../intern/memutil",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

pub const SOURCES: &[&str] = &[
    "intern/wm.cc",
    "intern/wm_cursors.cc",
    "intern/wm_dragdrop.cc",
    "intern/wm_draw.cc",
    "intern/wm_event_query.cc",
    "intern/wm_event_system.cc",
    "intern/wm_files.cc",
    "intern/wm_files_colorspace.cc",
    "intern/wm_files_link.cc",
    "intern/wm_gesture.cc",
    "intern/wm_gesture_ops.cc",
    "intern/wm_init_exit.cc",
    "intern/wm_jobs.cc",
    "intern/wm_keymap.cc",
    "intern/wm_keymap_utils.cc",
    "intern/wm_menu_type.cc",
    "intern/wm_operator_props.cc",
    "intern/wm_operator_type.cc",
    "intern/wm_operator_utils.cc",
    "intern/wm_operators.cc",
    "intern/wm_panel_type.cc",
    "intern/wm_platform.cc",
    "intern/wm_platform_support.cc",
    "intern/wm_playanim.cc",
    "intern/wm_splash_screen.cc",
    "intern/wm_stereo.cc",
    "intern/wm_subwindow.cc",
    "intern/wm_surface.cc",
    "intern/wm_toolsystem.cc",
    "intern/wm_tooltip.cc",
    "intern/wm_uilist_type.cc",
    "intern/wm_utils.cc",
    "intern/wm_window.cc",
    "intern/wm_window_ime_draw.cc",
    "gizmo/intern/wm_gizmo.cc",
    "gizmo/intern/wm_gizmo_group.cc",
    "gizmo/intern/wm_gizmo_group_type.cc",
    "gizmo/intern/wm_gizmo_map.cc",
    "gizmo/intern/wm_gizmo_target_props.cc",
    "gizmo/intern/wm_gizmo_type.cc",
    "message_bus/intern/wm_message_bus.cc",
    "message_bus/intern/wm_message_bus_remote_io.cc",
    "message_bus/intern/wm_message_bus_rna.cc",
    "message_bus/intern/wm_message_bus_static.cc",
    "WM_api.hh",
    "WM_keymap.hh",
    "WM_message.hh",
    "WM_toolsystem.hh",
    "WM_types.hh",
    "wm.hh",
    "wm_cursors.hh",
    "wm_draw.hh",
    "wm_event_system.hh",
    "wm_event_types.hh",
    "wm_files.hh",
    "wm_surface.hh",
    "wm_window.hh",
    "intern/wm_platform_support.hh",
    "intern/wm_window_private.hh",
    "gizmo/WM_gizmo_api.hh",
    "gizmo/WM_gizmo_types.hh",
    "gizmo/wm_gizmo_fn.hh",
    "gizmo/wm_gizmo_wmapi.hh",
    "gizmo/intern/wm_gizmo_intern.hh",
    "message_bus/intern/wm_message_bus_intern.hh",
    "message_bus/wm_message_bus.hh",
];

pub const LIBRARIES: &[&str] = &[
    "PRIVATE bf::asset_system",
    "PRIVATE bf::blenfont",
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blenloader",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::bmesh",
    "PRIVATE bf::depsgraph",
    "PRIVATE bf::dna",
    "PRIVATE bf::draw",
    "bf_editor_screen",
    "bf_editor_undo",
    "PRIVATE bf::gpu",
    "PRIVATE bf::imbuf",
    "PRIVATE bf::imbuf::movie",
    "PRIVATE bf::intern::clog",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::intern::profile",
    "PRIVATE bf::animrig",
    "PRIVATE bf::nodes",
    "PRIVATE bf::render",
    "PRIVATE bf::sequencer",
    "bf_intern_ghost",
    "bf_compositor",
    "PRIVATE bf::dependencies::optional::ffmpeg",
    "PRIVATE bf::dependencies::optional::audaspace",
];

/// Build options that change this target's sources, includes, libraries
/// or compile definitions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub headless: bool,
    pub ghost_wayland: bool,
    pub ghost_csd: bool,
    pub cycles: bool,
    pub opengl_backend: bool,
    pub vulkan_backend: bool,
    pub python: bool,
    pub python_module: bool,
    pub buildinfo: bool,
    pub input_ndof: bool,
    pub input_ime: bool,
    pub xr_openxr: bool,
    pub gtests: bool,
}

/// Fully resolved target description for a set of options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolvedTarget {
    pub include_dirs: Vec<&'static str>,
    pub sources: Vec<&'static str>,
    pub libraries: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    /// Files generated at build time (data-to-C conversions).
    pub generated: Vec<&'static str>,
    pub test_sources: Vec<&'static str>,
}

pub fn resolve(opts: &BuildOptions) -> ResolvedTarget {
    let mut r = ResolvedTarget {
        include_dirs: INCLUDE_DIRS.to_vec(),
        sources: SOURCES.to_vec(),
        libraries: LIBRARIES.to_vec(),
        ..Default::default()
    };
    if opts.headless {
        r.definitions.push("WITH_HEADLESS");
    } else {
        // SVG cursors come from the editor datafiles.
        r.libraries.push("PRIVATE bf::editor::datafiles");
    }
    if opts.ghost_wayland {
        r.sources.extend(["intern/wm_window_icon.cc", "intern/wm_window_icon.hh"]);
        r.generated.push("blender_app_icon.svg.c");
        r.definitions.push("WITH_GHOST_WAYLAND");
    }
    if opts.ghost_csd {
        r.sources.extend(["intern/wm_window_csd_draw.cc", "intern/wm_window_csd_layout.cc"]);
        r.definitions.push("WITH_GHOST_CSD");
    }
    if opts.cycles {
        r.definitions.push("WITH_CYCLES");
    }
    if opts.opengl_backend {
        r.definitions.push("WITH_OPENGL_BACKEND");
    }
    if opts.vulkan_backend {
        r.definitions.push("WITH_VULKAN_BACKEND");
    }
    if opts.python {
        r.include_dirs.push("../python");
        r.definitions.push("WITH_PYTHON");
        if opts.python_module {
            r.definitions.push("WITH_PYTHON_MODULE");
        }
    }
    if opts.buildinfo {
        r.definitions.push("WITH_BUILDINFO");
    }
    if opts.input_ndof {
        r.definitions.push("WITH_INPUT_NDOF");
    }
    if opts.input_ime {
        r.definitions.push("WITH_INPUT_IME");
    }
    if opts.xr_openxr {
        r.definitions.push("WITH_XR_OPENXR");
        r.include_dirs.push("xr");
        r.sources.extend([
            "xr/intern/wm_xr.cc",
            "xr/intern/wm_xr_action.cc",
            "xr/intern/wm_xr_actionmap.cc",
            "xr/intern/wm_xr_draw.cc",
            "xr/intern/wm_xr_location_scouting.cc",
            "xr/intern/wm_xr_operators.cc",
            "xr/intern/wm_xr_session.cc",
            "xr/wm_xr.hh",
            "xr/intern/wm_xr_intern.hh",
        ]);
    }
    if opts.gtests {
        r.test_sources = TEST_SOURCES.to_vec();
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_target() {
        let r = resolve(&BuildOptions::default());
        assert_eq!(r.sources.len(), SOURCES.len());
        assert!(r.sources.contains(&"intern/wm.cc"));
        assert!(r.libraries.contains(&"bf_intern_ghost"));
        // Not headless by default: SVG cursor datafiles are linked.
        assert!(r.libraries.iter().any(|l| l.contains("datafiles")));
        assert!(r.test_sources.is_empty());
    }

    #[test]
    fn conditionals() {
        let opts = BuildOptions {
            headless: true,
            ghost_wayland: true,
            python: true,
            python_module: true,
            xr_openxr: true,
            gtests: true,
            ..Default::default()
        };
        let r = resolve(&opts);
        assert!(r.definitions.contains(&"WITH_HEADLESS"));
        assert!(!r.libraries.iter().any(|l| l.contains("datafiles")));
        assert!(r.sources.contains(&"xr/intern/wm_xr_session.cc"));
        assert!(r.include_dirs.contains(&"../python"));
        assert_eq!(r.test_sources, TEST_SOURCES);
        assert_eq!(r.generated, ["blender_app_icon.svg.c"]);
    }
}
