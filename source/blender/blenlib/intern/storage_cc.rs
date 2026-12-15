//! Rust port of `source/blender/blenlib/intern/storage.cc` (7d892b4e).
//! Low-level file operations: working directory, home dir, file size /
//! attributes / existence, reading files as memory or lines, mtime compare.
//! Implemented on `std::fs` (portable); upstream platform branches collapse.
//! Omitted: Windows attribute mapping beyond readonly/hidden-by-name,
//! macOS alias resolution (`BLI_file_alias_target` handles symlinks only),
//! `BLI_dir_free_space` (needs statvfs; returns `None`), raw `FILE*`/`fd`
//! seek/tell wrappers (use `std::io::Seek`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/storage.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 614;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::path::{Path, PathBuf};

/// `eFileAttributes` flags.
pub mod file_attributes {
    pub const FILE_ATTR_READONLY: u32 = 1 << 0;
    pub const FILE_ATTR_HIDDEN: u32 = 1 << 1;
    pub const FILE_ATTR_SYSTEM: u32 = 1 << 2;
    pub const FILE_ATTR_ARCHIVE: u32 = 1 << 3;
    pub const FILE_ATTR_COMPRESSED: u32 = 1 << 4;
    pub const FILE_ATTR_ENCRYPTED: u32 = 1 << 5;
    pub const FILE_ATTR_RESTRICTED: u32 = 1 << 6;
    pub const FILE_ATTR_TEMPORARY: u32 = 1 << 7;
    pub const FILE_ATTR_SPARSE_FILE: u32 = 1 << 8;
    pub const FILE_ATTR_OFFLINE: u32 = 1 << 9;
    pub const FILE_ATTR_ALIAS: u32 = 1 << 10;
    pub const FILE_ATTR_REPARSE_POINT: u32 = 1 << 11;
    pub const FILE_ATTR_SYMLINK: u32 = 1 << 12;
    pub const FILE_ATTR_JUNCTION_POINT: u32 = 1 << 13;
    pub const FILE_ATTR_MOUNT_POINT: u32 = 1 << 14;
    pub const FILE_ATTR_HARDLINK: u32 = 1 << 15;
    pub const FILE_ATTR_ANY_LINK: u32 = FILE_ATTR_ALIAS | FILE_ATTR_REPARSE_POINT
        | FILE_ATTR_SYMLINK | FILE_ATTR_JUNCTION_POINT | FILE_ATTR_MOUNT_POINT
        | FILE_ATTR_HARDLINK;
}
use file_attributes::*;

/// `BLI_change_working_dir` (main-thread assert upstream).
pub fn change_working_dir(dir: &Path) -> bool {
    if !is_dir(dir) { return false; }
    std::env::set_current_dir(dir).is_ok()
}
/// `BLI_current_working_dir`.
pub fn current_working_dir() -> Option<PathBuf> {
    std::env::current_dir().ok()
}
/// `BLI_dir_home`: `$HOME` (or `%USERPROFILE%`), passwd fallback omitted.
pub fn dir_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}
/// `BLI_dir_free_space`: not available via std; always `None` here.
pub fn dir_free_space(_dir: &Path) -> Option<f64> { None }

/// `BLI_file_size` (`usize::MAX` on error, mirroring upstream -1).
pub fn file_size(path: &Path) -> usize {
    std::fs::metadata(path).map(|m| m.len() as usize).unwrap_or(usize::MAX)
}
/// `BLI_file_descriptor_size`.
pub fn file_descriptor_size(file: &std::fs::File) -> usize {
    file.metadata().map(|m| m.len() as usize).unwrap_or(usize::MAX)
}
/// `BLI_file_attributes`.
pub fn file_attributes(path: &Path) -> u32 {
    let mut ret = 0u32;
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            ret |= FILE_ATTR_SYMLINK | FILE_ATTR_REPARSE_POINT;
        }
        if meta.permissions().readonly() {
            ret |= FILE_ATTR_READONLY;
        }
    }
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') && name.len() > 1 {
            ret |= FILE_ATTR_HIDDEN;
        }
    }
    ret
}
/// `BLI_file_alias_target`: resolve a symlink to its target path.
pub fn file_alias_target(filepath: &Path) -> Option<PathBuf> {
    let target = std::fs::read_link(filepath).ok()?;
    let resolved = if target.is_absolute() {
        target
    } else {
        filepath.parent().map(|p| p.join(&target)).unwrap_or(target)
    };
    if resolved.as_os_str().is_empty() { None } else { Some(resolved) }
}
/// `BLI_file_stat_mode`: unix mode bits, 0 on error / non-unix.
pub fn file_stat_mode(path: &Path) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).map(|m| m.mode()).unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        0
    }
}
/// `BLI_exists`.
pub fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}
/// `BLI_is_dir` / `BLI_is_file`.
pub fn is_dir(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}
pub fn is_file(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| !m.is_dir()).unwrap_or(false)
}
/// `BLI_file_read_binary_as_mem` / `BLI_file_read_text_as_mem`.
/// Text mode upstream may translate CRLF on Windows; bytes returned as-is.
pub fn file_read_binary_as_mem(filepath: &Path) -> Option<Vec<u8>> {
    std::fs::read(filepath).ok()
}
pub fn file_read_text_as_mem(filepath: &Path) -> Option<Vec<u8>> {
    std::fs::read(filepath).ok()
}
/// `BLI_file_read_data_as_mem_from_handle`.
pub fn file_read_data_as_mem_from_handle(
    file: &mut std::fs::File,
) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut data = Vec::new();
    file.read_to_end(&mut data).ok()?;
    Some(data)
}
/// `BLI_file_read_as_lines` (upstream `LinkNode` list; `Vec<String>` here,
/// lines without trailing newline; `BLI_file_free_lines` is `Drop`).
pub fn file_read_as_lines(filepath: &Path) -> Option<Vec<String>> {
    let data = std::fs::read(filepath).ok()?;
    let text = String::from_utf8_lossy(&data);
    Some(text.lines().map(|l| l.to_string()).collect())
}
/// `BLI_file_older`: true when file1's mtime is before file2's.
pub fn file_older(file1: &Path, file2: &Path) -> bool {
    let m1 = std::fs::metadata(file1).and_then(|m| m.modified());
    let m2 = std::fs::metadata(file2).and_then(|m| m.modified());
    match (m1, m2) {
        (Ok(a), Ok(b)) => a < b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temp_file_ops() {
        let dir = std::env::temp_dir().join("blenlib_storage_test");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("data.txt");
        std::fs::write(&file, b"one\ntwo\n").unwrap();
        assert!(exists(&file));
        assert!(is_file(&file));
        assert!(is_dir(&dir));
        assert_eq!(file_size(&file), 8);
        assert_eq!(file_read_as_lines(&file).unwrap(), vec!["one", "two"]);
        assert_eq!(file_read_binary_as_mem(&file).unwrap(), b"one\ntwo\n");
        assert!(!file_older(&file, &file));
        assert_eq!(file_size(&dir.join("missing")), usize::MAX);
        std::fs::remove_dir_all(&dir).ok();
    }
}
