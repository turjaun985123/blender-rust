//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/intern/wayland_dynload_client.c`.
//!
//! Loader for `<wayland-client.h>`: dlopens the first candidate library
//! path that opens, registers the exit handler with `atexit`, then
//! resolves every symbol from the X-macro lists in
//! `wayland_dynload_client.h`, copying the interface structs out first.
//! Any failure after the library is open calls exit before
//! returning false, so the handle never leaks. The dlopen/dlsym/
//! dlclose/atexit calls are recorded as [`LoadAction`]s over a
//! stand-in loader; the init/exit logic is expressed in full. The
//! trailing `WAYLAND_DYNLOAD_VALIDATE` signature check is a
//! compile-time device with no runtime counterpart. Self-contained
//! (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/intern/wayland_dynload_client.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 90;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: dlopen/dlsym/dlclose/atexit calls recorded as actions over stand-in loader";

/// Global function-pointer table instance in the original.
pub const TABLE_HANDLE: &str = "wayland_dynload_client";

/// Candidate library paths, most specific first.
pub const LIBRARY_PATHS: &[&str] = &[
    "libwayland-client.so.0",
    "libwayland-client.so",
];

/// Interface data symbols copied out of the library first
/// (`WAYLAND_DYNLOAD_IFACE` list), before the function symbols.
pub const INTERFACE_SYMBOLS: &[&str] = &[
    "wl_buffer_interface",
    "wl_callback_interface",
    "wl_compositor_interface",
    "wl_data_device_interface",
    "wl_data_device_manager_interface",
    "wl_data_source_interface",
    "wl_keyboard_interface",
    "wl_output_interface",
    "wl_pointer_interface",
    "wl_region_interface",
    "wl_registry_interface",
    "wl_seat_interface",
    "wl_shm_interface",
    "wl_shm_pool_interface",
    "wl_subcompositor_interface",
    "wl_subsurface_interface",
    "wl_surface_interface",
    "wl_touch_interface",
];

/// Function symbols resolved into the table
/// (`WAYLAND_DYNLOAD_FN` list), in loader order.
pub const FUNCTION_SYMBOLS: &[&str] = &[
    "wl_display_connect",
    "wl_display_disconnect",
    "wl_display_dispatch",
    "wl_display_dispatch_pending",
    "wl_display_dispatch_queue",
    "wl_display_dispatch_queue_pending",
    "wl_display_create_queue",
    "wl_display_get_fd",
    "wl_display_get_protocol_error",
    "wl_display_prepare_read",
    "wl_display_prepare_read_queue",
    "wl_display_read_events",
    "wl_display_cancel_read",
    "wl_display_roundtrip",
    "wl_display_flush",
    "wl_display_get_error",
    "wl_event_queue_destroy",
    "wl_log_set_handler_client",
    "wl_proxy_add_listener",
    "wl_proxy_create_wrapper",
    "wl_proxy_destroy",
    "wl_proxy_wrapper_destroy",
    "wl_proxy_marshal_flags",
    "wl_proxy_marshal_array_flags",
    "wl_proxy_set_queue",
    "wl_proxy_set_user_data",
    "wl_proxy_get_user_data",
    "wl_proxy_get_version",
    "wl_proxy_get_tag",
    "wl_proxy_set_tag",
];

/// External OS operations the original performs, recorded instead
/// of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadAction {
    /// `dlopen(path, RTLD_NOW)` attempt via the utils helper.
    Dlopen { path: &'static str },
    /// `fprintf(stderr, "Unable to find '<last path>'")` when no
    /// candidate opens and verbose is set.
    ReportLibraryNotFound { path: &'static str },
    /// `atexit(wayland_dynload_client_exit)` registration.
    RegisterAtexit,
    /// `dlsym(lib, symbol)` via the utils helper.
    Dlsym { symbol: &'static str },
    /// `memcpy(&symbol, symbol_val, sizeof(symbol))` for an
    /// interface struct.
    CopyInterface { symbol: &'static str },
    /// `dlclose(lib)` in exit (errors ignored).
    Dlclose,
}

/// Stand-in for `<dlfcn.h>` plus `atexit`: which paths open, which
/// symbols resolve, whether atexit registration succeeds.
pub trait DynamicLoader {
    fn open(&mut self, path: &str) -> bool;
    fn find(&mut self, symbol: &str) -> bool;
    fn register_atexit(&mut self) -> bool;
}

/// Loader stand-in backed by fixed availability sets; by default
/// everything is available.
#[derive(Debug, Clone)]
pub struct StandInLoader {
    pub available_paths: Vec<String>,
    pub available_symbols: Vec<String>,
    pub atexit_succeeds: bool,
}

impl Default for StandInLoader {
    fn default() -> Self {
        StandInLoader {
            available_paths: LIBRARY_PATHS.iter().map(|s| s.to_string()).collect(),
            available_symbols: INTERFACE_SYMBOLS
                .iter()
                .chain(FUNCTION_SYMBOLS.iter())
                .map(|s| s.to_string())
                .collect(),
            atexit_succeeds: true,
        }
    }
}

impl DynamicLoader for StandInLoader {
    fn open(&mut self, path: &str) -> bool {
        self.available_paths.iter().any(|p| p == path)
    }
    fn find(&mut self, symbol: &str) -> bool {
        self.available_symbols.iter().any(|s| s == symbol)
    }
    fn register_atexit(&mut self) -> bool {
        self.atexit_succeeds
    }
}

/// The loader state: the static library handle plus resolved
/// symbols (the function-pointer table contents).
#[derive(Debug)]
pub struct DynloadClient<L: DynamicLoader> {
    /// Whether `lib` is non-NULL.
    pub lib_open: bool,
    /// Index of the path that opened.
    pub path_index: Option<usize>,
    pub resolved_functions: Vec<&'static str>,
    pub resolved_interfaces: Vec<&'static str>,
    pub loader: L,
    pub actions: Vec<LoadAction>,
}

impl<L: DynamicLoader> DynloadClient<L> {
    pub fn new(loader: L) -> Self {
        DynloadClient {
            lib_open: false,
            path_index: None,
            resolved_functions: Vec::new(),
            resolved_interfaces: Vec::new(),
            loader,
            actions: Vec::new(),
        }
    }

    fn find_symbol(&mut self, symbol: &'static str, _path_lib: &str, _verbose: bool) -> bool {
        self.actions.push(LoadAction::Dlsym { symbol });
        self.loader.find(symbol)
    }

    /// `wayland_dynload_client_init`. Returning false after the
    /// library was opened always goes through exit first, so the
    /// handle is never leaked.
    pub fn init(&mut self, verbose: bool) -> bool {
        let paths = LIBRARY_PATHS;
        let mut opened = None;
        for (index, path) in paths.iter().enumerate() {
            self.actions.push(LoadAction::Dlopen { path });
            if self.loader.open(path) {
                opened = Some(index);
                break;
            }
        }
        let path_index = match opened {
            Some(index) => index,
            None => {
                if verbose {
                    self.actions.push(LoadAction::ReportLibraryNotFound {
                        path: paths[paths.len() - 1],
                    });
                }
                return false;
            }
        };
        self.lib_open = true;
        self.path_index = Some(path_index);

        self.actions.push(LoadAction::RegisterAtexit);
        if !self.loader.register_atexit() {
            self.exit();
            return false;
        }

        // Interface structs are memcpy'ed out of the library first.
        for symbol in INTERFACE_SYMBOLS {
            if !self.find_symbol(symbol, paths[path_index], verbose) {
                self.exit();
                return false;
            }
            self.actions.push(LoadAction::CopyInterface { symbol });
            self.resolved_interfaces.push(symbol);
        }

        for symbol in FUNCTION_SYMBOLS {
            if !self.find_symbol(symbol, paths[path_index], verbose) {
                self.exit();
                return false;
            }
            self.resolved_functions.push(symbol);
        }
        true
    }

    /// `wayland_dynload_client_exit`: close the library if open,
    /// ignoring errors; safe to call repeatedly.
    pub fn exit(&mut self) {
        if self.lib_open {
            self.actions.push(LoadAction::Dlclose);
            self.lib_open = false;
        }
    }

    /// Whether init completed with every symbol resolved.
    pub fn fully_loaded(&self) -> bool {
        self.lib_open && self.resolved_functions.len() == FUNCTION_SYMBOLS.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_resolves_everything() {
        let mut loader = DynloadClient::new(StandInLoader::default());
        assert!(loader.init(true));
        assert!(loader.fully_loaded());
        assert_eq!(loader.path_index, Some(0));
        assert_eq!(loader.resolved_functions.len(), FUNCTION_SYMBOLS.len());
        assert_eq!(loader.resolved_interfaces.len(), 18);
        loader.exit();
        assert!(!loader.lib_open);
        // Exit is idempotent.
        let actions = loader.actions.len();
        loader.exit();
        assert_eq!(loader.actions.len(), actions);
    }

    #[test]
    fn missing_library_reports_last_path() {
        let mut stand_in = StandInLoader::default();
        stand_in.available_paths.clear();
        let mut loader = DynloadClient::new(stand_in);
        assert!(!loader.init(true));
        assert!(!loader.lib_open);
        assert_eq!(
            loader.actions.last(),
            Some(&LoadAction::ReportLibraryNotFound {
                path: LIBRARY_PATHS[LIBRARY_PATHS.len() - 1]
            })
        );
    }

    #[test]
    fn missing_symbol_cleans_up() {
        let mut stand_in = StandInLoader::default();
        stand_in
            .available_symbols
            .retain(|s| s != FUNCTION_SYMBOLS[0]);
        let mut loader = DynloadClient::new(stand_in);
        assert!(!loader.init(false));
        // Handle closed on the failure path: no leak.
        assert!(!loader.lib_open);
        assert_eq!(loader.actions.last(), Some(&LoadAction::Dlclose));
    }

    #[test]
    fn atexit_failure_cleans_up() {
        let mut stand_in = StandInLoader::default();
        stand_in.atexit_succeeds = false;
        let mut loader = DynloadClient::new(stand_in);
        assert!(!loader.init(false));
        assert!(!loader.lib_open);
    }
}
