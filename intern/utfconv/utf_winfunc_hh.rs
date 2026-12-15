//! Rust counterpart of upstream Blender file
//! `intern/utfconv/utf_winfunc.hh`.
//!
//! Declarations of the Windows-only UTF-8 wrappers around wide-char
//! file and environment functions: callers pass UTF-8 paths/names, the
//! wrappers convert to UTF-16 and call the `W` API. The original
//! header hard-errors on non-Windows builds (`#error "This file can
//! only compile on windows"`); here the Windows-only nature is data
//! ([`WINDOWS_ONLY`]) and the OS calls themselves are recorded actions
//! in the implementation counterpart.
//!
//! This file carries the declared interface: the return-value
//! conventions and the function signatures. C strings are
//! NUL-terminated byte slices, `None` is a null pointer, and a `FILE *`
//! is an opaque handle id (`None` for null).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/utfconv/utf_winfunc.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The original refuses to compile off Windows. The wrappers only make
/// sense where the wide-char API is the native one and `wchar_t` is
/// UTF-16.
pub const WINDOWS_ONLY: bool = true;

/// Opaque `FILE *` handle: `Some(id)` for an open stream, `None` for
/// the null pointer the original returns on failure.
pub type FileHandle = Option<u64>;

/// Failure return of the `int`-returning wrappers (`uopen`, `uaccess`,
/// `umkdir`, `uputenv`), matching the C runtime convention. `urename`
/// is the exception: it returns 0 on success, 1 on failure, and -1
/// only when a path could not be converted at all.
pub const FAILURE: i32 = -1;

/// Success return of `umkdir` / `uputenv` / `urename`.
pub const SUCCESS: i32 = 0;

/// `urename` failure return when `MoveFileExW` itself fails (its
/// boolean result is inverted by the original).
pub const RENAME_FAILURE: i32 = 1;

/// `uput_getenv` return when the value was looked up (1), even if the
/// variable turned out to be unset; 0 when the buffer size was zero or
/// the name could not be converted.
pub const PUT_GETENV_FOUND: i32 = 1;

/// Signature of `ufopen`: open `filename` with `mode`, both UTF-8.
pub type UfopenFn = fn(filename: Option<&[u8]>, mode: Option<&[u8]>) -> FileHandle;

/// Signature of `uopen`: open `filename` with `oflag` / `pmode`
/// (`_O_*` flags and permission bits), returning a file descriptor or
/// [`FAILURE`].
pub type UopenFn = fn(filename: Option<&[u8]>, oflag: i32, pmode: i32) -> i32;

/// Signature of `uaccess`: test `filename` accessibility with `mode`
/// (the `_access` mode bits), 0 on success.
pub type UaccessFn = fn(filename: Option<&[u8]>, mode: i32) -> i32;

/// Signature of `urename`: rename `oldname` to `newname`, replacing an
/// existing destination only when `do_replace` is set.
pub type UrenameFn =
    fn(oldname: Option<&[u8]>, newname: Option<&[u8]>, do_replace: bool) -> i32;

/// Signature of `umkdir`: create the directory `pathname`.
pub type UmkdirFn = fn(pathname: Option<&[u8]>) -> i32;

/// Signature of `u_alloc_getenv`: allocate the UTF-8 value of the
/// environment variable `varname`; `None` when unset or unconvertible.
/// The result is freed with `u_free_getenv`.
pub type UAllocGetenvFn = fn(varname: Option<&[u8]>) -> Option<Vec<u8>>;

/// Signature of `u_free_getenv`: free a value from `u_alloc_getenv`.
pub type UFreeGetenvFn = fn(val: Option<Vec<u8>>);

/// Signature of `uput_getenv`: copy the UTF-8 value of `varname` into
/// `value` (whose length is the buffer size), returning
/// [`PUT_GETENV_FOUND`] or 0.
pub type UputGetenvFn = fn(varname: Option<&[u8]>, value: &mut [u8]) -> i32;

/// Signature of `uputenv`: set environment variable `name` to `value`;
/// a null value removes the variable.
pub type UputenvFn = fn(name: Option<&[u8]>, value: Option<&[u8]>) -> i32;

/// The declared wrapper names, in header order.
pub const DECLARED_FUNCTIONS: &[&str] = &[
    "ufopen",
    "uopen",
    "uaccess",
    "urename",
    "u_alloc_getenv",
    "u_free_getenv",
    "uput_getenv",
    "uputenv",
    "umkdir",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_only() {
        assert!(WINDOWS_ONLY);
    }

    #[test]
    fn return_conventions() {
        assert_eq!(FAILURE, -1);
        assert_eq!(SUCCESS, 0);
        assert_eq!(RENAME_FAILURE, 1);
        assert_eq!(PUT_GETENV_FOUND, 1);
    }

    #[test]
    fn declared_surface() {
        assert_eq!(DECLARED_FUNCTIONS.len(), 9);
        assert!(DECLARED_FUNCTIONS.contains(&"ufopen"));
        assert!(DECLARED_FUNCTIONS.contains(&"umkdir"));
    }
}
