//! SPZ header validation with the upstream error messages and version ranges.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_header.cc";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;
pub const SPZ_HEADER_ANTIALIASED: u8 = 0x01;
pub const SPZ_HEADER_HAS_EXTENSIONS: u8 = 0x02;
pub const NGSP_FILE_HEADER_SIZE: u32 = 32;
pub const MAX_SH_DEGREE: u8 = 4;
pub const MAX_FRACTIONAL_BITS_EXCLUSIVE: u8 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackedGaussiansHeader {
    pub magic: u32, pub version: u32, pub num_points: u32,
    pub sh_degree: u8, pub fractional_bits: u8, pub flags: u8, pub reserved: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NgspFileHeader {
    pub magic: u32, pub version: u32, pub num_points: u32,
    pub sh_degree: u8, pub fractional_bits: u8, pub flags: u8,
    pub num_streams: u8, pub toc_byte_offset: u32, pub reserved: [u8; 12],
}
impl Default for NgspFileHeader {
    fn default() -> Self {
        Self { magic: 0, version: 0, num_points: 0, sh_degree: 0,
               fractional_bits: 0, flags: 0, num_streams: 0,
               toc_byte_offset: 0, reserved: [0; 12] }
    }
}

fn check_common(
    magic: u32, version: u32, num_points: u32, sh_degree: u8,
    fractional_bits: u8, min_version: u32, max_version: u32,
) -> Option<String> {
    if magic != SPZ_HEADER_MAGIC {
        return Some(format!("Unexpected SPZ header magic 0x{magic:X}"));
    }
    if version < min_version || version > max_version {
        return Some(format!("Unsupported SPZ version {version}"));
    }
    if num_points > i32::MAX as u32 {
        return Some("Too many points".to_string());
    }
    // Blender supports spherical harmonics up to degree 4.
    if sh_degree > MAX_SH_DEGREE {
        return Some(format!("Unsupported SH degree {sh_degree}"));
    }
    // Range supported by the 24-bit fixed-point position decoder.
    if fractional_bits >= MAX_FRACTIONAL_BITS_EXCLUSIVE {
        return Some(format!(
            "Unsupported number of position fractional bits {fractional_bits}"));
    }
    None
}

/// Error message for a header the importer cannot use, or None on success.
/// Only header fields are checked, not payload or TOC entries.
pub fn check_packed_header_for_errors(header: &PackedGaussiansHeader) -> Option<String> {
    check_common(header.magic, header.version, header.num_points,
                 header.sh_degree, header.fractional_bits, 2, 3)
}

pub fn check_ngsp_header_for_errors(header: &NgspFileHeader) -> Option<String> {
    if let Some(error) = check_common(header.magic, header.version, header.num_points,
                                      header.sh_degree, header.fractional_bits, 4, 4) {
        return Some(error);
    }
    if header.toc_byte_offset < NGSP_FILE_HEADER_SIZE {
        return Some("TOC byte offset is less than the size of the header".to_string());
    }
    // Positions, alphas, colors, scales, rotations, spherical harmonics.
    if header.num_streams < 6 {
        return Some("Unexpected number of Zstd streams".to_string());
    }
    None
}
