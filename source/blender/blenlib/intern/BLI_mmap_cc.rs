//! Rust port of `source/blender/blenlib/intern/BLI_mmap.cc` (7d892b4e).
//! `BLI_mmap_file`: read-only memory-mapped file with IO-error reporting.
//! Unix path uses the real `mmap`/`munmap` via libc symbols (no external
//! crate); other platforms fall back to an owned buffer read from the file,
//! which preserves the read API but not zero-copy mapping.
//! Omitted: SIGBUS / Windows page-exception handler that remaps faulting
//! regions to zeroes and sets `io_error` (so `any_io_error` only reflects
//! open/read bounds failures here), Windows `MapViewOfFile3` placeholder
//! mapping, the global open-mmaps registry.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_mmap.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 507;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static ID_COUNTER: AtomicUsize = AtomicUsize::new(0);

enum Backing {
    #[cfg(unix)]
    Mapped { ptr: *mut u8, length: usize },
    Owned(Vec<u8>),
}
// SAFETY: mapped region is read-only and owned exclusively by this struct;
// raw pointer is never exposed mutably.
unsafe impl Send for Backing {}
unsafe impl Sync for Backing {}

/// `blender::BLI_mmap_file`.
pub struct MmapFile {
    backing: Backing,
    length: usize,
    io_error: AtomicBool,
    id: usize,
}

#[cfg(unix)]
mod sys {
    use std::os::unix::io::RawFd;
    extern "C" {
        fn mmap(addr: *mut core::ffi::c_void, length: usize, prot: i32,
                flags: i32, fd: RawFd, offset: i64) -> *mut core::ffi::c_void;
        fn munmap(addr: *mut core::ffi::c_void, length: usize) -> i32;
    }
    pub const PROT_READ: i32 = 1;
    pub const MAP_PRIVATE: i32 = 2;
    pub unsafe fn map_file(fd: RawFd, length: usize) -> Option<*mut u8> {
        // SAFETY: caller passes a valid fd and non-zero length; result is
        // checked against MAP_FAILED ((void*)-1).
        let ptr = mmap(std::ptr::null_mut(), length, PROT_READ, MAP_PRIVATE, fd, 0);
        if ptr as isize == -1 { None } else { Some(ptr.cast::<u8>()) }
    }
    pub unsafe fn unmap(ptr: *mut u8, length: usize) {
        // SAFETY: ptr/length come from a successful map_file call.
        munmap(ptr.cast::<core::ffi::c_void>(), length);
    }
}

impl MmapFile {
    /// `BLI_mmap_open(fd)`: map the whole file read-only.
    pub fn open(file: &std::fs::File) -> Option<Self> {
        let length = file.metadata().ok()?.len() as usize;
        if length == 0 {
            return Some(Self {
                backing: Backing::Owned(Vec::new()), length: 0,
                io_error: AtomicBool::new(false),
                id: ID_COUNTER.fetch_add(1, Ordering::Relaxed),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::io::AsRawFd;
            // SAFETY: fd is valid for the duration of the call; mapping
            // outlives it as with upstream (fd may be closed by caller).
            if let Some(ptr) = unsafe { sys::map_file(file.as_raw_fd(), length) } {
                return Some(Self {
                    backing: Backing::Mapped { ptr, length }, length,
                    io_error: AtomicBool::new(false),
                    id: ID_COUNTER.fetch_add(1, Ordering::Relaxed),
                });
            }
            return None;
        }
        #[cfg(not(unix))]
        {
            use std::io::{Read, Seek, SeekFrom};
            let mut f = file.try_clone().ok()?;
            f.seek(SeekFrom::Start(0)).ok()?;
            let mut data = Vec::with_capacity(length);
            f.read_to_end(&mut data).ok()?;
            return Some(Self {
                backing: Backing::Owned(data), length,
                io_error: AtomicBool::new(false),
                id: ID_COUNTER.fetch_add(1, Ordering::Relaxed),
            });
        }
        #[allow(unreachable_code)]
        None
    }
    /// Open by path (convenience over `BLI_mmap_open`).
    pub fn open_path(path: &std::path::Path) -> Option<Self> {
        Self::open(&std::fs::File::open(path).ok()?)
    }
    fn as_slice(&self) -> &[u8] {
        match &self.backing {
            #[cfg(unix)]
            Backing::Mapped { ptr, length } => {
                // SAFETY: ptr maps `length` readable bytes for our lifetime.
                unsafe { std::slice::from_raw_parts(*ptr, *length) }
            }
            Backing::Owned(data) => data,
        }
    }
    /// `BLI_mmap_read`: false on prior IO error or out-of-bounds read.
    pub fn read(&self, dest: &mut [u8], offset: usize) -> bool {
        if self.any_io_error() || offset + dest.len() > self.length {
            return false;
        }
        dest.copy_from_slice(&self.as_slice()[offset..offset + dest.len()]);
        !self.any_io_error()
    }
    /// `BLI_mmap_get_pointer` (as a slice; raw pointer upstream).
    pub fn pointer(&self) -> &[u8] { self.as_slice() }
    /// `BLI_mmap_get_length`.
    pub fn length(&self) -> usize { self.length }
    /// `BLI_mmap_any_io_error`.
    pub fn any_io_error(&self) -> bool { self.io_error.load(Ordering::Relaxed) }
    pub fn id(&self) -> usize { self.id }
    /// `BLI_mmap_free` is `Drop` in Rust.
    pub fn free(self) {}
}

impl Drop for MmapFile {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Backing::Mapped { ptr, length } = &self.backing {
            // SAFETY: ptr/length from successful mmap, unmapped once here.
            unsafe { sys::unmap(*ptr, *length) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_and_read() {
        let path = std::env::temp_dir().join("blenlib_mmap_test.bin");
        std::fs::write(&path, b"hello mmap").unwrap();
        let file = MmapFile::open_path(&path).expect("open");
        assert_eq!(file.length(), 10);
        assert_eq!(file.pointer(), b"hello mmap");
        let mut buf = [0u8; 4];
        assert!(file.read(&mut buf, 6));
        assert_eq!(&buf, b"mmap");
        assert!(!file.read(&mut buf, 8), "out of bounds");
        assert!(!file.any_io_error());
        drop(file);
        std::fs::remove_file(&path).ok();
    }
}
