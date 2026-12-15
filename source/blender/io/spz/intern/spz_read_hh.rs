//! SPZ reader interface: format-dispatching entry plus gzip (v2/v3) and NGSP (v4) readers.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_read.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: FILE/PointCloud/ReportList modeled as byte slices and stand-in records";

#[derive(Debug, Clone, Default)]
pub struct GsplatPointCloud {
    pub positions: Vec<[f32; 3]>,
    pub radiance_base: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>, // w, x, y, z
    pub sh: Vec<Vec<[f32; 3]>>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpzFormat {
    /// Single GZip stream, format versions 2 and 3.
    Gzip,
    /// NGSP: uncompressed header, multiple zstd streams (version 4).
    Ngsp,
}

pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;
pub const GZIP_MAGIC_LOW16: u32 = 0x8b1f;

pub fn detect_format(magic: u32) -> Option<SpzFormat> {
    if magic == SPZ_HEADER_MAGIC {
        Some(SpzFormat::Ngsp)
    } else if magic & 0xffff == GZIP_MAGIC_LOW16 {
        Some(SpzFormat::Gzip)
    } else {
        None
    }
}
