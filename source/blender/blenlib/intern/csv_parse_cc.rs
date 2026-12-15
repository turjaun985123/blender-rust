// Rust port of upstream Blender file `source/blender/blenlib/intern/csv_parse.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Omissions: chunks are processed sequentially, not in parallel (same
// results and malformed-chunk fallback); fields borrow the input buffer.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/csv_parse.cc";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug)]
pub struct CsvParseOptions {
    pub delimiter: u8,
    pub quote: u8,
    pub quote_escape_chars: &'static [u8],
    pub chunk_size_bytes: i64,
}
impl Default for CsvParseOptions {
    fn default() -> Self {
        Self { delimiter: b',', quote: b'"', quote_escape_chars: b"\"\\",
               chunk_size_bytes: 64 * 1024 }
    }
}

/// A record view: `'x` is the borrow of the field-pointer array, `'a`
/// the lifetime of the input buffer the fields point into. Keeping
/// them separate is required: the array is a caller-owned scratch
/// `Vec` reused between chunks, while the fields borrow the buffer.
#[derive(Clone, Copy, Debug, Default)]
pub struct CsvRecord<'x, 'a> {
    fields: &'x [&'a [u8]],
}
impl<'x, 'a> CsvRecord<'x, 'a> {
    pub fn size(&self) -> i64 { self.fields.len() as i64 }
    pub fn field(&self, index: i64) -> &'a [u8] {
        self.fields.get(index as usize).copied().unwrap_or(&[])
    }
    pub fn field_str(&self, index: i64) -> &'a str {
        std::str::from_utf8(self.field(index)).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CsvRecords<'x, 'a> {
    offsets: &'x [i64],
    fields: &'x [&'a [u8]],
}
impl<'x, 'a> CsvRecords<'x, 'a> {
    pub fn size(&self) -> i64 { self.offsets.len().saturating_sub(1) as i64 }
    pub fn record(&self, index: i64) -> CsvRecord<'_, 'a> {
        let (a, b) = (self.offsets[index as usize], self.offsets[index as usize + 1]);
        CsvRecord { fields: &self.fields[a as usize..b as usize] }
    }
}

fn guess_next_record_start(buffer: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < buffer.len() {
        if buffer[i] == b'\n' { return i + 1; }
        i += 1;
    }
    buffer.len()
}

/// Split into ~chunk-sized pieces aligned to (guessed) record starts; a
/// guess can split a quoted multi-line field, detected later as malformed.
fn split_into_aligned_chunks<'a>(buffer: &'a [u8], approximate: i64) -> Vec<&'a [u8]> {
    let approximate = approximate.max(1) as usize;
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < buffer.len() {
        let end = guess_next_record_start(buffer, (start + approximate).min(buffer.len()));
        chunks.push(&buffer[start..end]);
        start = end;
    }
    chunks
}

pub mod detail {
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

    /// Append the fields of the record at `start`; return the next record's
    /// start, or None for a malformed (unclosed quoted) field.
    pub fn parse_record_fields<'a>(buffer: &'a [u8], start: usize, delimiter: u8, quote: u8,
                                   quote_escape_chars: &[u8],
                                   fields: &mut Vec<&'a [u8]>) -> Option<usize> {
        // After a delimiter, a following newline/EOF means a trailing empty field.
        fn trailing(buffer: &[u8], i: usize, fields: &mut Vec<&[u8]>) {
            if i >= buffer.len() || buffer[i] == b'\n' || buffer[i] == b'\r' {
                fields.push(&[]);
            }
        }
        let mut i = start;
        while i < buffer.len() {
            let c = buffer[i];
            if c == b'\n' { return Some(i + 1); }
            if c == b'\r' { i += 1; continue; }
            if c == delimiter {
                fields.push(&[]);
                i += 1;
                trailing(buffer, i, fields);
                continue;
            }
            if c == quote {
                i += 1;
                let end = find_end_of_quoted_field(buffer, i, quote, quote_escape_chars)?;
                fields.push(&buffer[i..end]);
                i = end;
                while i < buffer.len() {
                    match buffer[i] {
                        c if c == quote => i += 1,
                        c if c == delimiter => {
                            i += 1;
                            trailing(buffer, i, fields);
                            break;
                        }
                        b'\n' | b'\r' => break,
                        _ => i += 1,
                    }
                }
                continue;
            }
            let end = find_end_of_simple_field(buffer, i, delimiter);
            fields.push(&buffer[i..end]);
            i = end;
            while i < buffer.len() {
                match buffer[i] {
                    c if c == delimiter => {
                        i += 1;
                        trailing(buffer, i, fields);
                        break;
                    }
                    b'\n' | b'\r' => break,
                    _ => unreachable!("simple field ends at delimiter/newline"),
                }
            }
        }
        Some(buffer.len())
    }
}

fn parse_records<'a>(buffer: &'a [u8], options: &CsvParseOptions,
                     offsets: &mut Vec<i64>, fields: &mut Vec<&'a [u8]>) -> bool {
    offsets.clear();
    fields.clear();
    offsets.push(0);
    let mut start = 0;
    while start < buffer.len() {
        let Some(next) = detail::parse_record_fields(
            buffer, start, options.delimiter, options.quote,
            options.quote_escape_chars, fields) else {
            return false;
        };
        if fields.len() as i64 > *offsets.last().unwrap() {
            offsets.push(fields.len() as i64); // empty lines are skipped
        }
        start = next;
    }
    true
}

/// Parse header + data records in chunks. `process_header` runs once;
/// `process_records` runs per chunk (results in order), and may run twice
/// for the same records if a chunk split a multi-line field and the whole
/// buffer is reparsed. None = malformed input.
pub fn parse_csv_in_chunks<'a, ChunkT>(
    buffer: &'a [u8],
    options: &CsvParseOptions,
    process_header: &mut dyn for<'x> FnMut(&CsvRecord<'x, 'a>),
    process_records: &mut dyn for<'x> FnMut(&CsvRecords<'x, 'a>) -> ChunkT,
) -> Option<Vec<ChunkT>> {
    let mut header_fields: Vec<&'a [u8]> = Vec::new();
    let first_data = detail::parse_record_fields(
        buffer, 0, options.delimiter, options.quote,
        options.quote_escape_chars, &mut header_fields)?;
    process_header(&CsvRecord { fields: &header_fields });

    let data = &buffer[first_data..];
    let chunks = split_into_aligned_chunks(data, options.chunk_size_bytes);
    let mut results = Vec::new();
    let (mut offsets, mut fields): (Vec<i64>, Vec<&'a [u8]>) = (Vec::new(), Vec::new());
    let mut malformed = false;
    for chunk in chunks {
        if !parse_records(chunk, options, &mut offsets, &mut fields) {
            malformed = true;
            break;
        }
        results.push(process_records(&CsvRecords { offsets: &offsets, fields: &fields }));
    }
    if malformed {
        results.clear();
        if !parse_records(data, options, &mut offsets, &mut fields) {
            return None;
        }
        results.push(process_records(&CsvRecords { offsets: &offsets, fields: &fields }));
    }
    Some(results)
}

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

#[cfg(test)]
mod tests {
    use super::*;
    fn parse_all(csv: &str, chunk: i64) -> Option<(Vec<String>, Vec<Vec<String>>)> {
        let opts = CsvParseOptions { chunk_size_bytes: chunk, ..Default::default() };
        let mut header = Vec::new();
        let rows = parse_csv_in_chunks(csv.as_bytes(), &opts,
            &mut |rec| header = (0..rec.size()).map(|i| rec.field_str(i).to_string()).collect(),
            &mut |recs| (0..recs.size()).map(|r| {
                let rec = recs.record(r);
                (0..rec.size()).map(|i| rec.field_str(i).to_string()).collect::<Vec<_>>()
            }).collect::<Vec<_>>())?;
        Some((header, rows.into_iter().flatten().collect()))
    }
    #[test]
    fn basic_and_quoted() {
        let (h, rows) = parse_all("a,b,c\n1,2,3\n\"x,y\",,\"q\"\"z\"\n", 1024).unwrap();
        assert_eq!(h, vec!["a", "b", "c"]);
        assert_eq!(rows, vec![vec!["1", "2", "3"], vec!["x,y", "", "q\"\"z"]]);
    }
    #[test]
    fn multiline_and_malformed() {
        // Tiny chunks split the quoted field: fallback must still parse it.
        let (_, rows) = parse_all("h\n\"line1\nline2\"\n", 4).unwrap();
        assert_eq!(rows, vec![vec!["line1\nline2"]]);
        assert!(parse_all("h\n\"unclosed\n", 1024).is_none());
        let (_, rows) = parse_all("a,b\r\n1,\r\n\r\n2,3", 1024).unwrap();
        assert_eq!(rows, vec![vec!["1", ""], vec!["2", "3"]]);
    }
}
