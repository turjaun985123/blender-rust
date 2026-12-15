//! Rust counterpart of upstream Blender file
//! `intern/dbus_dynload/intern/dbus_dynload.c`.
//!
//! The loader: `dbus_dynload_init` opens libdbus by soname and
//! resolves every wrapper symbol into the public `DBusDynload`
//! table. If any symbol is missing the table is zeroed, the
//! library is closed, and initialization reports failure, leaving
//! the module in its initial state so a later call can retry. The
//! library is deliberately never unloaded on success: D-Bus is used
//! from a background thread that may still be running at exit, so
//! there is no `atexit` handler (unlike `wayland_dynload`).
//!
//! The initialization state machine is real logic. The OS calls
//! (`dlopen`/`dlsym`/`dlclose`) go through the [`LibraryLoader`]
//! stand-in trait, the function table holds resolved addresses,
//! and stderr diagnostics are recorded as [`Action::Stderr`]
//! values. The trailing signature-validation re-include of the
//! header (`DBUS_DYNLOAD_VALIDATE`) is a compile-time check with no
//! runtime counterpart; the symbol list below is the single source
//! both the table and the resolution loop are generated from, which
//! is the invariant that check protects.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/intern/dbus_dynload.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dlopen/dlsym/dlclose OS calls via LibraryLoader stand-in trait, function table holds addresses, fprintf(stderr) recorded as actions; init state machine and failure rollback are real";

/// Library paths tried, in order: the versioned soname first, then
/// the unversioned linker name.
pub const LIBRARY_PATHS: &[&str] = &["libdbus-1.so.3", "libdbus-1.so"];

/// Every symbol resolved into the table, in `DBusDynload` field
/// order (the `DBUS_DYNLOAD_FN` expansion of `dbus_dynload.h`).
pub const SYMBOL_NAMES: &[&str] = &[
    "dbus_error_init",
    "dbus_error_is_set",
    "dbus_error_free",
    "dbus_message_new_method_call",
    "dbus_message_append_args",
    "dbus_message_is_signal",
    "dbus_message_unref",
    "dbus_connection_send_with_reply_and_block",
    "dbus_connection_read_write_dispatch",
    "dbus_connection_get_dispatch_status",
    "dbus_connection_get_unix_fd",
    "dbus_connection_set_exit_on_disconnect",
    "dbus_connection_add_filter",
    "dbus_connection_flush",
    "dbus_connection_close",
    "dbus_connection_unref",
    "dbus_message_iter_init",
    "dbus_message_iter_next",
    "dbus_message_iter_get_arg_type",
    "dbus_message_iter_recurse",
    "dbus_message_iter_get_basic",
    "dbus_bus_get_private",
    "dbus_bus_add_match",
];

/// Opaque handle of an opened shared library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicLibrary(pub u64);

/// The OS dynamic-loading operations, as a stand-in trait:
/// `open` is `dlopen(path, RTLD_NOW)`, `find` is `dlsym`, and
/// `close` is `dlclose`.
pub trait LibraryLoader {
    fn open(&mut self, path: &str) -> Option<DynamicLibrary>;
    fn find(&mut self, lib: DynamicLibrary, symbol: &str) -> Option<usize>;
    fn close(&mut self, lib: DynamicLibrary);
}

/// An external effect the original performs, recorded instead of
/// executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// A `fprintf(stderr, ...)` diagnostic, newline included.
    Stderr(String),
    /// `dlclose` of the library after a failed symbol resolution.
    /// Recorded separately from the loader call so tests can assert
    /// the rollback happened exactly once. (Never recorded on
    /// success: the library stays loaded for the process lifetime.)
    LibraryClosed(DynamicLibrary),
}

/// The module state: the original's public `dbus_dynload` table
/// plus its file-static library handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbusDynloadState {
    /// Resolved symbol addresses in [`SYMBOL_NAMES`] order; `None`
    /// is a `NULL` function pointer.
    pub table: [Option<usize>; SYMBOL_NAMES.len()],
    /// The opened library, once initialization has succeeded.
    pub lib: Option<DynamicLibrary>,
    /// Which of [`LIBRARY_PATHS`] the library was opened from.
    pub path_index: Option<usize>,
}

impl Default for DbusDynloadState {
    fn default() -> Self {
        Self::new()
    }
}

impl DbusDynloadState {
    /// Initial state: zeroed table, no library
    /// (`struct DBusDynload dbus_dynload = {NULL}`, `lib = NULL`).
    pub fn new() -> Self {
        Self {
            table: [None; SYMBOL_NAMES.len()],
            lib: None,
            path_index: None,
        }
    }

    /// Whether initialization has succeeded and the table is fully
    /// resolved.
    pub fn is_loaded(&self) -> bool {
        self.lib.is_some() && self.table.iter().all(Option::is_some)
    }

    /// Counterpart of `bool dbus_dynload_init(bool verbose)`.
    ///
    /// Already loaded: return `true` without touching the loader.
    /// Otherwise open the first of [`LIBRARY_PATHS`] that loads
    /// (reporting the last, least specific name when none does and
    /// `verbose` is set), then resolve each symbol in order. The
    /// first missing symbol zeroes the table, closes the library,
    /// and returns `false`.
    pub fn dbus_dynload_init(
        &mut self,
        loader: &mut impl LibraryLoader,
        verbose: bool,
        actions: &mut Vec<Action>,
    ) -> bool {
        if self.lib.is_some() {
            return true;
        }

        // `dynamic_library_open_array_with_error` from the utils.
        let mut opened = None;
        for (index, path) in LIBRARY_PATHS.iter().enumerate() {
            if let Some(lib) = loader.open(path) {
                opened = Some((lib, index));
                break;
            }
        }
        let Some((lib, path_index)) = opened else {
            if verbose {
                let last = LIBRARY_PATHS[LIBRARY_PATHS.len() - 1];
                actions.push(Action::Stderr(format!("Unable to find '{last}'\n")));
            }
            return false;
        };

        // The `DBUS_DYNLOAD_FN` resolution loop. On the first
        // missing symbol: report it (the utils' message), zero the
        // table, close the library, forget the handle, fail.
        let path_lib = LIBRARY_PATHS[path_index];
        for (index, symbol) in SYMBOL_NAMES.iter().enumerate() {
            match loader.find(lib, symbol) {
                Some(address) => self.table[index] = Some(address),
                None => {
                    if verbose {
                        actions.push(Action::Stderr(format!(
                            "Unable to find '{symbol}' in '{path_lib}'.\n"
                        )));
                    }
                    self.table = [None; SYMBOL_NAMES.len()];
                    loader.close(lib);
                    actions.push(Action::LibraryClosed(lib));
                    self.lib = None;
                    self.path_index = None;
                    return false;
                }
            }
        }

        self.lib = Some(lib);
        self.path_index = Some(path_index);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fake loader with configurable openable paths and symbols.
    struct FakeLoader {
        openable: Vec<&'static str>,
        missing_symbol: Option<&'static str>,
        open_attempts: Vec<String>,
        find_attempts: Vec<String>,
        close_count: usize,
    }

    impl FakeLoader {
        fn working() -> Self {
            Self {
                openable: vec!["libdbus-1.so.3"],
                missing_symbol: None,
                open_attempts: Vec::new(),
                find_attempts: Vec::new(),
                close_count: 0,
            }
        }
    }

    impl LibraryLoader for FakeLoader {
        fn open(&mut self, path: &str) -> Option<DynamicLibrary> {
            self.open_attempts.push(path.to_string());
            self.openable
                .iter()
                .position(|candidate| *candidate == path)
                .map(|index| DynamicLibrary(index as u64 + 1))
        }

        fn find(&mut self, _lib: DynamicLibrary, symbol: &str) -> Option<usize> {
            self.find_attempts.push(symbol.to_string());
            if self.missing_symbol == Some(symbol) {
                None
            } else {
                SYMBOL_NAMES
                    .iter()
                    .position(|name| *name == symbol)
                    .map(|index| 0x1000 + index)
            }
        }

        fn close(&mut self, _lib: DynamicLibrary) {
            self.close_count += 1;
        }
    }

    #[test]
    fn successful_init_resolves_everything_in_order() {
        let mut state = DbusDynloadState::new();
        let mut loader = FakeLoader::working();
        let mut actions = Vec::new();
        assert!(state.dbus_dynload_init(&mut loader, true, &mut actions));
        assert!(state.is_loaded());
        assert_eq!(state.path_index, Some(0));
        assert_eq!(loader.open_attempts, vec!["libdbus-1.so.3"]);
        assert_eq!(loader.find_attempts.len(), SYMBOL_NAMES.len());
        assert_eq!(loader.find_attempts[0], "dbus_error_init");
        assert_eq!(loader.find_attempts[22], "dbus_bus_add_match");
        assert_eq!(state.table[0], Some(0x1000));
        assert_eq!(loader.close_count, 0);
        assert!(actions.is_empty());
    }

    #[test]
    fn second_init_is_a_no_op() {
        let mut state = DbusDynloadState::new();
        let mut loader = FakeLoader::working();
        let mut actions = Vec::new();
        assert!(state.dbus_dynload_init(&mut loader, false, &mut actions));
        let attempts = loader.open_attempts.len();
        assert!(state.dbus_dynload_init(&mut loader, false, &mut actions));
        assert_eq!(loader.open_attempts.len(), attempts);
    }

    #[test]
    fn falls_back_to_unversioned_soname() {
        let mut state = DbusDynloadState::new();
        let mut loader = FakeLoader::working();
        loader.openable = vec!["libdbus-1.so"];
        let mut actions = Vec::new();
        assert!(state.dbus_dynload_init(&mut loader, true, &mut actions));
        assert_eq!(state.path_index, Some(1));
        assert_eq!(loader.open_attempts, vec!["libdbus-1.so.3", "libdbus-1.so"]);
    }

    #[test]
    fn missing_library_reports_last_path() {
        let mut state = DbusDynloadState::new();
        let mut loader = FakeLoader::working();
        loader.openable = vec![];
        let mut actions = Vec::new();
        assert!(!state.dbus_dynload_init(&mut loader, true, &mut actions));
        assert!(!state.is_loaded());
        assert_eq!(
            actions,
            vec![Action::Stderr("Unable to find 'libdbus-1.so'\n".to_string())]
        );
        // Quiet mode: no diagnostic, still failure, retry possible.
        let mut quiet = Vec::new();
        assert!(!state.dbus_dynload_init(&mut loader, false, &mut quiet));
        assert!(quiet.is_empty());
    }

    #[test]
    fn missing_symbol_rolls_back_and_can_retry() {
        let mut state = DbusDynloadState::new();
        let mut loader = FakeLoader::working();
        loader.missing_symbol = Some("dbus_bus_get_private");
        let mut actions = Vec::new();
        assert!(!state.dbus_dynload_init(&mut loader, true, &mut actions));
        // Table zeroed, library closed and forgotten.
        assert!(state.table.iter().all(Option::is_none));
        assert_eq!(state.lib, None);
        assert_eq!(state.path_index, None);
        assert_eq!(loader.close_count, 1);
        assert_eq!(
            actions,
            vec![
                Action::Stderr(
                    "Unable to find 'dbus_bus_get_private' in 'libdbus-1.so.3'.\n".to_string()
                ),
                Action::LibraryClosed(DynamicLibrary(1)),
            ]
        );
        // Resolution stopped at the missing symbol (index 21).
        assert_eq!(loader.find_attempts.len(), 22);
        // A later retry with a fixed library succeeds.
        loader.missing_symbol = None;
        let mut retry_actions = Vec::new();
        assert!(state.dbus_dynload_init(&mut loader, true, &mut retry_actions));
        assert!(state.is_loaded());
    }
}
