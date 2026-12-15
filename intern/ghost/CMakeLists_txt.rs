//! Conversion of upstream Blender file `intern/ghost/CMakeLists.txt`.
//!
//! Build description for the `bf_intern_ghost` library: base sources,
//! include dirs and link libs, plus per-backend / per-option appends
//! (IME, OpenGL/Vulkan, GHOST debug, NDOF, headless/SDL/Cocoa/X11/Wayland/
//! Win32, EGL/Metal contexts, system-paths variants, OpenXR) and the
//! compile definitions each option adds. Expressed as plan logic over a
//! config struct; nothing is built. The long Wayland protocol-generation
//! and X11/XR per-file appends are summarized by their defining sources
//! and defines rather than reproduced file-for-file (see STATUS).

pub const ORIGINAL_PATH: &str = "intern/ghost/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 678;
pub const STATUS: &str =
    "written-partial: Wayland protocol-generation commands and exhaustive X11/Wayland/OpenXR per-file source lists summarized";

pub const LIBRARY_NAME: &str = "bf_intern_ghost";

/// Base `INC` (public `.`, guardedalloc).
pub const BASE_INC: &[&str] = &["PUBLIC .", "../guardedalloc"];
/// Base `LIB`.
pub const BASE_LIB: &[&str] = &[
    "PRIVATE bf::blenlib", "PRIVATE bf::dna", "PRIVATE bf::gpu",
    "PRIVATE bf::imbuf", "PRIVATE bf::intern::clog",
];
/// Base `SRC` (always compiled, incl. public + intern headers).
pub const BASE_SRC: &[&str] = &[
    "intern/GHOST_Buttons.cc", "intern/GHOST_CallbackEventConsumer.cc",
    "intern/GHOST_Context.cc", "intern/GHOST_ContextNone.cc",
    "intern/GHOST_EventManager.cc", "intern/GHOST_ISystem.cc",
    "intern/GHOST_ISystemPaths.cc", "intern/GHOST_ModifierKeys.cc",
    "intern/GHOST_PathUtils.cc", "intern/GHOST_Rect.cc",
    "intern/GHOST_System.cc", "intern/GHOST_TimerManager.cc",
    "intern/GHOST_Window.cc", "intern/GHOST_WindowManager.cc",
    "GHOST_CallbackEventConsumer.hh", "GHOST_IContext.hh", "GHOST_IEvent.hh",
    "GHOST_IEventConsumer.hh", "GHOST_ISystem.hh", "GHOST_ISystemPaths.hh",
    "GHOST_ITimerTask.hh", "GHOST_IWindow.hh", "GHOST_Rect.hh",
    "GHOST_Types.hh",
    "intern/GHOST_Buttons.hh", "intern/GHOST_Context.hh",
    "intern/GHOST_ContextNone.hh", "intern/GHOST_Debug.hh",
    "intern/GHOST_Event.hh", "intern/GHOST_EventButton.hh",
    "intern/GHOST_EventCursor.hh", "intern/GHOST_EventDragnDrop.hh",
    "intern/GHOST_EventKey.hh", "intern/GHOST_EventManager.hh",
    "intern/GHOST_EventString.hh", "intern/GHOST_EventTrackpad.hh",
    "intern/GHOST_EventWheel.hh", "intern/GHOST_ModifierKeys.hh",
    "intern/GHOST_PathUtils.hh", "intern/GHOST_System.hh",
    "intern/GHOST_SystemPaths.hh", "intern/GHOST_TimerManager.hh",
    "intern/GHOST_TimerTask.hh", "intern/GHOST_Util.hh",
    "intern/GHOST_Window.hh", "intern/GHOST_WindowManager.hh",
    "intern/GHOST_utildefines.hh", "intern/GHOST_utildefines_variadic.hh",
    // Appended unconditionally after the NDOF block.
    "intern/GHOST_SystemHeadless.hh", "intern/GHOST_WindowNULL.hh",
];

/// CMake options / platform variables the file branches on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GhostBuildConfig {
    pub with_input_ime: bool,
    pub with_opengl_backend: bool,
    pub with_vulkan_backend: bool,
    pub with_metal_backend: bool,
    pub with_ghost_debug: bool,
    pub with_input_ndof: bool,
    pub ndof_include_dirs: bool,
    pub ndof_libraries: bool,
    pub with_headless: bool,
    pub with_ghost_sdl: bool,
    pub apple: bool,
    pub unix: bool,
    pub win32: bool,
    pub with_ghost_x11: bool,
    pub with_ghost_wayland: bool,
    pub with_ghost_xdnd: bool,
    pub x11_xf86keysym: bool,
    pub with_x11_xfixes: bool,
    pub with_x11_xinput: bool,
    pub with_ghost_wayland_dynload: bool,
    pub with_ghost_csd: bool,
    pub have_memfd_create: bool,
    pub wayland_app_id: String,
    pub with_ghost_dbus: bool,
    pub with_ghost_dbus_dynload: bool,
    pub with_install_portable: bool,
    pub with_python_module: bool,
    pub install_prefix: String,
    pub install_libdir: String,
    pub with_xr_openxr: bool,
}

/// Resolved build plan (`blender_add_lib` arguments + definitions).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildPlan {
    pub library: &'static str,
    pub src: Vec<&'static str>,
    pub inc: Vec<&'static str>,
    pub inc_sys: Vec<&'static str>,
    pub lib: Vec<&'static str>,
    pub definitions: Vec<String>,
}
impl BuildPlan {
    fn define(&mut self, d: &str) {
        self.definitions.push(d.to_string());
    }
}

/// Which windowing backend the if/elseif chain selects, in upstream order:
/// headless, SDL, Cocoa (Apple w/o X11), X11/Wayland, Win32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Headless,
    Sdl,
    Cocoa,
    X11Wayland,
    Win32,
    None,
}
pub fn select_backend(c: &GhostBuildConfig) -> Backend {
    if c.with_headless {
        Backend::Headless
    } else if c.with_ghost_sdl {
        Backend::Sdl
    } else if c.apple && !c.with_ghost_x11 {
        Backend::Cocoa
    } else if c.with_ghost_x11 || c.with_ghost_wayland {
        Backend::X11Wayland
    } else if c.win32 {
        Backend::Win32
    } else {
        Backend::None
    }
}

/// Compute the plan exactly along the upstream branch structure.
pub fn build_plan(c: &GhostBuildConfig) -> BuildPlan {
    let mut p = BuildPlan {
        library: LIBRARY_NAME,
        src: BASE_SRC.to_vec(),
        inc: BASE_INC.to_vec(),
        inc_sys: Vec::new(),
        lib: BASE_LIB.to_vec(),
        definitions: Vec::new(),
    };
    if c.with_input_ime {
        p.define("WITH_INPUT_IME");
    }
    if c.with_opengl_backend {
        p.lib.push("bf::dependencies::optional::opengl");
        p.define("WITH_OPENGL_BACKEND");
    }
    if c.with_vulkan_backend {
        p.src.extend(["intern/GHOST_ContextVK.cc", "intern/GHOST_ContextVK.hh"]);
        p.inc_sys.push("${VULKAN_INCLUDE_DIRS}");
        p.lib.push("bf::dependencies::optional::vulkan");
        p.define("WITH_VULKAN_BACKEND");
    }
    if c.with_ghost_debug {
        p.src.extend(["intern/GHOST_EventPrinter.cc", "intern/GHOST_EventPrinter.hh"]);
        p.define("WITH_GHOST_DEBUG");
    }
    if c.with_input_ndof {
        p.define("WITH_INPUT_NDOF");
        p.src.extend(["intern/GHOST_NDOFManager.cc", "intern/GHOST_NDOFManager.hh"]);
        if c.ndof_include_dirs {
            p.inc_sys.push("${NDOF_INCLUDE_DIRS}");
        }
        if c.ndof_libraries {
            p.lib.push("${NDOF_LIBRARIES}");
        }
    }
    match select_backend(c) {
        Backend::Headless => p.define("WITH_HEADLESS"),
        Backend::Sdl => {
            p.src.extend([
                "intern/GHOST_SystemSDL.cc", "intern/GHOST_WindowSDL.cc",
                "intern/GHOST_SystemSDL.hh", "intern/GHOST_WindowSDL.hh",
            ]);
            // SDL/OpenGL uses ContextSDL; SDL/Vulkan the common ContextVK.
            if c.with_opengl_backend {
                p.src.extend(["intern/GHOST_ContextSDL.cc", "intern/GHOST_ContextSDL.hh"]);
            }
            p.define("WITH_GHOST_SDL");
            p.lib.push("bf::dependencies::optional::sdl");
        }
        Backend::Cocoa => {
            p.src.extend([
                "intern/GHOST_GestureHandlerCocoa.mm",
                "intern/GHOST_SystemCocoa.mm", "intern/GHOST_WindowCocoa.mm",
                "intern/GHOST_SystemCocoa.hh", "intern/GHOST_WindowCocoa.hh",
            ]);
            if c.with_input_ndof {
                p.src.extend(["intern/GHOST_NDOFManagerCocoa.mm",
                              "intern/GHOST_NDOFManagerCocoa.hh"]);
            }
        }
        Backend::X11Wayland => {
            if c.with_ghost_x11 {
                p.inc_sys.push("${X11_INCLUDE_DIR}");
                p.lib.push("${X11_LIBRARIES}");
                p.src.extend(["intern/GHOST_SystemX11.cc", "intern/GHOST_WindowX11.cc",
                              "intern/GHOST_SystemX11.hh", "intern/GHOST_WindowX11.hh"]);
                if c.with_opengl_backend {
                    p.src.extend(["intern/GHOST_ContextGLX.cc",
                                  "intern/GHOST_ContextGLX.hh"]);
                }
                if c.with_ghost_xdnd {
                    p.define("WITH_XDND");
                    p.src.extend(["intern/GHOST_DropTargetX11.cc",
                                  "intern/GHOST_DropTargetX11.hh"]);
                }
                if c.x11_xf86keysym {
                    p.define("WITH_XF86KEYSYM");
                }
                if c.with_x11_xfixes {
                    p.define("WITH_X11_XFIXES");
                }
                if c.with_x11_xinput {
                    p.define("WITH_X11_XINPUT");
                }
                p.define("WITH_GHOST_X11");
            }
            if c.with_ghost_wayland {
                p.inc_sys.push("${WAYLAND_INCLUDE_DIRS}");
                p.lib.push("${WAYLAND_LIBRARIES}");
                if c.with_ghost_wayland_dynload {
                    p.define("WITH_GHOST_WAYLAND_DYNLOAD");
                }
                if c.with_ghost_csd {
                    p.src.extend(["intern/GHOST_WindowWaylandCSD.cc",
                                  "intern/GHOST_WindowWaylandCSD.hh"]);
                    p.define("WITH_GHOST_CSD");
                }
                // CheckSymbolExists(memfd_create) under _GNU_SOURCE.
                if c.have_memfd_create {
                    p.define("HAVE_MEMFD_CREATE");
                }
                p.src.extend(["intern/GHOST_SystemWayland.cc",
                              "intern/GHOST_WindowWayland.cc",
                              "intern/GHOST_SystemWayland.hh",
                              "intern/GHOST_WindowWayland.hh"]);
                p.define("WITH_GHOST_WAYLAND");
                if !c.wayland_app_id.is_empty() {
                    p.definitions.push(format!(
                        "WITH_GHOST_WAYLAND_APP_ID={}", c.wayland_app_id));
                }
            }
            if c.with_ghost_dbus {
                p.src.extend(["intern/GHOST_Dbus.cc", "intern/GHOST_Dbus.hh"]);
                p.define("WITH_GHOST_DBUS");
                if c.with_ghost_dbus_dynload {
                    p.define("WITH_GHOST_DBUS_DYNLOAD");
                }
            }
            if c.with_input_ndof {
                p.src.extend(["intern/GHOST_NDOFManagerX11.cc",
                              "intern/GHOST_NDOFManagerX11.hh"]);
            }
        }
        Backend::Win32 => {
            p.inc_sys.push("${WINTAB_INC}");
            p.src.extend([
                "intern/GHOST_ContextD3D.cc", "intern/GHOST_DropTargetWin32.cc",
                "intern/GHOST_SystemWin32.cc", "intern/GHOST_TrackpadWin32.cc",
                "intern/GHOST_WindowWin32.cc", "intern/GHOST_Wintab.cc",
                "intern/GHOST_ContextD3D.hh", "intern/GHOST_DropTargetWin32.hh",
                "intern/GHOST_SystemWin32.hh", "intern/GHOST_TaskbarWin32.hh",
                "intern/GHOST_TrackpadWin32.hh", "intern/GHOST_WindowWin32.hh",
                "intern/GHOST_Wintab.hh",
                "../../extern/wintab/include/pktdef.h",
                "../../extern/wintab/include/wintab.h",
                "intern/GHOST_ContextWGL.cc", "intern/GHOST_ContextWGL.hh",
            ]);
            if c.with_input_ime {
                p.src.extend(["intern/GHOST_ImeWin32.cc", "intern/GHOST_ImeWin32.hh"]);
            }
            if c.with_input_ndof {
                p.src.extend(["intern/GHOST_NDOFManagerWin32.cc",
                              "intern/GHOST_NDOFManagerWin32.hh"]);
            }
        }
        Backend::None => {}
    }
    if c.unix && !c.apple && c.with_opengl_backend {
        p.src.extend(["intern/GHOST_ContextEGL.cc", "intern/GHOST_ContextEGL.hh"]);
    }
    if c.apple {
        p.src.extend(["intern/GHOST_ContextMTL.mm", "intern/GHOST_ContextMTL.hh"]);
    }
    // System-paths variant.
    if c.apple {
        p.src.extend(["intern/GHOST_SystemPathsCocoa.hh",
                      "intern/GHOST_SystemPathsCocoa.mm"]);
    } else if c.unix {
        p.src.extend(["intern/GHOST_SystemPathsUnix.cc",
                      "intern/GHOST_SystemPathsUnix.hh"]);
        if !c.with_install_portable {
            p.definitions.push(format!("PREFIX=\"{}\"", c.install_prefix));
            if !c.with_python_module {
                let lib = if c.install_libdir.is_empty() {
                    "lib"
                } else {
                    c.install_libdir.as_str()
                };
                p.definitions.push(format!("BLENDER_INSTALL_LIBDIR=\"{lib}\""));
            }
        }
    } else if c.win32 {
        p.src.extend(["intern/GHOST_SystemPathsWin32.cc",
                      "intern/GHOST_SystemPathsWin32.hh"]);
        p.inc.push("../utfconv");
    }
    if c.with_xr_openxr {
        p.src.extend(["intern/GHOST_XrContext.cc", "intern/GHOST_XrSession.cc",
                      "GHOST_IXrContext.hh", "GHOST_Xr-api.hh"]);
        if c.apple {
            p.src.push("intern/GHOST_XrGraphicsBindingMetal.mm");
        }
        if c.win32 {
            p.src.push("intern/GHOST_XrGraphicsBindingD3D.cc");
        }
        p.lib.push("bf::dependencies::optional::openxr");
        let mut xr_defines = vec!["WITH_XR_OPENXR".to_string()];
        if c.with_opengl_backend {
            xr_defines.push("XR_USE_GRAPHICS_API_OPENGL".into());
        }
        if c.with_vulkan_backend {
            xr_defines.push("XR_USE_GRAPHICS_API_VULKAN".into());
            p.src.push("intern/GHOST_XrGraphicsBindingVulkan.cc");
        }
        if c.with_metal_backend {
            xr_defines.push("XR_USE_GRAPHICS_API_METAL".into());
        }
        if c.win32 {
            xr_defines.push("XR_OS_WINDOWS".into());
            xr_defines.push("XR_USE_PLATFORM_WIN32".into());
        } else if c.unix && !c.apple {
            xr_defines.push("XR_OS_LINUX".into());
            if c.with_ghost_wayland {
                xr_defines.push("XR_USE_PLATFORM_WAYLAND".into());
            }
            if c.with_ghost_x11 {
                xr_defines.push("XR_USE_PLATFORM_EGL".into());
                xr_defines.push("XR_USE_PLATFORM_XLIB".into());
            }
        }
        p.definitions.extend(xr_defines);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    fn linux_x11() -> GhostBuildConfig {
        GhostBuildConfig {
            with_opengl_backend: true, unix: true, with_ghost_x11: true,
            install_prefix: "/usr".into(), ..Default::default()
        }
    }
    #[test]
    fn backend_selection_order() {
        let mut c = linux_x11();
        assert_eq!(select_backend(&c), Backend::X11Wayland);
        c.with_headless = true;
        assert_eq!(select_backend(&c), Backend::Headless);
        let mac = GhostBuildConfig { apple: true, unix: true, ..Default::default() };
        assert_eq!(select_backend(&mac), Backend::Cocoa);
        let mac_x11 = GhostBuildConfig { with_ghost_x11: true, ..mac.clone() };
        assert_eq!(select_backend(&mac_x11), Backend::X11Wayland);
    }
    #[test]
    fn linux_plan() {
        let p = build_plan(&linux_x11());
        assert_eq!(p.library, "bf_intern_ghost");
        assert!(p.src.contains(&"intern/GHOST_Rect.cc"));
        assert!(p.src.contains(&"intern/GHOST_ContextGLX.cc"));
        assert!(p.src.contains(&"intern/GHOST_ContextEGL.cc"));
        assert!(p.src.contains(&"intern/GHOST_SystemPathsUnix.cc"));
        assert!(p.definitions.iter().any(|d| d == "WITH_GHOST_X11"));
        assert!(p.definitions.iter().any(|d| d == "PREFIX=\"/usr\""));
        assert!(p.definitions.iter().any(|d| d == "BLENDER_INSTALL_LIBDIR=\"lib\""));
        // Portable install drops both defines.
        let portable = GhostBuildConfig { with_install_portable: true, ..linux_x11() };
        let p = build_plan(&portable);
        assert!(!p.definitions.iter().any(|d| d.starts_with("PREFIX")));
    }
    #[test]
    fn xr_defines() {
        let c = GhostBuildConfig {
            with_xr_openxr: true, with_vulkan_backend: true, ..linux_x11()
        };
        let p = build_plan(&c);
        for d in ["WITH_XR_OPENXR", "XR_USE_GRAPHICS_API_OPENGL",
                  "XR_USE_GRAPHICS_API_VULKAN", "XR_OS_LINUX",
                  "XR_USE_PLATFORM_EGL", "XR_USE_PLATFORM_XLIB"] {
            assert!(p.definitions.iter().any(|x| x == d), "{d}");
        }
    }
}
