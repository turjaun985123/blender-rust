//! Rust port of upstream Blender file `source/blender/blenlib/intern/fileops.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/fileops.cc";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

//! `blender::fstream`: an `std::fstream` that opens UTF-8 paths on
//! Windows via UTF-16. Rust `std::fs` already handles Unicode paths
//! natively on every platform, so the port is a thin wrapper pairing
//! a read/write `File` with the open mode semantics of
//! `ios_base::openmode` (default `in | out`, no truncation).

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};

/// Subset of `std::ios_base::openmode` used with `blender::fstream`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenMode(pub u32);
impl OpenMode {
    pub const IN: Self = Self(1 << 0);
    pub const OUT: Self = Self(1 << 1);
    pub const APP: Self = Self(1 << 2);
    pub const TRUNC: Self = Self(1 << 3);
    pub const BINARY: Self = Self(1 << 4);
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for OpenMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl Default for OpenMode {
    /// Upstream default: `ios_base::in | ios_base::out`.
    fn default() -> Self {
        Self::IN | Self::OUT
    }
}

/// `blender::fstream`.
#[derive(Debug)]
pub struct FStream {
    file: Option<File>,
    path: PathBuf,
}

impl FStream {
    pub fn new() -> Self {
        Self { file: None, path: PathBuf::new() }
    }
    /// `fstream(filepath, mode)` constructor.
    pub fn open_path(filepath: &Path, mode: OpenMode) -> io::Result<Self> {
        let mut s = Self::new();
        s.open(filepath, mode)?;
        Ok(s)
    }
    /// `fstream::open(StringRefNull, openmode)`.
    pub fn open(&mut self, filepath: &Path, mode: OpenMode) -> io::Result<()> {
        let mut opts = OpenOptions::new();
        opts.read(mode.contains(OpenMode::IN))
            .write(mode.contains(OpenMode::OUT) || mode.contains(OpenMode::APP))
            .append(mode.contains(OpenMode::APP))
            .truncate(mode.contains(OpenMode::TRUNC))
            .create(mode.contains(OpenMode::OUT) || mode.contains(OpenMode::APP));
        self.file = Some(opts.open(filepath)?);
        self.path = filepath.to_owned();
        Ok(())
    }
    pub fn is_open(&self) -> bool {
        self.file.is_some()
    }
    pub fn close(&mut self) {
        self.file = None;
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
impl Default for FStream {
    fn default() -> Self {
        Self::new()
    }
}
impl Read for FStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.as_mut().ok_or_else(not_open)?.read(buf)
    }
}
impl Write for FStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.as_mut().ok_or_else(not_open)?.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().ok_or_else(not_open)?.flush()
    }
}
impl Seek for FStream {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.file.as_mut().ok_or_else(not_open)?.seek(pos)
    }
}
fn not_open() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "fstream is not open")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_path_round_trip() {
        let dir = std::env::temp_dir().join("blender-rust-fstream-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("héllo.txt");
        let mut f = FStream::open_path(&path, OpenMode::OUT | OpenMode::TRUNC).unwrap();
        f.write_all(b"hi").unwrap();
        drop(f);
        let mut f = FStream::open_path(&path, OpenMode::IN).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        assert_eq!(s, "hi");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
