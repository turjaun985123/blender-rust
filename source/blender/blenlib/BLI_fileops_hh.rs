//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fileops.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fileops.hh";
pub const ORIGINAL_LINES: u32 = 455;
pub const STATUS: &str = "written-partial";

//! File operations (`BLI_exists`, copy/move/delete, stat, file-list,
//! read-as-memory, gzip/zstd magic, `blender::fstream`).
//! Return conventions follow upstream: 0 = success for int-returning
//! ops. Omitted: `BLI_gzopen` handle type (use the gzip reader
//! port), zstd compress/decompress to memory (no zstd codec in this
//! port; magic checks included), Windows short names / external
//! shell operations (reported unsupported), `FILE*`/`fd` forms
//! (std `File` equivalents given).

use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub const PATH_MAX: usize = 4096;
pub const O_BINARY: i32 = 0;

/// Stat result (`BLI_stat_t`).
pub type BliStatT = Metadata;

/// `BLI_exists`.
pub fn bli_exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}
/// `BLI_file_stat_mode`: st_mode or 0.
pub fn bli_file_stat_mode(path: &Path) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).map_or(0, |m| m.mode())
    }
    #[cfg(not(unix))]
    {
        std::fs::metadata(path).map_or(0, |m| if m.is_dir() { 0o040755 } else { 0o100644 })
    }
}
/// `BLI_copy`: copy file, preserving nothing but contents.
pub fn bli_copy(path_src: &Path, path_dst: &Path) -> i32 {
    match std::fs::copy(path_src, path_dst) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}
/// `BLI_path_move`: rename, falling back to copy+delete across
/// filesystems (directories: rename only).
pub fn bli_path_move(path_src: &Path, path_dst: &Path) -> i32 {
    if std::fs::rename(path_src, path_dst).is_ok() {
        return 0;
    }
    if path_src.is_dir() {
        return -1;
    }
    if bli_copy(path_src, path_dst) == 0 && std::fs::remove_file(path_src).is_ok() {
        0
    } else {
        -1
    }
}
/// `BLI_rename`.
pub fn bli_rename(from: &Path, to: &Path) -> i32 {
    if std::fs::rename(from, to).is_ok() {
        0
    } else {
        -1
    }
}
/// `BLI_rename_overwrite`: delete destination file first; fails
/// when the destination is a directory.
pub fn bli_rename_overwrite(from: &Path, to: &Path) -> i32 {
    if to.is_dir() && !to.is_symlink() {
        return -1;
    }
    if to.symlink_metadata().is_ok() {
        let _ = std::fs::remove_file(to);
    }
    bli_rename(from, to)
}
/// `BLI_delete(path, dir, recursive)`: symlinks are removed, never
/// followed; `dir` with a symlink fails.
pub fn bli_delete(path: &Path, dir: bool, recursive: bool) -> i32 {
    let result = if recursive {
        if path.is_dir() && !path.is_symlink() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        }
    } else if dir {
        if path.is_symlink() {
            return -1;
        }
        std::fs::remove_dir(path)
    } else {
        std::fs::remove_file(path)
    };
    if result.is_ok() {
        0
    } else {
        -1
    }
}
/// `BLI_delete_soft`: move to trash. Only macOS has an upstream
/// implementation in this batch (`fileops_apple.mm`); elsewhere the
/// platform fileops provides it — here: unsupported error.
pub fn bli_delete_soft(filepath: &Path) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")
            .ok_or("The Cocoa API call to delete file or directory failed")?;
        let trash = PathBuf::from(home).join(".Trash");
        std::fs::create_dir_all(&trash)
            .map_err(|_| "The Cocoa API call to delete file or directory failed")?;
        let name = filepath
            .file_name()
            .ok_or("The Cocoa API call to delete file or directory failed")?;
        std::fs::rename(filepath, trash.join(name))
            .map_err(|_| "The Cocoa API call to delete file or directory failed")
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = filepath;
        Err("soft delete not supported on this platform in this port")
    }
}

/// `BLI_stat` / `BLI_fstat`.
pub fn bli_stat(path: &Path) -> io::Result<BliStatT> {
    std::fs::metadata(path)
}
pub fn bli_fstat(file: &File) -> io::Result<BliStatT> {
    file.metadata()
}
/// `BLI_ftell` / `BLI_fseek` / `BLI_lseek` (whence 0/1/2).
pub fn bli_ftell(file: &mut File) -> i64 {
    file.stream_position().map_or(-1, |p| p as i64)
}
pub fn bli_fseek(file: &mut File, offset: i64, whence: i32) -> i32 {
    if bli_lseek(file, offset, whence) < 0 {
        -1
    } else {
        0
    }
}
pub fn bli_lseek(file: &mut File, offset: i64, whence: i32) -> i64 {
    let pos = match whence {
        0 => u64::try_from(offset).ok().map(SeekFrom::Start),
        1 => Some(SeekFrom::Current(offset)),
        2 => Some(SeekFrom::End(offset)),
        _ => None,
    };
    pos.and_then(|p| file.seek(p).ok()).map_or(-1, |p| p as i64)
}

/// File attributes (`eFileAttributes`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileAttributes(pub u32);
impl FileAttributes {
    pub const READONLY: Self = Self(1 << 0);
    pub const HIDDEN: Self = Self(1 << 1);
    pub const SYSTEM: Self = Self(1 << 2);
    pub const ARCHIVE: Self = Self(1 << 3);
    pub const COMPRESSED: Self = Self(1 << 4);
    pub const ENCRYPTED: Self = Self(1 << 5);
    pub const RESTRICTED: Self = Self(1 << 6);
    pub const TEMPORARY: Self = Self(1 << 7);
    pub const SPARSE_FILE: Self = Self(1 << 8);
    pub const OFFLINE: Self = Self(1 << 9);
    pub const ALIAS: Self = Self(1 << 10);
    pub const REPARSE_POINT: Self = Self(1 << 11);
    pub const SYMLINK: Self = Self(1 << 12);
    pub const JUNCTION_POINT: Self = Self(1 << 13);
    pub const MOUNT_POINT: Self = Self(1 << 14);
    pub const HARDLINK: Self = Self(1 << 15);
    /// `FILE_ATTR_ANY_LINK`.
    pub const ANY_LINK: Self = Self(
        Self::ALIAS.0
            | Self::REPARSE_POINT.0
            | Self::SYMLINK.0
            | Self::JUNCTION_POINT.0
            | Self::MOUNT_POINT.0
            | Self::HARDLINK.0,
    );
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for FileAttributes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
pub const FILE_ATTR_READONLY: FileAttributes = FileAttributes::READONLY;
pub const FILE_ATTR_HIDDEN: FileAttributes = FileAttributes::HIDDEN;
pub const FILE_ATTR_SYMLINK: FileAttributes = FileAttributes::SYMLINK;
pub const FILE_ATTR_ANY_LINK: FileAttributes = FileAttributes::ANY_LINK;

/// `BLI_file_attributes`.
pub fn bli_file_attributes(path: &Path) -> FileAttributes {
    let mut attrs = FileAttributes::default();
    if let Ok(meta) = path.symlink_metadata() {
        if meta.permissions().readonly() {
            attrs = attrs | FileAttributes::READONLY;
        }
        if meta.file_type().is_symlink() {
            attrs = attrs | FileAttributes::SYMLINK;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() > 1 && meta.is_file() {
                attrs = attrs | FileAttributes::HARDLINK;
            }
        }
    }
    if path
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with('.'))
    {
        attrs = attrs | FileAttributes::HIDDEN;
    }
    attrs
}

/// External operations (`FileExternalOperation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileExternalOperation {
    Open = 1,
    FolderOpen = 2,
    Edit = 3,
    New = 4,
    Find = 5,
    Show = 6,
    Play = 7,
    Browse = 8,
    Preview = 9,
    Print = 10,
    Install = 11,
    RunAs = 12,
    Properties = 13,
    FolderFind = 14,
    FolderCmd = 15,
}
/// `BLI_file_external_operation_supported`: shell integration is
/// not part of this port.
pub fn bli_file_external_operation_supported(
    _filepath: &Path,
    _op: FileExternalOperation,
) -> bool {
    false
}
pub fn bli_file_external_operation_execute(
    _filepath: &Path,
    _op: FileExternalOperation,
) -> bool {
    false
}

/// `BLI_is_dir` / `BLI_is_file`.
pub fn bli_is_dir(path: &Path) -> bool {
    path.is_dir()
}
pub fn bli_is_file(path: &Path) -> bool {
    path.is_file()
}
/// `BLI_dir_create_recursive`.
pub fn bli_dir_create_recursive(dirname: &Path) -> bool {
    std::fs::create_dir_all(dirname).is_ok()
}
/// `BLI_dir_free_space`: bytes free; -1 when unknown (no statvfs
/// binding in std).
pub fn bli_dir_free_space(_dir: &Path) -> f64 {
    -1.0
}
/// `BLI_current_working_dir`.
pub fn bli_current_working_dir() -> Option<PathBuf> {
    std::env::current_dir().ok()
}
/// `BLI_dir_home`.
pub fn bli_dir_home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}
/// `BLI_change_working_dir`.
pub fn bli_change_working_dir(dir: &Path) -> bool {
    std::env::set_current_dir(dir).is_ok()
}

/// Directory entry for the file-list API (`direntry`).
#[derive(Clone, Debug)]
pub struct DirEntry {
    pub type_: u32,
    pub relname: String,
    pub path: PathBuf,
    pub stat: Option<Metadata>,
}
/// `BLI_filelist_dir_contents`: sorted names incl. `.`/`..` when
/// present upstream; full implementation in `BLI_filelist.cc` port.
pub fn bli_filelist_dir_contents(dirname: &Path) -> Vec<DirEntry> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dirname) {
        for e in entries.flatten() {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    if !names.iter().any(|n| n == ".") {
        names.push(".".into());
    }
    if dirname.parent().is_some() && !names.iter().any(|n| n == "..") {
        names.push("..".into());
    }
    let mut out: Vec<DirEntry> = names
        .into_iter()
        .map(|relname| {
            let path = dirname.join(&relname);
            let stat = std::fs::metadata(&path).ok();
            DirEntry {
                type_: stat.as_ref().map_or(0, |_| bli_file_stat_mode(&path)),
                relname,
                path,
                stat,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        let dir_rank = |e: &DirEntry| u8::from(!e.path.is_dir());
        dir_rank(a)
            .cmp(&dir_rank(b))
            .then_with(|| a.relname.to_lowercase().cmp(&b.relname.to_lowercase()))
    });
    out
}
/// `BLI_filelist_entry_duplicate` / `_duplicate`.
pub fn bli_filelist_duplicate(src: &[DirEntry]) -> Vec<DirEntry> {
    src.iter()
        .map(|e| DirEntry {
            type_: e.type_,
            relname: e.relname.clone(),
            path: e.path.clone(),
            stat: std::fs::metadata(&e.path).ok(),
        })
        .collect()
}
/// `BLI_filelist_entry_free` / `BLI_filelist_free`.
pub fn bli_filelist_free(filelist: Vec<DirEntry>) {
    drop(filelist);
}
/// `BLI_filelist_entry_size_to_string`.
pub fn bli_filelist_entry_size_to_string(
    entry: Option<&DirEntry>,
    st_size_fallback: u64,
    compact: bool,
) -> String {
    let size = entry
        .and_then(|e| e.stat.as_ref())
        .map_or(st_size_fallback, |m| m.len()) as f64;
    let (div, units): (f64, &[&str]) = if cfg!(windows) {
        (1024.0, &["B", "KB", "MB", "GB", "TB"])
    } else {
        (1000.0, &["B", "kB", "MB", "GB", "TB"])
    };
    let (mut value, mut unit) = (size, 0usize);
    while value >= div && unit + 1 < units.len() {
        value /= div;
        unit += 1;
    }
    if compact || unit == 0 {
        format!("{value:.0} {}", units[unit])
    } else {
        format!("{value:.2} {}", units[unit])
    }
}
/// `BLI_filelist_entry_mode_to_string`.
pub fn bli_filelist_entry_mode_to_string(entry: &DirEntry) -> (String, String, String) {
    const TYPES: [&str; 8] = ["---", "--x", "-w-", "-wx", "r--", "r-x", "rw-", "rwx"];
    if cfg!(windows) {
        return (TYPES[0].into(), TYPES[0].into(), TYPES[0].into());
    }
    let mode = entry.type_;
    (
        TYPES[((mode & 0o700) >> 6) as usize].into(),
        TYPES[((mode & 0o070) >> 3) as usize].into(),
        TYPES[(mode & 0o007) as usize].into(),
    )
}
/// `BLI_filelist_entry_owner_to_string` (uid fallback, no passwd).
pub fn bli_filelist_entry_owner_to_string(entry: &DirEntry) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        entry.stat.as_ref().map_or_else(|| "unknown".into(), |m| m.uid().to_string())
    }
    #[cfg(not(unix))]
    {
        let _ = entry;
        "unknown".into()
    }
}

/// `BLI_fopen` with C mode string.
pub fn bli_fopen(filepath: &Path, mode: &str) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    match mode.trim_end_matches('b') {
        "r" => opts.read(true),
        "r+" => opts.read(true).write(true),
        "w" => opts.write(true).create(true).truncate(true),
        "w+" => opts.read(true).write(true).create(true).truncate(true),
        "a" => opts.append(true).create(true),
        "a+" => opts.read(true).append(true).create(true),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad fopen mode")),
    };
    opts.open(filepath)
}
/// `BLI_open` with POSIX flags subset (O_RDONLY/WRONLY/RDWR/CREAT/
/// TRUNC/APPEND values on Linux).
pub fn bli_open(filepath: &Path, oflag: i32, _pmode: i32) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    match oflag & 0o3 {
        0 => opts.read(true),
        1 => opts.write(true),
        _ => opts.read(true).write(true),
    };
    if oflag & 0o100 != 0 {
        opts.create(true);
    }
    if oflag & 0o1000 != 0 {
        opts.truncate(true);
    }
    if oflag & 0o2000 != 0 {
        opts.append(true);
    }
    opts.open(filepath)
}
/// `BLI_access` (F_OK=0, X_OK=1, W_OK=2, R_OK=4): 0 when allowed.
pub fn bli_access(filepath: &Path, mode: i32) -> i32 {
    let Ok(meta) = std::fs::metadata(filepath) else {
        return -1;
    };
    if mode & 2 != 0 && meta.permissions().readonly() {
        return -1;
    }
    #[cfg(unix)]
    if mode & 1 != 0 {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return -1;
        }
    }
    0
}
/// `BLI_read`.
pub fn bli_read(file: &mut File, buf: &mut [u8]) -> i64 {
    file.read(buf).map_or(-1, |n| n as i64)
}
/// `BLI_file_is_writable`.
pub fn bli_file_is_writable(filepath: &Path) -> bool {
    bli_access(filepath, 2) == 0
}
/// `BLI_file_touch`: create if missing, update mtime otherwise.
pub fn bli_file_touch(filepath: &Path) -> bool {
    match OpenOptions::new().write(true).create(true).open(filepath) {
        Ok(f) => f.set_modified(std::time::SystemTime::now()).is_ok(),
        Err(_) => false,
    }
}
/// `BLI_file_ensure_parent_dir_exists`.
pub fn bli_file_ensure_parent_dir_exists(filepath: &Path) -> bool {
    match filepath.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            std::fs::create_dir_all(parent).is_ok()
        }
        _ => true,
    }
}
/// `BLI_file_alias_target`: resolve a symlink/alias target.
pub fn bli_file_alias_target(filepath: &Path) -> Option<PathBuf> {
    std::fs::read_link(filepath).ok().map(|target| {
        if target.is_absolute() {
            target
        } else {
            filepath.parent().map_or(target.clone(), |p| p.join(target))
        }
    })
}
/// `BLI_file_magic_is_gzip`.
pub fn bli_file_magic_is_gzip(header: &[u8; 4]) -> bool {
    header[0] == 0x1F && header[1] == 0x8B
}
/// `BLI_file_magic_is_zstd`.
pub fn bli_file_magic_is_zstd(header: &[u8; 4]) -> bool {
    u32::from_le_bytes(*header) == 0xFD2F_B528
}
/// `BLI_file_descriptor_size`.
pub fn bli_file_descriptor_size(file: &File) -> usize {
    file.metadata().map_or(0, |m| m.len() as usize)
}
/// `BLI_file_size`.
pub fn bli_file_size(path: &Path) -> usize {
    std::fs::metadata(path).map_or(0, |m| m.len() as usize)
}
/// `BLI_file_older`: file1 older than file2.
pub fn bli_file_older(file1: &Path, file2: &Path) -> bool {
    let t = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    match (t(file1), t(file2)) {
        (Some(a), Some(b)) => a < b,
        _ => false,
    }
}
/// `BLI_file_read_as_lines` (+ `BLI_file_free_lines` = drop).
pub fn bli_file_read_as_lines(filepath: &Path) -> Option<Vec<String>> {
    let data = std::fs::read(filepath).ok()?;
    Some(
        String::from_utf8_lossy(&data)
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}
/// `BLI_file_read_data_as_mem_from_handle`.
pub fn bli_file_read_data_as_mem_from_handle(
    file: &mut File,
    read_size_exact: bool,
    pad_bytes: i64,
) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    if read_size_exact {
        let size = bli_file_descriptor_size(file);
        data.resize(size, 0);
        file.read_exact(&mut data).ok()?;
    } else {
        file.read_to_end(&mut data).ok()?;
    }
    if pad_bytes > 0 {
        data.resize(data.len() + pad_bytes as usize, 0);
    }
    Some(data)
}
/// `BLI_file_read_binary_as_mem`.
pub fn bli_file_read_binary_as_mem(filepath: &Path, pad_bytes: i64) -> Option<Vec<u8>> {
    let mut data = std::fs::read(filepath).ok()?;
    if pad_bytes > 0 {
        data.resize(data.len() + pad_bytes as usize, 0);
    }
    Some(data)
}
/// `BLI_file_read_text_as_mem`: like binary, NUL-padded by default
/// usage (pad_bytes given by caller).
pub fn bli_file_read_text_as_mem(filepath: &Path, pad_bytes: i64) -> Option<Vec<u8>> {
    bli_file_read_binary_as_mem(filepath, pad_bytes)
}

/// `blender::fstream` declaration (implementation in `fileops.cc`).
#[derive(Debug, Default)]
pub struct FStream {
    file: Option<File>,
}
impl FStream {
    pub fn open(&mut self, filepath: &Path, write: bool) -> io::Result<()> {
        self.file = Some(
            OpenOptions::new()
                .read(true)
                .write(write)
                .create(write)
                .open(filepath)?,
        );
        Ok(())
    }
    pub fn is_open(&self) -> bool {
        self.file.is_some()
    }
}
impl Read for FStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.as_mut().map_or(Ok(0), |f| f.read(buf))
    }
}
impl Write for FStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "not open"))?
            .write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), |f| f.flush())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fileops_round_trip() {
        let dir = std::env::temp_dir().join("blender-rust-fileops-test");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(bli_dir_create_recursive(&dir));
        let a = dir.join("a.txt");
        assert!(bli_file_touch(&a));
        std::fs::write(&a, b"hello").unwrap();
        assert!(bli_exists(&a) && bli_is_file(&a) && bli_is_dir(&dir));
        assert_eq!(bli_file_size(&a), 5);
        let b = dir.join("b.txt");
        assert_eq!(bli_copy(&a, &b), 0);
        assert_eq!(bli_rename_overwrite(&b, &a), 0);
        assert_eq!(bli_file_read_as_lines(&a).unwrap(), vec!["hello"]);
        assert!(bli_file_magic_is_gzip(&[0x1F, 0x8B, 8, 0]));
        assert!(bli_file_magic_is_zstd(&0xFD2F_B528u32.to_le_bytes()));
        assert_eq!(bli_delete(&dir, true, true), 0);
        assert!(!bli_exists(&dir));
    }
}
