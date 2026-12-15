//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/intern/wayland_dynload_cursor.c`.
//!
//! Loader for `<wayland-cursor.h>`: dlopens the first candidate library
//! path that opens, registers the exit handler with `atexit`, then
//! resolves every symbol from the X-macro lists in
//! `wayland_dynload_cursor.h`.
//! Any failure after the library is open calls exit before
//! returning false, so the handle never leaks. The dlopen/dlsym/
//! dlclose/atexit calls are recorded as [`LoadAction`]s over a
//! stand-in loader; the init/exit logic is expressed in full. The
//! trailing `WAYLAND_DYNLOAD_VALIDATE` signature check is a
//! compile-time device with no runtime counterpart. Self-contained
//! (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/intern/wayland_dynload_cursor.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: dlopen/dlsym/dlclose/atexit calls recorded as actions over stand-in loader";

/// Global function-pointer table instance in the original.
pub const TABLE_HANDLE: &str = "wayland_dynload_cursor";

/// Candidate library paths, most specific first.
pub const LIBRARY_PATHS: &[&str] = &[
    "libwayland-cursor.so.0",
    "libwayland-cursor.so",
];

/// This library exports no interface data symbols.
pub const INTERFACE_SYMBOLS: &[&str] = &[];

/// Function symbols resolved into the table
/// (`WAYLAND_DYNLOAD_FN` list), in loader order.
pub const FUNCTION_SYMBOLS: &[&str] = &[
    "wl_cursor_theme_load",
    "wl_cursor_theme_destroy",
    "wl_cursor_theme_get_cursor",
    "wl_cursor_image_get_buffer",
    "wl_cursor_frame",
    "wl_cursor_frame_and_duration",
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
    /// `atexit(wayland_dynload_cursor_exit)` registration.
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
pub struct DynloadCursor<L: DynamicLoader> {
    /// Whether `lib` is non-NULL.
    pub lib_open: bool,
    /// Index of the path that opened.
    pub path_index: Option<usize>,
    pub resolved_functions: Vec<&'static str>,
    pub loader: L,
    pub actions: Vec<LoadAction>,
}

impl<L: DynamicLoader> DynloadCursor<L> {
    pub fn new(loader: L) -> Self {
        DynloadCursor {
            lib_open: false,
            path_index: None,
            resolved_functions: Vec::new(),
            loader,
            actions: Vec::new(),
        }
    }

    fn find_symbol(&mut self, symbol: &'static str, _path_lib: &str, _verbose: bool) -> bool {
        self.actions.push(LoadAction::Dlsym { symbol });
        self.loader.find(symbol)
    }

    /// `wayland_dynload_cursor_init`. Returning false after the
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

        for symbol in FUNCTION_SYMBOLS {
            if !self.find_symbol(symbol, paths[path_index], verbose) {
                self.exit();
                return false;
            }
            self.resolved_functions.push(symbol);
        }
        true
    }

    /// `wayland_dynload_cursor_exit`: close the library if open,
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
        let mut loader = DynloadCursor::new(StandInLoader::default());
        assert!(loader.init(true));
        assert!(loader.fully_loaded());
        assert_eq!(loader.path_index, Some(0));
        assert_eq!(loader.resolved_functions.len(), FUNCTION_SYMBOLS.len());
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
        let mut loader = DynloadCursor::new(stand_in);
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
        let mut loader = DynloadCursor::new(stand_in);
        assert!(!loader.init(false));
        // Handle closed on the failure path: no leak.
        assert!(!loader.lib_open);
        assert_eq!(loader.actions.last(), Some(&LoadAction::Dlclose));
    }

    #[test]
    fn atexit_failure_cleans_up() {
        let mut stand_in = StandInLoader::default();
        stand_in.atexit_succeeds = false;
        let mut loader = DynloadCursor::new(stand_in);
        assert!(!loader.init(false));
        assert!(!loader.lib_open);
    }
}
