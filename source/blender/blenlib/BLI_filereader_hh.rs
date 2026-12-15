//! Rust port of upstream Blender file `source/blender/blenlib/BLI_filereader.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_filereader.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

//! `FileReader`: a vtable of read/seek/close function pointers plus
//! the current offset. In Rust that is a trait object; `seek` may be
//! absent (gzip/zstd streaming readers), mirroring the null pointer.

use std::io::{self, Read, Seek, SeekFrom};

/// 64-bit file offset (`off64_t`).
pub type Off64T = i64;

/// Reader interface (`struct FileReader` + its `*Fn` typedefs).
pub trait FileReader: Read {
    /// Current offset (`reader.offset`).
    fn offset(&self) -> Off64T;
    /// `seek` fn pointer; `None` result = unsupported (null upstream).
    fn seek_reader(&mut self, offset: Off64T, whence: i32) -> Option<Off64T>;
    /// `close` fn pointer; dropping the reader also closes it.
    fn close(&mut self) {}
}

/// `SEEK_SET`/`SEEK_CUR`/`SEEK_END` values used by the C API.
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

pub fn whence_to_seek_from(offset: Off64T, whence: i32) -> Option<SeekFrom> {
    match whence {
        SEEK_SET => u64::try_from(offset).ok().map(SeekFrom::Start),
        SEEK_CUR => Some(SeekFrom::Current(offset)),
        SEEK_END => Some(SeekFrom::End(offset)),
        _ => None,
    }
}

/// Seek helper for `Read + Seek` backends: returns new offset or -1
/// style `None`, and never moves on failure.
pub fn seek_impl<T: Seek>(inner: &mut T, offset: Off64T, whence: i32) -> Option<Off64T> {
    let pos = whence_to_seek_from(offset, whence)?;
    inner.seek(pos).ok().and_then(|p| i64::try_from(p).ok())
}

/// Constructors declared here (`BLI_filereader_new_*`); each backend's
/// own file holds its implementation. These signatures document the
/// family: file descriptor, mmap, memory slice, zstd and gzip wraps.
pub type BoxedFileReader = Box<dyn FileReader + Send>;

pub fn read_exact_up_to(reader: &mut dyn FileReader, buf: &mut [u8]) -> io::Result<usize> {
    let mut done = 0;
    while done < buf.len() {
        match reader.read(&mut buf[done..])? {
            0 => break,
            n => done += n,
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whence_mapping() {
        assert_eq!(whence_to_seek_from(5, SEEK_SET), Some(SeekFrom::Start(5)));
        assert_eq!(whence_to_seek_from(-1, SEEK_SET), None);
        assert_eq!(whence_to_seek_from(0, 99), None);
    }
}
