//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/tables.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/tables.hh";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written";

/// Character class codes (mirroring `CharClass` values).
pub mod class {
    pub const NONE: u8 = 0;
    pub const SEPARATOR: u8 = 1 << 1;
    pub const MULTI_TOK: u8 = 1 << 2;
    pub const WHITE_SPACE: u8 = 1 << 3;
    pub const ALPHA: u8 = b'A';
    pub const NUMERIC: u8 = b'1';
}

/// Class for each ASCII character; 128-byte aligned in the original for
/// SIMD table loads.
#[repr(align(128))]
pub struct CharClassTable(pub [u8; 128]);
pub const CHAR_CLASS_TABLE: CharClassTable = CharClassTable(build_table());

const fn build_table() -> [u8; 128] {
    use class::*;
    let mut t = [NONE; 128];
    t[b'\t' as usize] = WHITE_SPACE;
    t[b'\n' as usize] = SEPARATOR;
    t[b'\r' as usize] = SEPARATOR;
    t[b' ' as usize] = WHITE_SPACE;
    let multi = *b"!%&*+-./<=>^|";
    let mut i = 0;
    while i < multi.len() { t[multi[i] as usize] = MULTI_TOK; i += 1; }
    let sep = *b"\"#$'(),:;?@[\\]`{}~";
    let mut i = 0;
    while i < sep.len() { t[sep[i] as usize] = SEPARATOR; i += 1; }
    let mut c = b'0';
    while c <= b'9' { t[c as usize] = NUMERIC; c += 1; }
    let mut c = b'A';
    while c <= b'Z' { t[c as usize] = ALPHA; c += 1; }
    let mut c = b'a';
    while c <= b'z' { t[c as usize] = ALPHA; c += 1; }
    t[b'_' as usize] = ALPHA; // Can also start identifiers.
    t
}

/// Class of an ASCII byte; non-ASCII maps to `NONE` (undefined in the
/// original; this mirror stays total).
pub fn char_class(byte: u8) -> u8 {
    if byte < 128 { CHAR_CLASS_TABLE.0[byte as usize] } else { class::NONE }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entries() {
        assert_eq!(char_class(b'a'), class::ALPHA);
        assert_eq!(char_class(b'_'), class::ALPHA);
        assert_eq!(char_class(b'7'), class::NUMERIC);
        assert_eq!(char_class(b' '), class::WHITE_SPACE);
        assert_eq!(char_class(b'\n'), class::SEPARATOR);
        assert_eq!(char_class(b'('), class::SEPARATOR);
        assert_eq!(char_class(b'+'), class::MULTI_TOK);
        assert_eq!(char_class(0), class::NONE);
        assert_eq!(char_class(0x7f), class::NONE);
    }
}
