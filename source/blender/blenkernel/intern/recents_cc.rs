//! Recents: persisted UI state stored as TOML, organised in named sections
//! with built-in defaults.
//!
//! Lookup order for a key: user value, per-key built-in default, the user's
//! section-level `_default`, the built-in section-level `_default`, then the
//! type's default. A present-but-wrong-typed value yields the type default
//! immediately (no fall-through), matching upstream.
//!
//! The TOML reader/writer here covers the subset this module produces and
//! consumes: tables (including quoted section names), strings, booleans,
//! integers, floats, arrays and inline tables. Non-UTF8 byte strings are
//! stored as arrays of string spans and byte values, as upstream.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/recents.cc";
pub const ORIGINAL_LINES: u32 = 428;
pub const STATUS: &str = "written-partial: full TOML 1.0 parsing/formatting (datetimes, multiline strings, dotted keys) is reduced to the subset recents files use; appdir config folder is caller-supplied";

pub const RECENTS_FILE: &str = "recents.toml";
/// `BLENDER_VERSION` (BKE_blender_version.h).
pub const BLENDER_VERSION: i64 = 504;

#[derive(Debug, Clone, PartialEq)]
pub enum TomlValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<TomlValue>),
    Table(BTreeMap<String, TomlValue>),
}

impl TomlValue {
    pub fn as_table(&self) -> Option<&BTreeMap<String, TomlValue>> {
        match self {
            TomlValue::Table(table) => Some(table),
            _ => None,
        }
    }
    pub fn is_empty_table(&self) -> bool {
        matches!(self, TomlValue::Table(table) if table.is_empty())
    }
}

/// A string that may contain arbitrary bytes (e.g. non-UTF8 paths).
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TomlByteString(pub Vec<u8>);

impl TomlByteString {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl From<&str> for TomlByteString {
    fn from(s: &str) -> Self {
        Self(s.as_bytes().to_vec())
    }
}

/// Length of the valid UTF-8 sequence starting at `bytes`, 0 when invalid.
/// Follows RFC 3629 ranges (rejects overlong forms and surrogates), which
/// is what TOML requires.
fn utf8_sequence_len(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    let first = bytes[0];
    if first < 0x80 {
        return 1;
    }
    // (lead min, lead max, second min, second max, total length)
    const RANGES: [(u8, u8, u8, u8, usize); 8] = [
        (0xc2, 0xdf, 0x80, 0xbf, 2),
        (0xe0, 0xe0, 0xa0, 0xbf, 3),
        (0xe1, 0xec, 0x80, 0xbf, 3),
        (0xed, 0xed, 0x80, 0x9f, 3),
        (0xee, 0xef, 0x80, 0xbf, 3),
        (0xf0, 0xf0, 0x90, 0xbf, 4),
        (0xf1, 0xf3, 0x80, 0xbf, 4),
        (0xf4, 0xf4, 0x80, 0x8f, 4),
    ];
    for (lead_min, lead_max, next_min, next_max, len) in RANGES {
        if first < lead_min || first > lead_max {
            continue;
        }
        if bytes.len() < len {
            return 0;
        }
        if bytes[1] < next_min || bytes[1] > next_max {
            return 0;
        }
        for byte in &bytes[2..len] {
            if byte & 0xc0 != 0x80 {
                return 0;
            }
        }
        return len;
    }
    0
}

pub fn byte_string_to_toml(value: &TomlByteString) -> TomlValue {
    let bytes = &value.0;
    let mut items: Vec<TomlValue> = Vec::new();
    let mut span_begin = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let len = utf8_sequence_len(&bytes[i..]);
        if len > 0 {
            i += len;
            continue;
        }
        if i != span_begin {
            items.push(TomlValue::String(
                String::from_utf8_lossy(&bytes[span_begin..i]).into_owned(),
            ));
        }
        items.push(TomlValue::Integer(bytes[i] as i64));
        i += 1;
        span_begin = i;
    }
    if items.is_empty() {
        return TomlValue::String(String::from_utf8_lossy(bytes).into_owned());
    }
    if span_begin != bytes.len() {
        items.push(TomlValue::String(
            String::from_utf8_lossy(&bytes[span_begin..]).into_owned(),
        ));
    }
    TomlValue::Array(items)
}

pub fn byte_string_from_toml(value: &TomlValue) -> Option<TomlByteString> {
    match value {
        TomlValue::String(s) => Some(TomlByteString(s.as_bytes().to_vec())),
        TomlValue::Array(items) => {
            let mut bytes = Vec::new();
            for item in items {
                match item {
                    TomlValue::String(s) => bytes.extend_from_slice(s.as_bytes()),
                    TomlValue::Integer(n) if (1..=255).contains(n) => bytes.push(*n as u8),
                    _ => return None,
                }
            }
            Some(TomlByteString(bytes))
        }
        _ => None,
    }
}

/// Conversion between Rust types and TOML values, for `Section::get/set`.
pub trait RecentsValue: Sized + Default {
    fn from_toml(value: &TomlValue) -> Option<Self>;
    fn into_toml(self) -> TomlValue;
}

impl RecentsValue for String {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::String(s) => Some(s.clone()),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::String(self)
    }
}

impl RecentsValue for char {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::String(s) if s.chars().count() == 1 => s.chars().next(),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::String(self.to_string())
    }
}

impl RecentsValue for bool {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::Boolean(self)
    }
}

macro_rules! int_value {
    ($($t:ty),*) => {$(
        impl RecentsValue for $t {
            fn from_toml(value: &TomlValue) -> Option<Self> {
                match value {
                    TomlValue::Integer(n) => <$t>::try_from(*n).ok(),
                    _ => None,
                }
            }
            fn into_toml(self) -> TomlValue {
                TomlValue::Integer(self as i64)
            }
        }
    )*};
}
int_value!(i16, u16, i32, u32, i64, u64);

impl RecentsValue for f32 {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::Float(f) => Some(*f as f32),
            TomlValue::Integer(n) => Some(*n as f32),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::Float(self as f64)
    }
}

impl RecentsValue for f64 {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::Float(f) => Some(*f),
            TomlValue::Integer(n) => Some(*n as f64),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::Float(self)
    }
}

impl<T: RecentsValue> RecentsValue for Vec<T> {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        match value {
            TomlValue::Array(items) => items.iter().map(T::from_toml).collect(),
            _ => None,
        }
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::Array(self.into_iter().map(T::into_toml).collect())
    }
}

impl RecentsValue for TomlByteString {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        byte_string_from_toml(value)
    }
    fn into_toml(self) -> TomlValue {
        byte_string_to_toml(&self)
    }
}

impl<V: RecentsValue> RecentsValue for BTreeMap<String, V> {
    fn from_toml(value: &TomlValue) -> Option<Self> {
        let table = value.as_table()?;
        let mut out = BTreeMap::new();
        for (key, item) in table {
            out.insert(key.clone(), V::from_toml(item)?);
        }
        Some(out)
    }
    fn into_toml(self) -> TomlValue {
        TomlValue::Table(
            self.into_iter()
                .map(|(key, value)| (key, value.into_toml()))
                .collect(),
        )
    }
}

// ---- TOML subset parser ----

struct Parser<'a> {
    text: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.text.len() && matches!(self.text[self.pos], b' ' | b'\t') {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    fn parse_string(&mut self) -> Result<String, String> {
        let quote = self.peek().ok_or("unexpected end")?;
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.peek().ok_or("unterminated string")?;
            self.pos += 1;
            if byte == quote {
                return Ok(out);
            }
            if quote == b'"' && byte == b'\\' {
                let esc = self.peek().ok_or("unterminated escape")?;
                self.pos += 1;
                match esc {
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    b'r' => out.push('\r'),
                    b'\\' => out.push('\\'),
                    b'"' => out.push('"'),
                    b'u' => {
                        let hex = std::str::from_utf8(
                            self.text.get(self.pos..self.pos + 4).ok_or("bad \\u")?,
                        )
                        .map_err(|_| "bad \\u")?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                        out.push(char::from_u32(code).ok_or("bad \\u")?);
                        self.pos += 4;
                    }
                    _ => return Err(format!("unknown escape \\{}", esc as char)),
                }
            } else {
                // Copy the full UTF-8 sequence.
                let start = self.pos - 1;
                let len = utf8_sequence_len(&self.text[start..]).max(1);
                out.push_str(
                    std::str::from_utf8(&self.text[start..start + len])
                        .map_err(|_| "invalid utf8 in string")?,
                );
                self.pos = start + len;
            }
        }
    }

    fn parse_key(&mut self) -> Result<String, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'"') | Some(b'\'') => self.parse_string(),
            _ => {
                let start = self.pos;
                while let Some(byte) = self.peek() {
                    if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if start == self.pos {
                    return Err("expected key".into());
                }
                Ok(String::from_utf8_lossy(&self.text[start..self.pos]).into_owned())
            }
        }
    }

    fn parse_value(&mut self) -> Result<TomlValue, String> {
        self.skip_ws();
        match self.peek().ok_or("unexpected end")? {
            b'"' | b'\'' => Ok(TomlValue::String(self.parse_string()?)),
            b'[' => {
                self.pos += 1;
                let mut items = Vec::new();
                loop {
                    self.skip_ws_and_newlines();
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                        return Ok(TomlValue::Array(items));
                    }
                    items.push(self.parse_value()?);
                    self.skip_ws_and_newlines();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {}
                        _ => return Err("expected ',' or ']' in array".into()),
                    }
                }
            }
            b'{' => {
                self.pos += 1;
                let mut table = BTreeMap::new();
                loop {
                    self.skip_ws();
                    if self.peek() == Some(b'}') {
                        self.pos += 1;
                        return Ok(TomlValue::Table(table));
                    }
                    let key = self.parse_key()?;
                    self.skip_ws();
                    if self.peek() != Some(b'=') {
                        return Err("expected '=' in inline table".into());
                    }
                    self.pos += 1;
                    let value = self.parse_value()?;
                    table.insert(key, value);
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {}
                        _ => return Err("expected ',' or '}' in inline table".into()),
                    }
                }
            }
            _ => {
                let start = self.pos;
                while let Some(byte) = self.peek() {
                    if matches!(byte, b',' | b']' | b'}' | b'\n' | b'#' | b' ' | b'\t') {
                        break;
                    }
                    self.pos += 1;
                }
                let token = std::str::from_utf8(&self.text[start..self.pos])
                    .map_err(|_| "invalid token")?;
                match token {
                    "true" => Ok(TomlValue::Boolean(true)),
                    "false" => Ok(TomlValue::Boolean(false)),
                    _ => {
                        let cleaned = token.replace('_', "");
                        if let Ok(n) = cleaned.parse::<i64>() {
                            Ok(TomlValue::Integer(n))
                        } else if let Ok(f) = cleaned.parse::<f64>() {
                            Ok(TomlValue::Float(f))
                        } else {
                            Err(format!("invalid value {token:?}"))
                        }
                    }
                }
            }
        }
    }

    fn skip_ws_and_newlines(&mut self) {
        while self.pos < self.text.len()
            && matches!(self.text[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
        if self.peek() == Some(b'#') {
            while let Some(byte) = self.peek() {
                if byte == b'\n' {
                    break;
                }
                self.pos += 1;
            }
            self.skip_ws_and_newlines();
        }
    }
}

pub fn parse_toml(text: &str) -> Result<TomlValue, String> {
    let mut root = BTreeMap::new();
    let mut current_section: Option<String> = None;
    for (line_no, raw_line) in text.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        let mut parser = Parser {
            text: line.as_bytes(),
            pos: 0,
        };
        if line.starts_with('[') && !line.starts_with("[[") {
            parser.pos = 1;
            let section = parser
                .parse_key()
                .map_err(|e| format!("line {}: {e}", line_no + 1))?;
            parser.skip_ws();
            if parser.peek() != Some(b']') {
                return Err(format!("line {}: expected ']'", line_no + 1));
            }
            root.entry(section.clone())
                .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
            current_section = Some(section);
            continue;
        }
        let key = parser
            .parse_key()
            .map_err(|e| format!("line {}: {e}", line_no + 1))?;
        parser.skip_ws();
        if parser.peek() != Some(b'=') {
            return Err(format!("line {}: expected '='", line_no + 1));
        }
        parser.pos += 1;
        // Arrays/inline tables may span the rest of the line only in files
        // this module writes (array-of-tables is written multiline, handled
        // by the document-level fallback below).
        let value = parser
            .parse_value()
            .map_err(|e| format!("line {}: {e}", line_no + 1))?;
        match &current_section {
            None => {
                root.insert(key, value);
            }
            Some(section) => {
                if let Some(TomlValue::Table(table)) = root.get_mut(section) {
                    table.insert(key, value);
                }
            }
        }
    }
    Ok(TomlValue::Table(root))
}

/// Parse a document that may contain multiline arrays (as `format_toml`
/// writes for arrays of tables) by first joining bracket-balanced lines.
pub fn parse_toml_document(text: &str) -> Result<TomlValue, String> {
    let mut joined = String::new();
    let mut depth = 0i32;
    for line in text.lines() {
        if depth > 0 {
            joined.push(' ');
        }
        joined.push_str(line);
        for byte in strip_comment(line).bytes() {
            match byte {
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 {
            depth = 0;
            joined.push('\n');
        }
    }
    parse_toml(&joined)
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_string: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        match in_string {
            Some(quote) => {
                if bytes[i] == b'\\' && quote == b'"' {
                    i += 1;
                } else if bytes[i] == quote {
                    in_string = None;
                }
            }
            None => match bytes[i] {
                b'"' | b'\'' => in_string = Some(bytes[i]),
                b'#' => return &line[..i],
                _ => {}
            },
        }
        i += 1;
    }
    line
}

// ---- TOML formatting ----

fn escape_string(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn format_key(key: &str) -> String {
    if !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        key.to_owned()
    } else {
        escape_string(key)
    }
}

fn format_value(value: &TomlValue) -> String {
    match value {
        TomlValue::String(s) => escape_string(s),
        TomlValue::Integer(n) => n.to_string(),
        TomlValue::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{f:.1}")
            } else {
                format!("{f}")
            }
        }
        TomlValue::Boolean(b) => b.to_string(),
        TomlValue::Array(items) => {
            if items.iter().any(|i| matches!(i, TomlValue::Table(_))) {
                // One inline table per line.
                let mut out = String::from("[\n");
                for item in items {
                    out.push_str("  ");
                    out.push_str(&format_value(item));
                    out.push_str(",\n");
                }
                out.push(']');
                out
            } else {
                let inner: Vec<String> = items.iter().map(format_value).collect();
                format!("[{}]", inner.join(", "))
            }
        }
        TomlValue::Table(table) => {
            let inner: Vec<String> = table
                .iter()
                .map(|(k, v)| format!("{} = {}", format_key(k), format_value(v)))
                .collect();
            format!("{{ {} }}", inner.join(", "))
        }
    }
}

pub fn format_toml(root: &TomlValue) -> String {
    let mut out = String::new();
    let Some(table) = root.as_table() else {
        return out;
    };
    for (key, value) in table {
        if !matches!(value, TomlValue::Table(_)) {
            out.push_str(&format!("{} = {}\n", format_key(key), format_value(value)));
        }
    }
    for (key, value) in table {
        if let TomlValue::Table(section) = value {
            out.push_str(&format!("\n[{}]\n", format_key(key)));
            for (item_key, item_value) in section {
                out.push_str(&format!(
                    "{} = {}\n",
                    format_key(item_key),
                    format_value(item_value)
                ));
            }
        }
    }
    out
}

// ---- Module state ----

const DEFAULTS_TOML: &str = r#"
title = "Saved UI State Settings"
name = "Blender"

["temp.window.dimensions"]
_default = [100.0, 900.0, 200.0, 800.0]
PREFERENCES = [100.0, 940.0, 350.0, 900.0]
FILE_BROWSER = [100.0, 1160.0, 350.0, 950.0]
IMAGE_EDITOR = [50.0, 1360.0, 50.0, 830.0]
GRAPH_EDITOR = [50.0, 950.0, 200.0, 780.0]
INFO = [100.0, 1000.0, 300.0, 880.0]
OUTLINER = [100.0, 550.0, 350.0, 800.0]
PROJECT = [100.0, 800.0, 500.0, 850.0]

["panel.sortorder"]
_default = -1

["panel.open"]
_default = true
"#;

fn defaults() -> TomlValue {
    parse_toml(DEFAULTS_TOML).unwrap_or(TomlValue::Table(BTreeMap::new()))
}

struct State {
    current: TomlValue,
    background: bool,
    config_dir: Option<PathBuf>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();
static READY: AtomicBool = AtomicBool::new(false);
static INIT_STARTED: AtomicBool = AtomicBool::new(false);

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            current: defaults(),
            background: false,
            config_dir: None,
        })
    })
}

/// Configure background mode / config folder (appdir + global flag upstream).
pub fn configure(background: bool, config_dir: Option<PathBuf>) {
    let mut state = state().lock().unwrap();
    state.background = background;
    state.config_dir = config_dir;
}

fn recents_file_path(state: &State, create_folder: bool) -> Option<PathBuf> {
    let dir = state.config_dir.as_ref()?;
    if create_folder {
        let _ = std::fs::create_dir_all(dir);
    }
    Some(dir.join(RECENTS_FILE))
}

fn init_impl() {
    let (background, path) = {
        let state = state().lock().unwrap();
        (state.background, recents_file_path(&state, false))
    };
    if !background {
        if let Some(path) = path {
            if let Ok(content) = std::fs::read_to_string(&path) {
                match parse_toml_document(&content) {
                    Ok(value) => {
                        state().lock().unwrap().current = value;
                    }
                    Err(error) => eprintln!("recents: {error}"),
                }
            }
        }
    }
    READY.store(true, Ordering::Release);
}

pub fn init() {
    INIT_STARTED.store(true, Ordering::Release);
    init_impl();
}

pub fn init_async() {
    if INIT_STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(init_impl);
}

pub fn ensure_init() {
    if READY.load(Ordering::Acquire) {
        return;
    }
    if !INIT_STARTED.swap(true, Ordering::AcqRel) {
        init_impl();
        return;
    }
    while !READY.load(Ordering::Acquire) {
        std::thread::yield_now();
    }
}

/// Stamp the version and write the file. In background mode the stamp still
/// happens in memory but nothing touches disk and false is returned.
pub fn save() -> bool {
    ensure_init();
    let mut state = state().lock().unwrap();
    if state.current.is_empty_table() {
        return false;
    }
    if let TomlValue::Table(table) = &mut state.current {
        table.insert(
            "blender_version".to_string(),
            TomlValue::Integer(BLENDER_VERSION),
        );
    }
    if state.background {
        return false;
    }
    let Some(path) = recents_file_path(&state, true) else {
        return false;
    };
    std::fs::write(&path, format_toml(&state.current)).is_ok()
}

fn find_in<'a>(root: &'a TomlValue, section: &str, item_key: &str) -> Option<&'a TomlValue> {
    let root_table = root.as_table()?;
    if section.is_empty() {
        return root_table.get(item_key);
    }
    root_table.get(section)?.as_table()?.get(item_key)
}

#[derive(Debug, Clone)]
pub struct Section {
    section: String,
}

impl Section {
    pub fn new(section: &str) -> Self {
        Self {
            section: section.to_owned(),
        }
    }

    pub fn get<T: RecentsValue>(&self, item_key: &str) -> T {
        ensure_init();
        let state = state().lock().unwrap();
        let defaults = defaults();
        if let Some(value) = find_in(&state.current, &self.section, item_key) {
            return T::from_toml(value).unwrap_or_default();
        }
        if let Some(value) = find_in(&defaults, &self.section, item_key) {
            return T::from_toml(value).unwrap_or_default();
        }
        if !self.section.is_empty() {
            if let Some(value) = find_in(&state.current, &self.section, "_default") {
                return T::from_toml(value).unwrap_or_default();
            }
            if let Some(value) = find_in(&defaults, &self.section, "_default") {
                return T::from_toml(value).unwrap_or_default();
            }
        }
        T::default()
    }

    pub fn set<T: RecentsValue>(&self, item_key: &str, value: T) {
        ensure_init();
        let mut state = state().lock().unwrap();
        if !matches!(state.current, TomlValue::Table(_)) {
            state.current = TomlValue::Table(BTreeMap::new());
        }
        let TomlValue::Table(root) = &mut state.current else {
            return;
        };
        let table = if self.section.is_empty() {
            root
        } else {
            let entry = root
                .entry(self.section.clone())
                .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
            if !matches!(entry, TomlValue::Table(_)) {
                *entry = TomlValue::Table(BTreeMap::new());
            }
            match entry {
                TomlValue::Table(table) => table,
                _ => unreachable!(),
            }
        };
        table.insert(item_key.to_owned(), value.into_toml());
    }

    pub fn remove(&self, item_key: &str) {
        ensure_init();
        let mut state = state().lock().unwrap();
        let Some(TomlValue::Table(root)) = Some(&mut state.current) else {
            return;
        };
        if self.section.is_empty() {
            root.remove(item_key);
        } else if let Some(TomlValue::Table(section)) = root.get_mut(&self.section) {
            section.remove(item_key);
        }
    }

    pub fn remove_section(&self) {
        ensure_init();
        if self.section.is_empty() {
            return;
        }
        let mut state = state().lock().unwrap();
        if let TomlValue::Table(root) = &mut state.current {
            root.remove(&self.section);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_round_trip() {
        let text = "title = \"x\"\ncount = -3\nratio = 1.5\nflag = true\n\
                    [\"a.b\"]\nitems = [1, 2, 3]\n";
        let value = parse_toml(text).unwrap();
        let formatted = format_toml(&value);
        assert_eq!(parse_toml_document(&formatted).unwrap(), value);
    }

    #[test]
    fn array_of_tables_round_trip() {
        let items: Vec<BTreeMap<String, String>> = vec![
            BTreeMap::from([("a".into(), "1".into()), ("b".into(), "2".into())]),
            BTreeMap::from([("a".into(), "3".into())]),
        ];
        let root = TomlValue::Table(BTreeMap::from([(
            "sec".to_string(),
            TomlValue::Table(BTreeMap::from([(
                "items".to_string(),
                items.clone().into_toml(),
            )])),
        )]));
        let parsed = parse_toml_document(&format_toml(&root)).unwrap();
        assert_eq!(parsed, root);
    }

    #[test]
    fn byte_string_encoding() {
        let utf8 = TomlByteString::from("/tmp/Café");
        assert!(matches!(byte_string_to_toml(&utf8), TomlValue::String(_)));
        let raw = TomlByteString::from_bytes(b"/tmp/Caf\xe9");
        let encoded = byte_string_to_toml(&raw);
        assert_eq!(
            encoded,
            TomlValue::Array(vec![
                TomlValue::String("/tmp/Caf".into()),
                TomlValue::Integer(233)
            ])
        );
        assert_eq!(byte_string_from_toml(&encoded), Some(raw));
        // Surrogate bytes and 5-byte sequences are invalid UTF-8 for TOML.
        let tricky = TomlByteString::from_bytes(b"\xed\xa1\x81\xf8\x88\x80\x80\x80");
        assert_eq!(
            byte_string_from_toml(&byte_string_to_toml(&tricky)),
            Some(tricky)
        );
        assert_eq!(
            byte_string_from_toml(&TomlValue::Array(vec![TomlValue::Integer(0)])),
            None
        );
    }

    #[test]
    fn defaults_parse() {
        let defaults = defaults();
        assert_eq!(
            find_in(&defaults, "", "title"),
            Some(&TomlValue::String("Saved UI State Settings".into()))
        );
        assert_eq!(
            find_in(&defaults, "panel.sortorder", "_default"),
            Some(&TomlValue::Integer(-1))
        );
    }
}
