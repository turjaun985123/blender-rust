//! Rust counterpart of upstream Blender file
//! `intern/dbus_dynload/extern/dbus_dynload_API.h`.
//!
//! The module's whole public entry point: one function that loads
//! libdbus at runtime and resolves the wrapper table declared in
//! `dbus_dynload.h`. The original is an `extern "C"` declaration
//! guarded for C++ inclusion; here it is a trait plus the request
//! value it takes, so callers and the implementation in
//! `dbus_dynload.c`'s counterpart share one signature.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/extern/dbus_dynload_API.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Name of the declared function, as exported by the original.
pub const INIT_FUNCTION_NAME: &str = "dbus_dynload_init";

/// The argument of `dbus_dynload_init`: whether load failures are
/// reported on stderr. Kept as a struct so the call is named at the
/// use site instead of a bare boolean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DbusDynloadInit {
    /// Print why loading failed (missing library or symbol).
    pub verbose: bool,
}

impl DbusDynloadInit {
    /// Quiet initialization: failures are silent.
    pub const QUIET: Self = Self { verbose: false };

    /// Verbose initialization: failures are printed to stderr.
    pub const VERBOSE: Self = Self { verbose: true };
}

/// The public API declared by the original header.
///
/// `dbus_dynload_init` loads libdbus (trying the versioned soname
/// first) and resolves every wrapper in the `DBusDynload` table.
/// It returns whether the library is ready to use; calling it again
/// after a successful load returns `true` immediately. On failure
/// the table is left zeroed and no library stays loaded, so a later
/// call may retry.
pub trait DbusDynloadApi {
    /// Counterpart of `bool dbus_dynload_init(bool verbose)`.
    fn dbus_dynload_init(&mut self, request: DbusDynloadInit) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal stand-in recording how it was called.
    struct Recorder {
        calls: Vec<bool>,
        result: bool,
    }

    impl DbusDynloadApi for Recorder {
        fn dbus_dynload_init(&mut self, request: DbusDynloadInit) -> bool {
            self.calls.push(request.verbose);
            self.result
        }
    }

    #[test]
    fn init_request_variants() {
        assert!(!DbusDynloadInit::QUIET.verbose);
        assert!(DbusDynloadInit::VERBOSE.verbose);
        assert_eq!(DbusDynloadInit::default(), DbusDynloadInit::QUIET);
        assert_eq!(INIT_FUNCTION_NAME, "dbus_dynload_init");
    }

    #[test]
    fn trait_dispatch() {
        let mut recorder = Recorder {
            calls: Vec::new(),
            result: true,
        };
        assert!(recorder.dbus_dynload_init(DbusDynloadInit::VERBOSE));
        assert_eq!(recorder.calls, vec![true]);
    }
}
