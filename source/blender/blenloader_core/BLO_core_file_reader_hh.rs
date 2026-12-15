//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/BLO_core_file_reader.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Declarations for obtaining a reader over the *uncompressed* contents
//! of a `.blend` file: files may be stored raw, gzip-compressed, or
//! zstd-compressed, and the sniffing/wrapping logic lives in
//! `intern/blo_core_file_reader.cc` (ported alongside this file).
//!
//! Stand-ins: upstream's opaque `FileReader *` (with ownership transfer
//! and `nullptr` for "not a blend file") becomes
//! `Option<Box<dyn FileReader>>`; real descriptor/mmap/decompressor
//! construction is recorded as [`ReaderAction`]s by the implementation
//! instead of being performed here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/BLO_core_file_reader.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Byte-source contract standing in for `blenlib`'s `FileReader`.
/// `read` returns the number of bytes read (negative on error); `seek`
/// takes `SEEK_SET`/`SEEK_CUR`/`SEEK_END` (0/1/2) as `whence`.
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> i64;
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
    fn close(&mut self) {}
}

/// `whence` values for [`FileReader::seek`].
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

/// Number of leading bytes inspected to classify a file: the length of
/// the `BLENDER` magic, which also covers the gzip/zstd magics.
pub const SNIFF_BYTES: usize = 7;

/// Magic prefix of an uncompressed `.blend` file.
pub const BLENDER_MAGIC: &[u8; 7] = b"BLENDER";

/// How the bytes behind a reader are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compression {
    /// Raw `.blend` contents; the reader is used as-is.
    None,
    /// gzip stream; the reader must be wrapped in a gzip decompressor.
    Gzip,
    /// zstd stream; the reader must be wrapped in a zstd decompressor.
    Zstd,
}

/// Classify the first bytes of a file, mirroring the checks in
/// `BLO_file_reader_uncompressed` plus `BLI_file_magic_is_gzip` /
/// `BLI_file_magic_is_zstd` from `blenlib`.
///
/// Returns `None` when the bytes match nothing a blend file can start
/// with. Fewer than 4 bytes can never classify (the magics need them),
/// though upstream guarantees 7 bytes were read before calling.
pub fn classify_first_bytes(first: &[u8]) -> Option<Compression> {
    if first.len() >= BLENDER_MAGIC.len() && &first[..BLENDER_MAGIC.len()] == BLENDER_MAGIC {
        return Some(Compression::None);
    }
    if first.len() < 4 {
        return None;
    }
    // gzip: magic 0x1f 0x8b, third byte 0x08 = DEFLATE.
    if first[0] == 0x1f && first[1] == 0x8b && first[2] == 0x08 {
        return Some(Compression::Gzip);
    }
    // zstd: frame magic 0xFD2FB528, or a skippable frame whose magic
    // matches 0x184D2A5* (little-endian u32, low nibble wildcard).
    let magic = u32::from_le_bytes([first[0], first[1], first[2], first[3]]);
    if magic == 0xFD2F_B528 || (magic >> 4) == 0x184D_2A5 {
        return Some(Compression::Zstd);
    }
    None
}

/// Side effects the implementation performs on the caller's behalf,
/// recorded instead of executed in this port: opening mmap/file/gzip/
/// zstd readers and closing descriptors or rejected readers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderAction {
    /// Try an mmap reader over this descriptor first.
    TryMmap { filedes: i32 },
    /// Fall back to a plain file reader over this descriptor.
    OpenFile { filedes: i32 },
    /// Close this descriptor (mmap stays valid afterwards, or the file
    /// was rejected).
    CloseDescriptor { filedes: i32 },
    /// Wrap the raw reader in a gzip decompressor (takes ownership).
    WrapGzip,
    /// Wrap the raw reader in a zstd decompressor (takes ownership).
    WrapZstd,
    /// Close and discard a reader that is not a blend file.
    CloseReader,
    /// Rewind the raw reader to offset 0 after sniffing.
    Rewind,
}

/// The three entry points declared by the upstream header, as a trait so
/// the implementation file can provide them over its own stand-ins.
///
/// Ownership rules mirror upstream: `uncompressed` takes ownership of
/// the raw reader and returns it directly or wrapped; `from_descriptor`
/// takes ownership of the descriptor (closed if not a blend file);
/// `from_memory` borrows the buffer — the caller keeps ownership and
/// must keep it alive while the reader is used. All return `None` when
/// the input is not detected as a blend file.
pub trait UncompressedReaderFactory {
    type Reader: FileReader;

    fn uncompressed(&mut self, rawfile: Option<Self::Reader>) -> Option<Self::Reader>;
    fn from_descriptor(&mut self, filedes: i32) -> Option<Self::Reader>;
    fn from_memory(&mut self, mem: &[u8]) -> Option<Self::Reader>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_uncompressed() {
        assert_eq!(classify_first_bytes(b"BLENDER-v305"), Some(Compression::None));
        assert_eq!(classify_first_bytes(b"BLENDER17-01v0405"), Some(Compression::None));
    }

    #[test]
    fn classify_gzip_and_zstd() {
        assert_eq!(
            classify_first_bytes(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0]),
            Some(Compression::Gzip)
        );
        // Wrong compression-method byte is not gzip.
        assert_eq!(classify_first_bytes(&[0x1f, 0x8b, 0x07, 0x00]), None);
        // zstd frame magic, little-endian on disk.
        assert_eq!(
            classify_first_bytes(&[0x28, 0xb5, 0x2f, 0xfd, 0, 0, 0]),
            Some(Compression::Zstd)
        );
        // zstd skippable frame magic 0x184D2A50..=0x184D2A5F.
        assert_eq!(
            classify_first_bytes(&[0x50, 0x2a, 0x4d, 0x18, 0, 0, 0]),
            Some(Compression::Zstd)
        );
    }

    #[test]
    fn classify_rejects_others() {
        assert_eq!(classify_first_bytes(b"BLENDE"), None);
        assert_eq!(classify_first_bytes(b"PK\x03\x04rest"), None);
        assert_eq!(classify_first_bytes(&[]), None);
    }
}
