//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/intern/blo_core_bhead.cc`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Reads the next block header from a `.blend` file, converting whichever
//! on-disk layout the file uses ([`BHead4`], [`SmallBHead8`],
//! [`LargeBHead8`]) into the normalized runtime [`BHead`].
//!
//! Stand-ins: types from `BLO_core_bhead.hh` are re-declared compactly so
//! the file is self-contained; `const void *old` is a `u64` address value
//! (opaque remapping key, never dereferenced). Upstream reads the struct
//! image directly and is therefore endianness-sensitive — a file saved
//! with the opposite endianness needs its headers byte-swapped by the
//! caller. This port decodes little-endian explicitly, which is the
//! layout of every format-version-1 file and of version-0 files saved on
//! little-endian systems.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/intern/blo_core_bhead.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Byte-source contract standing in for `blenlib`'s `FileReader`:
/// `read` returns the number of bytes read (negative on error).
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> i64;
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
    fn close(&mut self) {}
}

/// Make a block code from 4 chars (little-endian `BLEND_MAKE_ID`).
pub const fn blend_make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    (d as i32) << 24 | (c as i32) << 16 | (b as i32) << 8 | (a as i32)
}

/// Arbitrary allocated memory blocks.
pub const BLO_CODE_DATA: i32 = blend_make_id(b'D', b'A', b'T', b'A');
/// Terminating block; carries no data.
pub const BLO_CODE_ENDB: i32 = blend_make_id(b'E', b'N', b'D', b'B');

/// Normalized runtime block header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BHead {
    pub code: i32,
    pub sdna_nr: i32,
    /// Address the block had when written (remapping key).
    pub old: u64,
    /// Payload size in bytes.
    pub len: i64,
    /// Number of structs in the payload array.
    pub nr: i64,
}

/// On-disk header, 32-bit pointers: `code, len, old, SDNAnr, nr`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BHead4 {
    pub code: i32,
    pub len: i32,
    pub old: u32,
    pub sdna_nr: i32,
    pub nr: i32,
}

/// On-disk header, 64-bit pointers, format 0: `code, len, old, SDNAnr, nr`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SmallBHead8 {
    pub code: i32,
    pub len: i32,
    pub old: u64,
    pub sdna_nr: i32,
    pub nr: i32,
}

/// On-disk header, format 1: `code, SDNAnr, old, len, nr` (64-bit sizes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LargeBHead8 {
    pub code: i32,
    pub sdna_nr: i32,
    pub old: u64,
    pub len: i64,
    pub nr: i64,
}

/// Which on-disk layout a file uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BHeadType {
    BHead4,
    SmallBHead8,
    LargeBHead8,
}

impl BHeadType {
    pub fn byte_size(self) -> usize {
        match self {
            BHeadType::BHead4 => 20,
            BHeadType::SmallBHead8 => 24,
            BHeadType::LargeBHead8 => 32,
        }
    }
}

/// Convert a 64-bit `old` pointer to 32 bit (shift, then truncate);
/// matches `cast_pointer_64_to_32`. Only sound when all relevant
/// pointers still differ after the shift.
pub fn uint32_from_uint64_ptr(ptr: u64) -> u32 {
    (ptr >> 3) as u32
}

fn bhead_from_bhead4(bhead4: &BHead4) -> BHead {
    BHead {
        code: bhead4.code,
        sdna_nr: bhead4.sdna_nr,
        old: u64::from(bhead4.old),
        len: i64::from(bhead4.len),
        nr: i64::from(bhead4.nr),
    }
}

/// Narrow a stored 64-bit `old` address to this host's pointer width.
/// On 64-bit hosts it passes through unchanged; on 32-bit hosts it goes
/// through [`uint32_from_uint64_ptr`], exactly like upstream's
/// `sizeof(void *)` branch.
fn old_ptr_from_uint64_ptr(ptr: u64) -> u64 {
    if cfg!(target_pointer_width = "64") {
        ptr
    } else {
        u64::from(uint32_from_uint64_ptr(ptr))
    }
}

fn bhead_from_small_bhead8(small: &SmallBHead8) -> BHead {
    BHead {
        code: small.code,
        sdna_nr: small.sdna_nr,
        old: old_ptr_from_uint64_ptr(small.old),
        len: i64::from(small.len),
        nr: i64::from(small.nr),
    }
}

fn bhead_from_large_bhead8(large: &LargeBHead8) -> BHead {
    BHead {
        code: large.code,
        sdna_nr: large.sdna_nr,
        old: old_ptr_from_uint64_ptr(large.old),
        len: large.len,
        nr: large.nr,
    }
}

fn get_i32(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn get_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn get_i64(bytes: &[u8], offset: usize) -> i64 {
    i64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

fn get_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

/// Decode one on-disk header image (little-endian) into [`BHead`].
/// `bytes` must hold at least `type.byte_size()` bytes; extra bytes are
/// ignored. Field order differs per layout — note `LargeBHead8` puts
/// `SDNAnr` second while the small layouts put `len` second.
pub fn decode_bhead(bytes: &[u8], bhead_type: BHeadType) -> BHead {
    match bhead_type {
        BHeadType::BHead4 => bhead_from_bhead4(&BHead4 {
            code: get_i32(bytes, 0),
            len: get_i32(bytes, 4),
            old: get_u32(bytes, 8),
            sdna_nr: get_i32(bytes, 12),
            nr: get_i32(bytes, 16),
        }),
        BHeadType::SmallBHead8 => bhead_from_small_bhead8(&SmallBHead8 {
            code: get_i32(bytes, 0),
            len: get_i32(bytes, 4),
            old: get_u64(bytes, 8),
            sdna_nr: get_i32(bytes, 16),
            nr: get_i32(bytes, 20),
        }),
        BHeadType::LargeBHead8 => bhead_from_large_bhead8(&LargeBHead8 {
            code: get_i32(bytes, 0),
            sdna_nr: get_i32(bytes, 4),
            old: get_u64(bytes, 8),
            len: get_i64(bytes, 16),
            nr: get_i64(bytes, 24),
        }),
    }
}

/// Parse the next block header, advancing the reader past it.
///
/// Returns `None` when the file is exhausted or truncated mid-header —
/// with one upstream quirk preserved: the header buffer is pre-seeded
/// with `BLO_CODE_DATA`, and a short read whose first 4 bytes already
/// spell `ENDB` still yields that terminating header (writers may emit
/// a bare `ENDB` code at end of file). Remaining fields of such a short
/// `ENDB` header read as zero.
pub fn blo_readfile_read_bhead(file: &mut dyn FileReader, bhead_type: BHeadType) -> Option<BHead> {
    let size = bhead_type.byte_size();
    let mut buf = [0u8; 32];
    buf[..4].copy_from_slice(&BLO_CODE_DATA.to_le_bytes());
    let readsize = file.read(&mut buf[..size]);
    let code = get_i32(&buf, 0);
    if readsize == size as i64 || code == BLO_CODE_ENDB {
        Some(decode_bhead(&buf[..size], bhead_type))
    } else {
        None
    }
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

    fn small_header(code: i32, len: i32, old: u64, sdna_nr: i32, nr: i32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&code.to_le_bytes());
        bytes.extend_from_slice(&len.to_le_bytes());
        bytes.extend_from_slice(&old.to_le_bytes());
        bytes.extend_from_slice(&sdna_nr.to_le_bytes());
        bytes.extend_from_slice(&nr.to_le_bytes());
        bytes
    }

    #[test]
    fn reads_small_bhead8() {
        let data = small_header(BLO_CODE_DATA, 96, 0x1234_5000, 7, 4);
        let mut reader = SliceReader { data: &data, pos: 0 };
        let bhead = blo_readfile_read_bhead(&mut reader, BHeadType::SmallBHead8).unwrap();
        assert_eq!(bhead.code, BLO_CODE_DATA);
        assert_eq!(bhead.len, 96);
        assert_eq!(bhead.old, 0x1234_5000);
        assert_eq!(bhead.sdna_nr, 7);
        assert_eq!(bhead.nr, 4);
        // Exhausted file: no further header.
        assert!(blo_readfile_read_bhead(&mut reader, BHeadType::SmallBHead8).is_none());
    }

    #[test]
    fn reads_bhead4_and_large_bhead8() {
        let mut data = Vec::new();
        data.extend_from_slice(&BLO_CODE_DATA.to_le_bytes());
        data.extend_from_slice(&40i32.to_le_bytes());
        data.extend_from_slice(&0x00ab_c000u32.to_le_bytes());
        data.extend_from_slice(&3i32.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        let mut reader = SliceReader { data: &data, pos: 0 };
        let bhead = blo_readfile_read_bhead(&mut reader, BHeadType::BHead4).unwrap();
        assert_eq!((bhead.len, bhead.old, bhead.sdna_nr, bhead.nr), (40, 0x00ab_c000, 3, 2));

        let mut data = Vec::new();
        data.extend_from_slice(&BLO_CODE_DATA.to_le_bytes());
        data.extend_from_slice(&9i32.to_le_bytes()); // SDNAnr comes second.
        data.extend_from_slice(&0x7f00_0000_1000u64.to_le_bytes());
        data.extend_from_slice(&3_000_000_000i64.to_le_bytes()); // > 2 GiB payload.
        data.extend_from_slice(&1i64.to_le_bytes());
        let mut reader = SliceReader { data: &data, pos: 0 };
        let bhead = blo_readfile_read_bhead(&mut reader, BHeadType::LargeBHead8).unwrap();
        assert_eq!(bhead.sdna_nr, 9);
        assert_eq!(bhead.len, 3_000_000_000);
        assert_eq!(bhead.nr, 1);
    }

    #[test]
    fn short_endb_still_terminates() {
        // Only the 4-byte ENDB code present: upstream accepts it.
        let data = BLO_CODE_ENDB.to_le_bytes();
        let mut reader = SliceReader { data: &data, pos: 0 };
        let bhead = blo_readfile_read_bhead(&mut reader, BHeadType::SmallBHead8).unwrap();
        assert_eq!(bhead.code, BLO_CODE_ENDB);
        assert_eq!(bhead.len, 0);
    }

    #[test]
    fn truncated_non_endb_is_none() {
        let data = small_header(BLO_CODE_DATA, 96, 0x1000, 7, 4);
        let mut reader = SliceReader { data: &data[..10], pos: 0 };
        assert!(blo_readfile_read_bhead(&mut reader, BHeadType::SmallBHead8).is_none());
    }
}
