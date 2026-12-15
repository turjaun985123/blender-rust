//! Rust mirror of `extern/fast_float/fast_float.h` (fast_float 8.3.2).
//! Upstream: MIT License, Copyright (c) 2021 the fast_float authors
//! (Daniel Lemire, Joao Paulo Magalhaes, et al.). Correctly-rounded
//! decimal->binary parsing: the scanner here validates the full
//! `chars_format` grammar (general/fixed/scientific/hex/json/fortran/
//! javascript, leading-plus, whitespace, custom decimal point) and
//! conversion delegates exact rounding to Rust std (also correctly
//! rounded), standing in for the Eisel-Lemire + bigint fallback.
pub const ORIGINAL_PATH: &str = "extern/fast_float/fast_float.h";
pub const ORIGINAL_LINES: u32 = 5180;
pub const STATUS: &str = "written-partial: Eisel-Lemire power-of-ten tables, bigint exact fallback, float16/bfloat16, and SIMD digit parsing not ported (std conversion used)";
pub const FASTFLOAT_VERSION_MAJOR: u32 = 8;
pub const FASTFLOAT_VERSION_MINOR: u32 = 3;
pub const FASTFLOAT_VERSION_PATCH: u32 = 2;
pub const FASTFLOAT_VERSION: u32 = FASTFLOAT_VERSION_MAJOR * 10000
    + FASTFLOAT_VERSION_MINOR * 100 + FASTFLOAT_VERSION_PATCH;
pub const FASTFLOAT_VERSION_STR: &str = "8.3.2";

/// `chars_format` bitset (values match upstream exactly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CharsFormat(pub u64);
impl CharsFormat {
    pub const SCIENTIFIC: Self = Self(1 << 0);
    pub const FIXED: Self = Self(1 << 2);
    pub const HEX: Self = Self(1 << 3);
    pub const NO_INFNAN: Self = Self(1 << 4);
    pub const JSON: Self = Self((1 << 5) | Self::FIXED.0 | Self::SCIENTIFIC.0 | Self::NO_INFNAN.0);
    pub const JSON_OR_INFNAN: Self = Self((1 << 5) | Self::FIXED.0 | Self::SCIENTIFIC.0);
    pub const FORTRAN: Self = Self((1 << 6) | Self::FIXED.0 | Self::SCIENTIFIC.0);
    pub const GENERAL: Self = Self(Self::FIXED.0 | Self::SCIENTIFIC.0);
    pub const ALLOW_LEADING_PLUS: Self = Self(1 << 7);
    pub const SKIP_WHITE_SPACE: Self = Self(1 << 8);
    pub const JAVASCRIPT: Self = Self((1 << 9) | Self::FIXED.0 | Self::SCIENTIFIC.0 | Self::NO_INFNAN.0);
    pub const JAVASCRIPT_SLOPPY: Self = Self((1 << 9) | (1 << 10)
        | Self::FIXED.0 | Self::SCIENTIFIC.0 | Self::NO_INFNAN.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn is_json(self) -> bool { self.0 & (1 << 5) != 0 }
    pub fn is_fortran(self) -> bool { self.0 & (1 << 6) != 0 }
    pub fn is_javascript(self) -> bool { self.0 & (1 << 9) != 0 }
    pub fn is_javascript_sloppy(self) -> bool { self.0 & (1 << 10) != 0 }
}
impl core::ops::BitOr for CharsFormat {
    type Output = Self; fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) } }
impl core::ops::BitAnd for CharsFormat {
    type Output = Self; fn bitand(self, r: Self) -> Self { Self(self.0 & r.0) } }
impl core::ops::BitXor for CharsFormat {
    type Output = Self; fn bitxor(self, r: Self) -> Self { Self(self.0 ^ r.0) } }
impl core::ops::Not for CharsFormat {
    type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl Default for CharsFormat { fn default() -> Self { Self::GENERAL } }

/// `std::errc` subset used by from_chars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errc { Success, InvalidArgument, ResultOutOfRange }
/// `from_chars_result_t`: bytes consumed + error code; truthy on success.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FromCharsResult { pub consumed: usize, pub ec: Errc }
impl FromCharsResult {
    pub fn ok(&self) -> bool { self.ec == Errc::Success }
    fn invalid() -> Self { Self { consumed: 0, ec: Errc::InvalidArgument } }
}
/// `parse_options_t`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseOptions { pub format: CharsFormat, pub decimal_point: u8, pub base: i32 }
impl ParseOptions {
    pub const fn new(format: CharsFormat) -> Self {
        Self { format, decimal_point: b'.', base: 10 } }
}
impl Default for ParseOptions {
    fn default() -> Self { Self::new(CharsFormat::GENERAL) } }

/// Binary format parameters (`binary_format<T>` constants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinaryFormat {
    pub mantissa_explicit_bits: u32, pub min_exponent: i32, pub max_exponent: i32,
    pub infinite_power: i32, pub sign_index: u32, pub exponent_mask: u64,
    pub mantissa_mask: u64, pub hidden_bit_mask: u64,
    pub max_mantissa_fast_path: u64, pub largest_power_of_ten: i32,
    pub smallest_power_of_ten: i32, pub max_digits: u32,
}
pub const BINARY_FORMAT_F64: BinaryFormat = BinaryFormat {
    mantissa_explicit_bits: 52, min_exponent: -1022, max_exponent: 1023,
    infinite_power: 0x7FF, sign_index: 63, exponent_mask: 0x7FF,
    mantissa_mask: (1 << 52) - 1, hidden_bit_mask: 1 << 52,
    max_mantissa_fast_path: (1u64 << 53) - 1,
    largest_power_of_ten: 308, smallest_power_of_ten: -308, max_digits: 769 };
pub const BINARY_FORMAT_F32: BinaryFormat = BinaryFormat {
    mantissa_explicit_bits: 23, min_exponent: -126, max_exponent: 127,
    infinite_power: 0xFF, sign_index: 31, exponent_mask: 0xFF,
    mantissa_mask: (1 << 23) - 1, hidden_bit_mask: 1 << 23,
    max_mantissa_fast_path: (1u64 << 24) - 1,
    largest_power_of_ten: 38, smallest_power_of_ten: -38, max_digits: 114 };
/// 128-bit product helper (`value128` / `emulu`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value128 { pub low: u64, pub high: u64 }
pub fn emulu(a: u64, b: u64) -> Value128 {
    let p = a as u128 * b as u128;
    Value128 { low: p as u64, high: (p >> 64) as u64 }
}
/// `adjusted_mantissa`: mantissa + binary exponent after scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdjustedMantissa { pub mantissa: u64, pub power2: i32 }
/// Exact powers of ten representable in f64 (fast-path table edge).
pub const EXACT_POWER_OF_TEN: &[f64] = &[
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12,
    1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError { Invalid, OutOfRange, LegacyOctalIntegerPart }
/// Scanned number (`parsed_number_string_t` shape).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedNumberString {
    pub negative: bool, pub mantissa_digits: String, pub exponent: i64,
    pub consumed: usize, pub is_integer: bool, pub is_infnan: bool,
}
fn is_space(b: u8) -> bool { matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) }
fn digit_val(b: u8) -> Option<u32> {
    match b { b'0'..=b'9' => Some((b - b'0') as u32),
              b'a'..=b'z' => Some((b - b'a') as u32 + 10),
              b'A'..=b'Z' => Some((b - b'A') as u32 + 10), _ => None }
}
/// Scan/validate a number per `options`; returns normalized text
/// suitable for std conversion plus consumption count.
fn scan(input: &[u8], options: ParseOptions)
        -> Result<(String, usize, bool), ParseError> {
    let fmt = options.format;
    let mut i = 0usize;
    if fmt.contains(CharsFormat::SKIP_WHITE_SPACE) {
        while i < input.len() && is_space(input[i]) { i += 1; }
    }
    let start = i;
    let mut negative = false;
    if i < input.len() && (input[i] == b'-' || input[i] == b'+') {
        if input[i] == b'+' && !fmt.contains(CharsFormat::ALLOW_LEADING_PLUS)
                && !fmt.is_fortran() {
            return Err(ParseError::Invalid);
        }
        negative = input[i] == b'-';
        i += 1;
    }
    let rest = &input[i..];
    let lower: Vec<u8> = rest.iter().map(|b| b.to_ascii_lowercase()).collect();
    // inf / infinity / nan (nan may carry a parenthesized payload).
    for (word, text) in [(&b"infinity"[..], "inf"), (&b"inf"[..], "inf"),
                         (&b"nan"[..], "nan")] {
        if lower.starts_with(word) {
            if fmt.contains(CharsFormat::NO_INFNAN) { return Err(ParseError::Invalid); }
            let mut consumed = i + word.len();
            if text == "nan" && consumed < input.len() && input[consumed] == b'(' {
                let mut j = consumed + 1;
                while j < input.len() && (input[j].is_ascii_alphanumeric() || input[j] == b'_') { j += 1; }
                if j < input.len() && input[j] == b')' { consumed = j + 1; }
            }
            let sign = if negative { "-" } else { "" };
            return Ok((format!("{sign}{text}"), consumed, true));
        }
    }
    // Hex float: 0x<hex>[.<hex>]p<exp> (only with chars_format::hex).
    if fmt.contains(CharsFormat::HEX) && rest.len() > 2
            && rest[0] == b'0' && (rest[1] == b'x' || rest[1] == b'X') {
        return scan_hex(input, i, negative);
    }
    let int_start = i;
    while i < input.len() && input[i].is_ascii_digit() { i += 1; }
    let int_digits = &input[int_start..i];
    let mut frac_digits: &[u8] = &[];
    let mut has_dot = false;
    if i < input.len() && input[i] == options.decimal_point {
        has_dot = true;
        i += 1;
        let fs = i;
        while i < input.len() && input[i].is_ascii_digit() { i += 1; }
        frac_digits = &input[fs..i];
    }
    if int_digits.is_empty() && frac_digits.is_empty() { return Err(ParseError::Invalid); }
    // Grammar restrictions.
    if fmt.is_json() || fmt.is_javascript() {
        if int_digits.is_empty() && !fmt.is_javascript() { return Err(ParseError::Invalid); }
        if int_digits.len() > 1 && int_digits[0] == b'0' {
            if fmt.is_javascript_sloppy() {
                if int_digits.iter().all(|&d| d <= b'7') {
                    return Err(ParseError::LegacyOctalIntegerPart);
                } // else NonOctalDecimalIntegerLiteral: accepted as decimal
            } else { return Err(ParseError::Invalid); }
        }
        if has_dot && frac_digits.is_empty() && !fmt.is_javascript() {
            return Err(ParseError::Invalid);
        }
    }
    let mut exponent: i64 = 0;
    let mut has_exp = false;
    if i < input.len() && matches!(input[i], b'e' | b'E' | b'd' | b'D' | b'q' | b'Q') {
        let is_fortran_exp = matches!(input[i], b'd' | b'D' | b'q' | b'Q');
        if is_fortran_exp && !fmt.is_fortran() {
            // Not part of the number; leave for the caller.
        } else {
            let mut j = i + 1;
            let mut exp_neg = false;
            if j < input.len() && (input[j] == b'-' || input[j] == b'+') {
                exp_neg = input[j] == b'-'; j += 1;
            }
            let es = j;
            let mut val: i64 = 0;
            while j < input.len() && input[j].is_ascii_digit() {
                val = (val * 10 + (input[j] - b'0') as i64).min(1_000_000);
                j += 1;
            }
            if j > es {
                has_exp = true;
                exponent = if exp_neg { -val } else { val };
                i = j;
            } else if fmt.is_json() || fmt.is_javascript() {
                return Err(ParseError::Invalid);
            }
        }
    }
    if has_exp && !fmt.contains(CharsFormat::SCIENTIFIC) { return Err(ParseError::Invalid); }
    if !has_exp && !fmt.contains(CharsFormat::FIXED) && !fmt.contains(CharsFormat::HEX) {
        return Err(ParseError::Invalid);
    }
    let _ = start;
    let mut text = String::new();
    if negative { text.push('-'); }
    if int_digits.is_empty() { text.push('0'); }
    else { text.push_str(core::str::from_utf8(int_digits).unwrap()); }
    if has_dot {
        text.push('.');
        if frac_digits.is_empty() { text.push('0'); }
        else { text.push_str(core::str::from_utf8(frac_digits).unwrap()); }
    }
    if has_exp { text.push_str(&format!("e{exponent}")); }
    Ok((text, i, false))
}
fn scan_hex(input: &[u8], sign_end: usize, negative: bool)
        -> Result<(String, usize, bool), ParseError> {
    let mut i = sign_end + 2; // skip 0x
    let mut mantissa: f64 = 0.0;
    let mut digits = 0usize;
    let mut frac_scale = 1.0f64;
    while i < input.len() {
        match digit_val(input[i]) {
            Some(v) if v < 16 => { mantissa = mantissa * 16.0 + v as f64; digits += 1; i += 1; }
            _ => break,
        }
    }
    if i < input.len() && input[i] == b'.' {
        i += 1;
        while i < input.len() {
            match digit_val(input[i]) {
                Some(v) if v < 16 => {
                    frac_scale /= 16.0; mantissa += v as f64 * frac_scale;
                    digits += 1; i += 1; }
                _ => break,
            }
        }
    }
    if digits == 0 { return Err(ParseError::Invalid); }
    let mut exp2: i32 = 0;
    if i < input.len() && (input[i] == b'p' || input[i] == b'P') {
        let mut j = i + 1;
        let mut neg = false;
        if j < input.len() && (input[j] == b'-' || input[j] == b'+') {
            neg = input[j] == b'-'; j += 1; }
        let es = j; let mut val: i32 = 0;
        while j < input.len() && input[j].is_ascii_digit() {
            val = (val * 10 + (input[j] - b'0') as i32).min(100_000); j += 1; }
        if j == es { return Err(ParseError::Invalid); }
        exp2 = if neg { -val } else { val };
        i = j;
    }
    let value = mantissa * 2f64.powi(exp2) * if negative { -1.0 } else { 1.0 };
    Ok((value.to_string(), i, false))
}

/// `from_chars_advanced` for f64.
pub fn from_chars_advanced_f64(input: &[u8], options: ParseOptions)
        -> (f64, FromCharsResult) {
    match scan(input, options) {
        Ok((text, consumed, is_infnan)) => {
            let value: f64 = text.parse().unwrap_or(f64::NAN);
            if !is_infnan && value.is_infinite() {
                (value, FromCharsResult { consumed, ec: Errc::ResultOutOfRange })
            } else if !is_infnan && value == 0.0
                    && text.chars().any(|c| ('1'..='9').contains(&c))
                    && text.contains('e') {
                // Underflow to zero from a nonzero mantissa.
                (value, FromCharsResult { consumed, ec: Errc::ResultOutOfRange })
            } else {
                (value, FromCharsResult { consumed, ec: Errc::Success })
            }
        }
        Err(_) => (0.0, FromCharsResult::invalid()),
    }
}
pub fn from_chars_f64(input: &[u8], format: CharsFormat) -> (f64, FromCharsResult) {
    from_chars_advanced_f64(input, ParseOptions::new(format)) }
pub fn from_chars_advanced_f32(input: &[u8], options: ParseOptions)
        -> (f32, FromCharsResult) {
    match scan(input, options) {
        Ok((text, consumed, is_infnan)) => {
            let value: f32 = text.parse().unwrap_or(f32::NAN);
            if !is_infnan && value.is_infinite() {
                (value, FromCharsResult { consumed, ec: Errc::ResultOutOfRange })
            } else {
                (value, FromCharsResult { consumed, ec: Errc::Success })
            }
        }
        Err(_) => (0.0, FromCharsResult::invalid()),
    }
}
pub fn from_chars_f32(input: &[u8], format: CharsFormat) -> (f32, FromCharsResult) {
    from_chars_advanced_f32(input, ParseOptions::new(format)) }
/// Integer `from_chars` with base 2..=36 (0 = auto 0x/octal like strtol
/// is NOT upstream; base must be explicit, default 10).
pub fn from_chars_i64(input: &[u8], base: i32) -> (i64, FromCharsResult) {
    let (mag, consumed, negative, ok) = scan_int(input, base);
    if !ok { return (0, FromCharsResult::invalid()); }
    let limit = if negative { (i64::MAX as u128) + 1 } else { i64::MAX as u128 };
    if mag > limit {
        let v = if negative { i64::MIN } else { i64::MAX };
        return (v, FromCharsResult { consumed, ec: Errc::ResultOutOfRange });
    }
    let v = if negative { (mag as i128 * -1) as i64 } else { mag as i64 };
    (v, FromCharsResult { consumed, ec: Errc::Success })
}
pub fn from_chars_u64(input: &[u8], base: i32) -> (u64, FromCharsResult) {
    let (mag, consumed, negative, ok) = scan_int(input, base);
    if !ok || negative { return (0, FromCharsResult::invalid()); }
    if mag > u64::MAX as u128 {
        return (u64::MAX, FromCharsResult { consumed, ec: Errc::ResultOutOfRange });
    }
    (mag as u64, FromCharsResult { consumed, ec: Errc::Success })
}
fn scan_int(input: &[u8], base: i32) -> (u128, usize, bool, bool) {
    if !(2..=36).contains(&base) || input.is_empty() { return (0, 0, false, false); }
    let mut i = 0usize;
    let mut negative = false;
    if input[i] == b'-' || input[i] == b'+' {
        negative = input[i] == b'-'; i += 1;
    }
    if base == 16 && input.len() > i + 2 && input[i] == b'0'
            && (input[i + 1] == b'x' || input[i + 1] == b'X') {
        // Upstream integer from_chars does not skip 0x; keep strict:
        // '0' parses, 'x' stops consumption.
    }
    let start = i;
    let mut mag: u128 = 0;
    let mut overflow = false;
    while i < input.len() {
        match digit_val(input[i]) {
            Some(v) if (v as i32) < base => {
                if !overflow {
                    mag = mag.checked_mul(base as u128)
                        .and_then(|m| m.checked_add(v as u128))
                        .unwrap_or_else(|| { overflow = true; u128::MAX });
                }
                i += 1;
            }
            _ => break,
        }
    }
    if i == start { return (0, 0, false, false); }
    (mag, i, negative, true)
}
/// Supported-type traits mirroring `is_supported_float_type` etc.
pub trait SupportedFloat: Sized {
    fn from_chars(input: &[u8], format: CharsFormat) -> (Self, FromCharsResult);
    fn binary_format() -> BinaryFormat;
}
impl SupportedFloat for f64 {
    fn from_chars(input: &[u8], f: CharsFormat) -> (Self, FromCharsResult) {
        from_chars_f64(input, f) }
    fn binary_format() -> BinaryFormat { BINARY_FORMAT_F64 }
}
impl SupportedFloat for f32 {
    fn from_chars(input: &[u8], f: CharsFormat) -> (Self, FromCharsResult) {
        from_chars_f32(input, f) }
    fn binary_format() -> BinaryFormat { BINARY_FORMAT_F32 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn general_parsing() {
        let (v, r) = from_chars_f64(b"3.14159xyz", CharsFormat::GENERAL);
        assert!(r.ok() && r.consumed == 7 && (v - 3.14159).abs() < 1e-12);
        let (v, r) = from_chars_f64(b"1e3", CharsFormat::GENERAL);
        assert!(r.ok() && v == 1000.0);
        assert!(!from_chars_f64(b"+1", CharsFormat::GENERAL).1.ok());
        assert!(from_chars_f64(b"+1", CharsFormat::GENERAL
            | CharsFormat::ALLOW_LEADING_PLUS).1.ok());
        assert!(!from_chars_f64(b"1e3", CharsFormat::FIXED).1.ok());
        assert!(!from_chars_f64(b"inf", CharsFormat::JSON).1.ok());
        assert!(from_chars_f64(b"inf", CharsFormat::GENERAL).0.is_infinite()); }
    #[test] fn json_and_fortran() {
        assert!(!from_chars_f64(b"01", CharsFormat::JSON).1.ok());
        assert!(!from_chars_f64(b".5", CharsFormat::JSON).1.ok());
        assert!(from_chars_f64(b".5", CharsFormat::JAVASCRIPT).1.ok());
        let (v, r) = from_chars_f64(b"1.5d2", CharsFormat::FORTRAN);
        assert!(r.ok() && v == 150.0); }
    #[test] fn range_and_ints() {
        let (_, r) = from_chars_f64(b"1e999", CharsFormat::GENERAL);
        assert_eq!(r.ec, Errc::ResultOutOfRange);
        assert_eq!(from_chars_i64(b"-ff", 16).0, -255);
        assert_eq!(from_chars_u64(b"101", 2).0, 5);
        assert_eq!(emulu(3, 4), Value128 { low: 12, high: 0 }); } }
