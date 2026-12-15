//! Rust counterpart of upstream Blender file
//! `intern/dbus_dynload/intern/dbus_dynload_utils.c`.
//!
//! The two error-reporting helpers declared in
//! `dbus_dynload_utils.h`: open the first library from a list of
//! candidate paths that loads, and look up a symbol — each printing
//! a diagnostic to stderr when `verbose` and the operation fails.
//! Kept in sync with `wayland_dynload_utils.c` upstream; the
//! modules are built independently, so the duplication is
//! intentional.
//!
//! The search/reporting logic and the exact message wording are
//! real. The OS calls underneath (`dlopen`/`dlsym`) go through the
//! [`DynamicLibraryOps`] stand-in trait, and stderr output is
//! recorded as [`Action::Stderr`] values instead of being printed,
//! so the behavior is observable without a real libdbus.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/intern/dbus_dynload_utils.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dlopen/dlsym OS calls via DynamicLibraryOps stand-in trait and fprintf(stderr) recorded as actions; search order and message wording are real";

/// Opaque handle of an opened shared library (the original's
/// `void *DynamicLibrary`); duplicated from the header counterpart
/// so this file stands alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DynamicLibrary(pub u64);

/// Address of a resolved symbol, as returned by `dlsym`.
pub type SymbolAddress = usize;

/// The `<dlfcn.h>` operations used here, as a stand-in trait:
/// `dynamic_library_open` is `dlopen(path, RTLD_NOW)` and
/// `dynamic_library_find` is `dlsym(lib, symbol)`.
pub trait DynamicLibraryOps {
    fn dynamic_library_open(&mut self, path: &str) -> Option<DynamicLibrary>;
    fn dynamic_library_find(
        &mut self,
        lib: DynamicLibrary,
        symbol: &str,
    ) -> Option<SymbolAddress>;
}

/// An external effect the original performs, recorded instead of
/// executed: the `fprintf(stderr, ...)` diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// One line written to stderr, newline included, exactly as
    /// the original formats it.
    Stderr(String),
}

/// Counterpart of `dynamic_library_open_array_with_error`: try each
/// path in order, return the first library that opens together
/// with its index (the original's `r_path_index`). When none opens
/// and `verbose` is set, report the last path — the original's
/// comment notes it is likely the least specific name, hence the
/// most useful one to show the user.
///
/// Deviation: with an empty `paths` the original would read
/// `paths[-1]` for the message (undefined behavior); here an empty
/// list simply fails without a message.
pub fn dynamic_library_open_array_with_error(
    ops: &mut impl DynamicLibraryOps,
    paths: &[&str],
    verbose: bool,
    actions: &mut Vec<Action>,
) -> Option<(DynamicLibrary, usize)> {
    for (index, path) in paths.iter().enumerate() {
        if let Some(lib) = ops.dynamic_library_open(path) {
            return Some((lib, index));
        }
    }
    if verbose {
        if let Some(last) = paths.last() {
            actions.push(Action::Stderr(format!("Unable to find '{last}'\n")));
        }
    }
    None
}

/// Counterpart of `dynamic_library_find_with_error`: look up
/// `symbol` in `lib`; when missing and `verbose` is set, report
/// the symbol and the path the library was loaded from
/// (`path_lib`).
pub fn dynamic_library_find_with_error(
    ops: &mut impl DynamicLibraryOps,
    lib: DynamicLibrary,
    symbol: &str,
    path_lib: &str,
    verbose: bool,
    actions: &mut Vec<Action>,
) -> Option<SymbolAddress> {
    let address = ops.dynamic_library_find(lib, symbol);
    if address.is_none() && verbose {
        actions.push(Action::Stderr(format!(
            "Unable to find '{symbol}' in '{path_lib}'.\n"
        )));
    }
    address
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fake loader: opens only the paths in `openable`, resolves
    /// only the symbols in `symbols`.
    struct FakeOps {
        openable: Vec<&'static str>,
        symbols: Vec<&'static str>,
        open_attempts: Vec<String>,
    }

    impl DynamicLibraryOps for FakeOps {
        fn dynamic_library_open(&mut self, path: &str) -> Option<DynamicLibrary> {
            self.open_attempts.push(path.to_string());
            self.openable
                .iter()
                .position(|candidate| *candidate == path)
                .map(|index| DynamicLibrary(index as u64 + 1))
        }

        fn dynamic_library_find(
            &mut self,
            _lib: DynamicLibrary,
            symbol: &str,
        ) -> Option<SymbolAddress> {
            self.symbols
                .iter()
                .position(|candidate| *candidate == symbol)
                .map(|index| 0x1000 + index)
        }
    }

    fn fake(openable: Vec<&'static str>, symbols: Vec<&'static str>) -> FakeOps {
        FakeOps {
            openable,
            symbols,
            open_attempts: Vec::new(),
        }
    }

    #[test]
    fn opens_first_working_path_and_reports_index() {
        let mut ops = fake(vec!["libdbus-1.so"], vec![]);
        let mut actions = Vec::new();
        let result = dynamic_library_open_array_with_error(
            &mut ops,
            &["libdbus-1.so.3", "libdbus-1.so"],
            true,
            &mut actions,
        );
        assert_eq!(result.map(|(_, index)| index), Some(1));
        assert_eq!(ops.open_attempts, vec!["libdbus-1.so.3", "libdbus-1.so"]);
        assert!(actions.is_empty());
    }

    #[test]
    fn stops_at_first_success() {
        let mut ops = fake(vec!["libdbus-1.so.3", "libdbus-1.so"], vec![]);
        let mut actions = Vec::new();
        let result = dynamic_library_open_array_with_error(
            &mut ops,
            &["libdbus-1.so.3", "libdbus-1.so"],
            true,
            &mut actions,
        );
        assert_eq!(result.map(|(_, index)| index), Some(0));
        assert_eq!(ops.open_attempts.len(), 1);
    }

    #[test]
    fn failure_reports_last_path_when_verbose() {
        let mut ops = fake(vec![], vec![]);
        let mut actions = Vec::new();
        let result = dynamic_library_open_array_with_error(
            &mut ops,
            &["libdbus-1.so.3", "libdbus-1.so"],
            true,
            &mut actions,
        );
        assert!(result.is_none());
        assert_eq!(
            actions,
            vec![Action::Stderr("Unable to find 'libdbus-1.so'\n".to_string())]
        );
    }

    #[test]
    fn failure_is_quiet_when_not_verbose_or_empty() {
        let mut ops = fake(vec![], vec![]);
        let mut actions = Vec::new();
        assert!(dynamic_library_open_array_with_error(
            &mut ops,
            &["libdbus-1.so"],
            false,
            &mut actions
        )
        .is_none());
        assert!(dynamic_library_open_array_with_error(&mut ops, &[], true, &mut actions).is_none());
        assert!(actions.is_empty());
    }

    #[test]
    fn find_with_error_messages() {
        let mut ops = fake(vec![], vec!["dbus_error_init"]);
        let lib = DynamicLibrary(1);
        let mut actions = Vec::new();
        assert_eq!(
            dynamic_library_find_with_error(
                &mut ops,
                lib,
                "dbus_error_init",
                "libdbus-1.so.3",
                true,
                &mut actions
            ),
            Some(0x1000)
        );
        assert!(actions.is_empty());
        assert!(dynamic_library_find_with_error(
            &mut ops,
            lib,
            "dbus_missing",
            "libdbus-1.so.3",
            true,
            &mut actions
        )
        .is_none());
        assert_eq!(
            actions,
            vec![Action::Stderr(
                "Unable to find 'dbus_missing' in 'libdbus-1.so.3'.\n".to_string()
            )]
        );
        // Quiet mode records nothing.
        let mut quiet = Vec::new();
        assert!(dynamic_library_find_with_error(
            &mut ops,
            lib,
            "dbus_missing",
            "libdbus-1.so.3",
            false,
            &mut quiet
        )
        .is_none());
        assert!(quiet.is_empty());
    }
}
