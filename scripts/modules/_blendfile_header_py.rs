//! Reading .blend file headers: pure port of the Python implementation
//! of BLO_core_blend_header / BLO_core_bhead (legacy and v1 headers,
//! BHead4 / SmallBHead8 / LargeBHead8 block headers, legacy ENDB).
pub const ORIGINAL_PATH: &str = "scripts/modules/_blendfile_header.py";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendHeaderError(pub String);
impl std::fmt::Display for BlendHeaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for BlendHeaderError {}
fn err<T>(msg: String) -> Result<T, BlendHeaderError> { Err(BlendHeaderError(msg)) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BHead4 { pub code: [u8; 4], pub len: i32, pub old: u32, pub sdna_nr: i32, pub nr: i32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmallBHead8 { pub code: [u8; 4], pub len: i32, pub old: u64, pub sdna_nr: i32, pub nr: i32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LargeBHead8 { pub code: [u8; 4], pub sdna_nr: i32, pub old: u64, pub len: i64, pub nr: i64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawBlockHeader { BHead4(BHead4), Small(SmallBHead8), Large(LargeBHead8) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockHeaderKind { BHead4, SmallBHead8, LargeBHead8 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockHeaderStruct { pub kind: BlockHeaderKind, pub is_little_endian: bool }
impl BlockHeaderStruct {
    pub fn size(&self) -> usize {
        match self.kind {
            BlockHeaderKind::BHead4 => 4 + 4 + 4 + 4 + 4,
            BlockHeaderKind::SmallBHead8 => 4 + 4 + 8 + 4 + 4,
            BlockHeaderKind::LargeBHead8 => 4 + 4 + 8 + 8 + 8,
        }
    }
    /// struct format string, e.g. "<4siQii".
    pub fn format(&self) -> &'static str {
        match (self.kind, self.is_little_endian) {
            (BlockHeaderKind::BHead4, true) => "<4siIii",
            (BlockHeaderKind::BHead4, false) => ">4siIii",
            (BlockHeaderKind::SmallBHead8, true) => "<4siQii",
            (BlockHeaderKind::SmallBHead8, false) => ">4siQii",
            (BlockHeaderKind::LargeBHead8, true) => "<4siQqq",
            (BlockHeaderKind::LargeBHead8, false) => ">4siQqq",
        }
    }
    pub fn parse(&self, data: &[u8]) -> Result<RawBlockHeader, BlendHeaderError> {
        if data.len() < self.size() { return err("invalid block header size".into()); }
        let le = self.is_little_endian;
        let code: [u8; 4] = data[0..4].try_into().unwrap();
        let i32_at = |o: usize| -> i32 {
            let b: [u8; 4] = data[o..o + 4].try_into().unwrap();
            if le { i32::from_le_bytes(b) } else { i32::from_be_bytes(b) }
        };
        let u32_at = |o: usize| -> u32 {
            let b: [u8; 4] = data[o..o + 4].try_into().unwrap();
            if le { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
        };
        let u64_at = |o: usize| -> u64 {
            let b: [u8; 8] = data[o..o + 8].try_into().unwrap();
            if le { u64::from_le_bytes(b) } else { u64::from_be_bytes(b) }
        };
        let i64_at = |o: usize| -> i64 {
            let b: [u8; 8] = data[o..o + 8].try_into().unwrap();
            if le { i64::from_le_bytes(b) } else { i64::from_be_bytes(b) }
        };
        Ok(match self.kind {
            BlockHeaderKind::BHead4 => RawBlockHeader::BHead4(BHead4 {
                code, len: i32_at(4), old: u32_at(8), sdna_nr: i32_at(12), nr: i32_at(16) }),
            BlockHeaderKind::SmallBHead8 => RawBlockHeader::Small(SmallBHead8 {
                code, len: i32_at(4), old: u64_at(8), sdna_nr: i32_at(16), nr: i32_at(20) }),
            BlockHeaderKind::LargeBHead8 => RawBlockHeader::Large(LargeBHead8 {
                code, sdna_nr: i32_at(4), old: u64_at(8), len: i64_at(16), nr: i64_at(24) }),
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendFileHeader {
    pub magic: [u8; 7],
    pub file_format_version: i64,
    pub pointer_size: usize,
    pub is_little_endian: bool,
    pub version: i64,
    /// Bytes consumed by the header (12 legacy, 17 for v1).
    pub header_size: usize,
}
impl BlendFileHeader {
    pub fn parse(data: &[u8]) -> Result<Self, BlendHeaderError> {
        let need = |n: usize| -> Result<&[u8], BlendHeaderError> {
            if data.len() < n { err("unexpected end of file".into()) } else { Ok(&data[..n]) }
        };
        let bytes_0_6 = need(7)?;
        if bytes_0_6 != b"BLENDER" {
            return err(format!("invalid first bytes {bytes_0_6:?}"));
        }
        let magic: [u8; 7] = bytes_0_6.try_into().unwrap();
        let byte_7 = need(8)?[7];
        if byte_7 == b'_' || byte_7 == b'-' {
            let pointer_size = if byte_7 == b'_' { 4 } else { 8 };
            let byte_8 = need(9)?[8];
            let is_little_endian = match byte_8 {
                b'v' => true,
                b'V' => false,
                _ => return err(format!("invalid endian indicator {:?}", [byte_8])),
            };
            let version_bytes = &need(12)?[9..12];
            let version: i64 = std::str::from_utf8(version_bytes).ok()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| BlendHeaderError("invalid version".into()))?;
            Ok(Self { magic, file_format_version: 0, pointer_size,
                is_little_endian, version, header_size: 12 })
        } else {
            let header_size = std::str::from_utf8(&need(9)?[7..9]).ok()
                .and_then(|s| s.parse::<i64>().ok())
                .ok_or_else(|| BlendHeaderError("invalid file header".into()))?;
            if header_size != 17 {
                return err(format!("unknown file header size {header_size}"));
            }
            if need(10)?[9] != b'-' { return err("invalid file header".into()); }
            let file_format_version: i64 = std::str::from_utf8(&need(12)?[10..12]).ok()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| BlendHeaderError("invalid file header".into()))?;
            if file_format_version != 1 {
                return err(format!("unsupported file format version {file_format_version}"));
            }
            if need(13)?[12] != b'v' { return err("invalid file header".into()); }
            let version: i64 = std::str::from_utf8(&need(17)?[13..17]).ok()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| BlendHeaderError("invalid file header".into()))?;
            Ok(Self { magic, file_format_version, pointer_size: 8,
                is_little_endian: true, version, header_size: 17 })
        }
    }
    pub fn create_block_header_struct(&self) -> BlockHeaderStruct {
        assert!(self.file_format_version == 0 || self.file_format_version == 1);
        let kind = if self.file_format_version == 1 {
            BlockHeaderKind::LargeBHead8
        } else if self.pointer_size == 4 {
            BlockHeaderKind::BHead4
        } else {
            assert_eq!(self.pointer_size, 8);
            BlockHeaderKind::SmallBHead8
        };
        BlockHeaderStruct { kind, is_little_endian: self.is_little_endian }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockHeader {
    pub code: Vec<u8>,
    pub size: i64,
    pub addr_old: u64,
    pub sdna_index: i64,
    pub count: i64,
}
impl BlockHeader {
    pub fn parse(data: &[u8], block_header_struct: &BlockHeaderStruct)
        -> Result<Self, BlendHeaderError> {
        if data.len() != block_header_struct.size() {
            if data.len() != 8 { return err("invalid block header size".into()); }
            // Legacy ENDB: struct '4sI'.
            if &data[0..4] != b"ENDB" { return err("invalid block header".into()); }
            return Ok(Self { code: b"ENDB".to_vec(), size: 0,
                addr_old: 0, sdna_index: 0, count: 0 });
        }
        let header = block_header_struct.parse(data)?;
        let (code, size, addr_old, sdna_index, count) = match header {
            RawBlockHeader::BHead4(h) =>
                (h.code, h.len as i64, h.old as u64, h.sdna_nr as i64, h.nr as i64),
            RawBlockHeader::Small(h) =>
                (h.code, h.len as i64, h.old, h.sdna_nr as i64, h.nr as i64),
            RawBlockHeader::Large(h) =>
                (h.code, h.len, h.old, h.sdna_nr as i64, h.nr),
        };
        let code = code.split(|b| *b == 0).next().unwrap_or(&[]).to_vec();
        Ok(Self { code, size, addr_old, sdna_index, count })
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn legacy_and_v1() {
        let h = BlendFileHeader::parse(b"BLENDER-v280").unwrap();
        assert_eq!((h.pointer_size, h.is_little_endian, h.version), (8, true, 280));
        assert_eq!(h.create_block_header_struct().size(), 24);
        let h4 = BlendFileHeader::parse(b"BLENDER_V249").unwrap();
        assert_eq!((h4.pointer_size, h4.is_little_endian), (4, false));
        let v1 = BlendFileHeader::parse(b"BLENDER17-01v0400").unwrap();
        assert_eq!((v1.file_format_version, v1.version, v1.header_size), (1, 400, 17));
        assert_eq!(v1.create_block_header_struct().kind, BlockHeaderKind::LargeBHead8);
        assert!(BlendFileHeader::parse(b"NOPE___-v280").is_err());
        let endb = BlockHeader::parse(b"ENDB\0\0\0\0",
            &h.create_block_header_struct()).unwrap();
        assert_eq!(endb.code, b"ENDB");
    } }
