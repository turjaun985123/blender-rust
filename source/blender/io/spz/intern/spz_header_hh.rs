//! SPZ file headers: magic, flags, packed (v2/v3) and NGSP (v4) header layouts.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_header.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

/// Bytes N, G, S, P in file order, shared by all format versions.
pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;

pub const SPZ_HEADER_ANTIALIASED: u8 = 0x01;
pub const SPZ_HEADER_HAS_EXTENSIONS: u8 = 0x02;

/// Header inside the Gzip stream in SPZ versions 2 and 3 (16 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackedGaussiansHeader {
    pub magic: u32,
    pub version: u32,
    pub num_points: u32,
    pub sh_degree: u8,
    pub fractional_bits: u8,
    pub flags: u8,
    pub reserved: u8,
}
pub const PACKED_GAUSSIANS_HEADER_SIZE: usize = 16;

/// Uncompressed header in SPZ version 4 (32 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NgspFileHeader {
    pub magic: u32,
    pub version: u32,
    pub num_points: u32,
    pub sh_degree: u8,
    pub fractional_bits: u8,
    pub flags: u8,
    /// Number of ZSTD-compressed attribute streams (typically 6).
    pub num_streams: u8,
    /// Byte offset from file start to the TOC.
    pub toc_byte_offset: u32,
    pub reserved: [u8; 12],
}
impl Default for NgspFileHeader {
    fn default() -> Self {
        Self { magic: 0, version: 0, num_points: 0, sh_degree: 0,
               fractional_bits: 0, flags: 0, num_streams: 0,
               toc_byte_offset: 0, reserved: [0; 12] }
    }
}
pub const NGSP_FILE_HEADER_SIZE: usize = 32;

fn u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?))
}

impl PackedGaussiansHeader {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < PACKED_GAUSSIANS_HEADER_SIZE { return None; }
        Some(Self {
            magic: u32_le(bytes, 0)?,
            version: u32_le(bytes, 4)?,
            num_points: u32_le(bytes, 8)?,
            sh_degree: bytes[12],
            fractional_bits: bytes[13],
            flags: bytes[14],
            reserved: bytes[15],
        })
    }
    pub fn to_bytes(&self) -> [u8; PACKED_GAUSSIANS_HEADER_SIZE] {
        let mut out = [0u8; PACKED_GAUSSIANS_HEADER_SIZE];
        out[0..4].copy_from_slice(&self.magic.to_le_bytes());
        out[4..8].copy_from_slice(&self.version.to_le_bytes());
        out[8..12].copy_from_slice(&self.num_points.to_le_bytes());
        out[12] = self.sh_degree;
        out[13] = self.fractional_bits;
        out[14] = self.flags;
        out[15] = self.reserved;
        out
    }
}

impl NgspFileHeader {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < NGSP_FILE_HEADER_SIZE { return None; }
        let mut reserved = [0u8; 12];
        reserved.copy_from_slice(&bytes[20..32]);
        Some(Self {
            magic: u32_le(bytes, 0)?,
            version: u32_le(bytes, 4)?,
            num_points: u32_le(bytes, 8)?,
            sh_degree: bytes[12],
            fractional_bits: bytes[13],
            flags: bytes[14],
            num_streams: bytes[15],
            toc_byte_offset: u32_le(bytes, 16)?,
            reserved,
        })
    }
    pub fn to_bytes(&self) -> [u8; NGSP_FILE_HEADER_SIZE] {
        let mut out = [0u8; NGSP_FILE_HEADER_SIZE];
        out[0..4].copy_from_slice(&self.magic.to_le_bytes());
        out[4..8].copy_from_slice(&self.version.to_le_bytes());
        out[8..12].copy_from_slice(&self.num_points.to_le_bytes());
        out[12] = self.sh_degree;
        out[13] = self.fractional_bits;
        out[14] = self.flags;
        out[15] = self.num_streams;
        out[16..20].copy_from_slice(&self.toc_byte_offset.to_le_bytes());
        out[20..32].copy_from_slice(&self.reserved);
        out
    }
}
