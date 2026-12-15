//! Rust port of upstream Blender file `source/blender/blenloader_core/BLO_core_bhead.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Block-header types for `.blend` files. The runtime [`BHead`] is the
//! normalized form; the three on-disk layouts ([`BHead4`], [`SmallBHead8`],
//! [`LargeBHead8`]) are converted to it by the reader in
//! `intern/blo_core_bhead.cc` (ported alongside this file).
//!
//! Stand-ins: the C++ `const void *old` becomes a plain `u64` address value
//! (it is only ever used as an opaque remapping key, never dereferenced),
//! and the forward-declared `FileReader` becomes the [`FileReader`] trait
//! carrying the two operations this module needs.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/BLO_core_bhead.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 134;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Minimal byte-source contract standing in for `blenlib`'s `FileReader`.
///
/// `read` fills as much of `buf` as it can and returns the number of bytes
/// read (negative on error), mirroring the C function-pointer interface.
/// `seek` mirrors `seek(file, offset, whence)` with `whence` values
/// `SEEK_SET`/`SEEK_CUR`/`SEEK_END` (0/1/2).
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> i64;
    fn seek(&mut self, offset: i64, whence: i32) -> i64;
    fn close(&mut self) {}
}

/// Normalized runtime block header, independent of the on-disk layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BHead {
    /// Identifier for this block: one of the `BLO_CODE_*` constants or an
    /// ID code such as `ID_OB`.
    pub code: i32,
    /// Identifier of the struct type stored in this block (index into the
    /// file's SDNA struct list).
    pub sdna_nr: i32,
    /// Address the block had when written; used to remap memory blocks on
    /// load. Unique across the whole file, except `BLO_CODE_DATA` blocks,
    /// which are unique within one ID.
    pub old: u64,
    /// Number of bytes in the block payload.
    pub len: i64,
    /// Number of structs in the array (1 for simple structs).
    pub nr: i64,
}

impl BHead {
    /// True for the terminating `ENDB` block (no payload follows).
    pub fn is_end(&self) -> bool {
        self.code == BLO_CODE_ENDB
    }

    /// Byte size of one struct in the payload, when `nr` divides `len`
    /// evenly; `None` for empty or inconsistent headers.
    pub fn struct_size(&self) -> Option<i64> {
        if self.nr <= 0 || self.len < 0 || self.len % self.nr != 0 {
            return None;
        }
        Some(self.len / self.nr)
    }
}

/// On-disk header for 32-bit-pointer files (format version 0, `_`).
/// Layout: `code, len, old, SDNAnr, nr` — 20 bytes, no padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BHead4 {
    pub code: i32,
    pub len: i32,
    pub old: u32,
    pub sdna_nr: i32,
    pub nr: i32,
}

impl BHead4 {
    pub const SIZE: usize = 20;
}

/// On-disk header for 64-bit-pointer files, format version 0 (`-`).
/// Layout: `code, len, old, SDNAnr, nr` — 24 bytes, no padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SmallBHead8 {
    pub code: i32,
    pub len: i32,
    pub old: u64,
    pub sdna_nr: i32,
    pub nr: i32,
}

impl SmallBHead8 {
    pub const SIZE: usize = 24;
}

/// On-disk header for format version 1 files; 64-bit `len`/`nr` allow
/// blocks larger than 2 GiB. Layout: `code, SDNAnr, old, len, nr` —
/// 32 bytes, no padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LargeBHead8 {
    pub code: i32,
    pub sdna_nr: i32,
    pub old: u64,
    pub len: i64,
    pub nr: i64,
}

impl LargeBHead8 {
    pub const SIZE: usize = 32;
}

/// Which on-disk block-header layout a file uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BHeadType {
    BHead4,
    SmallBHead8,
    LargeBHead8,
}

impl BHeadType {
    /// Size in bytes of one header of this type in the file.
    pub fn byte_size(self) -> usize {
        match self {
            BHeadType::BHead4 => BHead4::SIZE,
            BHeadType::SmallBHead8 => SmallBHead8::SIZE,
            BHeadType::LargeBHead8 => LargeBHead8::SIZE,
        }
    }

    /// Pointer size (4 or 8) implied by this header type.
    pub fn pointer_size(self) -> i32 {
        match self {
            BHeadType::BHead4 => 4,
            BHeadType::SmallBHead8 | BHeadType::LargeBHead8 => 8,
        }
    }
}

/// Make a `BHead.code` from 4 chars, little-endian packing (the
/// `BLEND_MAKE_ID` macro on little-endian systems): the first char ends
/// up in the lowest byte, so the code reads as the ASCII string in file
/// order.
pub const fn blend_make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    (d as i32) << 24 | (c as i32) << 16 | (b as i32) << 8 | (a as i32)
}

/// Big-endian variant of [`blend_make_id`] (the macro's `__BIG_ENDIAN__`
/// branch); kept so codes from big-endian files can be recognized.
pub const fn blend_make_id_big_endian(a: u8, b: u8, c: u8, d: u8) -> i32 {
    (a as i32) << 24 | (b as i32) << 16 | (c as i32) << 8 | (d as i32)
}

/// Arbitrary allocated memory, typically owned by an ID and freed when it
/// has no users.
pub const BLO_CODE_DATA: i32 = blend_make_id(b'D', b'A', b'T', b'A');
/// The `Global` struct.
pub const BLO_CODE_GLOB: i32 = blend_make_id(b'G', b'L', b'O', b'B');
/// The encoded SDNA string, decoded into an `SDNA` on load.
pub const BLO_CODE_DNA1: i32 = blend_make_id(b'D', b'N', b'A', b'1');
/// Thumbnail preview, written between `REND` and `GLOB` blocks and ignored
/// during regular file reading.
pub const BLO_CODE_TEST: i32 = blend_make_id(b'T', b'E', b'S', b'T');
/// `RenderInfo`: basic scene and frame-range info, readable by other
/// applications without a full blend parser.
pub const BLO_CODE_REND: i32 = blend_make_id(b'R', b'E', b'N', b'D');
/// `UserDef` user-preferences data (startup / userpref files).
pub const BLO_CODE_USER: i32 = blend_make_id(b'U', b'S', b'E', b'R');
/// Terminate reading; carries no data.
pub const BLO_CODE_ENDB: i32 = blend_make_id(b'E', b'N', b'D', b'B');

/// All non-ID block codes, in declaration order.
pub const BLO_CODES: [i32; 7] = [
    BLO_CODE_DATA,
    BLO_CODE_GLOB,
    BLO_CODE_DNA1,
    BLO_CODE_TEST,
    BLO_CODE_REND,
    BLO_CODE_USER,
    BLO_CODE_ENDB,
];

/// True if `code` is one of the `BLO_CODE_*` block codes (as opposed to
/// an ID code such as `ID_OB`).
pub fn is_blo_code(code: i32) -> bool {
    BLO_CODES.contains(&code)
}

/// The 4 ASCII chars of a block code in file order (inverse of
/// [`blend_make_id`]), e.g. `BLO_CODE_DATA -> *b"DATA"`.
pub fn code_to_chars(code: i32) -> [u8; 4] {
    [
        (code & 0xff) as u8,
        ((code >> 8) & 0xff) as u8,
        ((code >> 16) & 0xff) as u8,
        ((code >> 24) & 0xff) as u8,
    ]
}

/// Convert a `BHead.old` pointer from 64 to 32 bit. This cannot work in
/// general — only when the lower 32 bits of all relevant 64-bit pointers
/// differ after the shift; otherwise two pointers map to the same value
/// and remapping breaks later. There is no way to check that here.
/// Behavior matches upstream `cast_pointer_64_to_32`.
pub fn uint32_from_uint64_ptr(ptr: u64) -> u32 {
    // NOTE: endianness-sensitive upstream; the shift drops the low
    // alignment bits so more distinguishing bits survive truncation.
    (ptr >> 3) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_packing_round_trips() {
        assert_eq!(code_to_chars(BLO_CODE_DATA), *b"DATA");
        assert_eq!(code_to_chars(BLO_CODE_ENDB), *b"ENDB");
        assert_eq!(blend_make_id(b'D', b'N', b'A', b'1'), BLO_CODE_DNA1);
        // Little- and big-endian packings are byte reversals of each other.
        assert_eq!(
            blend_make_id(b'A', b'B', b'C', b'D'),
            blend_make_id_big_endian(b'D', b'C', b'B', b'A')
        );
    }

    #[test]
    fn header_sizes() {
        assert_eq!(BHeadType::BHead4.byte_size(), 20);
        assert_eq!(BHeadType::SmallBHead8.byte_size(), 24);
        assert_eq!(BHeadType::LargeBHead8.byte_size(), 32);
        assert_eq!(BHeadType::BHead4.pointer_size(), 4);
        assert_eq!(BHeadType::LargeBHead8.pointer_size(), 8);
    }

    #[test]
    fn uint32_from_uint64_ptr_shifts_then_truncates() {
        assert_eq!(uint32_from_uint64_ptr(0), 0);
        assert_eq!(uint32_from_uint64_ptr(0x1000), 0x200);
        assert_eq!(uint32_from_uint64_ptr(u64::MAX), u32::MAX);
    }

    #[test]
    fn bhead_helpers() {
        let end = BHead { code: BLO_CODE_ENDB, ..Default::default() };
        assert!(end.is_end());
        let array = BHead { code: BLO_CODE_DATA, len: 96, nr: 4, ..Default::default() };
        assert_eq!(array.struct_size(), Some(24));
        let odd = BHead { len: 10, nr: 3, ..Default::default() };
        assert_eq!(odd.struct_size(), None);
        assert!(is_blo_code(BLO_CODE_GLOB));
        assert!(!is_blo_code(blend_make_id(b'O', b'B', 0, 0)));
    }
}
