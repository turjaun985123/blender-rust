//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/intern/blo_core_blend_header.cc`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Decodes the header at the start of a `.blend` file (both format
//! versions; see `BLO_core_blend_header.hh`, ported alongside) and maps
//! a decoded header to the block-header layout the file uses.
//!
//! Stand-ins: header/result types are re-declared compactly so the file
//! is self-contained; the reader is the [`FileReader`] trait. The decode
//! logic, including which failures yield `Invalid` versus `Unknown`,
//! follows upstream exactly:
//!
//! - Fewer than 12 bytes readable, or the first 7 bytes are not
//!   `BLENDER`: `Invalid` (not a blend file).
//! - `BLENDER` matched but anything after it fails to parse: `Unknown`
//!   (a blend file, possibly of a newer format than this reader knows).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/intern/blo_core_blend_header.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 129;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Byte-source contract standing in for `blenlib`'s `FileReader`:
/// `read` returns the number of bytes read (negative on error).
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> i64;
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
    fn close(&mut self) {}
}

pub const BLEND_FILE_FORMAT_VERSION_0: i32 = 0;
pub const BLEND_FILE_FORMAT_VERSION_1: i32 = 1;
pub const L_ENDIAN: i32 = 1;
pub const B_ENDIAN: i32 = 0;
pub const MIN_SIZEOFBLENDERHEADER: usize = 12;
pub const MAX_SIZEOFBLENDERHEADER: usize = 17;

/// Which on-disk block-header layout a file uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BHeadType {
    BHead4,
    SmallBHead8,
    LargeBHead8,
}

/// A successfully decoded `.blend` file header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlenderHeader {
    /// 4 or 8.
    pub pointer_size: i32,
    /// [`L_ENDIAN`] or [`B_ENDIAN`].
    pub endian: i32,
    /// `BLENDER_FILE_VERSION`, e.g. 305 or 405.
    pub file_version: i32,
    /// 0 or 1.
    pub file_format_version: i32,
}

impl BlenderHeader {
    /// Block-header layout used by this file: 4-byte pointers always
    /// mean `BHead4`; otherwise format 0 uses `SmallBHead8` and format
    /// 1 uses `LargeBHead8`.
    pub fn bhead_type(&self) -> BHeadType {
        if self.pointer_size == 4 {
            return BHeadType::BHead4;
        }
        if self.file_format_version == BLEND_FILE_FORMAT_VERSION_0 {
            return BHeadType::SmallBHead8;
        }
        debug_assert_eq!(self.file_format_version, BLEND_FILE_FORMAT_VERSION_1);
        BHeadType::LargeBHead8
    }
}

/// Detected as a Blender file, but the header could not be decoded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlenderHeaderUnknown;

/// Not a Blender file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlenderHeaderInvalid;

/// Decode outcome (upstream `BlenderHeaderVariant`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderHeaderVariant {
    Invalid(BlenderHeaderInvalid),
    Unknown(BlenderHeaderUnknown),
    Header(BlenderHeader),
}

fn invalid() -> BlenderHeaderVariant {
    BlenderHeaderVariant::Invalid(BlenderHeaderInvalid)
}

fn unknown() -> BlenderHeaderVariant {
    BlenderHeaderVariant::Unknown(BlenderHeaderUnknown)
}

/// Parse a run of ASCII digits as a non-negative integer; `None` if any
/// byte is not a digit. Callers have already digit-checked in upstream
/// (via `isdigit` + `atoi`); folding the check in here keeps each call
/// site a single branch with the same accept/reject behavior.
fn parse_digits(bytes: &[u8]) -> Option<i32> {
    let mut value: i32 = 0;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + i32::from(byte - b'0');
    }
    Some(value)
}

/// Read and decode the header at the beginning of a `.blend` file,
/// advancing the reader past it (12 bytes for format 0, 17 for
/// format 1; on `Unknown` from a format-1 candidate the extra bytes may
/// already have been consumed, as upstream).
pub fn blo_readfile_blender_header_decode(file: &mut dyn FileReader) -> BlenderHeaderVariant {
    let mut header_bytes = [0u8; MAX_SIZEOFBLENDERHEADER];
    // Read the minimal number of header bytes first; the rest, if the
    // format needs it, is read below.
    let readsize = file.read(&mut header_bytes[..MIN_SIZEOFBLENDERHEADER]);
    if readsize != MIN_SIZEOFBLENDERHEADER as i64 {
        return invalid();
    }
    if &header_bytes[..7] != b"BLENDER" {
        return invalid();
    }
    // The first 7 bytes match, so this is very likely a blend file of
    // some version; failures from here report `Unknown`, not `Invalid`.

    // In the legacy header the next byte gives the pointer size; in the
    // new format a header-size number comes next instead.
    let is_legacy_header = matches!(header_bytes[7], b'_' | b'-');
    if is_legacy_header {
        let pointer_size = match header_bytes[7] {
            b'_' => 4,
            b'-' => 8,
            _ => return unknown(),
        };
        let endian = match header_bytes[8] {
            b'v' => L_ENDIAN,
            b'V' => B_ENDIAN,
            _ => return unknown(),
        };
        let Some(file_version) = parse_digits(&header_bytes[9..12]) else {
            return unknown();
        };
        return BlenderHeaderVariant::Header(BlenderHeader {
            pointer_size,
            endian,
            file_version,
            file_format_version: BLEND_FILE_FORMAT_VERSION_0,
        });
    }

    let Some(header_size) = parse_digits(&header_bytes[7..9]) else {
        return unknown();
    };
    if header_size != MAX_SIZEOFBLENDERHEADER as i32 {
        return unknown();
    }

    // Read the remaining header bytes.
    let remaining = header_size as usize - MIN_SIZEOFBLENDERHEADER;
    let readsize = file.read(&mut header_bytes[MIN_SIZEOFBLENDERHEADER..MIN_SIZEOFBLENDERHEADER + remaining]);
    if readsize != remaining as i64 {
        return unknown();
    }
    if header_bytes[9] != b'-' {
        return unknown();
    }
    // Format 1 is always 8-byte pointers.
    let pointer_size = 8;
    let Some(file_format_version) = parse_digits(&header_bytes[10..12]) else {
        return unknown();
    };
    if file_format_version != BLEND_FILE_FORMAT_VERSION_1 {
        return unknown();
    }
    if header_bytes[12] != b'v' {
        // Format 1 is always little-endian; `V` is not accepted here.
        return unknown();
    }
    let endian = L_ENDIAN;
    let Some(file_version) = parse_digits(&header_bytes[13..17]) else {
        return unknown();
    };
    BlenderHeaderVariant::Header(BlenderHeader {
        pointer_size,
        endian,
        file_version,
        file_format_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SliceReader<'a> {
        data: &'a [u8],
        pos: usize,
    }

    impl FileReader for SliceReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> i64 {
            let available = self.data.len() - self.pos;
            let count = available.min(buf.len());
            buf[..count].copy_from_slice(&self.data[self.pos..self.pos + count]);
            self.pos += count;
            count as i64
        }
        fn seek(&mut self, offset: i64, _whence: i32) -> i64 {
            self.pos = offset as usize;
            offset
        }
    }

    fn decode(data: &[u8]) -> BlenderHeaderVariant {
        blo_readfile_blender_header_decode(&mut SliceReader { data, pos: 0 })
    }

    fn header(data: &[u8]) -> BlenderHeader {
        match decode(data) {
            BlenderHeaderVariant::Header(header) => header,
            other => panic!("expected header, got {other:?}"),
        }
    }

    #[test]
    fn legacy_64bit_little_endian() {
        let header = header(b"BLENDER-v305");
        assert_eq!(header.pointer_size, 8);
        assert_eq!(header.endian, L_ENDIAN);
        assert_eq!(header.file_version, 305);
        assert_eq!(header.file_format_version, 0);
        assert_eq!(header.bhead_type(), BHeadType::SmallBHead8);
    }

    #[test]
    fn legacy_32bit_big_endian() {
        let header = header(b"BLENDER_V279");
        assert_eq!(header.pointer_size, 4);
        assert_eq!(header.endian, B_ENDIAN);
        assert_eq!(header.file_version, 279);
        assert_eq!(header.bhead_type(), BHeadType::BHead4);
    }

    #[test]
    fn format_version_1() {
        let header = header(b"BLENDER17-01v0405");
        assert_eq!(header.pointer_size, 8);
        assert_eq!(header.endian, L_ENDIAN);
        assert_eq!(header.file_version, 405);
        assert_eq!(header.file_format_version, 1);
        assert_eq!(header.bhead_type(), BHeadType::LargeBHead8);
    }

    #[test]
    fn invalid_when_not_blender_or_too_short() {
        assert_eq!(decode(b"NOTBLEND-v305"), invalid());
        assert_eq!(decode(b"BLENDER-v30"), invalid());
        assert_eq!(decode(b""), invalid());
    }

    #[test]
    fn unknown_when_blender_but_undecodable() {
        // Bad endian byte in a legacy header.
        assert_eq!(decode(b"BLENDER-x305"), unknown());
        // Non-digit version.
        assert_eq!(decode(b"BLENDER-v30x"), unknown());
        // Future header size.
        assert_eq!(decode(b"BLENDER99-01v0405"), unknown());
        // Future format version.
        assert_eq!(decode(b"BLENDER17-02v0405"), unknown());
        // Big-endian marker is not valid in format 1.
        assert_eq!(decode(b"BLENDER17-01V0405"), unknown());
        // Truncated format-1 header (only the first 12 bytes present).
        assert_eq!(decode(b"BLENDER17-01"), unknown());
    }
}
