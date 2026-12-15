//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/BLO_core_blend_header.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! The low-level `.blend` file header: two format versions exist.
//!
//! - Version 0 (12 bytes): `BLENDER`, then `-` (8-byte pointers,
//!   `SmallBHead8`) or `_` (4-byte pointers, `BHead4`), then `v`
//!   (little-endian) or `V` (big-endian), then 3 ASCII digits encoding
//!   the file version (e.g. `305` for Blender 3.5).
//! - Version 1 (17 bytes): `BLENDER`, 2 ASCII digits with the header size
//!   (always `17`), `-`, 2 ASCII digits with the format version (always
//!   `01`), `v`, then 4 ASCII digits encoding the file version (e.g.
//!   `0405` for Blender 4.5). Always uses `LargeBHead8`, always
//!   little-endian, always 8-byte pointers.
//!
//! Decoding itself lives in `intern/blo_core_blend_header.cc` (ported
//! alongside this file); this header carries the constants and result
//! types. `BHeadType` is re-declared here as a stand-in so the file is
//! self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/BLO_core_blend_header.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Low-level format version 0: 12-byte header, `BHead4` or `SmallBHead8`
/// block headers depending on the pointer-size byte.
pub const BLEND_FILE_FORMAT_VERSION_0: i32 = 0;
/// Low-level format version 1: 17-byte header, always `LargeBHead8`.
pub const BLEND_FILE_FORMAT_VERSION_1: i32 = 1;

/// Endianness markers, matching `BLI_endian_defines.hh`.
pub const L_ENDIAN: i32 = 1;
pub const B_ENDIAN: i32 = 0;

/// Only "modern" systems (little-endian, 64-bit) support writing
/// format-version-1 files; other systems are deprecated. This reduces
/// the variation readers must handle.
pub const SYSTEM_SUPPORTS_WRITING_FILE_VERSION_1: bool =
    cfg!(target_endian = "little") && cfg!(target_pointer_width = "64");

pub const MIN_SIZEOFBLENDERHEADER: usize = 12;
pub const MAX_SIZEOFBLENDERHEADER: usize = 17;
pub const SIZEOFBLENDERHEADER_VERSION_0: usize = 12;
pub const SIZEOFBLENDERHEADER_VERSION_1: usize = 17;

/// Magic prefix every `.blend` file starts with (after decompression).
pub const BLENDER_MAGIC: &[u8; 7] = b"BLENDER";

/// Which on-disk block-header layout a file uses (stand-in for the type
/// declared in `BLO_core_bhead.hh`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BHeadType {
    BHead4,
    SmallBHead8,
    LargeBHead8,
}

/// A header that has been parsed successfully.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlenderHeader {
    /// 4 or 8.
    pub pointer_size: i32,
    /// [`L_ENDIAN`] or [`B_ENDIAN`].
    pub endian: i32,
    /// `BLENDER_FILE_VERSION`, e.g. 305 for Blender 3.5, 405 for 4.5.
    pub file_version: i32,
    /// `BLEND_FILE_FORMAT_VERSION`: 0 or 1.
    pub file_format_version: i32,
}

impl BlenderHeader {
    /// Header length in bytes for this file's format version.
    pub fn header_size(&self) -> usize {
        match self.file_format_version {
            BLEND_FILE_FORMAT_VERSION_1 => SIZEOFBLENDERHEADER_VERSION_1,
            _ => SIZEOFBLENDERHEADER_VERSION_0,
        }
    }

    /// Major component of the file version (305 -> 3, 405 -> 4).
    pub fn version_major(&self) -> i32 {
        self.file_version / 100
    }

    /// Minor component of the file version (305 -> 5, 405 -> 5).
    pub fn version_minor(&self) -> i32 {
        self.file_version % 100
    }

    /// True when the file's endianness differs from this host's, meaning
    /// block payloads need byte-swapping after reading.
    pub fn needs_endian_switch(&self) -> bool {
        let host = if cfg!(target_endian = "little") { L_ENDIAN } else { B_ENDIAN };
        self.endian != host
    }
}

/// The file is detected to be a Blender file, but could not be decoded
/// successfully (possibly a newer format version than this reader knows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlenderHeaderUnknown;

/// The file is not a Blender file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlenderHeaderInvalid;

/// Result of decoding the header at the start of a `.blend` file
/// (upstream `std::variant<Invalid, Unknown, BlenderHeader>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderHeaderVariant {
    Invalid(BlenderHeaderInvalid),
    Unknown(BlenderHeaderUnknown),
    Header(BlenderHeader),
}

impl BlenderHeaderVariant {
    /// The decoded header, if decoding succeeded.
    pub fn header(&self) -> Option<&BlenderHeader> {
        match self {
            BlenderHeaderVariant::Header(header) => Some(header),
            _ => None,
        }
    }

    /// True if the bytes were recognized as a Blender file at all,
    /// whether or not this reader could decode the header.
    pub fn is_blender_file(&self) -> bool {
        !matches!(self, BlenderHeaderVariant::Invalid(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_components() {
        let header = BlenderHeader {
            pointer_size: 8,
            endian: L_ENDIAN,
            file_version: 405,
            file_format_version: BLEND_FILE_FORMAT_VERSION_1,
        };
        assert_eq!(header.version_major(), 4);
        assert_eq!(header.version_minor(), 5);
        assert_eq!(header.header_size(), MAX_SIZEOFBLENDERHEADER);
    }

    #[test]
    fn variant_accessors() {
        let invalid = BlenderHeaderVariant::Invalid(BlenderHeaderInvalid);
        assert!(!invalid.is_blender_file());
        assert!(invalid.header().is_none());
        let unknown = BlenderHeaderVariant::Unknown(BlenderHeaderUnknown);
        assert!(unknown.is_blender_file());
        assert!(unknown.header().is_none());
    }

    #[test]
    fn header_size_constants() {
        assert_eq!(MIN_SIZEOFBLENDERHEADER, SIZEOFBLENDERHEADER_VERSION_0);
        assert_eq!(MAX_SIZEOFBLENDERHEADER, SIZEOFBLENDERHEADER_VERSION_1);
    }
}
