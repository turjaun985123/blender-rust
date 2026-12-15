//! Rust counterpart of upstream Blender file
//! `intern/dbus_dynload/intern/dbus_dynload_utils.h`.
//!
//! Utility declarations for the dynamic loader: an opaque library
//! handle type, three macros mapping onto `<dlfcn.h>`
//! (`dlopen`/`dlclose`/`dlsym`), and the two error-reporting
//! helpers implemented in `dbus_dynload_utils.c`. The original notes
//! it is kept in sync with `wayland_dynload_utils.h`; the modules
//! are built independently, so the duplication is intentional.
//!
//! Omission: the `dlopen`/`dlclose`/`dlsym` calls themselves are
//! not bound. They are the [`DynamicLibraryOps`] trait, implemented
//! by whatever actually talks to the OS loader; everything above
//! that line (search order, error reporting) is real logic in the
//! `.c` counterpart.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/intern/dbus_dynload_utils.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dlopen/dlclose/dlsym macros not bound to the OS loader; modeled as the DynamicLibraryOps trait over an opaque handle";

/// `RTLD_NOW` from `<dlfcn.h>`: resolve all symbols at load time.
/// This is the flag `dynamic_library_open` passes to `dlopen`, so a
/// library with unresolved dependencies fails to open immediately
/// instead of at first use. Value as on Linux/glibc.
pub const RTLD_NOW: i32 = 2;

/// Opaque handle of an opened shared library: the original's
/// `typedef void *DynamicLibrary`. The wrapped value is an
/// identifier assigned by the [`DynamicLibraryOps`] implementation;
/// `None` in an `Option<DynamicLibrary>` is the original's `NULL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DynamicLibrary(pub u64);

/// Address of a resolved symbol, as returned by `dlsym`. Kept as an
/// integer stand-in: nothing here calls through it, the loader in
/// `dbus_dynload.c`'s counterpart only records whether resolution
/// succeeded and stores the address in its function table.
pub type SymbolAddress = usize;

/// The three `<dlfcn.h>` operations the original's macros wrap:
///
/// - `dynamic_library_open(path)` is `dlopen(path, RTLD_NOW)`,
/// - `dynamic_library_close(lib)` is `dlclose(lib)`,
/// - `dynamic_library_find(lib, symbol)` is `dlsym(lib, symbol)`.
///
/// `None` results are the original's `NULL` returns.
pub trait DynamicLibraryOps {
    /// Open the library at `path` with [`RTLD_NOW`].
    fn dynamic_library_open(&mut self, path: &str) -> Option<DynamicLibrary>;

    /// Close a previously opened library.
    fn dynamic_library_close(&mut self, lib: DynamicLibrary);

    /// Look up `symbol` in `lib`.
    fn dynamic_library_find(
        &mut self,
        lib: DynamicLibrary,
        symbol: &str,
    ) -> Option<SymbolAddress>;
}

/// Signature of `dynamic_library_open_array_with_error`, declared
/// here and implemented in `dbus_dynload_utils.c`: load a library
/// from an array of candidate paths, printing an error when none
/// opens. Returns the handle and the index of the path that worked
/// (the original's `r_path_index` out-parameter).
pub trait DynamicLibraryArrayOpen {
    fn dynamic_library_open_array_with_error(
        &mut self,
        paths: &[&str],
        verbose: bool,
    ) -> Option<(DynamicLibrary, usize)>;
}

/// Signature of `dynamic_library_find_with_error`, declared here
/// and implemented in `dbus_dynload_utils.c`: find a symbol,
/// printing an error naming the symbol and library path when it is
/// missing.
pub trait DynamicLibraryFindWithError {
    fn dynamic_library_find_with_error(
        &mut self,
        lib: DynamicLibrary,
        symbol: &str,
        path_lib: &str,
        verbose: bool,
    ) -> Option<SymbolAddress>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeOps;

    impl DynamicLibraryOps for FakeOps {
        fn dynamic_library_open(&mut self, path: &str) -> Option<DynamicLibrary> {
            (path == "libdbus-1.so.3").then_some(DynamicLibrary(1))
        }

        fn dynamic_library_close(&mut self, _lib: DynamicLibrary) {}

        fn dynamic_library_find(
            &mut self,
            _lib: DynamicLibrary,
            symbol: &str,
        ) -> Option<SymbolAddress> {
            (symbol == "dbus_error_init").then_some(0x1000)
        }
    }

    #[test]
    fn rtld_now_value() {
        assert_eq!(RTLD_NOW, 2);
    }

    #[test]
    fn ops_trait_round_trip() {
        let mut ops = FakeOps;
        let lib = ops.dynamic_library_open("libdbus-1.so.3").unwrap();
        assert!(ops.dynamic_library_open("libmissing.so").is_none());
        assert_eq!(ops.dynamic_library_find(lib, "dbus_error_init"), Some(0x1000));
        assert!(ops.dynamic_library_find(lib, "nope").is_none());
        ops.dynamic_library_close(lib);
    }
}
