//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/fileops_c.cc`.
//!
//! Upstream commit: 7d892b4e. Original names in doc comments; `std::fs`
//! replaces the POSIX/Win32 pairs. Return conventions follow upstream:
//! `0` success, non-zero/`-1` failure for the `int`-returning functions.
//! Symbolic links are not followed by recursive operations, as upstream.
//!
//! Omissions (why `written-partial`):
//! - `BLI_file_zstd_from_mem_at_pos`/`BLI_file_unzstd_to_mem_at_pos` and
//!   `BLI_gzopen` need zstd/zlib, which std does not provide: they return
//!   `io::ErrorKind::Unsupported`.
//! - Windows shell operations (`BLI_file_external_operation_*`,
//!   recycle-bin `delete_soft`, `BLI_get_short_name`) have no std
//!   equivalent; non-Windows upstream returns `false` for external
//!   operations, and that is kept. `BLI_delete_soft` uses `gio trash` /
//!   `kioclient5` on Linux like upstream.
//! - Copying special files (devices/FIFOs/sockets via `mknod`) and
//!   ownership (`chown`) are not reproduced; permissions are.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/fileops_c.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1584;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Upstream `FILE_MAX_STATIC_BUF`.
pub const FILE_MAX_STATIC_BUF: usize = 256;

/// Upstream `FileExternalOperation` (`BLI_fileops.hh`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileExternalOperation {
    Open = 1,
    FolderOpen,
    Edit,
    New,
    Find,
    Show,
    Play,
    Browse,
    Preview,
    Print,
    Install,
    RunAs,
    Properties,
    FolderFind,
    FolderCmd,
}
/// Upstream `windows_operation_string`: shell verb for the operation.
pub fn windows_operation_string(operation: FileExternalOperation) -> &'static str {
    use FileExternalOperation::*;
    match operation {
        Open | FolderOpen => "open",
        Edit => "edit",
        New => "new",
        Find | FolderFind => "find",
        Show => "show",
        Play => "play",
        Browse => "browse",
        Preview => "preview",
        Print => "print",
        Install => "install",
        RunAs => "runas",
        Properties => "properties",
        FolderCmd => "cmd",
    }
}
/// Upstream `BLI_file_external_operation_supported`: Windows-only upstream,
/// `false` elsewhere.
pub fn file_external_operation_supported(_filepath: &str, _op: FileExternalOperation) -> bool {
    false
}
/// Upstream `BLI_file_external_operation_execute`: Windows-only upstream.
pub fn file_external_operation_execute(_filepath: &str, _op: FileExternalOperation) -> bool {
    false
}

/// Upstream `BLI_read(fd, buf, nbytes)`: read until `buf` is full or EOF
/// (short reads are looped over); returns bytes read or -1 on error.
pub fn read_full<R: Read>(reader: &mut R, buf: &mut [u8]) -> i64 {
    let mut total = 0usize;
    while total < buf.len() {
        match reader.read(&mut buf[total..]) {
            Ok(0) => break, // EOF
            Ok(n) => total += n,
            Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return -1,
        }
    }
    total as i64
}

/// Upstream `BLI_file_zstd_from_mem_at_pos`: unsupported without zstd.
pub fn file_zstd_from_mem_at_pos(
    _buf: &[u8],
    _file: &mut File,
    _file_offset: u64,
    _compression_level: i32,
) -> io::Result<usize> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "zstd not available in std"))
}
/// Upstream `BLI_file_unzstd_to_mem_at_pos`: unsupported without zstd.
pub fn file_unzstd_to_mem_at_pos(
    _buf: &mut [u8],
    _file: &mut File,
    _file_offset: u64,
) -> io::Result<usize> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "zstd not available in std"))
}
/// Upstream `BLI_file_magic_is_gzip(header[4])`.
pub fn file_magic_is_gzip(header: &[u8; 4]) -> bool {
    header[0] == 0x1F && header[1] == 0x8B && header[2] == 0x08
}
/// Upstream `BLI_file_magic_is_zstd(header[4])`: zstd or skippable frame.
pub fn file_magic_is_zstd(header: &[u8; 4]) -> bool {
    let magic = u32::from_le_bytes(*header);
    magic == 0xFD2F_B528 || (magic >> 4) == 0x184D_2A5
}

/// `access(2)` mode bits used by upstream callers.
pub const F_OK: i32 = 0;
pub const X_OK: i32 = 1;
pub const W_OK: i32 = 2;
pub const R_OK: i32 = 4;

/// Upstream `BLI_access(filepath, mode)`: 0 when accessible, -1 otherwise.
pub fn access(filepath: &str, mode: i32) -> i32 {
    let path = Path::new(filepath);
    let Ok(meta) = fs::metadata(path) else {
        return -1;
    };
    if mode == F_OK {
        return 0;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perm = meta.permissions().mode();
        // Owner bits (upstream access() uses the real uid/gid; the owner
        // approximation matches the common single-user case).
        let mut ok = true;
        if mode & R_OK != 0 {
            ok &= perm & 0o400 != 0;
        }
        if mode & W_OK != 0 {
            ok &= perm & 0o200 != 0;
        }
        if mode & X_OK != 0 {
            ok &= perm & 0o100 != 0;
        }
        if ok {
            0
        } else {
            -1
        }
    }
    #[cfg(not(unix))]
    {
        if mode & W_OK != 0 && meta.permissions().readonly() {
            -1
        } else {
            0
        }
    }
}

/// Upstream `BLI_file_is_writable`: writable file, or creatable in a
/// writable+executable parent directory.
pub fn file_is_writable(filepath: &str) -> bool {
    if access(filepath, W_OK) == 0 {
        return true;
    }
    if Path::new(filepath).exists() {
        return false;
    }
    let parent = split_dir_part(filepath);
    let mode = if cfg!(windows) { W_OK } else { X_OK | W_OK };
    access(&parent, mode) == 0
}
fn split_dir_part(filepath: &str) -> String {
    match filepath.rfind(['/', '\\']) {
        Some(i) => filepath[..=i].to_string(),
        None => String::new(),
    }
}
fn basename(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Upstream `BLI_file_touch`: create if missing, else update mtime by
/// rewriting the first byte (empty files are reopened truncated).
pub fn file_touch(filepath: &str) -> bool {
    match OpenOptions::new().read(true).write(true).open(filepath) {
        Ok(mut f) => {
            let mut byte = [0u8; 1];
            match f.read(&mut byte) {
                Ok(0) => {
                    drop(f);
                    OpenOptions::new().write(true).truncate(true).open(filepath).is_ok()
                }
                Ok(_) => {
                    f.seek(SeekFrom::Start(0)).is_ok() && f.write_all(&byte).is_ok()
                }
                Err(_) => false,
            }
        }
        Err(_) => File::create(filepath).is_ok(),
    }
}

/// Upstream `dir_create_recursive` + `BLI_dir_create_recursive`: create
/// the directory and parents; existing directory is success, existing
/// file is failure. Race with another creator is tolerated.
pub fn dir_create_recursive(dirname: &str) -> bool {
    let trimmed = dirname.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return false;
    }
    match fs::metadata(trimmed) {
        Ok(meta) => return meta.is_dir(),
        Err(_) => {}
    }
    match fs::create_dir_all(trimmed) {
        Ok(()) => true,
        Err(_) => Path::new(trimmed).is_dir(),
    }
}
/// Upstream `BLI_file_ensure_parent_dir_exists`.
pub fn file_ensure_parent_dir_exists(filepath: &str) -> bool {
    let dir = split_dir_part(filepath);
    if dir.is_empty() {
        // No directory component: the CWD must exist.
        return std::env::current_dir().is_ok();
    }
    dir_create_recursive(&dir)
}

/// Upstream `BLI_rename(from, to)`: rename without replacing an existing
/// target; 1 when the source is missing or the target exists.
pub fn rename_no_replace(from: &str, to: &str) -> i32 {
    if !Path::new(from).exists() && fs::symlink_metadata(from).is_err() {
        return 1;
    }
    if fs::symlink_metadata(to).is_ok() {
        return 1;
    }
    if fs::rename(from, to).is_ok() {
        0
    } else {
        -1
    }
}
/// Upstream `BLI_rename_overwrite(from, to)`.
pub fn rename_overwrite(from: &str, to: &str) -> i32 {
    if !Path::new(from).exists() && fs::symlink_metadata(from).is_err() {
        return 1;
    }
    #[cfg(windows)]
    if Path::new(to).is_dir() && delete(to, true, false) != 0 {
        return 1;
    }
    if fs::rename(from, to).is_ok() {
        0
    } else {
        -1
    }
}

/// Upstream `BLI_fopen(filepath, mode)`: C mode string to `OpenOptions`.
pub fn fopen(filepath: &str, mode: &str) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    let plus = mode.contains('+');
    match mode.chars().next() {
        Some('r') => {
            opts.read(true).write(plus);
        }
        Some('w') => {
            opts.write(true).read(plus).create(true).truncate(true);
        }
        Some('a') => {
            opts.append(true).read(plus).create(true);
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad fopen mode")),
    }
    opts.open(filepath)
}
/// Upstream `BLI_get_short_name` (Windows 8.3 name; identity elsewhere).
pub fn get_short_name(filepath: &str) -> String {
    filepath.chars().take(255).collect()
}
/// Upstream `BLI_gzopen`: unsupported without zlib.
pub fn gzopen(_filepath: &str, _mode: &str) -> io::Result<File> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "gzip not available in std"))
}
/// `open(2)` flag values (Linux) accepted by `open_file`.
pub const O_RDONLY: i32 = 0;
pub const O_WRONLY: i32 = 1;
pub const O_RDWR: i32 = 2;
pub const O_CREAT: i32 = 0o100;
pub const O_TRUNC: i32 = 0o1000;
pub const O_APPEND: i32 = 0o2000;
/// Upstream `BLI_open(filepath, oflag, pmode)`.
pub fn open_file(filepath: &str, oflag: i32, _pmode: i32) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    match oflag & 0b11 {
        O_WRONLY => {
            opts.write(true);
        }
        O_RDWR => {
            opts.read(true).write(true);
        }
        _ => {
            opts.read(true);
        }
    }
    if oflag & O_CREAT != 0 {
        opts.create(true);
    }
    if oflag & O_TRUNC != 0 {
        opts.truncate(true);
    }
    if oflag & O_APPEND != 0 {
        opts.append(true);
    }
    opts.open(filepath)
}

/// Upstream recursive-operation callback results.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecursiveOpResult {
    /// `RecursiveOp_Callback_OK`.
    Ok,
    /// `RecursiveOp_Callback_StopRecurs`: skip this directory, not an error.
    StopRecursion,
    /// `RecursiveOp_Callback_Error`: abort with failure.
    Error,
}

/// Upstream `recursive_operation`: walk `path_src` (symlinks not followed),
/// mapping each entry to the corresponding `path_dst` path, invoking
/// dir-pre / file / dir-post callbacks. Returns 0 on success, -1 on error.
pub fn recursive_operation(
    path_src: &str,
    path_dst: Option<&str>,
    callback_dir_pre: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
    callback_file: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
    callback_dir_post: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
) -> i32 {
    let src = Path::new(path_src.trim_end_matches(['/', '\\']));
    let dst = path_dst.map(|d| PathBuf::from(d.trim_end_matches(['/', '\\'])));
    recursive_operation_impl(src, dst.as_deref(), callback_dir_pre, callback_file, callback_dir_post)
}
fn recursive_operation_impl(
    src: &Path,
    dst: Option<&Path>,
    dir_pre: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
    file_cb: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
    dir_post: &mut dyn FnMut(&Path, Option<&Path>) -> RecursiveOpResult,
) -> i32 {
    let Ok(meta) = fs::symlink_metadata(src) else {
        return -1; // source not found
    };
    if !meta.is_dir() {
        return match file_cb(src, dst) {
            RecursiveOpResult::Ok => 0,
            _ => -1,
        };
    }
    match dir_pre(src, dst) {
        RecursiveOpResult::Ok => {}
        RecursiveOpResult::StopRecursion => return 0,
        RecursiveOpResult::Error => return -1,
    }
    let Ok(entries) = fs::read_dir(src) else {
        return -1;
    };
    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name()); // upstream alphasort
    for entry in entries {
        let name = entry.file_name();
        if name == "." || name == ".." {
            continue;
        }
        let child_src = src.join(&name);
        let child_dst = dst.map(|d| d.join(&name));
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let ret = if is_dir {
            recursive_operation_impl(&child_src, child_dst.as_deref(), dir_pre, file_cb, dir_post)
        } else {
            match file_cb(&child_src, child_dst.as_deref()) {
                RecursiveOpResult::Ok => 0,
                _ => -1,
            }
        };
        if ret != 0 {
            return ret;
        }
    }
    match dir_post(src, dst) {
        RecursiveOpResult::Ok => 0,
        _ => -1,
    }
}

/// Upstream `delete_single_file` / `delete_callback_post` / `delete_unique`.
fn delete_single_file(from: &Path) -> RecursiveOpResult {
    if fs::remove_file(from).is_ok() {
        RecursiveOpResult::Ok
    } else {
        RecursiveOpResult::Error
    }
}
/// Upstream `BLI_delete(path, dir, recursive)`: 0 on success.
pub fn delete(path: &str, dir: bool, recursive: bool) -> i32 {
    assert!(!(recursive && !dir), "recursive file deletion is not meaningful");
    if recursive {
        return recursive_operation(
            path,
            None,
            &mut |_, _| RecursiveOpResult::Ok,
            &mut |from, _| delete_single_file(from),
            &mut |from, _| {
                if fs::remove_dir(from).is_ok() {
                    RecursiveOpResult::Ok
                } else {
                    RecursiveOpResult::Error
                }
            },
        );
    }
    let result = if dir {
        fs::remove_dir(path)
    } else {
        fs::remove_file(path)
    };
    if result.is_ok() {
        0
    } else {
        -1
    }
}
/// Upstream `BLI_delete_soft(filepath, r_error_message)`: move to trash
/// (`gio trash`, or `kioclient5` on KDE). Returns `(result, error_message)`.
pub fn delete_soft(filepath: &str) -> (i32, Option<&'static str>) {
    #[cfg(target_os = "linux")]
    {
        let desktop = std::env::var("ORIGINAL_XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("XDG_CURRENT_DESKTOP"))
            .unwrap_or_default();
        let session = std::env::var("XDG_SESSION_DESKTOP").unwrap_or_default();
        let kde = desktop.split(':').any(|d| d == "KDE") || session == "KDE";
        let (program, args, failure): (&str, Vec<&str>, &'static str) = if kde {
            ("kioclient5", vec!["move", filepath, "trash:/"], "kioclient5 reported failure")
        } else {
            ("gio", vec!["trash", filepath], "gio reported failure")
        };
        match std::process::Command::new(program).args(&args).status() {
            Ok(status) if status.success() => (0, None),
            Ok(_) => (-1, Some(failure)),
            Err(_) => (
                -1,
                Some("Blender may not support moving files or directories to trash on your system."),
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = filepath;
        (
            -1,
            Some("Blender may not support moving files or directories to trash on your system."),
        )
    }
}

/// Upstream `check_the_same`: same device+inode (lstat, no follow).
fn check_the_same(path_a: &Path, path_b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (fs::symlink_metadata(path_a), fs::symlink_metadata(path_b)) {
            (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        match (fs::canonicalize(path_a), fs::canonicalize(path_b)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }
}
/// Upstream `copy_callback_pre`: create destination directory with the
/// source's permissions.
fn copy_callback_pre(from: &Path, to: Option<&Path>) -> RecursiveOpResult {
    let Some(to) = to else {
        return RecursiveOpResult::Error;
    };
    if check_the_same(from, to) {
        return RecursiveOpResult::Error;
    }
    let Ok(meta) = fs::symlink_metadata(from) else {
        return RecursiveOpResult::Error;
    };
    if fs::create_dir(to).is_err() {
        return RecursiveOpResult::Error;
    }
    let _ = fs::set_permissions(to, meta.permissions());
    RecursiveOpResult::Ok
}
/// Upstream `copy_single_file`: regular files copied with permissions,
/// symlinks recreated as symlinks.
fn copy_single_file(from: &Path, to: Option<&Path>) -> RecursiveOpResult {
    let Some(to) = to else {
        return RecursiveOpResult::Error;
    };
    if check_the_same(from, to) {
        return RecursiveOpResult::Error;
    }
    let Ok(meta) = fs::symlink_metadata(from) else {
        return RecursiveOpResult::Error;
    };
    if meta.file_type().is_symlink() {
        let Ok(target) = fs::read_link(from) else {
            return RecursiveOpResult::Error;
        };
        return if create_symlink(&target, to) == 0 {
            RecursiveOpResult::Ok
        } else {
            RecursiveOpResult::Error
        };
    }
    if !meta.is_file() {
        return RecursiveOpResult::Error; // special files unsupported (see header)
    }
    match fs::copy(from, to) {
        Ok(_) => {
            let _ = fs::set_permissions(to, meta.permissions());
            RecursiveOpResult::Ok
        }
        Err(_) => RecursiveOpResult::Error,
    }
}
/// Upstream `path_destination_ensure_filename`: when the destination is a
/// directory (Unix) or ends with a slash (Windows), append the source
/// basename.
fn path_destination_ensure_filename(path_src: &str, path_dst: &str) -> String {
    let dst_is_dir = Path::new(path_dst).is_dir()
        || (cfg!(windows) && path_dst.ends_with(['/', '\\']));
    if dst_is_dir {
        let src_trimmed = path_src.trim_end_matches(['/', '\\']);
        let name = basename(src_trimmed);
        if name.len() != src_trimmed.len() {
            return Path::new(path_dst).join(name).to_string_lossy().into_owned();
        }
    }
    path_dst.to_string()
}
/// Upstream `BLI_copy(path_src, path_dst)`: recursive copy; 0 on success.
pub fn copy(path_src: &str, path_dst: &str) -> i32 {
    let dst = path_destination_ensure_filename(path_src, path_dst);
    recursive_operation(
        path_src,
        Some(&dst),
        &mut copy_callback_pre,
        &mut copy_single_file,
        &mut |_, _| RecursiveOpResult::Ok,
    )
}
/// Upstream `BLI_path_move(path_src, path_dst)`: rename when possible,
/// otherwise copy recursively and delete the source.
pub fn path_move(path_src: &str, path_dst: &str) -> i32 {
    let dst = path_destination_ensure_filename(path_src, path_dst);
    if fs::rename(path_src, &dst).is_ok() {
        return 0;
    }
    // Cross-device etc.: copy then delete (upstream move_callback_pre /
    // move_single_file fall back per entry; whole-tree copy is equivalent
    // in outcome).
    let ret = recursive_operation(
        path_src,
        Some(&dst),
        &mut copy_callback_pre,
        &mut copy_single_file,
        &mut |_, _| RecursiveOpResult::Ok,
    );
    if ret != 0 {
        return ret;
    }
    let is_dir = Path::new(path_src).is_dir();
    delete(path_src, is_dir, is_dir)
}
/// Upstream `BLI_create_symlink` (disabled upstream with `#if 0`):
/// create symlink at `link` pointing to `target`; 0 on success.
pub fn create_symlink(target: &Path, link: &Path) -> i32 {
    #[cfg(unix)]
    {
        if std::os::unix::fs::symlink(target, link).is_ok() {
            0
        } else {
            -1
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (target, link);
        1 // upstream Windows: "Linking files is unsupported"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("blenlib-fileops-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    #[test]
    fn magic_and_access() {
        assert!(file_magic_is_gzip(&[0x1F, 0x8B, 0x08, 0]));
        assert!(!file_magic_is_gzip(&[0x1F, 0x8B, 0x07, 0]));
        assert!(file_magic_is_zstd(&[0x28, 0xB5, 0x2F, 0xFD]));
        assert!(file_magic_is_zstd(&[0x50, 0x2A, 0x4D, 0x18])); // skippable
        assert!(!file_magic_is_zstd(b"nope"));
        assert_eq!(windows_operation_string(FileExternalOperation::FolderCmd), "cmd");
    }
    #[test]
    fn file_lifecycle() {
        let dir = temp_dir("lifecycle");
        let file = dir.join("a/b/c.txt");
        assert!(file_ensure_parent_dir_exists(file.to_str().unwrap()));
        assert!(file_touch(file.to_str().unwrap()));
        assert!(file_is_writable(file.to_str().unwrap()));
        fs::write(&file, b"hello").unwrap();
        assert!(file_touch(file.to_str().unwrap()));
        assert_eq!(fs::read(&file).unwrap(), b"hello"); // content preserved
        let renamed = dir.join("a/b/d.txt");
        assert_eq!(rename_no_replace(file.to_str().unwrap(), renamed.to_str().unwrap()), 0);
        assert_eq!(rename_no_replace(renamed.to_str().unwrap(), renamed.to_str().unwrap()), 1);
        let copy_dst = dir.join("copy");
        assert_eq!(copy(dir.join("a").to_str().unwrap(), copy_dst.to_str().unwrap()), 0);
        assert_eq!(fs::read(copy_dst.join("b/d.txt")).unwrap(), b"hello");
        let moved = dir.join("moved");
        assert_eq!(path_move(copy_dst.to_str().unwrap(), moved.to_str().unwrap()), 0);
        assert!(moved.join("b/d.txt").exists());
        assert!(!copy_dst.exists());
        assert_eq!(delete(dir.to_str().unwrap(), true, true), 0);
        assert!(!dir.exists());
    }
    #[test]
    fn read_full_and_fopen() {
        let dir = temp_dir("read");
        let file = dir.join("data.bin");
        fs::write(&file, b"0123456789").unwrap();
        let mut f = fopen(file.to_str().unwrap(), "rb").unwrap();
        let mut buf = [0u8; 16];
        assert_eq!(read_full(&mut f, &mut buf), 10);
        assert_eq!(&buf[..10], b"0123456789");
        assert_eq!(access(file.to_str().unwrap(), R_OK | W_OK), 0);
        assert_eq!(access(dir.join("missing").to_str().unwrap(), F_OK), -1);
        let _ = fs::remove_dir_all(&dir);
    }
}
