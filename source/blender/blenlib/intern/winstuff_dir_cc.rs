//! Rust port of upstream Blender file `source/blender/blenlib/intern/winstuff_dir.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/winstuff_dir.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written-partial";

//! POSIX `opendir`/`readdir`/`closedir` emulation for Windows
//! (`__dirstream` over `FindFirstFileW`/`FindNextFileW`, UTF-8
//! names). `std::fs::read_dir` provides the same iteration on every
//! platform, including non-ASCII names, so the port wraps it with
//! the C-shaped API. Omitted: the raw Win32 handle/`WIN32_FIND_DATAW`
//! layout and `d_ino`/`d_off`/`d_reclen` fields (always 0 upstream).

use std::fs::ReadDir;
use std::path::Path;

/// Directory stream (`DIR` / `__dirstream`).
pub struct DirStream {
    inner: ReadDir,
    path: String,
}

/// One entry (`struct dirent`); `d_name` is UTF-8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirEnt {
    pub d_name: String,
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: u16,
}

/// `opendir(path)`: `None` when not a directory / too long.
pub fn opendir(path: &str) -> Option<DirStream> {
    // Upstream rejects paths that don't fit MAX_PATH + "\*".
    if path.len() >= 260 {
        return None;
    }
    if !Path::new(path).is_dir() {
        return None;
    }
    std::fs::read_dir(path).ok().map(|inner| DirStream { inner, path: path.to_owned() })
}

/// `readdir(dp)`: next entry or `None` at end.
pub fn readdir(dp: &mut DirStream) -> Option<DirEnt> {
    let entry = dp.inner.next()?.ok()?;
    Some(DirEnt {
        d_name: entry.file_name().to_string_lossy().into_owned(),
        d_ino: 0,
        d_off: 0,
        d_reclen: 0,
    })
}

/// `closedir(dp)`: always 0 upstream.
pub fn closedir(dp: DirStream) -> i32 {
    drop(dp);
    0
}

impl DirStream {
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn next_entry(&mut self) -> Option<DirEnt> {
        readdir(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn iterate_temp_dir() {
        let dir = std::env::temp_dir().join("blender-rust-winstuff-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("héllo.txt"), b"x").unwrap();
        let mut dp = opendir(dir.to_str().unwrap()).unwrap();
        let mut names = Vec::new();
        while let Some(e) = readdir(&mut dp) {
            names.push(e.d_name);
        }
        assert_eq!(closedir(dp), 0);
        assert!(names.iter().any(|n| n == "héllo.txt"));
        assert!(opendir("/nonexistent-xyz").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
