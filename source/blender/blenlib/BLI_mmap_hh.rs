//! Rust port of upstream Blender file `source/blender/blenlib/BLI_mmap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_mmap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Memory-mapped file IO. Omission: contents are read into memory instead
//! of a true OS mapping (no libc dependency); read/error semantics match.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub struct BliMmapFile {
    data: Vec<u8>,
    io_error: bool,
}
impl BliMmapFile {
    /// Prepare an opened file; seeks to end to determine length upstream.
    /// Returns `None` on failure.
    pub fn open(mut file: File) -> Option<Self> {
        let len = file.seek(SeekFrom::End(0)).ok()?;
        file.seek(SeekFrom::Start(0)).ok()?;
        let mut data = Vec::with_capacity(len as usize);
        file.read_to_end(&mut data).ok()?;
        Some(Self { data, io_error: false })
    }
    pub fn from_bytes(data: Vec<u8>) -> Self { Self { data, io_error: false } }
    /// Read `length` bytes at `offset` into `dest`; false beyond file end.
    pub fn read(&mut self, dest: &mut [u8], offset: usize, length: usize) -> bool {
        if length > dest.len() || offset.checked_add(length)
            .is_none_or(|end| end > self.data.len()) {
            self.io_error = true;
            return false;
        }
        dest[..length].copy_from_slice(&self.data[offset..offset + length]);
        true
    }
    pub fn get_pointer(&self) -> *const u8 { self.data.as_ptr() }
    pub fn as_slice(&self) -> &[u8] { &self.data }
    pub fn get_length(&self) -> usize { self.data.len() }
    pub fn any_io_error(&self) -> bool { self.io_error }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn read_bounds() {
        let mut f = BliMmapFile::from_bytes(vec![1, 2, 3, 4]);
        let mut buf = [0u8; 2];
        assert!(f.read(&mut buf, 1, 2));
        assert_eq!(buf, [2, 3]);
        assert!(!f.read(&mut buf, 3, 2));
        assert!(f.any_io_error());
        assert_eq!(f.get_length(), 4);
    }
}
