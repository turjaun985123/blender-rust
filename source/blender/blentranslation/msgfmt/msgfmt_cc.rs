//! `msgfmt`: convert a textual gettext catalog (`.po`) into a binary
//! GNU catalog (`.mo`). A deliberately simple implementation of the
//! GNU tool: fuzzy and untranslated entries are dropped, plural forms
//! are NUL-joined, contexts are joined to msgids with `\x04`, and the
//! output index tables are sorted by key with no hash table.
//!
//! File reading/writing are recorded as actions (`make` takes injected
//! IO); parsing, unescaping and binary generation are implemented here.
//! Input encoding is assumed UTF-8.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/msgfmt/msgfmt.cc";
pub const ORIGINAL_LINES: u32 = 400;
pub const STATUS: &str = "written";

pub const MO_MAGIC: u32 = 0x9504_12de;
pub const CONTEXT_SEPARATOR: char = '\u{4}';
pub const EXIT_SUCCESS: i32 = 0;
pub const EXIT_FAILURE: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SectionType {
    #[default]
    None = 0,
    Ctx = 1,
    Id = 2,
    Str = 3,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub ctxt: String,
    pub id: String,
    pub string: String,
    pub is_fuzzy: bool,
}

impl Message {
    pub fn clear(&mut self) {
        self.ctxt.clear();
        self.id.clear();
        self.string.clear();
        self.is_fuzzy = false;
    }
    /// Stored `.mo` key: bare msgid, or `ctxt \x04 msgid`.
    pub fn key(&self) -> String {
        if self.ctxt.is_empty() {
            self.id.clone()
        } else {
            format!("{}{CONTEXT_SEPARATOR}{}", self.ctxt, self.id)
        }
    }
}

/// Unescape a quoted `.po` string fragment in place semantics:
/// `\\`, `\n`, `\t` map to the control characters, any other escaped
/// character loses its backslash, a trailing backslash is dropped,
/// and surrounding double quotes are stripped when both are present.
pub fn unescape(input: &str) -> String {
    let bytes: Vec<char> = input.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(bytes.len());
    let mut next = 0;
    while next < bytes.len() {
        if bytes[next] == '\\' {
            if next == bytes.len() - 1 {
                // Trailing escape char: dropped.
                next += 1;
                continue;
            }
            match bytes[next + 1] {
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                other => out.push(other),
            }
            next += 2;
        } else {
            out.push(bytes[next]);
            next += 1;
        }
    }
    let s: String = out.into_iter().collect();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1].to_string()
    } else {
        s
    }
}

/// Little-endian u32 serialisation (the `.mo` layout this tool emits,
/// regardless of host byte order as written byte by byte upstream).
pub fn uint32_to_bytes(value: u32) -> [u8; 4] {
    value.to_le_bytes()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offset {
    pub key_offset: u32,
    pub key_len: u32,
    pub val_offset: u32,
    pub val_len: u32,
}

/// Layout arithmetic for the generated file: 7-word header, key index,
/// value index, key strings, value strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoLayout {
    pub num_keys: u32,
    pub idx_keystart: u32,
    pub idx_valstart: u32,
    pub keystart: u32,
    pub valstart: u32,
    pub total_size: u32,
}

pub fn mo_layout(num_keys: u32, tot_keys_len: u32, tot_vals_len: u32) -> MoLayout {
    let idx_keystart = 7 * 4;
    let idx_valstart = idx_keystart + 8 * num_keys;
    let keystart = idx_valstart + 8 * num_keys;
    let valstart = keystart + tot_keys_len;
    MoLayout {
        num_keys,
        idx_keystart,
        idx_valstart,
        keystart,
        valstart,
        total_size: valstart + tot_vals_len,
    }
}

/// Generate the binary `.mo` image for a key->translation map. Keys
/// are sorted; each string is NUL-terminated in the file, the NUL not
/// counting into its recorded length. Header hash-table fields are 0.
pub fn generate(messages: &BTreeMap<String, String>) -> Vec<u8> {
    let items: Vec<(&String, &String)> = messages.iter().collect();
    let num_keys = items.len() as u32;
    let mut offsets = Vec::with_capacity(items.len());
    let (mut tot_keys_len, mut tot_vals_len) = (0u32, 0u32);
    for (key, value) in &items {
        offsets.push(Offset {
            key_offset: tot_keys_len,
            key_len: key.len() as u32,
            val_offset: tot_vals_len,
            val_len: value.len() as u32,
        });
        tot_keys_len += key.len() as u32 + 1;
        tot_vals_len += value.len() as u32 + 1;
    }
    let layout = mo_layout(num_keys, tot_keys_len, tot_vals_len);
    let mut output = vec![0u8; layout.total_size as usize];
    let mut write_u32 = |pos: usize, value: u32, output: &mut Vec<u8>| {
        output[pos..pos + 4].copy_from_slice(&uint32_to_bytes(value));
    };
    // Header.
    write_u32(0, MO_MAGIC, &mut output);
    write_u32(4, 0, &mut output); // version
    write_u32(8, num_keys, &mut output);
    write_u32(12, layout.idx_keystart, &mut output);
    write_u32(16, layout.idx_valstart, &mut output);
    write_u32(20, 0, &mut output); // hash table size
    write_u32(24, 0, &mut output); // hash table offset
    // Index tables and string pools.
    for (i, ((key, value), off)) in items.iter().zip(&offsets).enumerate() {
        let ik = layout.idx_keystart as usize + i * 8;
        write_u32(ik, off.key_len, &mut output);
        write_u32(ik + 4, off.key_offset + layout.keystart, &mut output);
        let iv = layout.idx_valstart as usize + i * 8;
        write_u32(iv, off.val_len, &mut output);
        write_u32(iv + 4, off.val_offset + layout.valstart, &mut output);
        let k = (off.key_offset + layout.keystart) as usize;
        output[k..k + key.len()].copy_from_slice(key.as_bytes());
        let v = (off.val_offset + layout.valstart) as usize;
        output[v..v + value.len()].copy_from_slice(value.as_bytes());
    }
    output
}

/// Add a finished message to the map: fuzzy entries and empty
/// translations are skipped. The message is always cleared.
pub fn add(messages: &mut BTreeMap<String, String>, msg: &mut Message) {
    if !msg.is_fuzzy && !msg.string.is_empty() {
        messages.insert(msg.key(), std::mem::take(&mut msg.string));
    }
    msg.clear();
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl ParseError {
    fn at(line: usize, message: &str) -> Self {
        Self { line, message: message.to_string() }
    }
    /// Upstream diagnostic shape: `<what> on <file>:<line>`.
    pub fn format(&self, input_file_name: &str) -> String {
        format!("{} on {input_file_name}:{}", self.message, self.line)
    }
}

/// Parse `.po` lines into the message map. Continuation lines append
/// to the current section; a comment or blank line after `msgstr`
/// closes the entry; `#, fuzzy` marks the next entry fuzzy; plural
/// msgids/msgstrs are joined with NUL separators.
pub fn parse_po<'a>(
    lines: impl IntoIterator<Item = &'a str>,
) -> Result<BTreeMap<String, String>, ParseError> {
    let mut messages = BTreeMap::new();
    let mut section = SectionType::None;
    let mut is_plural = false;
    let mut msg = Message::default();

    for (index, raw_line) in lines.into_iter().enumerate() {
        let lno = index + 1;
        let mut l = raw_line;
        if l.is_empty() {
            continue;
        }
        if l.starts_with('#') {
            if section == SectionType::Str {
                add(&mut messages, &mut msg);
                section = SectionType::None;
            }
            if l.len() > 1 && l.as_bytes()[1] == b',' && l.contains("fuzzy") {
                msg.is_fuzzy = true;
            }
            continue;
        }
        if let Some(rest) = l.strip_prefix("msgctxt") {
            if section == SectionType::Str {
                add(&mut messages, &mut msg);
                section = SectionType::None;
            }
            if !matches!(section, SectionType::None | SectionType::Str) {
                return Err(ParseError::at(lno, "msgctxt not at start of new message"));
            }
            section = SectionType::Ctx;
            l = rest;
            msg.clear();
        } else if let Some(rest) = l.strip_prefix("msgid_plural") {
            if section != SectionType::Id {
                return Err(ParseError::at(lno, "msgid_plural not preceded by msgid"));
            }
            l = rest;
            msg.id.push('\0');
            is_plural = true;
        } else if let Some(rest) = l.strip_prefix("msgid") {
            if section == SectionType::Str {
                add(&mut messages, &mut msg);
            }
            if section != SectionType::Ctx {
                msg.clear();
            }
            section = SectionType::Id;
            l = rest;
            is_plural = false;
        } else if let Some(rest) = l.strip_prefix("msgstr") {
            l = rest;
            section = SectionType::Str;
            if l.starts_with('[') {
                if !is_plural {
                    return Err(ParseError::at(lno, "plural without msgid_plural"));
                }
                let Some(close) = l.find(']') else {
                    return Err(ParseError::at(lno, "Syntax error"));
                };
                l = &l[close + 1..];
                if !msg.string.is_empty() {
                    msg.string.push('\0');
                }
            } else if is_plural {
                return Err(ParseError::at(lno, "indexed msgstr required for plural"));
            }
        }
        let trimmed = l.trim();
        if trimmed.is_empty() {
            if section == SectionType::Str {
                add(&mut messages, &mut msg);
            }
            section = SectionType::None;
            continue;
        }
        let fragment = unescape(trimmed);
        match section {
            SectionType::Ctx => msg.ctxt.push_str(&fragment),
            SectionType::Id => msg.id.push_str(&fragment),
            SectionType::Str => msg.string.push_str(&fragment),
            SectionType::None => return Err(ParseError::at(lno, "Syntax error")),
        }
    }
    if section == SectionType::Str {
        add(&mut messages, &mut msg);
    }
    Ok(messages)
}

/// Recorded IO actions for `make`.
pub trait MsgfmtIo {
    fn read_lines(&mut self, input_file_name: &str) -> Vec<String>;
    fn write_bytes(&mut self, output_file_name: &str, bytes: &[u8]);
    fn report_error(&mut self, message: &str);
}

pub fn make(io: &mut dyn MsgfmtIo, input_file_name: &str, output_file_name: &str) -> i32 {
    let lines = io.read_lines(input_file_name);
    match parse_po(lines.iter().map(String::as_str)) {
        Ok(messages) => {
            let output = generate(&messages);
            io.write_bytes(output_file_name, &output);
            EXIT_SUCCESS
        }
        Err(err) => {
            io.report_error(&err.format(input_file_name));
            EXIT_FAILURE
        }
    }
}

/// `main`: exactly `<input.po> <output.mo>` after the program name.
pub fn main(io: &mut dyn MsgfmtIo, argv: &[String]) -> i32 {
    if argv.len() != 3 {
        io.report_error(&format!(
            "Usage: {} <input.po> <output.mo>",
            argv.first().map_or("msgfmt", String::as_str)
        ));
        return EXIT_FAILURE;
    }
    make(io, &argv[1], &argv[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_rules() {
        assert_eq!(unescape(r#""hello""#), "hello");
        assert_eq!(unescape(r#""a\nb\tc\\d""#), "a\nb\tc\\d");
        assert_eq!(unescape(r#""a\"b""#), "a\"b");
        assert_eq!(unescape(r#""trailing\""#), "trailing");
        assert_eq!(unescape("unquoted"), "unquoted");
    }

    const PO: &str = "\
# header
msgid \"\"
msgstr \"Content-Type: text/plain; charset=UTF-8\\n\"

msgctxt \"Object\"
msgid \"Cube\"
msgstr \"Cubo\"

#, fuzzy
msgid \"Sphere\"
msgstr \"Esfera\"

msgid \"Untranslated\"
msgstr \"\"

msgid \"one %d thing\"
msgid_plural \"many %d things\"
msgstr[0] \"una cosa\"
msgstr[1] \"muchas cosas\"

msgid \"multi\"
\"line id\"
msgstr \"multi\"
\"line str\"
";

    #[test]
    fn parse_catalog() {
        let messages = parse_po(PO.lines()).unwrap();
        assert_eq!(messages.get("").map(String::as_str),
                   Some("Content-Type: text/plain; charset=UTF-8\n"));
        assert_eq!(messages.get("Object\u{4}Cube").map(String::as_str), Some("Cubo"));
        // Fuzzy and untranslated entries are dropped.
        assert!(!messages.contains_key("Sphere"));
        assert!(!messages.contains_key("Untranslated"));
        assert_eq!(
            messages.get("one %d thing\0many %d things").map(String::as_str),
            Some("una cosa\0muchas cosas")
        );
        assert_eq!(messages.get("multiline id").map(String::as_str), Some("multiline str"));
        assert_eq!(messages.len(), 4);
    }

    #[test]
    fn parse_errors() {
        let err = parse_po(["msgid_plural \"x\""].into_iter()).unwrap_err();
        assert_eq!(err.format("in.po"), "msgid_plural not preceded by msgid on in.po:1");
        let err = parse_po(["msgid \"a\"", "msgstr[0] \"b\""].into_iter()).unwrap_err();
        assert_eq!(err.message, "plural without msgid_plural");
        let err = parse_po(["msgid \"a\"", "msgid_plural \"b\"", "msgstr \"c\""].into_iter())
            .unwrap_err();
        assert_eq!(err.message, "indexed msgstr required for plural");
        let err = parse_po(["\"orphan\""].into_iter()).unwrap_err();
        assert_eq!(err.message, "Syntax error");
    }

    #[test]
    fn generate_layout_and_content() {
        let mut messages = BTreeMap::new();
        messages.insert("Cube".to_string(), "Cubo".to_string());
        messages.insert("".to_string(), "charset=UTF-8".to_string());
        let out = generate(&messages);
        let read_u32 = |pos: usize| u32::from_le_bytes(out[pos..pos + 4].try_into().unwrap());
        assert_eq!(read_u32(0), MO_MAGIC);
        assert_eq!(read_u32(8), 2);
        assert_eq!(read_u32(12), 28);
        assert_eq!(read_u32(16), 28 + 16);
        assert_eq!(read_u32(20), 0);
        // Keys sorted: "" first, then "Cube".
        let key0_off = read_u32(28 + 4) as usize;
        assert_eq!(read_u32(28), 0);
        assert_eq!(out[key0_off], 0);
        let key1_len = read_u32(28 + 8) as usize;
        let key1_off = read_u32(28 + 12) as usize;
        assert_eq!(&out[key1_off..key1_off + key1_len], b"Cube");
        let val1_len = read_u32(44 + 8) as usize;
        let val1_off = read_u32(44 + 12) as usize;
        assert_eq!(&out[val1_off..val1_off + val1_len], b"Cubo");
        // Layout helper agrees with the emitted size.
        assert_eq!(mo_layout(2, 6, 19).total_size as usize, out.len());
    }

    struct FakeIo {
        lines: Vec<String>,
        written: Vec<(String, Vec<u8>)>,
        errors: Vec<String>,
    }
    impl MsgfmtIo for FakeIo {
        fn read_lines(&mut self, _input: &str) -> Vec<String> {
            self.lines.clone()
        }
        fn write_bytes(&mut self, output: &str, bytes: &[u8]) {
            self.written.push((output.to_string(), bytes.to_vec()));
        }
        fn report_error(&mut self, message: &str) {
            self.errors.push(message.to_string());
        }
    }

    #[test]
    fn make_and_main() {
        let mut io = FakeIo {
            lines: PO.lines().map(str::to_string).collect(),
            written: Vec::new(),
            errors: Vec::new(),
        };
        assert_eq!(main(&mut io, &["msgfmt".into()]), EXIT_FAILURE);
        assert!(io.errors[0].starts_with("Usage: msgfmt"));
        assert_eq!(
            main(&mut io, &["msgfmt".into(), "in.po".into(), "out.mo".into()]),
            EXIT_SUCCESS
        );
        assert_eq!(io.written.len(), 1);
        assert_eq!(io.written[0].0, "out.mo");
        assert_eq!(&io.written[0].1[0..4], &MO_MAGIC.to_le_bytes());
    }
}
