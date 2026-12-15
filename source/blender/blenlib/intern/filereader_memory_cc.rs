//! Rust port of upstream Blender file `source/blender/blenlib/intern/filereader_memory.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/filereader_memory.cc";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written-partial";

//! Memory- and mmap-backed readers (`BLI_filereader_new_memory`,
//! `BLI_filereader_new_mmap`). The memory reader borrows a slice;
//! the mmap reader loads the file through `std::fs` (no mmap crate),
//! which preserves read/seek semantics. Omitted: true memory
//! mapping (page-fault loading, shared pages).

use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Shared seek logic (`memory_seek`): bounded to `[0, length]`.
fn memory_seek(offset: &mut i64, length: usize, off: i64, whence: i32) -> i64 {
    let new_pos = match whence {
        1 => *offset + off,            // SEEK_CUR
        0 => off,                      // SEEK_SET
        2 => length as i64 + off,      // SEEK_END
        _ => return -1,
    };
    if new_pos < 0 || new_pos > length as i64 {
        return -1;
    }
    *offset = new_pos;
    *offset
}

/// `MemoryReader` over a borrowed slice.
#[derive(Debug)]
pub struct MemoryReader<'a> {
    data: &'a [u8],
    pub offset: i64,
}
impl<'a> MemoryReader<'a> {
    /// `BLI_filereader_new_memory(data, len)`.
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }
    pub fn length(&self) -> usize {
        self.data.len()
    }
    /// `memory_read_raw`.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let avail = self.data.len() - self.offset as usize;
        let n = avail.min(buf.len());
        buf[..n].copy_from_slice(&self.data[self.offset as usize..self.offset as usize + n]);
        self.offset += n as i64;
        n
    }
    pub fn seek(&mut self, off: i64, whence: i32) -> i64 {
        memory_seek(&mut self.offset, self.data.len(), off, whence)
    }
}
impl Read for MemoryReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Ok(MemoryReader::read(self, buf))
    }
}
impl Seek for MemoryReader<'_> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (off, whence) = match pos {
            SeekFrom::Start(n) => (n as i64, 0),
            SeekFrom::Current(n) => (n, 1),
            SeekFrom::End(n) => (n, 2),
        };
        let r = MemoryReader::seek(self, off, whence);
        if r < 0 {
            Err(io::Error::new(io::ErrorKind::InvalidInput, "seek out of bounds"))
        } else {
            Ok(r as u64)
        }
    }
}

/// `MemoryReader` over a file loaded in place of an mmap.
#[derive(Debug)]
pub struct MmapReader {
    data: Vec<u8>,
    pub offset: i64,
}
impl MmapReader {
    /// `BLI_filereader_new_mmap(filedes)`: `None` when the file
    /// cannot be opened/mapped.
    pub fn new(path: &Path) -> Option<Self> {
        std::fs::read(path).ok().map(|data| Self { data, offset: 0 })
    }
    pub fn from_file(file: &std::fs::File) -> Option<Self> {
        use std::io::Read as _;
        let mut f = file.try_clone().ok()?;
        f.seek(SeekFrom::Start(0)).ok()?;
        let mut data = Vec::new();
        f.read_to_end(&mut data).ok()?;
        Some(Self { data, offset: 0 })
    }
    pub fn length(&self) -> usize {
        self.data.len()
    }
    /// `memory_read_mmap`.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let avail = self.data.len() - self.offset as usize;
        let n = avail.min(buf.len());
        buf[..n].copy_from_slice(&self.data[self.offset as usize..self.offset as usize + n]);
        self.offset += n as i64;
        n
    }
    pub fn seek(&mut self, off: i64, whence: i32) -> i64 {
        memory_seek(&mut self.offset, self.data.len(), off, whence)
    }
    /// `memory_close_mmap`.
    pub fn close(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_read_seek_bounds() {
        let mut r = MemoryReader::new(b"abcdef");
        let mut buf = [0u8; 4];
        assert_eq!(r.read(&mut buf), 4);
        assert_eq!(r.seek(-2, 2), 4);
        assert_eq!(r.seek(10, 0), -1);
        assert_eq!(r.offset, 4);
        assert_eq!(r.seek(0, 99), -1);
    }
}
