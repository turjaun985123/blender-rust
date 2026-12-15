//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/intern/wayland_dynload_utils.c`.
//!
//! Error-reporting dynamic-loading helpers: open the first library
//! path that succeeds (reporting the last, least-specific path when
//! none does), and resolve a symbol (reporting symbol and library
//! when missing). The dlopen/dlsym calls and `fprintf(stderr, ...)`
//! diagnostics are recorded as [`UtilAction`]s over a stand-in
//! loader; the search/report logic is expressed in full.
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/intern/wayland_dynload_utils.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: dlopen/dlsym and fprintf(stderr) calls recorded as actions over stand-in loader";

/// Stand-in for the `DynamicLibrary` handle (`void *`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicLibrary(pub usize);

/// External OS operations the original performs, recorded instead
/// of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UtilAction {
    /// `dlopen(path, RTLD_NOW)` attempt.
    Dlopen { path: String },
    /// `dlsym(lib, symbol)` attempt.
    Dlsym { symbol: String },
    /// `fprintf(stderr, "Unable to find '%s'\n", path)`.
    ReportLibraryNotFound { path: String },
    /// `fprintf(stderr, "Unable to find '%s' in '%s'.\n", ...)`.
    ReportSymbolNotFound { symbol: String, path_lib: String },
}

/// Stand-in for `<dlfcn.h>`: which paths open and which symbols
/// resolve.
pub trait DynamicLoader {
    /// `dlopen(path, RTLD_NOW)`: handle on success.
    fn open(&mut self, path: &str) -> Option<DynamicLibrary>;
    /// `dlsym(lib, symbol)`: whether the symbol exists.
    fn find(&mut self, lib: DynamicLibrary, symbol: &str) -> bool;
}

/// Loader stand-in backed by fixed sets of available paths/symbols.
#[derive(Debug, Default, Clone)]
pub struct StandInLoader {
    pub available_paths: Vec<String>,
    pub available_symbols: Vec<String>,
    next_handle: usize,
}

impl DynamicLoader for StandInLoader {
    fn open(&mut self, path: &str) -> Option<DynamicLibrary> {
        if self.available_paths.iter().any(|p| p == path) {
            self.next_handle += 1;
            Some(DynamicLibrary(self.next_handle))
        } else {
            None
        }
    }

    fn find(&mut self, _lib: DynamicLibrary, symbol: &str) -> bool {
        self.available_symbols.iter().any(|s| s == symbol)
    }
}

/// The helpers, recording actions as they go.
#[derive(Debug)]
pub struct DynloadUtils<L: DynamicLoader> {
    pub loader: L,
    pub actions: Vec<UtilAction>,
}

impl<L: DynamicLoader> DynloadUtils<L> {
    pub fn new(loader: L) -> Self {
        DynloadUtils {
            loader,
            actions: Vec::new(),
        }
    }

    /// `dynamic_library_open_array_with_error`: try each path in
    /// order; on success return the handle and the winning index
    /// (`r_path_index`). When none opens and `verbose` is set,
    /// report the last path (likely the least specific).
    pub fn open_array_with_error(
        &mut self,
        paths: &[&str],
        verbose: bool,
    ) -> Option<(DynamicLibrary, usize)> {
        for (index, path) in paths.iter().enumerate() {
            self.actions.push(UtilAction::Dlopen {
                path: path.to_string(),
            });
            if let Some(lib) = self.loader.open(path) {
                return Some((lib, index));
            }
        }
        if verbose {
            if let Some(last) = paths.last() {
                self.actions.push(UtilAction::ReportLibraryNotFound {
                    path: last.to_string(),
                });
            }
        }
        None
    }

    /// `dynamic_library_find_with_error`: resolve `symbol`, reporting
    /// symbol and library path when missing and `verbose` is set.
    /// Returns whether the symbol was found (the original returns
    /// the address or NULL).
    pub fn find_with_error(
        &mut self,
        lib: DynamicLibrary,
        symbol: &str,
        path_lib: &str,
        verbose: bool,
    ) -> bool {
        self.actions.push(UtilAction::Dlsym {
            symbol: symbol.to_string(),
        });
        let found = self.loader.find(lib, symbol);
        if !found && verbose {
            self.actions.push(UtilAction::ReportSymbolNotFound {
                symbol: symbol.to_string(),
                path_lib: path_lib.to_string(),
            });
        }
        found
    }
}

/// The exact diagnostic for a missing library.
pub fn library_not_found_message(path: &str) -> String {
    format!("Unable to find '{}'\n", path)
}

/// The exact diagnostic for a missing symbol.
pub fn symbol_not_found_message(symbol: &str, path_lib: &str) -> String {
    format!("Unable to find '{}' in '{}'.\n", symbol, path_lib)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utils(paths: &[&str], symbols: &[&str]) -> DynloadUtils<StandInLoader> {
        DynloadUtils::new(StandInLoader {
            available_paths: paths.iter().map(|s| s.to_string()).collect(),
            available_symbols: symbols.iter().map(|s| s.to_string()).collect(),
            next_handle: 0,
        })
    }

    #[test]
    fn first_openable_path_wins() {
        let mut utils = utils(&["libwayland-client.so"], &[]);
        let (lib, index) = utils
            .open_array_with_error(
                &["libwayland-client.so.0", "libwayland-client.so"],
                true,
            )
            .unwrap();
        assert_eq!(index, 1);
        assert_ne!(lib.0, 0);
        assert_eq!(utils.actions.len(), 2); // two dlopen attempts, no report
    }

    #[test]
    fn missing_library_reports_last_path_when_verbose() {
        let mut utils = utils(&[], &[]);
        assert!(utils
            .open_array_with_error(&["libx.so.0", "libx.so"], true)
            .is_none());
        assert_eq!(
            utils.actions.last(),
            Some(&UtilAction::ReportLibraryNotFound {
                path: "libx.so".to_string()
            })
        );
        let mut quiet = utils(&[], &[]);
        assert!(quiet.open_array_with_error(&["libx.so"], false).is_none());
        assert_eq!(quiet.actions.len(), 1); // dlopen only
    }

    #[test]
    fn symbol_lookup_reporting() {
        let mut utils = utils(&["libx.so"], &["wl_display_connect"]);
        let (lib, _) = utils.open_array_with_error(&["libx.so"], false).unwrap();
        assert!(utils.find_with_error(lib, "wl_display_connect", "libx.so", true));
        assert!(!utils.find_with_error(lib, "wl_missing", "libx.so", true));
        assert_eq!(
            utils.actions.last(),
            Some(&UtilAction::ReportSymbolNotFound {
                symbol: "wl_missing".to_string(),
                path_lib: "libx.so".to_string()
            })
        );
        assert_eq!(
            symbol_not_found_message("wl_missing", "libx.so"),
            "Unable to find 'wl_missing' in 'libx.so'.\n"
        );
        assert_eq!(
            library_not_found_message("libx.so"),
            "Unable to find 'libx.so'\n"
        );
    }
}
