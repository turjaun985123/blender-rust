//! SPZ reader dispatch: sniff the magic, rewind, route to the NGSP or gzip reader, report unrecognized formats.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_read.cc";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: file I/O modeled over byte slices with injected format readers; big-endian check kept";

#[derive(Debug, Clone, Default)]
pub struct GsplatPointCloud {
    pub positions: Vec<[f32; 3]>,
    pub warnings: Vec<String>,
}

pub const SPZ_HEADER_MAGIC: u32 = 0x5053_474e;
pub const GZIP_MAGIC_LOW16: u32 = 0x8b1f;
pub const LOG_CHANNEL: &str = "io.spz";

pub fn read_spz_scalar_u32(bytes: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(0..4)?.try_into().ok()?))
}

pub fn read_spz_file(
    filepath: &str,
    reports: &mut Vec<String>,
    open_file: &dyn Fn(&str) -> Option<Vec<u8>>,
    read_ngsp: &dyn Fn(&[u8], &mut Vec<String>) -> Option<GsplatPointCloud>,
    read_gzip: &dyn Fn(&[u8], &mut Vec<String>) -> Option<GsplatPointCloud>,
) -> Option<GsplatPointCloud> {
    if cfg!(target_endian = "big") {
        reports.push("SPZ Read: Big endian machines are not supported".into());
        return None;
    }
    let Some(bytes) = open_file(filepath) else {
        reports.push("SPZ Read: Error opening file for read".into());
        return None;
    };
    let Some(magic) = read_spz_scalar_u32(&bytes) else {
        reports.push("SPZ Read: Error reading magic value from file".into());
        return None;
    };
    // Specialized readers start from the beginning of the file.
    if magic == SPZ_HEADER_MAGIC {
        read_ngsp(&bytes, reports)
    } else if magic & 0xffff == GZIP_MAGIC_LOW16 {
        // Format prior to v4: single GZip stream.
        read_gzip(&bytes, reports)
    } else {
        reports.push("SPZ Read: Unrecognized file format".into());
        None
    }
}
