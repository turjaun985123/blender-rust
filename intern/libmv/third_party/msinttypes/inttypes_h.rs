//! Rust port of upstream Blender file `intern/libmv/third_party/msinttypes/inttypes.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! BSD-3-Clause third-party header by Alexander Chemeris (2006-2008), for MSVC; no upstream code copied.
//! ISO C99 inttypes for MSVC: PRI*/SCN* printf/scanf format
//! spellings (MSVC I32/I64 prefixes), imaxdiv_t, imaxabs,
//! imaxdiv, strtoimax/strtoumax.

pub const ORIGINAL_PATH: &str = "intern/libmv/third_party/msinttypes/inttypes.h";
pub const ORIGINAL_LINES: u32 = 305;
pub const STATUS: &str = "written-partial: wide-char wcstoimax/wcstoumax map to the same parsers; MSVC I32/I64 format spellings kept as constants";

pub type Intmax = i64;
pub type Uintmax = u64;

// printf format specifiers (PRI*) and scanf specifiers (SCN*),
// upstream MSVC spellings verbatim as data.
pub const PRId8: &str = "d";
pub const PRIi8: &str = "i";
pub const PRIdLEAST8: &str = "d";
pub const PRIiLEAST8: &str = "i";
pub const PRIdFAST8: &str = "d";
pub const PRIiFAST8: &str = "i";
pub const PRId16: &str = "hd";
pub const PRIi16: &str = "hi";
pub const PRIdLEAST16: &str = "hd";
pub const PRIiLEAST16: &str = "hi";
pub const PRIdFAST16: &str = "hd";
pub const PRIiFAST16: &str = "hi";
pub const PRId32: &str = "I32d";
pub const PRIi32: &str = "I32i";
pub const PRIdLEAST32: &str = "I32d";
pub const PRIiLEAST32: &str = "I32i";
pub const PRIdFAST32: &str = "I32d";
pub const PRIiFAST32: &str = "I32i";
pub const PRId64: &str = "I64d";
pub const PRIi64: &str = "I64i";
pub const PRIdLEAST64: &str = "I64d";
pub const PRIiLEAST64: &str = "I64i";
pub const PRIdFAST64: &str = "I64d";
pub const PRIiFAST64: &str = "I64i";
pub const PRIdMAX: &str = "I64d";
pub const PRIiMAX: &str = "I64i";
pub const PRIdPTR: &str = "Id";
pub const PRIiPTR: &str = "Ii";
pub const PRIo8: &str = "o";
pub const PRIu8: &str = "u";
pub const PRIx8: &str = "x";
pub const PRIX8: &str = "X";
pub const PRIoLEAST8: &str = "o";
pub const PRIuLEAST8: &str = "u";
pub const PRIxLEAST8: &str = "x";
pub const PRIXLEAST8: &str = "X";
pub const PRIoFAST8: &str = "o";
pub const PRIuFAST8: &str = "u";
pub const PRIxFAST8: &str = "x";
pub const PRIXFAST8: &str = "X";
pub const PRIo16: &str = "ho";
pub const PRIu16: &str = "hu";
pub const PRIx16: &str = "hx";
pub const PRIX16: &str = "hX";
pub const PRIoLEAST16: &str = "ho";
pub const PRIuLEAST16: &str = "hu";
pub const PRIxLEAST16: &str = "hx";
pub const PRIXLEAST16: &str = "hX";
pub const PRIoFAST16: &str = "ho";
pub const PRIuFAST16: &str = "hu";
pub const PRIxFAST16: &str = "hx";
pub const PRIXFAST16: &str = "hX";
pub const PRIo32: &str = "I32o";
pub const PRIu32: &str = "I32u";
pub const PRIx32: &str = "I32x";
pub const PRIX32: &str = "I32X";
pub const PRIoLEAST32: &str = "I32o";
pub const PRIuLEAST32: &str = "I32u";
pub const PRIxLEAST32: &str = "I32x";
pub const PRIXLEAST32: &str = "I32X";
pub const PRIoFAST32: &str = "I32o";
pub const PRIuFAST32: &str = "I32u";
pub const PRIxFAST32: &str = "I32x";
pub const PRIXFAST32: &str = "I32X";
pub const PRIo64: &str = "I64o";
pub const PRIu64: &str = "I64u";
pub const PRIx64: &str = "I64x";
pub const PRIX64: &str = "I64X";
pub const PRIoLEAST64: &str = "I64o";
pub const PRIuLEAST64: &str = "I64u";
pub const PRIxLEAST64: &str = "I64x";
pub const PRIXLEAST64: &str = "I64X";
pub const PRIoFAST64: &str = "I64o";
pub const PRIuFAST64: &str = "I64u";
pub const PRIxFAST64: &str = "I64x";
pub const PRIXFAST64: &str = "I64X";
pub const PRIoMAX: &str = "I64o";
pub const PRIuMAX: &str = "I64u";
pub const PRIxMAX: &str = "I64x";
pub const PRIXMAX: &str = "I64X";
pub const PRIoPTR: &str = "Io";
pub const PRIuPTR: &str = "Iu";
pub const PRIxPTR: &str = "Ix";
pub const PRIXPTR: &str = "IX";
pub const SCNd8: &str = "d";
pub const SCNi8: &str = "i";
pub const SCNdLEAST8: &str = "d";
pub const SCNiLEAST8: &str = "i";
pub const SCNdFAST8: &str = "d";
pub const SCNiFAST8: &str = "i";
pub const SCNd16: &str = "hd";
pub const SCNi16: &str = "hi";
pub const SCNdLEAST16: &str = "hd";
pub const SCNiLEAST16: &str = "hi";
pub const SCNdFAST16: &str = "hd";
pub const SCNiFAST16: &str = "hi";
pub const SCNd32: &str = "ld";
pub const SCNi32: &str = "li";
pub const SCNdLEAST32: &str = "ld";
pub const SCNiLEAST32: &str = "li";
pub const SCNdFAST32: &str = "ld";
pub const SCNiFAST32: &str = "li";
pub const SCNd64: &str = "I64d";
pub const SCNi64: &str = "I64i";
pub const SCNdLEAST64: &str = "I64d";
pub const SCNiLEAST64: &str = "I64i";
pub const SCNdFAST64: &str = "I64d";
pub const SCNiFAST64: &str = "I64i";
pub const SCNdMAX: &str = "I64d";
pub const SCNiMAX: &str = "I64i";
pub const SCNo8: &str = "o";
pub const SCNu8: &str = "u";
pub const SCNx8: &str = "x";
pub const SCNX8: &str = "X";
pub const SCNoLEAST8: &str = "o";
pub const SCNuLEAST8: &str = "u";
pub const SCNxLEAST8: &str = "x";
pub const SCNXLEAST8: &str = "X";
pub const SCNoFAST8: &str = "o";
pub const SCNuFAST8: &str = "u";
pub const SCNxFAST8: &str = "x";
pub const SCNXFAST8: &str = "X";
pub const SCNo16: &str = "ho";
pub const SCNu16: &str = "hu";
pub const SCNx16: &str = "hx";
pub const SCNX16: &str = "hX";
pub const SCNoLEAST16: &str = "ho";
pub const SCNuLEAST16: &str = "hu";
pub const SCNxLEAST16: &str = "hx";
pub const SCNXLEAST16: &str = "hX";
pub const SCNoFAST16: &str = "ho";
pub const SCNuFAST16: &str = "hu";
pub const SCNxFAST16: &str = "hx";
pub const SCNXFAST16: &str = "hX";
pub const SCNo32: &str = "lo";
pub const SCNu32: &str = "lu";
pub const SCNx32: &str = "lx";
pub const SCNX32: &str = "lX";
pub const SCNoLEAST32: &str = "lo";
pub const SCNuLEAST32: &str = "lu";
pub const SCNxLEAST32: &str = "lx";
pub const SCNXLEAST32: &str = "lX";
pub const SCNoFAST32: &str = "lo";
pub const SCNuFAST32: &str = "lu";
pub const SCNxFAST32: &str = "lx";
pub const SCNXFAST32: &str = "lX";
pub const SCNo64: &str = "I64o";
pub const SCNu64: &str = "I64u";
pub const SCNx64: &str = "I64x";
pub const SCNX64: &str = "I64X";
pub const SCNoLEAST64: &str = "I64o";
pub const SCNuLEAST64: &str = "I64u";
pub const SCNxLEAST64: &str = "I64x";
pub const SCNXLEAST64: &str = "I64X";
pub const SCNoFAST64: &str = "I64o";
pub const SCNuFAST64: &str = "I64u";
pub const SCNxFAST64: &str = "I64x";
pub const SCNXFAST64: &str = "I64X";
pub const SCNoMAX: &str = "I64o";
pub const SCNuMAX: &str = "I64u";
pub const SCNxMAX: &str = "I64x";
pub const SCNXMAX: &str = "I64X";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Imaxdiv { pub quot: Intmax, pub rem: Intmax }
/// imaxabs: absolute value (upstream _abs64).
pub fn imaxabs(v: Intmax) -> Intmax { v.abs() }
/// imaxdiv: quotient/remainder pair (truncating division).
pub fn imaxdiv(numer: Intmax, denom: Intmax) -> Imaxdiv {
    Imaxdiv { quot: numer/denom, rem: numer%denom }
}
fn parse_intmax(s: &str, base: u32) -> (Intmax, usize) {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() { i += 1; }
    let mut negative = false;
    if i < bytes.len() && (bytes[i]==b'+' || bytes[i]==b'-') {
        negative = bytes[i]==b'-';
        i += 1;
    }
    let mut radix = base;
    if radix == 0 {
        radix = if i+1 < bytes.len() && bytes[i]==b'0'
            && (bytes[i+1]==b'x' || bytes[i+1]==b'X') { 16 }
            else if i < bytes.len() && bytes[i]==b'0' { 8 } else { 10 };
    }
    if radix == 16 && i+1 < bytes.len() && bytes[i]==b'0'
        && (bytes[i+1]==b'x' || bytes[i+1]==b'X') { i += 2; }
    let start_digits = i;
    let mut value: i128 = 0;
    while i < bytes.len() {
        match (bytes[i] as char).to_digit(radix) {
            Some(d) => { value = value*radix as i128 + d as i128; i += 1; }
            None => break,
        }
    }
    if i == start_digits { return (0, 0); }
    let signed = if negative { -value } else { value };
    let clamped = signed.clamp(Intmax::MIN as i128, Intmax::MAX as i128);
    (clamped as Intmax, i)
}
/// strtoimax (upstream _strtoi64): returns (value, bytes consumed).
pub fn strtoimax(s: &str, base: u32) -> (Intmax, usize) {
    parse_intmax(s, base)
}
/// strtoumax (upstream _strtoui64); negative input wraps modulo 2^64.
pub fn strtoumax(s: &str, base: u32) -> (Uintmax, usize) {
    let trimmed = s.trim_start();
    let skipped = s.len() - trimmed.len();
    if let Some(rest) = trimmed.strip_prefix('-') {
        let (v, n) = parse_intmax(rest, base);
        return ((v as Uintmax).wrapping_neg(), skipped + 1 + n);
    }
    // Parse via i128 headroom so values above INTMAX_MAX survive.
    let bytes = trimmed.as_bytes();
    let mut i = usize::from(!bytes.is_empty() && bytes[0] == b'+');
    let mut radix = base;
    if radix == 0 {
        radix = if i+1 < bytes.len() && bytes[i]==b'0'
            && (bytes[i+1]==b'x' || bytes[i+1]==b'X') { 16 }
            else if i < bytes.len() && bytes[i]==b'0' { 8 } else { 10 };
    }
    if radix == 16 && i+1 < bytes.len() && bytes[i]==b'0'
        && (bytes[i+1]==b'x' || bytes[i+1]==b'X') { i += 2; }
    let start = i;
    let mut value: u128 = 0;
    while i < bytes.len() {
        match (bytes[i] as char).to_digit(radix) {
            Some(d) => { value = value*radix as u128 + d as u128; i += 1; }
            None => break,
        }
    }
    if i == start { return (0, 0); }
    (value.min(Uintmax::MAX as u128) as Uintmax, skipped + i)
}
/// wcstoimax / wcstoumax: wide-char variants; same parsing on &str.
pub fn wcstoimax(s: &str, base: u32) -> (Intmax, usize) { strtoimax(s, base) }
pub fn wcstoumax(s: &str, base: u32) -> (Uintmax, usize) { strtoumax(s, base) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_spellings() {
        assert_eq!(PRId8,"d");
        assert_eq!(PRId16,"hd");
        assert_eq!(PRId32,"I32d");
        assert_eq!(PRId64,"I64d");
        assert_eq!(PRIxMAX,"I64x");
        assert_eq!(SCNd32,"ld");
    }
    #[test]
    fn imax_functions() {
        assert_eq!(imaxabs(-42),42);
        assert_eq!(imaxdiv(-7,2),Imaxdiv{quot:-3,rem:-1});
        assert_eq!(strtoimax("  -0x1Fz",0),(-31,7));
        assert_eq!(strtoimax("010",0),(8,3));
        assert_eq!(strtoumax("18446744073709551615",10).0,u64::MAX as i64 as u64);
        assert_eq!(strtoimax("abc",10),(0,0));
    }
}
