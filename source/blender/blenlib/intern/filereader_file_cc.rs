//! Rust port of upstream Blender file `source/blender/blenlib/intern/filereader_file.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/filereader_file.cc";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

//! Raw file-descriptor reader (`BLI_filereader_new_file`): read /
//! seek / close over an owned `File`, tracking `reader.offset`.
//! Upstream takes ownership of the fd; here ownership is the `File`.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

/// `RawFileReader`.
#[derive(Debug)]
pub struct RawFileReader {
    file: File,
    pub offset: i64,
}

impl RawFileReader {
    /// `BLI_filereader_new_file(filedes)`.
    pub fn new(file: File) -> Self {
        Self { file, offset: 0 }
    }
    /// `file_read`: bytes read, offset advanced on success.
    pub fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(buf)?;
        self.offset += n as i64;
        Ok(n)
    }
    /// `file_seek` with C whence (0/1/2); -1 on failure upstream.
    pub fn seek(&mut self, offset: i64, whence: i32) -> i64 {
        let pos = match whence {
            0 => u64::try_from(offset).ok().map(SeekFrom::Start),
            1 => Some(SeekFrom::Current(offset)),
            2 => Some(SeekFrom::End(offset)),
            _ => None,
        };
        match pos.and_then(|p| self.file.seek(p).ok()) {
            Some(p) => {
                self.offset = p as i64;
                self.offset
            }
            None => -1,
        }
    }
    /// `file_close`: consume and close.
    pub fn close(self) {
        drop(self.file);
    }
}
impl Read for RawFileReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        RawFileReader::read(self, buf)
    }
}
impl Seek for RawFileReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let p = self.file.seek(pos)?;
        self.offset = p as i64;
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn read_seek_close() {
        let path = std::env::temp_dir().join("blender-rust-rawreader-test.bin");
        std::fs::write(&path, b"abcdef").unwrap();
        let mut r = RawFileReader::new(File::open(&path).unwrap());
        let mut buf = [0u8; 3];
        assert_eq!(r.read(&mut buf).unwrap(), 3);
        assert_eq!(&buf, b"abc");
        assert_eq!(r.seek(1, 0), 1);
        assert_eq!(r.seek(-1, 2), 5);
        assert_eq!(r.seek(0, 99), -1);
        r.close();
        let _ = std::fs::remove_file(&path);
        let _ = io::stdout().flush();
    }
}
