//! Rust port of upstream Blender file `source/blender/blenlib/intern/storage_apple.mm` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/storage_apple.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 209;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! macOS file helpers: alias resolution, file attributes (including
//! OneDrive offline placeholders), and working-directory access.
//!
//! Partial: the pure logic (xattr list parsing, attribute-bit assembly,
//! working directory) is implemented; the Foundation/NSURL calls
//! (alias-file resolution and resource-value queries) are stubbed
//! behind `cfg(target_os = "macos")` returning failure, since they need
//! Objective-C FFI that cannot be verified in this wave.

/// `FILE_MAXDIR` from `BLI_path_utils.hh`.
pub const FILE_MAXDIR: usize = 768;

/// File attribute bits (`eFileAttributes` in `BLI_fileops.hh`).
pub mod file_attributes {
    pub const READONLY: u32 = 1 << 0;
    pub const HIDDEN: u32 = 1 << 1;
    pub const SYSTEM: u32 = 1 << 2;
    pub const OFFLINE: u32 = 1 << 9;
    pub const ALIAS: u32 = 1 << 10;
    pub const SYMLINK: u32 = 1 << 12;
}

/// Find `name` in a `listxattr` buffer: consecutive NUL-terminated
/// attribute names.
pub fn find_attribute(attributes: &[u8], name: &str) -> bool {
    let mut start = 0;
    while start < attributes.len() {
        let end = attributes[start..].iter().position(|&c| c == 0)
            .map_or(attributes.len(), |pos| start + pos);
        if &attributes[start..end] == name.as_bytes() {
            return true;
        }
        start = end + 1;
    }
    false
}

/// Whether the xattr list marks a OneDrive offline placeholder.
pub fn is_offline_placeholder(attributes: &[u8]) -> bool {
    find_attribute(attributes, "com.microsoft.OneDrive.RecallOnOpen")
}

/// Assemble attribute bits from the queried properties, mirroring the
/// upstream logic (readable/writable are not queried for offline
/// placeholders, to avoid triggering a download).
pub fn assemble_attributes(
    is_symlink: bool,
    is_alias: bool,
    is_hidden: bool,
    is_offline: bool,
    readable: Option<bool>,
    writable: Option<bool>,
) -> u32 {
    use file_attributes::*;
    let mut attributes = 0;
    if is_offline {
        attributes |= OFFLINE;
    }
    if let (Some(readable), Some(writable)) = (readable, writable) {
        if readable && !writable {
            attributes |= READONLY;
        }
        if !readable {
            attributes |= SYSTEM;
        }
    }
    if is_hidden {
        attributes |= HIDDEN;
    }
    if is_symlink {
        attributes |= SYMLINK;
    } else if is_alias {
        attributes |= ALIAS;
    }
    attributes
}

/// Resolve a macOS alias file to its target path. Returns the target on
/// success; `None` when not an alias, unresolvable, or the target is
/// the input path itself (upstream still fills the output buffer in
/// the last case; here the input is returned via `same_path`).
#[cfg(target_os = "macos")]
pub fn bli_file_alias_target(_filepath: &str) -> Option<String> {
    // Requires NSURL bookmark resolution via Objective-C FFI; not
    // implemented in this wave (see module docs).
    None
}
#[cfg(not(target_os = "macos"))]
pub fn bli_file_alias_target(_filepath: &str) -> Option<String> {
    None
}

/// File attributes for `path` (see `file_attributes`).
#[cfg(target_os = "macos")]
pub fn bli_file_attributes(_path: &str) -> u32 {
    // Requires NSURL resource values + listxattr via FFI; not
    // implemented in this wave (see module docs). The bit assembly is
    // in `assemble_attributes`.
    0
}
#[cfg(not(target_os = "macos"))]
pub fn bli_file_attributes(_path: &str) -> u32 {
    0
}

/// Current working directory (`BLI_current_working_dir`).
pub fn bli_current_working_dir() -> Option<String> {
    std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned())
}
/// Change working directory (`BLI_change_working_dir`).
pub fn bli_change_working_dir(dir: &str) -> bool {
    std::env::set_current_dir(dir).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xattr_parsing() {
        let attrs = b"com.apple.FinderInfo\0com.microsoft.OneDrive.RecallOnOpen\0";
        assert!(find_attribute(attrs, "com.apple.FinderInfo"));
        assert!(is_offline_placeholder(attrs));
        assert!(!find_attribute(attrs, "com.apple.quarantine"));
        assert!(!find_attribute(b"", "x"));
        assert!(!is_offline_placeholder(b"user.test\0"));
    }
    #[test]
    fn attribute_bits() {
        use file_attributes::*;
        assert_eq!(assemble_attributes(false, false, false, false, Some(true), Some(true)), 0);
        assert_eq!(assemble_attributes(false, false, true, false, Some(true), Some(false)),
                   HIDDEN | READONLY);
        assert_eq!(assemble_attributes(true, true, false, false, Some(false), Some(false)),
                   SYMLINK | SYSTEM);
        assert_eq!(assemble_attributes(false, true, false, true, None, None),
                   ALIAS | OFFLINE);
    }
    #[test]
    fn working_dir() {
        assert!(bli_current_working_dir().is_some());
    }
}
