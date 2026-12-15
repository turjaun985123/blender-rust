//! Rust port of upstream Blender file `source/blender/blenlib/BLI_csv_parse.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Omissions: chunked parallel entry point lives in intern/csv_parse_cc.rs;
//! fields borrow the input buffer as byte slices instead of Span<char>.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_csv_parse.hh";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written-partial";

/// Fields of one record (usually one line).
#[derive(Clone, Copy, Debug, Default)]
pub struct CsvRecord<'a> {
    fields: &'a [&'a [u8]],
}
impl<'a> CsvRecord<'a> {
    pub fn new(fields: &'a [&'a [u8]]) -> Self { Self { fields } }
    pub fn size(&self) -> i64 { self.fields.len() as i64 }
    pub fn index_range(&self) -> std::ops::Range<i64> { 0..self.size() }
    /// Empty slice when the index is out of range (upstream behaviour).
    pub fn field(&self, index: i64) -> &'a [u8] {
        debug_assert!(index >= 0);
        self.fields.get(index as usize).copied().unwrap_or(&[])
    }
    pub fn field_str(&self, index: i64) -> &'a str {
        std::str::from_utf8(self.field(index)).unwrap_or("")
    }
}

/// Fields of many records, addressed through record offsets.
#[derive(Clone, Copy, Debug)]
pub struct CsvRecords<'a> {
    offsets: &'a [i64],
    fields: &'a [&'a [u8]],
}
impl<'a> CsvRecords<'a> {
    pub fn new(offsets: &'a [i64], fields: &'a [&'a [u8]]) -> Self {
        Self { offsets, fields }
    }
    pub fn size(&self) -> i64 { self.offsets.len().saturating_sub(1) as i64 }
    pub fn index_range(&self) -> std::ops::Range<i64> { 0..self.size() }
    pub fn record(&self, index: i64) -> CsvRecord<'a> {
        let (a, b) = (self.offsets[index as usize], self.offsets[index as usize + 1]);
        CsvRecord::new(&self.fields[a as usize..b as usize])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CsvParseOptions {
    pub delimiter: u8,
    pub quote: u8,
    /// Chars that may escape the quote; default `""` and `\"` both work.
    pub quote_escape_chars: &'static [u8],
    /// Approximate bytes per chunk when splitting for parallel parsing.
    pub chunk_size_bytes: i64,
}
impl Default for CsvParseOptions {
    fn default() -> Self {
        Self { delimiter: b',', quote: b'"', quote_escape_chars: b"\"\\",
               chunk_size_bytes: 64 * 1024 }
    }
}

/// Replace escaped quotes (`""`, `\"`) with the quote char. Borrows the
/// input when nothing needs unescaping.
pub fn unescape_field<'a>(s: &'a str, options: &CsvParseOptions) -> std::borrow::Cow<'a, str> {
    let bytes = s.as_bytes();
    if !bytes.iter().any(|c| options.quote_escape_chars.contains(c)) {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if options.quote_escape_chars.contains(&bytes[i])
            && i + 1 < bytes.len() && bytes[i + 1] == options.quote {
            out.push(options.quote);
            i += 2;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    std::borrow::Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

pub mod detail {
    /// Index of the next delimiter/newline at or after `start`.
    pub fn find_end_of_simple_field(buffer: &[u8], start: usize, delimiter: u8) -> usize {
        let mut i = start;
        while i < buffer.len() {
            if buffer[i] == delimiter || buffer[i] == b'\n' || buffer[i] == b'\r' {
                return i;
            }
            i += 1;
        }
        buffer.len()
    }
    /// Index of the closing quote, or None if the field is malformed.
    /// `start` is just after the opening quote.
    pub fn find_end_of_quoted_field(buffer: &[u8], start: usize, quote: u8,
                                    escape_chars: &[u8]) -> Option<usize> {
        let mut i = start;
        while i < buffer.len() {
            if escape_chars.contains(&buffer[i])
                && i + 1 < buffer.len() && buffer[i + 1] == quote {
                i += 2;
                continue;
            }
            if buffer[i] == quote { return Some(i); }
            i += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_access() {
        let fields: Vec<&[u8]> = vec![b"a", b"bb"];
        let rec = CsvRecord::new(&fields);
        assert_eq!(rec.size(), 2);
        assert_eq!(rec.field_str(1), "bb");
        assert_eq!(rec.field_str(9), "");
        let offsets = [0, 2, 2];
        let records = CsvRecords::new(&offsets, &fields);
        assert_eq!(records.size(), 2);
        assert_eq!(records.record(0).field_str(0), "a");
    }
    #[test]
    fn unescape() {
        let opts = CsvParseOptions::default();
        assert_eq!(unescape_field("plain", &opts), "plain");
        assert_eq!(unescape_field("a\"\"b", &opts), "a\"b");
        assert_eq!(unescape_field("a\\\"b", &opts), "a\"b");
    }
}
