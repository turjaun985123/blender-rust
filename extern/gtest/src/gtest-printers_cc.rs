//! Rust port of `extern/gtest/src/gtest-printers.cc` (GoogleTest universal
//! value printer). Third-party license: BSD-3-Clause (Copyright 2007,
//! Google Inc.). Formatting rules expressed as pure `String` functions.
//! Unported C body: template `UniversalPrinter<T>` dispatch / ADL `PrintTo`
//! lookup and sanitizer attributes.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-printers.cc";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: UniversalPrinter<T> template/ADL PrintTo dispatch and sanitizer attributes unported";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharFormat { AsIs, HexEscape, SpecialEscape }
pub fn is_printable_ascii(c: u32) -> bool { (0x20..=0x7e).contains(&c) }
pub fn to_char32_i8(v: i8) -> u32 { v as u8 as u32 }
pub fn to_char32_u16(v: u16) -> u32 { v as u32 }
pub fn to_char32_i32(v: i32) -> u32 { v as u32 }

fn print_byte_segment(bytes: &[u8], start: usize, count: usize, out: &mut String) {
    for i in 0..count {
        let j = start + i;
        if i != 0 { out.push(if j % 2 == 0 { ' ' } else { '-' }); }
        out.push_str(&format!("{:02X}", bytes[j]));
    }
}
/// PrintBytesInObjectTo; middle elided past 132 bytes (first/last 64).
pub fn print_bytes_in_object_to(bytes: &[u8]) -> String {
    let count = bytes.len();
    let mut out = format!("{count}-byte object <");
    if count < 132 {
        print_byte_segment(bytes, 0, count, &mut out);
    } else {
        print_byte_segment(bytes, 0, 64, &mut out);
        out.push_str(" ... ");
        let resume = (count - 64 + 1) / 2 * 2;
        print_byte_segment(bytes, resume, count - resume, &mut out);
    }
    out.push('>');
    out
}
pub fn print_as_char_literal_to(c: u32, out: &mut String) -> CharFormat {
    let esc = match c {
        0 => Some("\\0"), 0x27 => Some("\\'"), 0x5c => Some("\\\\"),
        7 => Some("\\a"), 8 => Some("\\b"), 0x0c => Some("\\f"),
        0x0a => Some("\\n"), 0x0d => Some("\\r"), 9 => Some("\\t"),
        0x0b => Some("\\v"), _ => None,
    };
    if let Some(s) = esc { out.push_str(s); CharFormat::SpecialEscape }
    else if is_printable_ascii(c) { out.push(char::from_u32(c).unwrap_or('?')); CharFormat::AsIs }
    else { out.push_str(&format!("\\x{c:X}")); CharFormat::HexEscape }
}
pub fn print_as_string_literal_to(c: u32, out: &mut String) -> CharFormat {
    match c {
        0x27 => { out.push('\''); CharFormat::AsIs }
        0x22 => { out.push_str("\\\""); CharFormat::SpecialEscape }
        _ => print_as_char_literal_to(c, out),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharKind { Char, Char8, Char16, Char32, Wide }
impl CharKind {
    pub fn width_prefix(self) -> &'static str {
        match self { Self::Char => "", Self::Char8 => "u8", Self::Char16 => "u",
                     Self::Char32 => "U", Self::Wide => "L" }
    }
}
/// PrintCharAndCodeTo: `'a' (97, 0x61)`; no code for NUL, no hex after a
/// hex escape or for codes 1..=9.
pub fn print_char_and_code_to(c: u32, kind: CharKind) -> String {
    let mut out = format!("{}'", kind.width_prefix());
    let fmt = print_as_char_literal_to(c, &mut out);
    out.push('\'');
    if c == 0 { return out; }
    out.push_str(&format!(" ({}", c as i32));
    if fmt != CharFormat::HexEscape && !(1..=9).contains(&c) {
        out.push_str(&format!(", 0x{:X}", c as i32));
    }
    out.push(')');
    out
}
pub fn print_to_u8(c: u8) -> String { print_char_and_code_to(c as u32, CharKind::Char) }
pub fn print_to_i8(c: i8) -> String { print_char_and_code_to(to_char32_i8(c), CharKind::Char) }
pub fn print_to_wide(c: u32) -> String { print_char_and_code_to(c, CharKind::Wide) }
pub fn print_to_char32(c: u32) -> String { format!("U+{c:04X}") }
pub fn print_to_u128(v: u128) -> String { v.to_string() }
pub fn print_to_i128(v: i128) -> String { v.to_string() }

fn is_xdigit(c: u32) -> bool { char::from_u32(c).is_some_and(|ch| ch.is_ascii_hexdigit()) }
/// PrintCharsAsStringTo; breaks literal after hex escape before a hex digit.
pub fn print_chars_as_string_to(codes: &[u32], kind: CharKind) -> (String, CharFormat) {
    let prefix = kind.width_prefix();
    let mut out = format!("{prefix}\"");
    let (mut prev_hex, mut result) = (false, CharFormat::AsIs);
    for &cur in codes {
        if prev_hex && is_xdigit(cur) { out.push_str(&format!("\" {prefix}\"")); }
        prev_hex = print_as_string_literal_to(cur, &mut out) == CharFormat::HexEscape;
        if prev_hex { result = CharFormat::HexEscape; }
    }
    out.push('"');
    (out, result)
}
pub fn universal_print_char_array(codes: &[u32], kind: CharKind) -> String {
    if codes.last() == Some(&0) {
        print_chars_as_string_to(&codes[..codes.len() - 1], kind).0
    } else {
        format!("{} (no terminating NUL)", print_chars_as_string_to(codes, kind).0)
    }
}
pub fn universal_print_array_u8(b: &[u8]) -> String {
    universal_print_char_array(&b.iter().map(|&x| x as u32).collect::<Vec<_>>(), CharKind::Char)
}
pub fn universal_print_array_u16(b: &[u16]) -> String {
    universal_print_char_array(&b.iter().map(|&x| x as u32).collect::<Vec<_>>(), CharKind::Char16)
}
pub fn universal_print_array_u32(b: &[u32]) -> String { universal_print_char_array(b, CharKind::Char32) }
/// PrintCStringTo; caller supplies address (safe Rust fabricates none).
pub fn print_c_string_to(s: Option<(&str, usize)>) -> String {
    match s {
        None => "NULL".to_string(),
        Some((text, addr)) => {
            let codes: Vec<u32> = text.bytes().map(|b| b as u32).collect();
            format!("0x{addr:X} pointing to {}", print_chars_as_string_to(&codes, CharKind::Char).0)
        }
    }
}
pub fn contains_unprintable_control_codes(bytes: &[u8]) -> bool {
    bytes.iter().any(|&ch| ch.is_ascii_control() && !matches!(ch, b'\t' | b'\n' | b'\r'))
}
pub fn is_utf8_trail_byte(t: u8) -> bool { (0x80..=0xbf).contains(&t) }
pub fn is_valid_utf8(s: &[u8]) -> bool {
    let mut i = 0usize;
    while i < s.len() {
        let lead = s[i]; i += 1;
        if lead <= 0x7f { continue; }
        if lead < 0xc2 { return false; }
        else if lead <= 0xdf && i + 1 <= s.len() && is_utf8_trail_byte(s[i]) { i += 1; }
        else if (0xe0..=0xef).contains(&lead) && i + 2 <= s.len()
            && is_utf8_trail_byte(s[i]) && is_utf8_trail_byte(s[i + 1])
            && (lead != 0xe0 || s[i] >= 0xa0) && (lead != 0xed || s[i] < 0xa0) { i += 2; }
        else if (0xf0..=0xf4).contains(&lead) && i + 3 <= s.len()
            && is_utf8_trail_byte(s[i]) && is_utf8_trail_byte(s[i + 1])
            && is_utf8_trail_byte(s[i + 2])
            && (lead != 0xf0 || s[i] >= 0x90) && (lead != 0xf4 || s[i] < 0x90) { i += 3; }
        else { return false; }
    }
    true
}
pub fn conditional_print_as_text(s: &[u8]) -> Option<String> {
    if !contains_unprintable_control_codes(s) && is_valid_utf8(s) {
        Some(format!("\n    As Text: \"{}\"", String::from_utf8_lossy(s)))
    } else { None }
}
pub fn print_string_to(s: &str, print_utf8: bool) -> String {
    let codes: Vec<u32> = s.bytes().map(|b| b as u32).collect();
    let (mut out, fmt) = print_chars_as_string_to(&codes, CharKind::Char);
    if fmt == CharFormat::HexEscape && print_utf8 {
        if let Some(extra) = conditional_print_as_text(s.as_bytes()) { out.push_str(&extra); }
    }
    out
}
pub fn print_u16_string_to(s: &[u16]) -> String {
    print_chars_as_string_to(&s.iter().map(|&x| x as u32).collect::<Vec<_>>(), CharKind::Char16).0
}
pub fn print_u32_string_to(s: &[u32]) -> String { print_chars_as_string_to(s, CharKind::Char32).0 }
pub fn print_wide_string_to(s: &[u32]) -> String { print_chars_as_string_to(s, CharKind::Wide).0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printers() {
        assert_eq!(print_bytes_in_object_to(&[0xab, 0xcd, 1]), "3-byte object <AB-CD 01>");
        assert_eq!(print_to_u8(b'a'), "'a' (97, 0x61)");
        assert_eq!(print_to_u8(0), "'\\0'");
        assert_eq!(print_to_u8(7), "'\\a' (7)");
        assert_eq!(print_to_char32(0x1f600), "U+1F600");
        assert_eq!(print_string_to("hi\n", true), "\"hi\\n\"");
        assert!(is_valid_utf8("héllo".as_bytes()));
        assert!(!is_valid_utf8(&[0xc0, 0x80]));
        assert_eq!(universal_print_array_u8(b"foo\0"), "\"foo\"");
        assert!(universal_print_array_u8(b"foo").ends_with("(no terminating NUL)"));
        assert_eq!(print_c_string_to(None), "NULL");
        assert!(print_bytes_in_object_to(&vec![0u8; 200]).contains(" ... "));
    }
}
