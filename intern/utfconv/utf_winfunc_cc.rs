//! Rust counterpart of upstream Blender file
//! `intern/utfconv/utf_winfunc.cc`.
//!
//! Windows-only UTF-8 wrappers around the wide-char file and
//! environment APIs: each wrapper converts its UTF-8 path/name to
//! UTF-16 (the `UTF16_ENCODE` pattern), calls the `W` function, and
//! frees the conversion. `ufopen` and `uopen` additionally fall back to
//! the narrow C runtime function when the wide call fails, printing a
//! warning if the narrow call then succeeds (the path was presumably
//! not UTF-8 at all).
//!
//! Following the workspace convention, the OS/library calls are
//! recorded as [`WinAction`]s through a [`WinBackend`] instead of being
//! performed: the backend supplies the results the OS would have
//! returned, and [`RecordingBackend`] logs every call in order. This
//! file is self-contained (not module-wired), so the small UTF
//! conversion helpers from `utfconv.cc` are restated here. C strings
//! are NUL-terminated byte slices, `None` is a null pointer (where the
//! original would pass null to the narrow fallback, this counterpart
//! skips the call instead of invoking undefined behaviour), and a
//! `FILE *` is an opaque handle id.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/utfconv/utf_winfunc.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 174;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `_WIN32_IE` level the original requests before including
/// `windows.h` (IE 5.01 API surface).
pub const WIN32_IE: u32 = 0x0501;

/// `MOVEFILE_REPLACE_EXISTING` flag passed to `MoveFileExW` when
/// `urename` is asked to replace an existing destination.
pub const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;

/// Warning printed when a narrow fallback succeeds where the wide call
/// failed; `%s` is the path as passed in.
pub const NON_UTF_PATH_WARNING: &str = "WARNING: %s is not utf path. Please update it.\n";

/// Format [`NON_UTF_PATH_WARNING`] for `path` (lossily, as `printf`
/// would emit the raw bytes).
pub fn non_utf_path_warning(path: &[u8]) -> String {
    let end = path.iter().position(|&byte| byte == 0).unwrap_or(path.len());
    NON_UTF_PATH_WARNING.replacen("%s", &String::from_utf8_lossy(&path[..end]), 1)
}

// ---------------------------------------------------------------------
// UTF conversion helpers (restated from utfconv.cc; self-contained)
// ---------------------------------------------------------------------

/// `UTF_ERROR_NULL_IN` from `utfconv.hh`, restated.
const UTF_ERROR_NULL_IN: i32 = 1 << 0;
/// `UTF_ERROR_SMALL` from `utfconv.hh`, restated.
const UTF_ERROR_SMALL: i32 = 1 << 2;

fn unit_at(string16: &[u16], index: usize) -> u16 {
    string16.get(index).copied().unwrap_or(0)
}

fn byte_at(string8: &[u8], index: usize) -> u8 {
    string8.get(index).copied().unwrap_or(0)
}

/// `alloc_utf16_from_8(in8, 0)`: NUL-terminated UTF-16 form of a
/// NUL-terminated UTF-8 string, `None` for a null input. Invalid lead
/// bytes are skipped, broken sequences and out-of-range code points
/// dropped, and surrogate code points written as-is, as in the
/// original converter.
fn alloc_utf16_from_8(in8: Option<&[u8]>) -> Option<Vec<u16>> {
    let in8 = in8?;
    let mut out: Vec<u16> = Vec::new();
    let mut seq_type = 0i32;
    let mut u32_acc = 0u32;
    let mut i = 0usize;
    loop {
        let u = byte_at(in8, i);
        if u == 0 {
            break;
        }
        i += 1;
        if seq_type == 0 {
            if u & 0x80 == 0 {
                out.push(u as u16);
                u32_acc = 0;
            } else if u & 0xE0 == 0xC0 {
                seq_type = 1;
                u32_acc = (u & 0x1F) as u32;
            } else if u & 0xF0 == 0xE0 {
                seq_type = 2;
                u32_acc = (u & 0x0F) as u32;
            } else if u & 0xF8 == 0xF0 {
                seq_type = 3;
                u32_acc = (u & 0x07) as u32;
            }
            continue;
        }
        if u & 0xC0 == 0x80 {
            u32_acc = (u32_acc << 6) | (u & 0x3F) as u32;
            seq_type -= 1;
        } else {
            u32_acc = 0;
            seq_type = 0;
        }
        if seq_type == 0 {
            if u32_acc > 0 && u32_acc < 0x10000 {
                out.push(u32_acc as u16);
            } else if (0x10000..0x110000).contains(&u32_acc) {
                let v = u32_acc - 0x10000;
                out.push(0xD800 + (v >> 10) as u16);
                out.push(0xDC00 + (v & 0x3FF) as u16);
            }
            u32_acc = 0;
        }
    }
    out.push(0);
    Some(out)
}

/// `alloc_utf_8_from_16(in16, 0)`: NUL-terminated UTF-8 form of a
/// NUL-terminated UTF-16 string, `None` for a null input. Lone
/// surrogates encode as 3-byte sequences so they round-trip.
fn alloc_utf_8_from_16(in16: Option<&[u16]>) -> Option<Vec<u8>> {
    let in16 = in16?;
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    loop {
        let u = unit_at(in16, i);
        if u == 0 {
            break;
        }
        i += 1;
        if u < 0x0080 {
            out.push(u as u8);
        } else if u < 0x0800 {
            out.push(0xC0 | ((u >> 6) as u8 & 0x1F));
            out.push(0x80 | (u as u8 & 0x3F));
        } else if (0xD800..0xDC00).contains(&u)
            && (0xDC00..0xE000).contains(&unit_at(in16, i))
        {
            let u2 = unit_at(in16, i);
            i += 1;
            let uc = 0x10000 + (u2 as u32 - 0xDC00) + ((u as u32 - 0xD800) << 10);
            out.push(0xF0 | ((uc >> 18) as u8 & 0x07));
            out.push(0x80 | ((uc >> 12) as u8 & 0x3F));
            out.push(0x80 | ((uc >> 6) as u8 & 0x3F));
            out.push(0x80 | (uc as u8 & 0x3F));
        } else {
            out.push(0xE0 | ((u >> 12) as u8 & 0x0F));
            out.push(0x80 | ((u >> 6) as u8 & 0x3F));
            out.push(0x80 | (u as u8 & 0x3F));
        }
    }
    out.push(0);
    Some(out)
}

/// `conv_utf_16_to_8(in16, out8, size8)` with `size8 == out8.len()`:
/// bounded conversion, always NUL-terminating, returning the error
/// mask. A null input writes nothing and returns `UTF_ERROR_NULL_IN`,
/// which `uput_getenv` relies on.
fn conv_utf_16_to_8(in16: Option<&[u16]>, out8: &mut [u8]) -> i32 {
    let in16 = match in16 {
        Some(in16) if !out8.is_empty() => in16,
        _ => return UTF_ERROR_NULL_IN,
    };
    let out_end = out8.len() - 1;
    let mut err = 0;
    let mut i = 0usize;
    let mut o = 0usize;
    while o < out_end {
        let u = unit_at(in16, i);
        if u == 0 {
            break;
        }
        if u < 0x0080 {
            out8[o] = u as u8;
        } else if u < 0x0800 {
            if o + 1 >= out_end {
                break;
            }
            out8[o] = 0xC0 | ((u >> 6) as u8 & 0x1F);
            o += 1;
            out8[o] = 0x80 | (u as u8 & 0x3F);
        } else if !((0xD800..0xDC00).contains(&u)
            && (0xDC00..0xE000).contains(&unit_at(in16, i + 1)))
        {
            if o + 2 >= out_end {
                break;
            }
            out8[o] = 0xE0 | ((u >> 12) as u8 & 0x0F);
            out8[o + 1] = 0x80 | ((u >> 6) as u8 & 0x3F);
            o += 2;
            out8[o] = 0x80 | (u as u8 & 0x3F);
        } else {
            i += 1;
            let u2 = unit_at(in16, i);
            if o + 3 >= out_end {
                break;
            }
            let uc = 0x10000 + (u2 as u32 - 0xDC00) + ((u as u32 - 0xD800) << 10);
            out8[o] = 0xF0 | ((uc >> 18) as u8 & 0x07);
            out8[o + 1] = 0x80 | ((uc >> 12) as u8 & 0x3F);
            out8[o + 2] = 0x80 | ((uc >> 6) as u8 & 0x3F);
            o += 3;
            out8[o] = 0x80 | (uc as u8 & 0x3F);
        }
        i += 1;
        o += 1;
    }
    out8[o] = 0;
    out8[out_end] = 0;
    if unit_at(in16, i) != 0 {
        err |= UTF_ERROR_SMALL;
    }
    err
}

// ---------------------------------------------------------------------
// OS backend: calls recorded as actions, results supplied by the caller
// ---------------------------------------------------------------------

/// One OS/library call a wrapper would have made. Wide strings include
/// their terminating NUL, as passed to the `W` API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WinAction {
    /// `_wfopen(path, mode)`.
    Wfopen { path: Vec<u16>, mode: Vec<u16> },
    /// Narrow fallback `fopen(path, mode)`.
    Fopen { path: Vec<u8>, mode: Vec<u8> },
    /// `_wopen(path, oflag, pmode)`.
    Wopen { path: Vec<u16>, oflag: i32, pmode: i32 },
    /// Narrow fallback `open(path, oflag, pmode)`.
    Open { path: Vec<u8>, oflag: i32, pmode: i32 },
    /// `_waccess(path, mode)`.
    Waccess { path: Vec<u16>, mode: i32 },
    /// `MoveFileExW(old, new, flags)`.
    MoveFileEx { old: Vec<u16>, new: Vec<u16>, flags: u32 },
    /// `CreateDirectoryW(path, NULL)`.
    CreateDirectory { path: Vec<u16> },
    /// `_wgetenv(name)`.
    Wgetenv { name: Vec<u16> },
    /// `_wputenv_s(name, value)`.
    WputenvS { name: Vec<u16>, value: Vec<u16> },
    /// `printf` of the non-UTF-path warning.
    PrintWarning { message: String },
}

/// The Windows/C-runtime surface the wrappers call. Implementations
/// return what the OS would: handle ids / descriptors, `-1` or `None`
/// on failure, booleans for the `BOOL`-returning calls, the
/// NUL-terminated value for `_wgetenv` (`None` when unset), and an
/// errno-style code (0 on success) for `_wputenv_s`.
pub trait WinBackend {
    fn wfopen(&mut self, path: &[u16], mode: &[u16]) -> Option<u64>;
    fn fopen(&mut self, path: &[u8], mode: &[u8]) -> Option<u64>;
    fn wopen(&mut self, path: &[u16], oflag: i32, pmode: i32) -> i32;
    fn open(&mut self, path: &[u8], oflag: i32, pmode: i32) -> i32;
    fn waccess(&mut self, path: &[u16], mode: i32) -> i32;
    fn move_file_ex(&mut self, old: &[u16], new: &[u16], flags: u32) -> bool;
    fn create_directory(&mut self, path: &[u16]) -> bool;
    fn wgetenv(&mut self, name: &[u16]) -> Option<Vec<u16>>;
    fn wputenv_s(&mut self, name: &[u16], value: &[u16]) -> i32;
    fn print_warning(&mut self, message: &str);
}

/// A backend that records every call as a [`WinAction`] and returns
/// canned results. All results default to failure.
#[derive(Debug, Clone)]
pub struct RecordingBackend {
    pub actions: Vec<WinAction>,
    pub wfopen_result: Option<u64>,
    pub fopen_result: Option<u64>,
    pub wopen_result: i32,
    pub open_result: i32,
    pub waccess_result: i32,
    pub move_file_ex_result: bool,
    pub create_directory_result: bool,
    pub wgetenv_result: Option<Vec<u16>>,
    pub wputenv_s_result: i32,
}

impl Default for RecordingBackend {
    fn default() -> RecordingBackend {
        RecordingBackend {
            actions: Vec::new(),
            wfopen_result: None,
            fopen_result: None,
            wopen_result: -1,
            open_result: -1,
            waccess_result: -1,
            move_file_ex_result: false,
            create_directory_result: false,
            wgetenv_result: None,
            wputenv_s_result: -1,
        }
    }
}

impl WinBackend for RecordingBackend {
    fn wfopen(&mut self, path: &[u16], mode: &[u16]) -> Option<u64> {
        self.actions.push(WinAction::Wfopen {
            path: path.to_vec(),
            mode: mode.to_vec(),
        });
        self.wfopen_result
    }

    fn fopen(&mut self, path: &[u8], mode: &[u8]) -> Option<u64> {
        self.actions.push(WinAction::Fopen {
            path: path.to_vec(),
            mode: mode.to_vec(),
        });
        self.fopen_result
    }

    fn wopen(&mut self, path: &[u16], oflag: i32, pmode: i32) -> i32 {
        self.actions.push(WinAction::Wopen {
            path: path.to_vec(),
            oflag,
            pmode,
        });
        self.wopen_result
    }

    fn open(&mut self, path: &[u8], oflag: i32, pmode: i32) -> i32 {
        self.actions.push(WinAction::Open {
            path: path.to_vec(),
            oflag,
            pmode,
        });
        self.open_result
    }

    fn waccess(&mut self, path: &[u16], mode: i32) -> i32 {
        self.actions.push(WinAction::Waccess {
            path: path.to_vec(),
            mode,
        });
        self.waccess_result
    }

    fn move_file_ex(&mut self, old: &[u16], new: &[u16], flags: u32) -> bool {
        self.actions.push(WinAction::MoveFileEx {
            old: old.to_vec(),
            new: new.to_vec(),
            flags,
        });
        self.move_file_ex_result
    }

    fn create_directory(&mut self, path: &[u16]) -> bool {
        self.actions.push(WinAction::CreateDirectory {
            path: path.to_vec(),
        });
        self.create_directory_result
    }

    fn wgetenv(&mut self, name: &[u16]) -> Option<Vec<u16>> {
        self.actions.push(WinAction::Wgetenv {
            name: name.to_vec(),
        });
        self.wgetenv_result.clone()
    }

    fn wputenv_s(&mut self, name: &[u16], value: &[u16]) -> i32 {
        self.actions.push(WinAction::WputenvS {
            name: name.to_vec(),
            value: value.to_vec(),
        });
        self.wputenv_s_result
    }

    fn print_warning(&mut self, message: &str) {
        self.actions.push(WinAction::PrintWarning {
            message: message.to_string(),
        });
    }
}

// ---------------------------------------------------------------------
// The wrappers
// ---------------------------------------------------------------------

/// `ufopen(filename, mode)`: convert both to UTF-16 and `_wfopen`. If
/// that yields no stream (including when a conversion was impossible),
/// fall back to narrow `fopen`, printing the non-UTF-path warning if
/// the fallback succeeds.
pub fn ufopen(
    filename: Option<&[u8]>,
    mode: Option<&[u8]>,
    backend: &mut dyn WinBackend,
) -> Option<u64> {
    let filename_16 = alloc_utf16_from_8(filename);
    let mode_16 = alloc_utf16_from_8(mode);
    let mut f = None;
    if let (Some(path), Some(mode)) = (&filename_16, &mode_16) {
        f = backend.wfopen(path, mode);
    }
    if f.is_none() {
        if let (Some(path), Some(mode)) = (filename, mode) {
            f = backend.fopen(path, mode);
            if f.is_some() {
                backend.print_warning(&non_utf_path_warning(path));
            }
        }
    }
    f
}

/// `uopen(filename, oflag, pmode)`: `_wopen` on the UTF-16 path, with
/// the same narrow fallback and warning as [`ufopen`]. Returns a file
/// descriptor or -1.
pub fn uopen(
    filename: Option<&[u8]>,
    oflag: i32,
    pmode: i32,
    backend: &mut dyn WinBackend,
) -> i32 {
    let filename_16 = alloc_utf16_from_8(filename);
    let mut f = -1;
    if let Some(path) = &filename_16 {
        f = backend.wopen(path, oflag, pmode);
    }
    if f == -1 {
        if let Some(path) = filename {
            f = backend.open(path, oflag, pmode);
            if f != -1 {
                backend.print_warning(&non_utf_path_warning(path));
            }
        }
    }
    f
}

/// `uaccess(filename, mode)`: `_waccess` on the UTF-16 path. No narrow
/// fallback. Returns 0 on success, -1 otherwise (including an
/// unconvertible path).
pub fn uaccess(filename: Option<&[u8]>, mode: i32, backend: &mut dyn WinBackend) -> i32 {
    let filename_16 = alloc_utf16_from_8(filename);
    let mut r = -1;
    if let Some(path) = &filename_16 {
        r = backend.waccess(path, mode);
    }
    r
}

/// `urename(oldname, newname, do_replace)`: `MoveFileExW`, closer to
/// UNIX `rename` behaviour as it at least allows replacing an existing
/// file (with `do_replace`); it still fails if the destination is open
/// anywhere. The return logic is inverted relative to the API: 0 on
/// success, 1 on failure, and -1 when a path could not be converted.
pub fn urename(
    oldname: Option<&[u8]>,
    newname: Option<&[u8]>,
    do_replace: bool,
    backend: &mut dyn WinBackend,
) -> i32 {
    let oldname_16 = alloc_utf16_from_8(oldname);
    let newname_16 = alloc_utf16_from_8(newname);
    let mut r = -1;
    if let (Some(old), Some(new)) = (&oldname_16, &newname_16) {
        let flags = if do_replace {
            MOVEFILE_REPLACE_EXISTING
        } else {
            0
        };
        r = if backend.move_file_ex(old, new, flags) {
            0
        } else {
            1
        };
    }
    r
}

/// `umkdir(pathname)`: `CreateDirectoryW` with default security.
/// Returns 0 on success, -1 on failure.
pub fn umkdir(pathname: Option<&[u8]>, backend: &mut dyn WinBackend) -> i32 {
    let pathname_16 = alloc_utf16_from_8(pathname);
    let mut r = false;
    if let Some(path) = &pathname_16 {
        r = backend.create_directory(path);
    }
    if r {
        0
    } else {
        -1
    }
}

/// `u_alloc_getenv(varname)`: `_wgetenv` on the UTF-16 name, converted
/// back to an allocated UTF-8 string (NUL-terminated). `None` when the
/// name is unconvertible or the variable is unset. Free the result
/// with [`u_free_getenv`].
pub fn u_alloc_getenv(varname: Option<&[u8]>, backend: &mut dyn WinBackend) -> Option<Vec<u8>> {
    let varname_16 = alloc_utf16_from_8(varname);
    let mut r = None;
    if let Some(name) = &varname_16 {
        let value_16 = backend.wgetenv(name);
        r = alloc_utf_8_from_16(value_16.as_deref());
    }
    r
}

/// `u_free_getenv(val)`: free a value from [`u_alloc_getenv`] (dropping
/// it here; freeing null is a no-op, as with `free`).
pub fn u_free_getenv(val: Option<Vec<u8>>) {
    drop(val);
}

/// `uput_getenv(varname, value, buffsize)` with
/// `buffsize == value.len()`: copy the UTF-8 value of `varname` into
/// `value`. Returns 0 immediately for a zero-size buffer, and 0 (with
/// `value[0]` cleared) when the name is unconvertible. Otherwise
/// returns 1 — even when the variable is unset, in which case the
/// conversion writes nothing and `value` is left untouched, a quirk of
/// the original preserved here.
pub fn uput_getenv(
    varname: Option<&[u8]>,
    value: &mut [u8],
    backend: &mut dyn WinBackend,
) -> i32 {
    if value.is_empty() {
        return 0;
    }
    let varname_16 = alloc_utf16_from_8(varname);
    let mut r = 0;
    if let Some(name) = &varname_16 {
        let value_16 = backend.wgetenv(name);
        conv_utf_16_to_8(value_16.as_deref(), value);
        r = 1;
    }
    if r == 0 {
        value[0] = 0;
    }
    r
}

/// `uputenv(name, value)`: `_wputenv_s` on the UTF-16 name and value,
/// which updates both the environment `getenv` reads and the block
/// child processes inherit (unlike `SetEnvironmentVariableW`). A null
/// value removes the variable (passed as the empty string, since
/// `_wputenv_s` does not accept null). Returns 0 on success, -1 on
/// failure.
pub fn uputenv(
    name: Option<&[u8]>,
    value: Option<&[u8]>,
    backend: &mut dyn WinBackend,
) -> i32 {
    let value = value.or(Some(b"".as_slice()));
    let name_16 = alloc_utf16_from_8(name);
    let mut r = -1;
    if let Some(name) = &name_16 {
        let value_16 = alloc_utf16_from_8(value);
        if let Some(value) = &value_16 {
            r = if backend.wputenv_s(name, value) == 0 {
                0
            } else {
                -1
            };
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ufopen_wide_success_no_fallback() {
        let mut backend = RecordingBackend {
            wfopen_result: Some(7),
            ..RecordingBackend::default()
        };
        let f = ufopen(Some(b"caf\xc3\xa9.txt"), Some(b"rb"), &mut backend);
        assert_eq!(f, Some(7));
        assert_eq!(
            backend.actions,
            vec![WinAction::Wfopen {
                path: vec![0x63, 0x61, 0x66, 0xE9, 0x2E, 0x74, 0x78, 0x74, 0],
                mode: vec![0x72, 0x62, 0],
            }]
        );
    }

    #[test]
    fn ufopen_fallback_warns_only_when_it_succeeds() {
        let mut backend = RecordingBackend {
            fopen_result: Some(9),
            ..RecordingBackend::default()
        };
        let f = ufopen(Some(b"legacy.txt"), Some(b"r"), &mut backend);
        assert_eq!(f, Some(9));
        assert_eq!(backend.actions.len(), 3);
        assert_eq!(
            backend.actions[2],
            WinAction::PrintWarning {
                message: "WARNING: legacy.txt is not utf path. Please update it.\n".to_string(),
            }
        );

        let mut backend = RecordingBackend::default();
        assert_eq!(ufopen(Some(b"nope.txt"), Some(b"r"), &mut backend), None);
        assert_eq!(backend.actions.len(), 2);
    }

    #[test]
    fn ufopen_null_arguments() {
        let mut backend = RecordingBackend::default();
        assert_eq!(ufopen(None, Some(b"r"), &mut backend), None);
        assert!(backend.actions.is_empty());
    }

    #[test]
    fn uopen_fallback_and_failure() {
        let mut backend = RecordingBackend {
            open_result: 3,
            ..RecordingBackend::default()
        };
        assert_eq!(uopen(Some(b"a.bin"), 0x8000, 0o644, &mut backend), 3);
        assert!(matches!(backend.actions[0], WinAction::Wopen { .. }));
        assert!(matches!(backend.actions[1], WinAction::Open { .. }));
        assert!(matches!(backend.actions[2], WinAction::PrintWarning { .. }));

        let mut backend = RecordingBackend::default();
        assert_eq!(uopen(Some(b"a.bin"), 0, 0, &mut backend), -1);
        assert_eq!(backend.actions.len(), 2);
    }

    #[test]
    fn uaccess_has_no_fallback() {
        let mut backend = RecordingBackend::default();
        assert_eq!(uaccess(Some(b"a.txt"), 0, &mut backend), -1);
        assert_eq!(backend.actions.len(), 1);
        assert_eq!(uaccess(None, 0, &mut backend), -1);
        assert_eq!(backend.actions.len(), 1);
    }

    #[test]
    fn urename_return_logic_and_flags() {
        let mut backend = RecordingBackend {
            move_file_ex_result: true,
            ..RecordingBackend::default()
        };
        assert_eq!(urename(Some(b"old"), Some(b"new"), true, &mut backend), 0);
        assert_eq!(
            backend.actions[0],
            WinAction::MoveFileEx {
                old: vec![0x6F, 0x6C, 0x64, 0],
                new: vec![0x6E, 0x65, 0x77, 0],
                flags: MOVEFILE_REPLACE_EXISTING,
            }
        );
        let mut backend = RecordingBackend::default();
        assert_eq!(urename(Some(b"old"), Some(b"new"), false, &mut backend), 1);
        assert_eq!(urename(None, Some(b"new"), false, &mut backend), -1);
        assert_eq!(backend.actions.len(), 1);
    }

    #[test]
    fn umkdir_result() {
        let mut backend = RecordingBackend {
            create_directory_result: true,
            ..RecordingBackend::default()
        };
        assert_eq!(umkdir(Some(b"dir"), &mut backend), 0);
        let mut backend = RecordingBackend::default();
        assert_eq!(umkdir(Some(b"dir"), &mut backend), -1);
        assert_eq!(umkdir(None, &mut backend), -1);
        assert_eq!(backend.actions.len(), 1);
    }

    #[test]
    fn alloc_getenv_round_trip() {
        let mut backend = RecordingBackend {
            wgetenv_result: Some(vec![0x63, 0x61, 0x66, 0xE9, 0]),
            ..RecordingBackend::default()
        };
        let value = u_alloc_getenv(Some(b"NAME"), &mut backend);
        assert_eq!(value, Some(b"caf\xc3\xa9\0".to_vec()));
        u_free_getenv(value);
        u_free_getenv(None);

        let mut backend = RecordingBackend::default();
        assert_eq!(u_alloc_getenv(Some(b"UNSET"), &mut backend), None);
        assert_eq!(u_alloc_getenv(None, &mut backend), None);
        assert_eq!(backend.actions.len(), 1);
    }

    #[test]
    fn put_getenv_quirks() {
        // Zero-size buffer: immediate 0, no lookup.
        let mut backend = RecordingBackend::default();
        let mut empty: [u8; 0] = [];
        assert_eq!(uput_getenv(Some(b"NAME"), &mut empty, &mut backend), 0);
        assert!(backend.actions.is_empty());

        // Unset variable: returns 1, buffer untouched.
        let mut backend = RecordingBackend::default();
        let mut value = [0xEEu8; 8];
        assert_eq!(uput_getenv(Some(b"UNSET"), &mut value, &mut backend), 1);
        assert_eq!(value, [0xEE; 8]);

        // Set variable: value copied and NUL-terminated.
        let mut backend = RecordingBackend {
            wgetenv_result: Some(vec![0x76, 0x61, 0x6C, 0]),
            ..RecordingBackend::default()
        };
        let mut value = [0xEEu8; 8];
        assert_eq!(uput_getenv(Some(b"NAME"), &mut value, &mut backend), 1);
        assert_eq!(&value[..4], b"val\0");

        // Unconvertible name: 0 and first byte cleared.
        let mut backend = RecordingBackend::default();
        let mut value = [0xEEu8; 8];
        assert_eq!(uput_getenv(None, &mut value, &mut backend), 0);
        assert_eq!(value[0], 0);
    }

    #[test]
    fn putenv_null_value_removes() {
        let mut backend = RecordingBackend {
            wputenv_s_result: 0,
            ..RecordingBackend::default()
        };
        assert_eq!(uputenv(Some(b"NAME"), None, &mut backend), 0);
        assert_eq!(
            backend.actions[0],
            WinAction::WputenvS {
                name: vec![0x4E, 0x41, 0x4D, 0x45, 0],
                value: vec![0],
            }
        );
        let mut backend = RecordingBackend::default();
        assert_eq!(uputenv(Some(b"NAME"), Some(b"v"), &mut backend), -1);
        assert_eq!(uputenv(None, Some(b"v"), &mut backend), -1);
        assert_eq!(backend.actions.len(), 1);
    }
}
