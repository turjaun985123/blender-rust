//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_toml_byte_string.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Byte-string TOML conversion: valid UTF-8 stays a string, invalid
//! bytes become an array of string spans and byte integers (RFC 3629
//! sequence validation, rejecting overlong/surrogate forms).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_toml_byte_string.hh";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct TomlByteString(pub Vec<u8>);
impl TomlByteString {
    pub fn new(bytes: Vec<u8>) -> Self { Self(bytes) }
    pub fn from_str(s: &str) -> Self { Self(s.as_bytes().to_vec()) }
    pub fn as_bytes(&self) -> &[u8] { &self.0 }
}
impl From<&str> for TomlByteString { fn from(s: &str) -> Self { Self::from_str(s) } }
impl From<String> for TomlByteString { fn from(s: String) -> Self { Self(s.into_bytes()) } }
#[derive(Clone, Debug, PartialEq)]
pub enum TomlValue { Str(String), Array(Vec<TomlArrayItem>) }
#[derive(Clone, Debug, PartialEq)]
pub enum TomlArrayItem { Str(String), Byte(i64) }
struct Range { lead_min: u8, lead_max: u8, next_min: u8, next_max: u8, len: usize }
const RANGES: &[Range] = &[
    Range { lead_min: 0xc2, lead_max: 0xdf, next_min: 0x80, next_max: 0xbf, len: 2 },
    Range { lead_min: 0xe0, lead_max: 0xe0, next_min: 0xa0, next_max: 0xbf, len: 3 },
    Range { lead_min: 0xe1, lead_max: 0xec, next_min: 0x80, next_max: 0xbf, len: 3 },
    Range { lead_min: 0xed, lead_max: 0xed, next_min: 0x80, next_max: 0x9f, len: 3 },
    Range { lead_min: 0xee, lead_max: 0xef, next_min: 0x80, next_max: 0xbf, len: 3 },
    Range { lead_min: 0xf0, lead_max: 0xf0, next_min: 0x90, next_max: 0xbf, len: 4 },
    Range { lead_min: 0xf1, lead_max: 0xf3, next_min: 0x80, next_max: 0xbf, len: 4 },
    Range { lead_min: 0xf4, lead_max: 0xf4, next_min: 0x80, next_max: 0x8f, len: 4 },
];
/// Length of the RFC 3629 UTF-8 sequence at `s`, or 0 when invalid.
pub fn utf8_sequence_len(s: &[u8]) -> usize {
    if s.is_empty() { return 0; }
    let c = s[0];
    if c < 0x80 { return 1; }
    for r in RANGES {
        if c < r.lead_min || c > r.lead_max { continue; }
        if s.len() < r.len { return 0; }
        if s[1] < r.next_min || s[1] > r.next_max { return 0; }
        for i in 2..r.len { if s[i] & 0xc0 != 0x80 { return 0; } }
        return r.len;
    }
    0
}
pub fn into_toml(str: &TomlByteString) -> TomlValue {
    let bytes = &str.0;
    let mut items: Vec<TomlArrayItem> = Vec::new();
    let mut span_beg = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let len = utf8_sequence_len(&bytes[i..]);
        if len > 0 { i += len; continue; }
        if i != span_beg {
            items.push(TomlArrayItem::Str(
                String::from_utf8_lossy(&bytes[span_beg..i]).into_owned()));
        }
        items.push(TomlArrayItem::Byte(bytes[i] as i64));
        i += 1; span_beg = i;
    }
    if items.is_empty() {
        return TomlValue::Str(String::from_utf8_lossy(bytes).into_owned());
    }
    if span_beg != bytes.len() {
        items.push(TomlArrayItem::Str(
            String::from_utf8_lossy(&bytes[span_beg..]).into_owned()));
    }
    TomlValue::Array(items)
}
pub fn from_toml(value: &TomlValue) -> Result<TomlByteString, String> {
    match value {
        TomlValue::Str(s) => Ok(TomlByteString::from_str(s)),
        TomlValue::Array(items) => {
            let mut out: Vec<u8> = Vec::new();
            for item in items {
                match item {
                    TomlArrayItem::Str(s) => out.extend_from_slice(s.as_bytes()),
                    TomlArrayItem::Byte(b) => {
                        if *b < 1 || *b > 255 {
                            return Err("Invalid byte: expected a string or an integer (1-255)".into());
                        }
                        out.push(*b as u8);
                    }
                }
            }
            Ok(TomlByteString(out))
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn roundtrip() {
        let valid = TomlByteString::from_str("/tmp/Café");
        assert!(matches!(into_toml(&valid), TomlValue::Str(_)));
        let invalid = TomlByteString::new(b"/tmp/Caf\xe9".to_vec());
        let v = into_toml(&invalid);
        assert_eq!(v, TomlValue::Array(vec![
            TomlArrayItem::Str("/tmp/Caf".into()), TomlArrayItem::Byte(233)]));
        assert_eq!(from_toml(&v).unwrap(), invalid);
        assert!(from_toml(&TomlValue::Array(vec![TomlArrayItem::Byte(0)])).is_err());
        assert_eq!(utf8_sequence_len(&[0xed, 0xa0, 0x80]), 0); // surrogate
    }
}
