//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/intern/blo_core_file_reader.cc`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Sniffs the first bytes of a candidate `.blend` file and returns a
//! reader over its uncompressed contents: raw files pass through,
//! gzip/zstd files get a decompressing wrapper, anything else is
//! rejected (and closed).
//!
//! Stand-ins: real `blenlib` readers (mmap, file, memory, gzip, zstd)
//! and descriptor closing are recorded as [`ReaderAction`]s in order,
//! and the returned reader is a [`ReaderHandle`] describing what would
//! have been constructed. The sniffing itself runs for real over the
//! provided byte source, so accept/reject and wrapping decisions match
//! upstream. For the descriptor entry point the caller supplies the
//! bytes the descriptor would yield plus whether mmap would succeed,
//! since no real descriptor is opened here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/intern/blo_core_file_reader.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Byte-source contract standing in for `blenlib`'s `FileReader`:
/// `read` returns the number of bytes read (negative on error), `seek`
/// takes `SEEK_SET`/`SEEK_CUR`/`SEEK_END` (0/1/2) as `whence`.
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> i64;
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
    fn close(&mut self) {}
}

pub const SEEK_SET: i32 = 0;

/// In-memory reader over a borrowed buffer (stand-in for
/// `BLI_filereader_new_memory`; ownership of the memory stays with the
/// caller, as upstream).
pub struct MemoryReader<'a> {
    data: &'a [u8],
    pos: usize,
    pub closed: bool,
}

impl<'a> MemoryReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        MemoryReader { data, pos: 0, closed: false }
    }
}

impl FileReader for MemoryReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> i64 {
        let available = self.data.len() - self.pos;
        let count = available.min(buf.len());
        buf[..count].copy_from_slice(&self.data[self.pos..self.pos + count]);
        self.pos += count;
        count as i64
    }

    fn seek(&mut self, offset: i64, whence: i32) -> i64 {
        let base = match whence {
            1 => self.pos as i64,
            2 => self.data.len() as i64,
            _ => 0,
        };
        self.pos = (base + offset).clamp(0, self.data.len() as i64) as usize;
        self.pos as i64
    }

    fn close(&mut self) {
        self.closed = true;
    }
}

/// How the accepted file is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compression {
    None,
    Gzip,
    Zstd,
}

/// What the returned reader wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderKind {
    /// The raw reader, returned directly (uncompressed file).
    Raw,
    /// Raw reader wrapped in a gzip decompressor.
    Gzip,
    /// Raw reader wrapped in a zstd decompressor.
    Zstd,
    /// mmap reader (possibly then wrapped per `compression`).
    Mmap,
    /// Plain file reader over a descriptor.
    File,
    /// Reader over a caller-owned memory buffer.
    Memory,
}

/// Handle describing the reader upstream would have returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderHandle {
    pub kind: ReaderKind,
    pub compression: Compression,
}

/// Side effects performed on the caller's behalf, recorded in order
/// instead of executed: constructing mmap/file/gzip/zstd readers and
/// closing descriptors or rejected readers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderAction {
    TryMmap { filedes: i32 },
    OpenFile { filedes: i32 },
    CloseDescriptor { filedes: i32 },
    WrapGzip,
    WrapZstd,
    CloseReader,
    Rewind,
}

/// gzip magic: `0x1f 0x8b` plus compression method `0x08` (DEFLATE).
/// Mirrors `BLI_file_magic_is_gzip`.
pub fn file_magic_is_gzip(header: &[u8]) -> bool {
    header.len() >= 3 && header[0] == 0x1f && header[1] == 0x8b && header[2] == 0x08
}

/// zstd magic: frame magic `0xFD2FB528` or a skippable frame
/// `0x184D2A5*`, as a little-endian u32. Mirrors
/// `BLI_file_magic_is_zstd`.
pub fn file_magic_is_zstd(header: &[u8]) -> bool {
    if header.len() < 4 {
        return false;
    }
    let magic = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    magic == 0xFD2F_B528 || (magic >> 4) == 0x184D_2A5
}

/// Core sniffing shared by all entry points: read the first 7 bytes,
/// rewind, and decide. `raw_kind` is what the unwrapped reader is.
/// On rejection the reader is closed (recorded) and `None` returned.
fn uncompressed_from(
    rawfile: &mut dyn FileReader,
    raw_kind: ReaderKind,
    actions: &mut Vec<ReaderAction>,
) -> Option<ReaderHandle> {
    let mut first_bytes = [0u8; 7];
    if rawfile.read(&mut first_bytes) != first_bytes.len() as i64 {
        // Too small to possibly be a valid blend file.
        rawfile.close();
        actions.push(ReaderAction::CloseReader);
        return None;
    }
    // Rewind to the start of the file.
    rawfile.seek(0, SEEK_SET);
    actions.push(ReaderAction::Rewind);
    if &first_bytes == b"BLENDER" {
        // Uncompressed: the raw reader is returned directly.
        return Some(ReaderHandle { kind: raw_kind, compression: Compression::None });
    }
    if file_magic_is_gzip(&first_bytes) {
        // The new reader takes ownership of the raw reader.
        actions.push(ReaderAction::WrapGzip);
        return Some(ReaderHandle { kind: ReaderKind::Gzip, compression: Compression::Gzip });
    }
    if file_magic_is_zstd(&first_bytes) {
        actions.push(ReaderAction::WrapZstd);
        return Some(ReaderHandle { kind: ReaderKind::Zstd, compression: Compression::Zstd });
    }
    rawfile.close();
    actions.push(ReaderAction::CloseReader);
    None
}

/// Take a raw reader and return it directly, or wrapped in a
/// decompressor, or `None` (reader closed) if it is not a blend file.
/// A `None` input (upstream `nullptr`) yields `None` with no actions.
pub fn blo_file_reader_uncompressed(
    rawfile: Option<&mut dyn FileReader>,
    actions: &mut Vec<ReaderAction>,
) -> Option<ReaderHandle> {
    let rawfile = rawfile?;
    uncompressed_from(rawfile, ReaderKind::Raw, actions)
}

/// Same, from a file descriptor whose ownership passes to this
/// function: the descriptor is closed if the file is not a blend file.
/// `contents`/`mmap_succeeds` stand in for the descriptor's bytes and
/// for whether `BLI_filereader_new_mmap` would succeed; when mmap
/// succeeds the descriptor is closed immediately (the mapping stays
/// valid), otherwise a plain file reader keeps using it.
pub fn blo_file_reader_uncompressed_from_descriptor(
    filedes: i32,
    contents: &[u8],
    mmap_succeeds: bool,
    actions: &mut Vec<ReaderAction>,
) -> Option<ReaderHandle> {
    actions.push(ReaderAction::TryMmap { filedes });
    let mut reader = MemoryReader::new(contents);
    if mmap_succeeds {
        // The mapped memory is still valid even when the file is closed.
        actions.push(ReaderAction::CloseDescriptor { filedes });
        return uncompressed_from(&mut reader, ReaderKind::Mmap, actions);
    }
    actions.push(ReaderAction::OpenFile { filedes });
    let handle = uncompressed_from(&mut reader, ReaderKind::File, actions);
    if handle.is_none() {
        // Ownership of the descriptor was transferred; a rejected file
        // leaves it closed (via the file reader's close upstream).
        actions.push(ReaderAction::CloseDescriptor { filedes });
    }
    handle
}

/// Same, reading directly from an existing buffer. Ownership of the
/// memory is *not* transferred; the caller remains responsible for it
/// and must keep it alive while the reader is used.
pub fn blo_file_reader_uncompressed_from_memory(
    mem: &[u8],
    actions: &mut Vec<ReaderAction>,
) -> Option<ReaderHandle> {
    let mut reader = MemoryReader::new(mem);
    uncompressed_from(&mut reader, ReaderKind::Memory, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uncompressed_blend_passes_through() {
        let mut actions = Vec::new();
        let handle =
            blo_file_reader_uncompressed_from_memory(b"BLENDER-v305....", &mut actions).unwrap();
        assert_eq!(handle.kind, ReaderKind::Memory);
        assert_eq!(handle.compression, Compression::None);
        assert_eq!(actions, [ReaderAction::Rewind]);
    }

    #[test]
    fn gzip_and_zstd_get_wrapped() {
        let mut actions = Vec::new();
        let handle = blo_file_reader_uncompressed_from_memory(
            &[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0],
            &mut actions,
        )
        .unwrap();
        assert_eq!(handle.kind, ReaderKind::Gzip);
        assert_eq!(actions, [ReaderAction::Rewind, ReaderAction::WrapGzip]);

        let mut actions = Vec::new();
        let handle = blo_file_reader_uncompressed_from_memory(
            &[0x28, 0xb5, 0x2f, 0xfd, 0x60, 0, 0, 0],
            &mut actions,
        )
        .unwrap();
        assert_eq!(handle.kind, ReaderKind::Zstd);
        assert_eq!(actions, [ReaderAction::Rewind, ReaderAction::WrapZstd]);
    }

    #[test]
    fn rejects_small_and_foreign_files() {
        let mut actions = Vec::new();
        assert!(blo_file_reader_uncompressed_from_memory(b"BLENDE", &mut actions).is_none());
        assert_eq!(actions, [ReaderAction::CloseReader]);

        let mut actions = Vec::new();
        assert!(blo_file_reader_uncompressed_from_memory(b"PK\x03\x04rest...", &mut actions).is_none());
        assert_eq!(actions, [ReaderAction::Rewind, ReaderAction::CloseReader]);

        // Null raw reader: no actions at all.
        let mut actions = Vec::new();
        assert!(blo_file_reader_uncompressed(None, &mut actions).is_none());
        assert!(actions.is_empty());
    }

    #[test]
    fn descriptor_mmap_path_closes_descriptor() {
        let mut actions = Vec::new();
        let handle = blo_file_reader_uncompressed_from_descriptor(
            42,
            b"BLENDER17-01v0405",
            true,
            &mut actions,
        )
        .unwrap();
        assert_eq!(handle.kind, ReaderKind::Mmap);
        assert_eq!(
            actions,
            [
                ReaderAction::TryMmap { filedes: 42 },
                ReaderAction::CloseDescriptor { filedes: 42 },
                ReaderAction::Rewind,
            ]
        );
    }

    #[test]
    fn descriptor_file_fallback_and_rejection() {
        let mut actions = Vec::new();
        let handle =
            blo_file_reader_uncompressed_from_descriptor(7, b"BLENDER-v305", false, &mut actions)
                .unwrap();
        assert_eq!(handle.kind, ReaderKind::File);
        assert_eq!(
            actions,
            [
                ReaderAction::TryMmap { filedes: 7 },
                ReaderAction::OpenFile { filedes: 7 },
                ReaderAction::Rewind,
            ]
        );

        let mut actions = Vec::new();
        assert!(blo_file_reader_uncompressed_from_descriptor(7, b"not a blend!", false, &mut actions)
            .is_none());
        assert_eq!(actions.last(), Some(&ReaderAction::CloseDescriptor { filedes: 7 }));
    }

    #[test]
    fn magic_checks() {
        assert!(file_magic_is_gzip(&[0x1f, 0x8b, 0x08]));
        assert!(!file_magic_is_gzip(&[0x1f, 0x8b, 0x07]));
        assert!(file_magic_is_zstd(&[0x28, 0xb5, 0x2f, 0xfd]));
        assert!(file_magic_is_zstd(&[0x5f, 0x2a, 0x4d, 0x18])); // skippable frame
        assert!(!file_magic_is_zstd(&[0x28, 0xb5, 0x2f, 0xfc]));
    }
}
