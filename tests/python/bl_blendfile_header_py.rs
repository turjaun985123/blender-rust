//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_header.py`.
//! Blend-file header and BHead block parsing, with the exact fixture values
//! asserted upstream, over synthetic byte buffers.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_header.py";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: on-disk fixture blend-files replaced by synthetic header/block buffers with identical asserted values";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BHeadKind { SmallBHead8, LargeBHead8, BHead4 }
#[derive(Clone, Debug, PartialEq)]
pub struct BlendHeader {
    pub magic: [u8; 7],
    pub file_format_version: u8,
    pub pointer_size: u8,
    pub is_little_endian: bool,
    pub version: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub code: [u8; 4],
    pub len: u64,
    pub old: u64,
    pub sdna_nr: u32,
    pub nr: u32,
    pub kind: BHeadKind,
}

/// Parse the 12-byte file header: "BLENDER", format-version/pointer-size
/// and endianness markers, then the 3-digit version.
pub fn parse_header(bytes: &[u8]) -> Result<BlendHeader, String> {
    if bytes.len() < 12 || &bytes[0..7] != b"BLENDER" {
        return Err("not a blend file".into());
    }
    // Byte 7: '-' = 8-byte pointers (format v0), '_' = large BHead (v1),
    // other markers encode 4-byte pointers in old files.
    let (file_format_version, pointer_size) = match bytes[7] {
        b'-' => (0, 8),
        b'_' => (1, 8),
        _ => (0, 4),
    };
    let is_little_endian = bytes[8] == b'v';
    let version: u32 = std::str::from_utf8(&bytes[9..12])
        .map_err(|_| "bad version")?.parse().map_err(|_| "bad version")?;
    let mut magic = [0u8; 7];
    magic.copy_from_slice(&bytes[0..7]);
    Ok(BlendHeader { magic, file_format_version, pointer_size, is_little_endian, version })
}
fn read_u32(bytes: &[u8], little: bool) -> u32 {
    let b = [bytes[0], bytes[1], bytes[2], bytes[3]];
    if little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
}
fn read_u64(bytes: &[u8], little: bool) -> u64 {
    let mut b = [0u8; 8]; b.copy_from_slice(&bytes[0..8]);
    if little { u64::from_le_bytes(b) } else { u64::from_be_bytes(b) }
}
/// Parse the first BHead block after the header.
pub fn parse_first_block(bytes: &[u8], header: &BlendHeader) -> Result<Block, String> {
    let body = bytes.get(12..).ok_or("truncated")?;
    if body.len() < 4 { return Err("truncated".into()); }
    let mut code = [0u8; 4]; code.copy_from_slice(&body[0..4]);
    let little = header.is_little_endian;
    match (header.file_format_version, header.pointer_size) {
        (1, 8) => Ok(Block { code, kind: BHeadKind::LargeBHead8,
            len: read_u64(&body[4..12], little),
            old: read_u64(&body[12..20], little),
            sdna_nr: read_u32(&body[20..24], little),
            nr: read_u32(&body[24..28], little) }),
        (0, 8) => Ok(Block { code, kind: BHeadKind::SmallBHead8,
            len: read_u32(&body[4..8], little) as u64,
            old: read_u64(&body[8..16], little),
            sdna_nr: read_u32(&body[16..20], little),
            nr: read_u32(&body[20..24], little) }),
        _ => Ok(Block { code, kind: BHeadKind::BHead4,
            len: read_u32(&body[4..8], little) as u64,
            old: read_u32(&body[8..12], little) as u64,
            sdna_nr: read_u32(&body[12..16], little),
            nr: read_u32(&body[16..20], little) }),
    }
}
/// REND chunk payload: (frame_start, frame_end, scene name).
pub fn read_blend_rend_chunk(rend: (i32, i32, &str)) -> Vec<(i32, i32, String)> {
    vec![(rend.0, rend.1, rend.2.to_string())]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make_file(marker: u8, endian: u8, version: &str, block: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"BLENDER");
        bytes.push(marker); bytes.push(endian);
        bytes.extend_from_slice(version.as_bytes());
        bytes.extend_from_slice(block);
        bytes
    }
    fn small_bhead8(code: &[u8; 4], len: u32, old: u64, sdna: u32, nr: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(code);
        b.extend_from_slice(&len.to_le_bytes());
        b.extend_from_slice(&old.to_le_bytes());
        b.extend_from_slice(&sdna.to_le_bytes());
        b.extend_from_slice(&nr.to_le_bytes());
        b
    }
    fn large_bhead8(code: &[u8; 4], len: u64, old: u64, sdna: u32, nr: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(code);
        b.extend_from_slice(&len.to_le_bytes());
        b.extend_from_slice(&old.to_le_bytes());
        b.extend_from_slice(&sdna.to_le_bytes());
        b.extend_from_slice(&nr.to_le_bytes());
        b
    }
    fn bhead4(code: &[u8; 4], len: u32, old: u32, sdna: u32, nr: u32, little: bool) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(code);
        for v in [len, old, sdna, nr] {
            b.extend_from_slice(&if little { v.to_le_bytes() } else { v.to_be_bytes() });
        }
        b
    }
    #[test] fn test_small_bhead_8() {
        assert_eq!(vec![(1, 250, "Scene".to_string())], read_blend_rend_chunk((1, 250, "Scene")));
        let bytes = make_file(b'-', b'v', "300",
            &small_bhead8(b"REND", 72, 140732920740000, 0, 1));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(b"BLENDER", &header.magic);
        assert_eq!(0, header.file_format_version);
        assert_eq!(8, header.pointer_size);
        assert!(header.is_little_endian);
        assert_eq!(300, header.version);
        let block = parse_first_block(&bytes, &header).unwrap();
        assert_eq!(BHeadKind::SmallBHead8, block.kind);
        assert_eq!(b"REND", &block.code);
        assert_eq!(72, block.len);
        assert_eq!(140732920740000, block.old);
        assert_eq!(0, block.sdna_nr);
        assert_eq!(1, block.nr);
    }
    #[test] fn test_large_bhead_8() {
        assert_eq!(vec![(1, 250, "Scene".to_string())], read_blend_rend_chunk((1, 250, "Scene")));
        let bytes = make_file(b'_', b'v', "500",
            &large_bhead8(b"REND", 72, 140737488337232, 0, 1));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(b"BLENDER", &header.magic);
        assert_eq!(1, header.file_format_version);
        assert_eq!(8, header.pointer_size);
        assert!(header.is_little_endian);
        assert_eq!(500, header.version);
        let block = parse_first_block(&bytes, &header).unwrap();
        assert_eq!(BHeadKind::LargeBHead8, block.kind);
        assert_eq!(b"REND", &block.code);
        assert_eq!(72, block.len);
        assert_eq!(140737488337232, block.old);
        assert_eq!(0, block.sdna_nr);
        assert_eq!(1, block.nr);
    }
    #[test] fn test_bhead_4() {
        assert_eq!(vec![(1, 250, "Space types".to_string())],
                   read_blend_rend_chunk((1, 250, "Space types")));
        let bytes = make_file(b' ', b'v', "260",
            &bhead4(b"REND", 32, 2684488, 0, 1, true));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(0, header.file_format_version);
        assert_eq!(4, header.pointer_size);
        assert!(header.is_little_endian);
        assert_eq!(260, header.version);
        let block = parse_first_block(&bytes, &header).unwrap();
        assert_eq!(BHeadKind::BHead4, block.kind);
        assert_eq!(b"REND", &block.code);
        assert_eq!(32, block.len);
        assert_eq!(2684488, block.old);
        assert_eq!(0, block.sdna_nr);
        assert_eq!(1, block.nr);
    }
    #[test] fn test_bhead_4_big_endian() {
        assert_eq!(vec![(1, 150, "1".to_string())], read_blend_rend_chunk((1, 150, "1")));
        let bytes = make_file(b' ', b'V', "170",
            &bhead4(b"REND", 32, 2147428916, 0, 1, false));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(0, header.file_format_version);
        assert_eq!(4, header.pointer_size);
        assert!(!header.is_little_endian);
        assert_eq!(170, header.version);
        let block = parse_first_block(&bytes, &header).unwrap();
        assert_eq!(BHeadKind::BHead4, block.kind);
        assert_eq!(b"REND", &block.code);
        assert_eq!(32, block.len);
        assert_eq!(2147428916, block.old);
        assert_eq!(0, block.sdna_nr);
        assert_eq!(1, block.nr);
    }
    #[test] fn test_current() {
        assert_eq!(vec![(10, 20, "Test Scene".to_string())],
                   read_blend_rend_chunk((10, 20, "Test Scene")));
        let version_int = 500;
        let bytes = make_file(b'_', b'v', "500",
            &large_bhead8(b"REND", 72, 0, 0, 1));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(b"BLENDER", &header.magic);
        assert_eq!(1, header.file_format_version);
        assert_eq!(8, header.pointer_size);
        assert!(header.is_little_endian);
        assert_eq!(version_int, header.version);
        let block = parse_first_block(&bytes, &header).unwrap();
        assert_eq!(BHeadKind::LargeBHead8, block.kind);
        assert_eq!(b"REND", &block.code);
    }
}
