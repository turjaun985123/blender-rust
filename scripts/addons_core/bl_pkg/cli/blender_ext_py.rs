//! Blender extension package manager CLI (`blender_ext`): manifest and
//! repository validation, path-pattern matching, platform/wheel/Python
//! compatibility logic, repository filtering and duplicate detection,
//! the full argument/subcommand tables, message output formats, and
//! build/install/uninstall/server-generate planning over plain data.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/cli/blender_ext.py";
pub const ORIGINAL_LINES: u32 = 5981;
pub const STATUS: &str = "written-partial: HTTP downloading, ZIP archive reading/writing/extraction, signal handling and argparse execution are caller responsibilities; validation, filtering, matching, tables and planning logic are implemented";

pub const VERSION: &str = "0.1";
pub const PKG_EXT: &str = ".zip";
pub const PKG_REPO_LIST_FILENAME: &str = "index.json";
pub const PKG_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";
pub const REPO_LOCAL_PRIVATE_DIR: &str = ".blender_ext";
pub const URL_KNOWN_PREFIX: &[&str] = &["http://", "https://", "file://"];
pub const PKG_MANIFEST_TYPE_SUPPORTED: &[&str] = &["add-on", "asset-library", "theme"];
pub const PKG_MANIFEST_ASSET_LIBRARY_AUTH_METHODS: &[&str] = &["TOKEN"];
/// Permissions accepted per extension type.
pub const PKG_MANIFEST_PERMISSIONS_BY_TYPE: &[(&str, &[&str])] = &[
    ("add-on", &["files", "network", "clipboard", "camera", "microphone"]),
    ("asset-library", &["scripts"]),
    ("theme", &[]),
];
pub const MESSAGE_TYPES: &[&str] = &[
    "STATUS", "PROGRESS", "WARN", "ERROR", "FATAL_ERROR", "PATH", "DONE",
];
pub const CHUNK_SIZE_DEFAULT: usize = 1 << 14;
pub const TERSE_DESCRIPTION_MAX_LENGTH: usize = 64;
pub const WHEEL_FILENAME_SPEC: &str =
    "{distribution}-{version}(-{build tag})?-{python tag}-{abi tag}-{platform tag}.whl";
pub const HTML_TEMPLATE: &str = "<!DOCTYPE html>\n<html>\n<head>\n  <meta charset=\"utf-8\">\n  <title>Blender Extensions</title>\n</head>\n<body>\n<p>Blender Extension Listing:</p>\n${body}\n<center><p>Built ${date}</p></center>\n</body>\n</html>\n";
/// Default valid-tags path override (Blender sets this internally).
pub const ARG_DEFAULT_BUILD_VALID_TAGS: &str = "";

/// Skip unknown extension types for forward compatibility.
pub fn pkg_manifest_skip_for_future_compat(item: &BTreeMap<String, Value>) -> bool {
    match item.get("type") {
        Some(Value::Str(t)) => !PKG_MANIFEST_TYPE_SUPPORTED.contains(&t.as_str()),
        Some(_) => true,
        None => false,
    }
}

// --- Messages ---------------------------------------------------------------
#[derive(Clone, Debug, PartialEq)]
pub enum Prim { Int(i64), Str(String), Seq(Vec<Prim>) }
#[derive(Clone, Debug, Default)]
pub struct MessageLogger {
    pub messages: Vec<(String, Prim)>,
    pub request_exit: bool,
}
impl MessageLogger {
    pub fn new() -> Self { Self::default() }
    fn send(&mut self, ty: &str, data: Prim) -> bool {
        assert!(MESSAGE_TYPES.contains(&ty));
        self.messages.push((ty.to_string(), data));
        self.request_exit
    }
    pub fn done(&mut self) -> bool { self.send("DONE", Prim::Str(String::new())) }
    pub fn warn(&mut self, s: &str) -> bool { self.send("WARN", Prim::Str(s.into())) }
    pub fn error(&mut self, s: &str) -> bool { self.send("ERROR", Prim::Str(s.into())) }
    pub fn fatal_error(&mut self, s: &str) -> bool { self.send("FATAL_ERROR", Prim::Str(s.into())) }
    pub fn status(&mut self, s: &str) -> bool { self.send("STATUS", Prim::Str(s.into())) }
    pub fn path(&mut self, s: &str) -> bool { self.send("PATH", Prim::Str(s.into())) }
    pub fn progress(&mut self, s: &str, progress: i64, progress_range: i64, unit: &str) -> bool {
        assert_eq!(unit, "BYTE");
        self.send("PROGRESS", Prim::Seq(vec![
            Prim::Str(s.into()), Prim::Str(unit.into()),
            Prim::Int(progress), Prim::Int(progress_range)]))
    }
}
fn prim_as_text(data: &Prim) -> String {
    match data {
        Prim::Int(i) => i.to_string(),
        Prim::Str(s) => s.clone(),
        Prim::Seq(items) => items.iter().map(prim_as_text).collect::<Vec<_>>().join(", "),
    }
}
/// TEXT output: STATUS unprefixed, everything else `TYPE: data`.
pub fn msg_format_text(ty: &str, data: &Prim) -> String {
    assert!(MESSAGE_TYPES.contains(&ty));
    if ty == "STATUS" { format!("{}\n", prim_as_text(data)) }
    else { format!("{ty}: {}\n", prim_as_text(data)) }
}
pub fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn prim_as_json(data: &Prim) -> String {
    match data {
        Prim::Int(i) => i.to_string(),
        Prim::Str(s) => json_escape(s),
        Prim::Seq(items) => format!("[{}]", items.iter().map(prim_as_json).collect::<Vec<_>>().join(", ")),
    }
}
pub fn msg_format_json(ty: &str, data: &Prim) -> String {
    format!("[{}, {}]\n", json_escape(ty), prim_as_json(data))
}
pub fn msg_format_json_0(ty: &str, data: &Prim) -> Vec<u8> {
    let mut out = format!("[{}, {}]", json_escape(ty), prim_as_json(data)).into_bytes();
    out.push(0);
    out
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OutputType { Text, Json, Json0 }
impl OutputType {
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "TEXT" => Ok(OutputType::Text), "JSON" => Ok(OutputType::Json),
            "JSON_0" => Ok(OutputType::Json0),
            _ => Err("Unknown output!".to_string()),
        }
    }
}

// --- Generic value (TOML/JSON subset) ---------------------------------------
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String), Int(i64), Float(f64), Bool(bool),
    Arr(Vec<Value>), Table(BTreeMap<String, Value>),
}
impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "str", Value::Int(_) => "int", Value::Float(_) => "float",
            Value::Bool(_) => "bool", Value::Arr(_) => "list", Value::Table(_) => "dict",
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Value::Str(s) = self { Some(s) } else { None }
    }
    pub fn as_table(&self) -> Option<&BTreeMap<String, Value>> {
        if let Value::Table(t) = self { Some(t) } else { None }
    }
    pub fn as_arr(&self) -> Option<&[Value]> {
        if let Value::Arr(a) = self { Some(a) } else { None }
    }
    pub fn to_json(&self) -> String {
        match self {
            Value::Str(s) => json_escape(s),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format!("{f}"),
            Value::Bool(b) => b.to_string(),
            Value::Arr(items) => format!("[{}]",
                items.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(", ")),
            Value::Table(t) => format!("{{{}}}",
                t.iter().map(|(k, v)| format!("{}: {}", json_escape(k), v.to_json()))
                    .collect::<Vec<_>>().join(", ")),
        }
    }
}

/// Parse the TOML subset manifests use: key/value pairs, `[table]` and
/// `[[array-table]]` headers, strings, numbers, booleans, arrays and
/// inline tables.
pub fn toml_parse(text: &str) -> Result<BTreeMap<String, Value>, String> {
    let mut root = BTreeMap::new();
    let mut current_path: Vec<String> = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(raw) = lines.next() {
        let line = strip_toml_comment(raw).trim().to_string();
        if line.is_empty() { continue; }
        if line.starts_with("[[") && line.ends_with("]]") {
            let path: Vec<String> = line[2..line.len() - 2].split('.')
                .map(|s| s.trim().trim_matches('"').to_string()).collect();
            // Append a fresh table to the array at path.
            let (last, parents) = path.split_last().unwrap();
            let parent = table_at_path(&mut root, parents);
            match parent.entry(last.clone()).or_insert_with(|| Value::Arr(Vec::new())) {
                Value::Arr(items) => items.push(Value::Table(BTreeMap::new())),
                _ => return Err(format!("{last} is not an array of tables")),
            }
            current_path = path;
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_path = line[1..line.len() - 1].split('.')
                .map(|s| s.trim().trim_matches('"').to_string()).collect();
            table_at_path(&mut root, &current_path);
            continue;
        }
        let Some((key, mut value_text)) = line.split_once('=') else {
            return Err(format!("invalid TOML line: {line}"));
        };
        let key = key.trim().trim_matches('"').to_string();
        value_text = value_text.trim();
        let mut owned = value_text.to_string();
        while bracket_balance(&owned) > 0 {
            match lines.next() {
                Some(next) => { owned.push('\n'); owned.push_str(strip_toml_comment(next)); }
                None => return Err("unterminated array".into()),
            }
        }
        let value = toml_value(&owned)?;
        let table = current_table(&mut root, &current_path);
        table.insert(key, value);
    }
    Ok(root)
}
fn strip_toml_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut prev = '\0';
    for (i, c) in line.char_indices() {
        if c == '"' && prev != '\\' { in_str = !in_str; }
        if c == '#' && !in_str { return &line[..i]; }
        prev = c;
    }
    line
}
fn bracket_balance(s: &str) -> i32 {
    let mut depth = 0;
    let mut in_str = false;
    let mut prev = '\0';
    for c in s.chars() {
        if c == '"' && prev != '\\' { in_str = !in_str; }
        if !in_str {
            match c { '[' | '{' => depth += 1, ']' | '}' => depth -= 1, _ => {} }
        }
        prev = c;
    }
    depth
}
fn table_at_path<'a>(root: &'a mut BTreeMap<String, Value>, path: &[String])
    -> &'a mut BTreeMap<String, Value> {
    let mut cur = root;
    for part in path {
        let entry = cur.entry(part.clone())
            .or_insert_with(|| Value::Table(BTreeMap::new()));
        cur = match entry {
            Value::Table(t) => t,
            Value::Arr(items) => match items.last_mut() {
                Some(Value::Table(t)) => t,
                _ => panic!("array-table element is not a table"),
            },
            _ => panic!("path component is not a table"),
        };
    }
    cur
}
fn current_table<'a>(root: &'a mut BTreeMap<String, Value>, path: &[String])
    -> &'a mut BTreeMap<String, Value> {
    table_at_path(root, path)
}
fn toml_value(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"') {
        let (s, _) = parse_basic_string(rest)?;
        return Ok(Value::Str(s));
    }
    if let Some(rest) = text.strip_prefix('\'') {
        let end = rest.find('\'').ok_or("unterminated literal string")?;
        return Ok(Value::Str(rest[..end].to_string()));
    }
    if text == "true" { return Ok(Value::Bool(true)); }
    if text == "false" { return Ok(Value::Bool(false)); }
    if text.starts_with('[') {
        let inner = text[1..text.len() - 1].trim();
        if inner.is_empty() { return Ok(Value::Arr(Vec::new())); }
        return Ok(Value::Arr(split_top_level(inner).iter()
            .map(|item| toml_value(item)).collect::<Result<_, _>>()?));
    }
    if text.starts_with('{') {
        let inner = text[1..text.len() - 1].trim();
        let mut table = BTreeMap::new();
        if !inner.is_empty() {
            for pair in split_top_level(inner) {
                let (k, v) = pair.split_once('=').ok_or("bad inline table")?;
                table.insert(k.trim().trim_matches('"').to_string(), toml_value(v)?);
            }
        }
        return Ok(Value::Table(table));
    }
    if let Ok(i) = text.replace('_', "").parse::<i64>() { return Ok(Value::Int(i)); }
    if let Ok(f) = text.parse::<f64>() { return Ok(Value::Float(f)); }
    Err(format!("unsupported TOML value: {text}"))
}
fn split_top_level(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut in_str = false;
    let mut prev = '\0';
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == '"' && prev != '\\' { in_str = !in_str; }
        if !in_str {
            match c {
                '[' | '{' => depth += 1, ']' | '}' => depth -= 1,
                ',' if depth == 0 => { parts.push(text[start..i].trim().to_string()); start = i + 1; }
                _ => {}
            }
        }
        prev = c;
    }
    let tail = text[start..].trim();
    if !tail.is_empty() { parts.push(tail.to_string()); }
    parts
}
fn parse_basic_string(rest: &str) -> Result<(String, usize), String> {
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, i + 1)),
            '\\' => {
                let (_, esc) = chars.next().ok_or("bad escape")?;
                match esc {
                    'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                    '"' => out.push('"'), '\\' => out.push('\\'),
                    'u' => {
                        let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    other => { out.push('\\'); out.push(other); }
                }
            }
            _ => out.push(c),
        }
    }
    Err("unterminated string".into())
}
pub fn toml_from_bytes_or_error(data: &[u8]) -> Result<BTreeMap<String, Value>, String> {
    toml_parse(std::str::from_utf8(data).map_err(|e| e.to_string())?)
}
pub fn toml_from_filepath_or_error(filepath: &Path) -> Result<BTreeMap<String, Value>, String> {
    let data = std::fs::read(filepath).map_err(|e| e.to_string())?;
    toml_from_bytes_or_error(&data)
}
/// Encode a string as a TOML basic-string literal (non-literal chars as
/// `\uXXXX` / `\UXXXXXXXX`, matching the original).
pub fn toml_repr_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || "/_-. ".contains(c) {
            out.push(c);
        } else if (c as u32) <= 0xffff {
            out.push_str(&format!("\\u{:04x}", c as u32));
        } else {
            out.push_str(&format!("\\U{:08x}", c as u32));
        }
    }
    out.push('"');
    out
}

/// Parse JSON into `Value` (repository listings).
pub fn json_parse(text: &str) -> Result<Value, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let value = json_value(&chars, &mut pos)?;
    while pos < chars.len() && chars[pos].is_whitespace() { pos += 1; }
    if pos != chars.len() { return Err("trailing data".into()); }
    Ok(value)
}
fn json_value(c: &[char], pos: &mut usize) -> Result<Value, String> {
    while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
    match c.get(*pos) {
        Some('"') => {
            *pos += 1;
            let rest: String = c[*pos..].iter().collect();
            let (s, used) = parse_basic_string(&rest)?;
            *pos += used;
            Ok(Value::Str(s))
        }
        Some('[') => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
                if c.get(*pos) == Some(&']') { *pos += 1; break; }
                items.push(json_value(c, pos)?);
                while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => { *pos += 1; break; }
                    _ => return Err("expected , or ]".into()),
                }
            }
            Ok(Value::Arr(items))
        }
        Some('{') => {
            *pos += 1;
            let mut table = BTreeMap::new();
            loop {
                while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
                if c.get(*pos) == Some(&'}') { *pos += 1; break; }
                let key = match json_value(c, pos)? {
                    Value::Str(s) => s,
                    _ => return Err("object key is not a string".into()),
                };
                while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
                if c.get(*pos) != Some(&':') { return Err("expected :".into()); }
                *pos += 1;
                let value = json_value(c, pos)?;
                table.insert(key, value);
                while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => { *pos += 1; break; }
                    _ => return Err("expected , or }".into()),
                }
            }
            Ok(Value::Table(table))
        }
        Some(_) => {
            let start = *pos;
            while *pos < c.len() && !matches!(c[*pos], ',' | ']' | '}' | ' ' | '\n' | '\t' | '\r') {
                *pos += 1;
            }
            let word: String = c[start..*pos].iter().collect();
            match word.as_str() {
                "true" => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                "null" => Ok(Value::Str(String::new())),
                _ => {
                    if let Ok(i) = word.parse::<i64>() { Ok(Value::Int(i)) }
                    else { word.parse::<f64>().map(Value::Float).map_err(|_| format!("bad literal {word}")) }
                }
            }
        }
        None => Err("unexpected end".into()),
    }
}

// --- Manifest data ------------------------------------------------------------
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PkgManifestBuild {
    pub paths: Option<Vec<String>>,
    pub paths_exclude_pattern: Option<Vec<String>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PkgManifest {
    pub schema_version: String, pub id: String, pub name: String,
    pub tagline: String, pub version: String, pub pkg_type: String,
    pub maintainer: String, pub license: Vec<String>,
    pub blender_version_min: String,
    pub blender_version_max: Option<String>, pub website: Option<String>,
    pub copyright: Option<Vec<String>>,
    pub permissions: Option<BTreeMap<String, String>>,
    pub tags: Option<Vec<String>>, pub platforms: Option<Vec<String>>,
    pub wheels: Option<Vec<String>>,
    pub asset_library: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PkgManifestArchive {
    pub manifest: PkgManifest, pub archive_size: i64,
    pub archive_hash: String, pub archive_url: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PkgServerRepoConfig {
    pub schema_version: String,
    pub blocklist: Vec<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PkgRepoData {
    pub version: String,
    pub blocklist: Vec<BTreeMap<String, Value>>,
    pub assetlib_auth_method: String,
    pub data: Vec<BTreeMap<String, Value>>,
}

// --- Validators ---------------------------------------------------------------
pub fn is_valid_semver(value: &str) -> bool {
    let (core, rest) = match value.split_once('-') {
        Some((c, r)) => (c, Some(r)),
        None => match value.split_once('+') {
            Some((c, r)) => (c, Some(r)),
            None => (value, None),
        },
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 { return false; }
    for part in &parts {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) { return false; }
        if part.len() > 1 && part.starts_with('0') { return false; }
    }
    if let Some(rest) = rest {
        if rest.is_empty() { return false; }
        for ident in rest.split(['.', '+']) {
            if ident.is_empty()
                || !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                return false;
            }
        }
    }
    true
}
pub fn has_control_chars(value: &str) -> bool {
    value.chars().any(|c| (c as u32) <= 0x1f || (0x7f..=0x9f).contains(&(c as u32)))
}
pub fn pkg_idname_is_valid_or_error(pkg_idname: &str) -> Option<String> {
    let ident_ok = !pkg_idname.is_empty()
        && pkg_idname.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false)
        && pkg_idname.chars().all(|c| c.is_alphanumeric() || c == '_');
    if !ident_ok { return Some("Not a valid Python identifier".into()); }
    if pkg_idname.contains("__") { return Some("Only single separators are supported".into()); }
    if pkg_idname.starts_with('_') { return Some("Names must not start with a \"_\"".into()); }
    if pkg_idname.ends_with('_') { return Some("Names must not end with a \"_\"".into()); }
    None
}
pub fn validate_non_empty_string(value: &str) -> Option<String> {
    if value.trim().is_empty() { Some("A non-empty string expected".into()) } else { None }
}
pub fn validate_stripped_no_control_chars(value: &str) -> Option<String> {
    if value.trim().is_empty() { return Some("a non-empty string expected".into()); }
    if value != value.trim() {
        return Some("text without leading/trailing white space expected".into());
    }
    if has_control_chars(value) {
        return Some("text without any control characters expected".into());
    }
    None
}
pub fn validate_terse_description(value: &str) -> Option<String> {
    if value.chars().count() > TERSE_DESCRIPTION_MAX_LENGTH {
        return Some(format!("a value no longer than {TERSE_DESCRIPTION_MAX_LENGTH} characters expected, found {}",
                            value.chars().count()));
    }
    if let Some(e) = validate_stripped_no_control_chars(value) { return Some(e); }
    match value.chars().last() {
        Some(c) if c.is_alphanumeric() || matches!(c, ')' | ']' | '}') => None,
        _ => Some("alphanumeric suffix expected, the string must not end with punctuation".into()),
    }
}
pub fn validate_list_of_non_empty_strings(value: &[Value]) -> Option<String> {
    for (i, item) in value.iter().enumerate() {
        match item {
            Value::Str(s) => {
                if s.trim().is_empty() {
                    return Some(format!("at index {i} must be a non-empty string"));
                }
            }
            other => return Some(format!("at index {i} must be a string not a {}", other.type_name())),
        }
    }
    None
}
pub fn validate_non_empty_list_of_non_empty_strings(value: &[Value]) -> Option<String> {
    if value.is_empty() { return Some("list may not be empty".into()); }
    validate_list_of_non_empty_strings(value)
}
pub fn validate_semver_field(value: &str) -> Option<String> {
    if is_valid_semver(value) { None }
    else { Some(format!("to be a semantic-version, found {value:?}")) }
}
pub fn validate_version_primitive(value: &str) -> Option<String> {
    if value.split('.').all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
        None
    } else {
        Some(format!("must be numbers separated by single \".\" characters, found \"{value}\""))
    }
}
pub fn validate_blender_version(value: &str, strict: bool) -> Option<String> {
    if let Some(e) = validate_version_primitive(value) { return Some(e); }
    if strict && value.matches('.').count() != 2 {
        return Some(format!("expected 3 numbers separated by \".\", found \"{value}\""));
    }
    None
}
pub fn validate_type_field(value: &str) -> Option<String> {
    if PKG_MANIFEST_TYPE_SUPPORTED.contains(&value) { None }
    else {
        let mut sorted = PKG_MANIFEST_TYPE_SUPPORTED.to_vec();
        sorted.sort_unstable();
        Some(format!("Expected to be one of [{}], found {value:?}", sorted.join(", ")))
    }
}
pub fn validate_tagline(value: &str, strict: bool) -> Option<String> {
    if strict { validate_terse_description(value) } else { validate_non_empty_string(value) }
}
pub fn validate_remote_url_value(value: &Value) -> Option<String> {
    match value {
        Value::Str(s) => {
            if s.is_empty() { Some("must be a non-empty string".into()) }
            else if !(s.starts_with("http://") || s.starts_with("https://")) {
                Some(format!("expected URL to start with \"http://\" or \"https://\", found {s:?}"))
            } else { None }
        }
        other => Some(format!("must be a string, not a {}", other.type_name())),
    }
}
pub fn validate_asset_library_auth(value: &Value, strict: bool) -> Option<String> {
    let Some(table) = value.as_table() else {
        return Some(format!("must be a table, not a {}", value.type_name()));
    };
    let mut errors = Vec::new();
    match table.get("required") {
        None => errors.push("missing \"required\"".to_string()),
        Some(Value::Bool(_)) => {}
        Some(other) => errors.push(format!("\"required\" must be a boolean, not a {}", other.type_name())),
    }
    match table.get("auth_method") {
        None => errors.push("missing \"auth_method\"".to_string()),
        Some(Value::Str(m)) => {
            if strict && !PKG_MANIFEST_ASSET_LIBRARY_AUTH_METHODS.contains(&m.as_str()) {
                errors.push(format!("\"auth_method\" must be one of ({}), found {m:?}",
                                    PKG_MANIFEST_ASSET_LIBRARY_AUTH_METHODS.join(", ")));
            }
        }
        Some(other) => errors.push(format!("\"auth_method\" must be a string, not a {}", other.type_name())),
    }
    if errors.is_empty() { None } else { Some(errors.join(", ")) }
}
pub fn validate_asset_library(value: &BTreeMap<String, Value>, strict: bool) -> Option<String> {
    let Some(remote_url) = value.get("remote_url") else {
        return Some("missing \"remote_url\"".into());
    };
    if let Some(e) = validate_remote_url_value(remote_url) {
        return Some(format!("\"remote_url\": {e}"));
    }
    if let Some(auth) = value.get("auth") {
        if let Some(e) = validate_asset_library_auth(auth, strict) {
            return Some(format!("\"auth\": {e}"));
        }
    }
    None
}
pub fn validate_copyright(value: &[Value], strict: bool) -> Option<String> {
    if !strict { return validate_list_of_non_empty_strings(value); }
    for (i, item) in value.iter().enumerate() {
        let Some(text) = item.as_str() else {
            return Some(format!("at index {i} must be a string not a {}", item.type_name()));
        };
        let (year, name) = match text.split_once(' ') {
            Some((y, n)) => (y, n),
            None => (text, ""),
        };
        let year_valid = match year.split_once('-') {
            Some((a, b)) => a.chars().all(|c| c.is_ascii_digit()) && !a.is_empty()
                && b.chars().all(|c| c.is_ascii_digit()) && !b.is_empty(),
            None => !year.is_empty() && year.chars().all(|c| c.is_ascii_digit()),
        };
        if !year_valid {
            return Some(format!("at index {i} must be a number or two numbers separated by \"-\""));
        }
        if name.trim().is_empty() {
            return Some(format!("at index {i} copyright name must be non-empty"));
        }
    }
    None
}
pub fn validate_permissions_value(value: &Value, strict: bool) -> Option<String> {
    match value {
        Value::Table(table) => {
            for (k, v) in table {
                let Some(v) = v.as_str() else {
                    return Some(format!("value of \"{k}\" must be a string not a {}", v.type_name()));
                };
                if strict {
                    if let Some(e) = validate_terse_description(v) {
                        return Some(format!("value of \"{k}\": {e}"));
                    }
                }
            }
            None
        }
        Value::Arr(items) => {
            if strict {
                return Some("permissions must be a table of strings, not a list".into());
            }
            for (i, item) in items.iter().enumerate() {
                if item.as_str().is_none() {
                    return Some(format!("Expected item at index {i} to be a string not a {}",
                                        item.type_name()));
                }
            }
            None
        }
        other => Some(format!("permissions must be a table of strings, not a {}", other.type_name())),
    }
}
pub fn pkg_manifest_permissions_valid_or_error(manifest_type: &str,
                                               permissions: &BTreeMap<String, String>)
    -> Option<String> {
    let valid = PKG_MANIFEST_PERMISSIONS_BY_TYPE.iter()
        .find(|(t, _)| *t == manifest_type).map(|(_, p)| *p).unwrap_or(&[]);
    if valid.is_empty() {
        if permissions.is_empty() { return None; }
        return Some(format!("no permissions are supported for type = \"{manifest_type}\""));
    }
    for permission in permissions.keys() {
        if !valid.contains(&permission.as_str()) {
            let mut sorted = valid.to_vec();
            sorted.sort_unstable();
            return Some(format!("key \"{permission}\" must be one of ({}) for type = \"{manifest_type}\"",
                                sorted.join(", ")));
        }
    }
    None
}
pub fn normalize_relative_path(item: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in item.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}
pub fn validate_build_path_list(value: &[Value]) -> Option<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for item in value {
        let Some(item) = item.as_str() else {
            return Some(format!("Expected \"paths\" to be a list of strings, found \"{}\"",
                                item.type_name()));
        };
        if item.is_empty() {
            return Some("Expected \"paths\" items to be a non-empty string".into());
        }
        if item.contains('\\') {
            return Some(format!("Expected \"paths\" items to use \"/\" slashes, found: \"{item}\""));
        }
        if item.contains('\n') {
            return Some(format!("Expected \"paths\" items to contain single lines, found: \"{item}\""));
        }
        if item.starts_with('/') {
            return Some(format!("Expected \"paths\" to be relative, found: \"{item}\""));
        }
        // `..` components that escape the source directory.
        let mut depth = 0i32;
        let mut escapes = false;
        for part in item.split('/') {
            match part {
                "" | "." => {}
                ".." => { depth -= 1; if depth < 0 { escapes = true; } }
                _ => depth += 1,
            }
        }
        if escapes {
            return Some(format!(
                "Expected \"paths\" items to reference paths within a directory, found: \"{item}\""));
        }
        let normalized = normalize_relative_path(item);
        if !seen.insert(normalized.to_lowercase()) {
            return Some(format!(
                "Expected \"paths\" to contain unique paths, duplicate found: \"{item}\""));
        }
        if normalized == PKG_MANIFEST_FILENAME_TOML {
            return Some(format!(
                "Expected \"paths\" not to contain the manifest, found: \"{item}\""));
        }
    }
    None
}
pub fn validate_wheels(value: &[Value]) -> Option<String> {
    if let Some(e) = validate_list_of_non_empty_strings(value) { return Some(e); }
    for item in value {
        let wheel = item.as_str().unwrap();
        if wheel.contains('"') {
            return Some(format!("wheel paths must not contain quotes, found {wheel:?}"));
        }
        if wheel.contains('\\') {
            return Some(format!("wheel paths must use forward slashes, found {wheel:?}"));
        }
        if let Some(e) = validate_stripped_no_control_chars(wheel) {
            return Some(format!("wheel path error: {e}, found {wheel:?}"));
        }
        let filename = wheel.rsplit('/').next().unwrap_or(wheel);
        if !filename.to_lowercase().ends_with(".whl") {
            return Some(format!("wheel paths must end with \".whl\", found {wheel:?}"));
        }
        let split: Vec<&str> = filename.split('-').collect();
        if !(5..=6).contains(&split.len()) {
            return Some(format!("wheel filename must follow the spec \"{WHEEL_FILENAME_SPEC}\", found {filename:?}"));
        }
    }
    None
}
pub fn validate_archive_size(value: i64) -> Option<String> {
    if value <= 0 { Some(format!("to be a positive integer, found {value}")) } else { None }
}
pub fn validate_archive_hash(value: &str) -> Option<String> {
    let Some((hash_type, hash_data)) = value.split_once(':') else {
        return Some(format!("Must have a \":\" separator {value:?}"));
    };
    if hash_type == "sha256" {
        if hash_data.len() != 64 || !hash_data.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("Must be 64 hex-digits, found {value:?}"));
        }
        None
    } else {
        Some(format!("Must use a prefix in [\"sha256\"], found {hash_type:?}"))
    }
}

/// (key, expected type names, required) in manifest field order.
pub const MANIFEST_KNOWN_KEYS: &[(&str, &[&str], bool)] = &[
    ("id", &["str"], true), ("schema_version", &["str"], true),
    ("name", &["str"], true), ("tagline", &["str"], true),
    ("version", &["str"], true), ("type", &["str"], true),
    ("maintainer", &["str"], true), ("license", &["list"], true),
    ("blender_version_min", &["str"], true),
    ("blender_version_max", &["str"], false), ("website", &["str"], false),
    ("copyright", &["list"], false), ("permissions", &["dict", "list"], false),
    ("tags", &["list"], false), ("platforms", &["list"], false),
    ("wheels", &["list"], false), ("asset_library", &["dict"], false),
];
pub const MANIFEST_KNOWN_KEYS_FROM_REPO: &[(&str, &[&str], bool)] = &[
    ("archive_size", &["int"], true), ("archive_hash", &["str"], true),
    ("archive_url", &["str"], true),
];
fn validate_manifest_field(key: &str, value: &Value, strict: bool) -> Option<String> {
    let s = value.as_str();
    match key {
        "id" => pkg_idname_is_valid_or_error(s.unwrap()),
        "schema_version" | "version" => validate_semver_field(s.unwrap()),
        "name" | "maintainer" | "website" => validate_stripped_no_control_chars(s.unwrap()),
        "tagline" => validate_tagline(s.unwrap(), strict),
        "type" => validate_type_field(s.unwrap()),
        "license" | "tags" | "platforms" =>
            validate_non_empty_list_of_non_empty_strings(value.as_arr().unwrap()),
        "blender_version_min" => validate_blender_version(s.unwrap(), strict),
        "blender_version_max" => {
            if s.unwrap().is_empty() { None } else { validate_blender_version(s.unwrap(), strict) }
        }
        "copyright" => validate_copyright(value.as_arr().unwrap(), strict),
        "permissions" => validate_permissions_value(value, strict),
        "wheels" => validate_wheels(value.as_arr().unwrap()),
        "asset_library" => validate_asset_library(value.as_table().unwrap(), strict),
        "archive_size" => match value { Value::Int(i) => validate_archive_size(*i), _ => None },
        "archive_hash" => validate_archive_hash(s.unwrap()),
        _ => None,
    }
}
pub fn pkg_manifest_is_valid_or_error_impl(data: &BTreeMap<String, Value>, from_repo: bool,
                                           all_errors: bool, strict: bool) -> Option<Vec<String>> {
    let mut error_list = Vec::new();
    let key_sets: Vec<&[(&str, &[&str], bool)]> = if from_repo {
        vec![MANIFEST_KNOWN_KEYS, MANIFEST_KNOWN_KEYS_FROM_REPO]
    } else { vec![MANIFEST_KNOWN_KEYS] };
    for keys in key_sets {
        for (key, types, required) in keys {
            let Some(value) = data.get(*key) else {
                if *required {
                    error_list.push(format!("missing \"{key}\""));
                    if !all_errors { return Some(error_list); }
                }
                continue;
            };
            // Bool is not an int for archive_size purposes.
            let type_ok = types.contains(&value.type_name())
                && !(*key == "archive_size" && matches!(value, Value::Bool(_)));
            if !type_ok {
                let expected = if types.len() > 1 {
                    format!("[{}]", types.join(", "))
                } else { types[0].to_string() };
                error_list.push(format!("\"{key}\" must be a {expected}, not a {}",
                                        value.type_name()));
                if !all_errors { return Some(error_list); }
                continue;
            }
            if let Some(e) = validate_manifest_field(key, value, strict) {
                error_list.push(format!("key \"{key}\" invalid: {e}"));
                if !all_errors { return Some(error_list); }
            }
        }
    }
    if !error_list.is_empty() { return Some(error_list); }
    if strict {
        if let Some(Value::Table(permissions)) = data.get("permissions") {
            if let Some(Value::Str(manifest_type)) = data.get("type") {
                let perms: BTreeMap<String, String> = permissions.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect();
                if let Some(e) = pkg_manifest_permissions_valid_or_error(manifest_type, &perms) {
                    return Some(vec![format!("key \"permissions\" invalid: {e}")]);
                }
            }
        }
    }
    None
}
pub fn pkg_manifest_is_valid_or_error(data: &BTreeMap<String, Value>, from_repo: bool,
                                      strict: bool) -> Option<String> {
    pkg_manifest_is_valid_or_error_impl(data, from_repo, false, strict)
        .map(|errors| errors[0].clone())
}

fn str_field(data: &BTreeMap<String, Value>, key: &str) -> String {
    data.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}
fn opt_str_field(data: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    data.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}
fn str_list_field(data: &BTreeMap<String, Value>, key: &str) -> Vec<String> {
    data.get(key).and_then(|v| v.as_arr()).map(|items| {
        items.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()
    }).unwrap_or_default()
}
fn opt_str_list_field(data: &BTreeMap<String, Value>, key: &str) -> Option<Vec<String>> {
    if data.contains_key(key) { Some(str_list_field(data, key)) } else { None }
}
pub fn pkg_manifest_from_dict_and_validate_impl(data: &BTreeMap<String, Value>,
                                                from_repo: bool, all_errors: bool,
                                                strict: bool) -> Result<PkgManifest, Vec<String>> {
    if let Some(errors) = pkg_manifest_is_valid_or_error_impl(data, from_repo, all_errors, strict) {
        return Err(errors);
    }
    let permissions = match data.get("permissions") {
        Some(Value::Table(t)) => Some(t.iter()
            .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect()),
        Some(Value::Arr(items)) => Some(items.iter()
            .filter_map(|v| v.as_str().map(|s| (s.to_string(), String::new()))).collect()),
        _ => None,
    };
    Ok(PkgManifest {
        schema_version: str_field(data, "schema_version"),
        id: str_field(data, "id"), name: str_field(data, "name"),
        tagline: str_field(data, "tagline"), version: str_field(data, "version"),
        pkg_type: str_field(data, "type"), maintainer: str_field(data, "maintainer"),
        license: str_list_field(data, "license"),
        blender_version_min: str_field(data, "blender_version_min"),
        blender_version_max: opt_str_field(data, "blender_version_max"),
        website: opt_str_field(data, "website"),
        copyright: opt_str_list_field(data, "copyright"),
        permissions,
        tags: opt_str_list_field(data, "tags"),
        platforms: opt_str_list_field(data, "platforms"),
        wheels: opt_str_list_field(data, "wheels"),
        asset_library: data.get("asset_library").and_then(|v| v.as_table()).cloned(),
    })
}
pub fn pkg_manifest_archive_from_dict_and_validate(data: &BTreeMap<String, Value>, strict: bool)
    -> Result<PkgManifestArchive, String> {
    let manifest = pkg_manifest_from_dict_and_validate_impl(data, true, false, strict)
        .map_err(|e| e[0].clone())?;
    Ok(PkgManifestArchive {
        manifest,
        archive_size: match data.get("archive_size") { Some(Value::Int(i)) => *i, _ => 0 },
        archive_hash: str_field(data, "archive_hash").to_lowercase(),
        archive_url: str_field(data, "archive_url"),
    })
}
/// Swap in `[build.generated]` platforms/wheels when present.
pub fn pkg_manifest_dict_apply_build_generated_table(data: &mut BTreeMap<String, Value>) {
    let generated = data.get("build").and_then(|v| v.as_table())
        .and_then(|b| b.get("generated")).and_then(|v| v.as_table()).cloned();
    if let Some(generated) = generated {
        if let Some(platforms) = generated.get("platforms") {
            data.insert("platforms".into(), platforms.clone());
        }
        if let Some(wheels) = generated.get("wheels") {
            data.insert("wheels".into(), wheels.clone());
        }
    }
}
impl PkgManifestBuild {
    pub fn from_dict_all_errors(manifest_build: &BTreeMap<String, Value>,
                                extra_paths: &[String]) -> Result<Self, Vec<String>> {
        let mut error_list = Vec::new();
        let mut paths = None;
        if let Some(value) = manifest_build.get("paths") {
            match value {
                Value::Arr(items) => {
                    let mut combined: Vec<Value> = items.clone();
                    combined.extend(extra_paths.iter().map(|p| Value::Str(p.clone())));
                    if let Some(e) = validate_build_path_list(&combined) {
                        error_list.push(e);
                    }
                    paths = Some(combined.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string())).collect());
                }
                other => error_list.push(format!(
                    "[build]: \"paths\" must be a list, not a {}", other.type_name())),
            }
        }
        let mut paths_exclude_pattern = None;
        if let Some(value) = manifest_build.get("paths_exclude_pattern") {
            match value {
                Value::Arr(items) => {
                    if let Some(e) = validate_list_of_non_empty_strings(items) {
                        error_list.push(e);
                    }
                    paths_exclude_pattern = Some(items.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string())).collect());
                }
                other => error_list.push(format!(
                    "[build]: \"paths_exclude_pattern\" must be a list, not a {}",
                    other.type_name())),
            }
        }
        if paths.is_some() && paths_exclude_pattern.is_some() {
            error_list.push(
                "[build]: declaring both \"paths\" and \"paths_exclude_pattern\" is not supported"
                    .to_string());
        }
        if error_list.is_empty() {
            Ok(Self { paths, paths_exclude_pattern })
        } else { Err(error_list) }
    }
    pub fn default_exclude_patterns() -> Vec<String> {
        vec!["__pycache__/".into(), ".*".into(), "/*.zip".into(), "*.blend[1-9]".into()]
    }
}

// --- Tags ---------------------------------------------------------------------
/// (python-file key, extension type) pairs for valid-tags data.
pub const TAG_KEYS: &[(&str, &str)] = &[
    ("addons", "add-on"), ("asset_libraries", "asset-library"), ("themes", "theme"),
];
pub fn pkg_manifest_tags_valid_or_error(valid_tags: &BTreeSet<String>,
                                        manifest_tags: &[String]) -> Option<String> {
    for tag in manifest_tags {
        if !valid_tags.contains(tag) {
            let sorted: Vec<&str> = valid_tags.iter().map(|s| s.as_str()).collect();
            return Some(format!("found invalid tag \"{tag}\" not found in:\n({})",
                                sorted.join(", ")));
        }
    }
    None
}
/// Valid-tags map from parsed JSON data (keys are extension types).
pub fn tags_map_from_json(data: &Value, manifest_type: Option<&str>)
    -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let Some(table) = data.as_table() else {
        return Err(format!("JSON must contain a dict not a {}", data.type_name()));
    };
    let mut result = BTreeMap::new();
    for key in PKG_MANIFEST_TYPE_SUPPORTED {
        if let Some(t) = manifest_type { if t != *key { continue; } }
        let Some(value) = table.get(*key) else {
            return Err(if manifest_type.is_some() {
                format!("missing key \"{key}\", required by the manifest type")
            } else { format!("missing key \"{key}\"") });
        };
        let Some(items) = value.as_arr() else {
            return Err(format!("key \"{key}\" must be a list, not a {}", value.type_name()));
        };
        let mut tags = BTreeSet::new();
        for tag in items {
            match tag.as_str() {
                Some(s) => { tags.insert(s.to_string()); }
                None => return Err(format!("key \"{key}\" must contain strings, found a {}",
                                           tag.type_name())),
            }
        }
        result.insert(key.to_string(), tags);
    }
    if result.is_empty() {
        return Err(format!("unknown extension type {:?}", manifest_type.unwrap_or("")));
    }
    Ok(result)
}

// --- Platforms, wheels, Python versions ---------------------------------------
pub const PLATFORM_SYSTEM_REPLACE: &[(&str, &str)] = &[("darwin", "macos")];
pub const PLATFORM_MACHINE_REPLACE: &[(&str, &str)] = &[
    ("x86_64", "x64"), ("amd64", "x64"), ("aarch64", "arm64"), ("aarch32", "arm32"),
];
pub const PLATFORM_SYSTEM_REPLACE_FOR_WHEELS: &[(&str, &str)] = &[
    ("macosx", "macos"), ("manylinux", "linux"), ("musllinux", "linux"), ("win", "windows"),
];
fn replace_lookup(table: &[(&str, &str)], key: &str) -> String {
    table.iter().find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_string()).unwrap_or_else(|| key.to_string())
}
pub fn platform_from_system(system: &str, machine: &str) -> String {
    format!("{}-{}",
            replace_lookup(PLATFORM_SYSTEM_REPLACE, &system.to_lowercase()),
            replace_lookup(PLATFORM_MACHINE_REPLACE, &machine.to_lowercase()))
}
pub fn blender_platforms_from_wheel_platform(wheel_platform: &str) -> Vec<String> {
    let Some(i) = wheel_platform.find('_') else {
        return vec![wheel_platform.to_string()];
    };
    let mut head = wheel_platform[..i].to_string();
    let mut tail = wheel_platform[i + 1..].to_string();
    for (src, dst) in PLATFORM_SYSTEM_REPLACE_FOR_WHEELS {
        if head == *src
            || (head.starts_with(src) && head[src.len()..].chars().all(|c| c.is_ascii_digit())
                && head.len() > src.len()) {
            head = dst.to_string();
            break;
        }
    }
    let mut replaced = false;
    for (src, dst) in PLATFORM_MACHINE_REPLACE {
        if tail == *src || tail.ends_with(&format!("_{src}")) {
            tail = dst.to_string();
            replaced = true;
            break;
        }
    }
    if !replaced {
        tail = tail.rsplit('_').next().unwrap_or(&tail).to_string();
    }
    let tails: Vec<&str> = if head == "macos" && tail == "universal2" {
        vec!["x64", "arm64"]
    } else { vec![tail.as_str()] };
    tails.iter().map(|t| format!("{head}-{t}")).collect()
}
pub fn blender_platform_compatible_with_wheel_platform(platform: &str, wheel_platform: &str)
    -> bool {
    assert!(!platform.is_empty());
    if wheel_platform == "any" { return true; }
    blender_platforms_from_wheel_platform(wheel_platform).iter().any(|p| p == platform)
}
pub fn wheel_platform_from_filepath(wheel_filepath: &str) -> String {
    let filename = wheel_filepath.rsplit('/').next().unwrap_or(wheel_filepath);
    let stem = filename.strip_suffix(".whl").unwrap_or(filename);
    stem.split('-').last().unwrap_or("").to_string()
}
pub fn blender_platform_compatible_with_wheel_filepath(platform: &str, wheel_filepath: &str)
    -> bool {
    blender_platform_compatible_with_wheel_platform(
        platform, &wheel_platform_from_filepath(wheel_filepath))
}
/// Python version as (major) or (major, minor); minor None = major only.
pub type PythonVersion = (u32, Option<u32>);
pub fn python_versions_from_wheel_python_tag(python_tag: &str)
    -> Result<BTreeSet<PythonVersion>, String> {
    let mut versions = BTreeSet::new();
    for tag in python_tag.split('.') {
        let split = tag.find(|c: char| c.is_ascii_digit());
        let Some(split) = split.filter(|&i| i > 0) else {
            return Err(format!("wheel filename version could not be extracted from: \"{tag}\""));
        };
        let (prefix, number) = (&tag[..split], &tag[split..]);
        if !number.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("wheel filename version could not be extracted from: \"{tag}\""));
        }
        let prefix = prefix.to_lowercase();
        if prefix == "py" || prefix == "cp" {
            if number.len() > 1 {
                versions.insert((number[..1].parse().unwrap(),
                                 Some(number[1..].parse().unwrap())));
            } else {
                versions.insert((number.parse().unwrap(), None));
            }
        } else {
            return Err(format!(
                "wheel filename version prefix not recognized, found \"{prefix}\" in \"{python_tag}\", expected a value in (cp, py)"));
        }
    }
    Ok(versions)
}
pub fn python_versions_from_wheel_abi_tag(abi_tag: &str) -> BTreeSet<PythonVersion> {
    // Stable ABI only (`abi3` -> Python 3).
    let mut versions = BTreeSet::new();
    for tag in abi_tag.split('.') {
        if let Some(rest) = tag.strip_prefix("abi") {
            if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                versions.insert((rest.parse().unwrap(), None));
            }
        }
    }
    versions
}
pub fn python_versions_from_wheel(wheel_filename: &str)
    -> Result<BTreeSet<PythonVersion>, String> {
    let split: Vec<&str> = wheel_filename.split('-').collect();
    if !(5..=6).contains(&split.len()) {
        return Err(format!(
            "wheel filename must follow the spec \"{WHEEL_FILENAME_SPEC}\", found {wheel_filename:?}"));
    }
    let python_tag = split[split.len() - 3];
    let abi_tag = split[split.len() - 2];
    let from_abi = python_versions_from_wheel_abi_tag(abi_tag);
    if !from_abi.is_empty() { return Ok(from_abi); }
    python_versions_from_wheel_python_tag(python_tag)
}
pub fn python_versions_from_wheels(wheel_files: &[String])
    -> Result<BTreeSet<PythonVersion>, String> {
    assert!(!wheel_files.is_empty());
    let mut major_only: BTreeSet<PythonVersion> = BTreeSet::new();
    let mut major_minor: BTreeSet<PythonVersion> = BTreeSet::new();
    for filepath in wheel_files {
        let filename = filepath.rsplit('/').next().unwrap_or(filepath);
        for version in python_versions_from_wheel(filename)? {
            if version.0 <= 2 { continue; }
            if version.1.is_none() { major_only.insert(version); }
            else { major_minor.insert(version); }
        }
    }
    for version in &major_minor {
        major_only.remove(&(version.0, None));
    }
    Ok(major_only.union(&major_minor).copied().collect())
}
pub fn paths_filter_wheels_by_platform(wheels: &[String], platform: &str) -> Vec<String> {
    wheels.iter()
        .filter(|w| blender_platform_compatible_with_wheel_filepath(platform, w))
        .cloned().collect()
}
/// Split build paths per platform; wheels are the `[wheel_range]` slice.
pub fn build_paths_filter_by_platform(build_paths: &[(String, String)],
                                      wheel_range: (usize, usize),
                                      platforms: &[String])
    -> Vec<(Vec<(String, String)>, String)> {
    if platforms.is_empty() {
        return vec![(build_paths.to_vec(), String::new())];
    }
    if wheel_range.0 == wheel_range.1 {
        return platforms.iter().map(|p| (build_paths.to_vec(), p.clone())).collect();
    }
    let head = &build_paths[..wheel_range.0];
    let wheels = &build_paths[wheel_range.0..wheel_range.1];
    let tail = &build_paths[wheel_range.1..];
    platforms.iter().map(|platform| {
        let mut paths: Vec<(String, String)> = head.to_vec();
        paths.extend(wheels.iter()
            .filter(|item| blender_platform_compatible_with_wheel_filepath(platform, &item.1))
            .cloned());
        paths.extend(tail.iter().cloned());
        (paths, platform.clone())
    }).collect()
}

// --- Versions and repository filtering -----------------------------------------
pub fn generic_version_triple_parse_or_error(version: &str, identifier: &str)
    -> Result<(u32, u32, u32), String> {
    let mut parts: Vec<u32> = Vec::new();
    for part in version.split('.') {
        match part.parse::<u32>() {
            Ok(n) => parts.push(n),
            Err(e) => return Err(format!("unable to parse {identifier} version: {version}, {e}")),
        }
    }
    if parts.is_empty() {
        return Err(format!("unable to parse empty {identifier} version: {version}"));
    }
    while parts.len() < 3 { parts.push(0); }
    Ok((parts[0], parts[1], parts[2]))
}
pub fn blender_version_parse_or_error(version: &str) -> Result<(u32, u32, u32), String> {
    generic_version_triple_parse_or_error(version, "Blender")
}
pub fn python_version_parse_or_error(version: &str) -> Result<(u32, u32, u32), String> {
    generic_version_triple_parse_or_error(version, "Python")
}

/// Why an item was skipped / malformed during repository filtering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterOutcome { Keep, Skip(Option<String>), Malformed(String) }
pub fn repository_filter_skip(item: &BTreeMap<String, Value>,
                              filter_blender_version: (u32, u32, u32),
                              filter_platform: &str,
                              filter_python_version: (u32, u32, u32)) -> FilterOutcome {
    if pkg_manifest_skip_for_future_compat(item) {
        return FilterOutcome::Skip(None);
    }
    if let Some(platforms) = item.get("platforms") {
        match platforms.as_arr() {
            None => return FilterOutcome::Malformed(format!(
                "platforms is not a list, found: {}", platforms.type_name())),
            Some(list) => {
                let names: Vec<&str> = list.iter().filter_map(|v| v.as_str()).collect();
                if !names.is_empty() && !names.contains(&filter_platform) {
                    return FilterOutcome::Skip(Some(format!(
                        "This platform ({filter_platform}) isn't one of ({})",
                        names.join(", "))));
                }
            }
        }
    }
    if filter_python_version != (0, 0, 0) {
        if let Some(python_versions) = item.get("python_versions") {
            match python_versions.as_arr() {
                None => return FilterOutcome::Malformed(format!(
                    "python_versions is not a list, found: {}", python_versions.type_name())),
                Some(list) if !list.is_empty() => {
                    let mut names: Vec<String> = Vec::new();
                    for v in list {
                        match v.as_str() {
                            Some(s) => names.push(s.to_string()),
                            None => return FilterOutcome::Malformed(format!(
                                "python_versions is not a list of strings, found an item of type: {}",
                                v.type_name())),
                        }
                    }
                    let major_minor = format!("{}.{}", filter_python_version.0,
                                              filter_python_version.1);
                    let major_only = format!("{}", filter_python_version.0);
                    if !names.contains(&major_minor) && !names.contains(&major_only) {
                        return FilterOutcome::Skip(Some(format!(
                            "This Python version ({major_minor}) isn't compatible with ({})",
                            names.join(", "))));
                    }
                }
                _ => {}
            }
        }
    }
    if filter_blender_version != (0, 0, 0) {
        let mut parse_bound = |key: &str| -> Result<Option<(u32, u32, u32)>, String> {
            match item.get(key) {
                None => Ok(None),
                Some(Value::Str(s)) => blender_version_parse_or_error(s)
                    .map(Some)
                    .map_err(|e| format!("{key} invalid format: {e}")),
                Some(other) => Err(format!("{key} expected a string, found: {}",
                                           other.type_name())),
            }
        };
        let version_min = match parse_bound("blender_version_min") {
            Ok(v) => v, Err(e) => return FilterOutcome::Malformed(e),
        };
        let version_max = match parse_bound("blender_version_max") {
            Ok(v) => v, Err(e) => return FilterOutcome::Malformed(e),
        };
        let fmt = |v: (u32, u32, u32)| format!("{}.{}.{}", v.0, v.1, v.2);
        if let Some(min) = version_min {
            if filter_blender_version < min {
                return FilterOutcome::Skip(Some(format!(
                    "This Blender version ({}) doesn't meet the minimum supported version ({})",
                    fmt(filter_blender_version), fmt(min))));
            }
        }
        if let Some(max) = version_max {
            if filter_blender_version >= max {
                return FilterOutcome::Skip(Some(format!(
                    "This Blender version ({}) must be less than the maximum version ({})",
                    fmt(filter_blender_version), fmt(max))));
            }
        }
    }
    FilterOutcome::Keep
}

// --- Duplicate detection --------------------------------------------------------
pub fn pkg_manifest_detect_duplicates(
    pkg_items: &[(PkgManifest, String, Vec<PythonVersion>)]) -> Option<String> {
    const DUMMY_MIN: (u32, u32, u32) = (0, 0, 0);
    const DUMMY_MAX: (u32, u32, u32) = (1000, 0, 0);
    #[derive(Clone)]
    struct DupeInfo {
        filename: String, index: usize,
        range: ((u32, u32, u32), (u32, u32, u32)),
        platforms: Vec<String>, python_versions: Vec<PythonVersion>,
        own_python_versions: Vec<PythonVersion>,
    }
    let parse_or = |v: &Option<String>, default: (u32, u32, u32)| -> (u32, u32, u32) {
        match v {
            None => default,
            Some(s) => blender_version_parse_or_error(s).unwrap_or(default),
        }
    };
    let mut items: Vec<DupeInfo> = pkg_items.iter().enumerate().map(|(i, (m, f, py))| DupeInfo {
        filename: f.clone(), index: i,
        range: (parse_or(&Some(m.blender_version_min.clone()), DUMMY_MIN),
                parse_or(&m.blender_version_max, DUMMY_MAX)),
        platforms: Vec::new(), python_versions: Vec::new(),
        own_python_versions: py.clone(),
    }).collect();
    let mut platforms_all: BTreeSet<String> = BTreeSet::new();
    let mut python_all: BTreeSet<PythonVersion> = BTreeSet::new();
    for (manifest, _, py) in pkg_items {
        if let Some(platforms) = &manifest.platforms {
            platforms_all.extend(platforms.iter().cloned());
        }
        python_all.extend(py.iter().copied());
    }
    for (i, item) in items.iter_mut().enumerate() {
        let manifest = &pkg_items[i].0;
        item.platforms = if platforms_all.is_empty() {
            vec![String::new()]
        } else {
            manifest.platforms.clone()
                .unwrap_or_else(|| platforms_all.iter().cloned().collect())
        };
        item.python_versions = if python_all.is_empty() {
            vec![(0, None)]
        } else if item.own_python_versions.is_empty() {
            python_all.iter().copied().collect()
        } else {
            item.own_python_versions.clone()
        };
    }
    // Expand major-only Python versions to known major.minor versions.
    let mut major_to_full: BTreeMap<u32, Vec<PythonVersion>> = BTreeMap::new();
    for version in &python_all {
        if version.1.is_some() && python_all.contains(&(version.0, None)) {
            major_to_full.entry(version.0).or_default().push(*version);
        }
    }
    for item in items.iter_mut() {
        let existing: BTreeSet<PythonVersion> = item.python_versions.iter().copied().collect();
        let mut extra = Vec::new();
        for version in &item.own_python_versions {
            if version.1.is_none() {
                if let Some(full) = major_to_full.get(&version.0) {
                    extra.extend(full.iter().filter(|v| !existing.contains(v)).copied());
                }
            }
        }
        item.python_versions.extend(extra);
    }
    let mut per_cfg: BTreeMap<(String, PythonVersion), Vec<usize>> = BTreeMap::new();
    for (i, item) in items.iter().enumerate() {
        for platform in &item.platforms {
            for version in &item.python_versions {
                per_cfg.entry((platform.clone(), *version)).or_default().push(i);
            }
        }
    }
    let range_str = |range: ((u32, u32, u32), (u32, u32, u32))| -> String {
        if range.0 == DUMMY_MIN && range.1 == DUMMY_MAX {
            return "[undefined]".to_string();
        }
        let min = if range.0 == DUMMY_MIN { "...".to_string() }
            else { format!("{}.{}.{}", range.0.0, range.0.1, range.0.2) };
        let max = if range.1 == DUMMY_MAX { "...".to_string() }
            else { format!("{}.{}.{}", range.1.0, range.1.1, range.1.2) };
        format!("[{min} -> {max}]")
    };
    let mut duplicate_indices: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut duplicates_found: Vec<String> = Vec::new();
    for cfg_items in per_cfg.values() {
        if cfg_items.len() == 1 { continue; }
        let mut sorted = cfg_items.clone();
        sorted.sort_by_key(|&i| items[i].range);
        for pair in sorted.windows(2) {
            let (prev, curr) = (&items[pair[0]], &items[pair[1]]);
            if prev.range.1 > curr.range.0 {
                let key = (prev.index.min(curr.index), prev.index.max(curr.index));
                if duplicate_indices.insert(key) {
                    duplicates_found.push(format!("{}={} & {}={}",
                        prev.filename, range_str(prev.range),
                        curr.filename, range_str(curr.range)));
                }
            }
        }
    }
    if duplicates_found.is_empty() { None }
    else {
        Some(format!("{} duplicate(s) found, conflicting blender versions {}",
                     duplicates_found.len(), duplicates_found.join(", ")))
    }
}

// --- Path pattern matching -------------------------------------------------------
pub fn segment_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        if p.is_empty() { return t.is_empty(); }
        match p[0] {
            '*' => (0..=t.len()).any(|n| go(&p[1..], &t[n..])),
            '?' => !t.is_empty() && go(&p[1..], &t[1..]),
            '[' => {
                if t.is_empty() { return false; }
                let mut i = 1;
                let negate = i < p.len() && (p[i] == '!' || p[i] == '^');
                if negate { i += 1; }
                let mut matched = false;
                let mut first = true;
                while i < p.len() && (p[i] != ']' || first) {
                    first = false;
                    if i + 2 < p.len() && p[i + 1] == '-' && p[i + 2] != ']' {
                        if p[i] <= t[0] && t[0] <= p[i + 2] { matched = true; }
                        i += 3;
                    } else {
                        if p[i] == t[0] { matched = true; }
                        i += 1;
                    }
                }
                if i >= p.len() { return t[0] == '[' && go(&p[1..], &t[1..]); }
                (matched != negate) && go(&p[i + 1..], &t[1..])
            }
            c => !t.is_empty() && t[0] == c && go(&p[1..], &t[1..]),
        }
    }
    go(&p, &t)
}
#[derive(Clone, Debug)]
struct CompiledPattern {
    negate: bool, any_prefix: bool, only_directory: bool, segments: Vec<String>,
}
fn compile_pattern(pattern: &str) -> Option<CompiledPattern> {
    let (negate, mut pat) = if let Some(rest) = pattern.strip_prefix("\\!") {
        (false, format!("!{rest}"))
    } else if let Some(rest) = pattern.strip_prefix('!') {
        (true, rest.trim_start_matches('!').to_string())
    } else {
        (false, pattern.to_string())
    };
    if pat.is_empty() { return None; }
    while pat.contains("//") { pat = pat.replace("//", "/"); }
    loop {
        if let Some(s) = pat.strip_suffix("/**/") { pat = s.to_string(); }
        else if let Some(s) = pat.strip_suffix("/**") { pat = format!("{s}/"); }
        else { break; }
    }
    loop {
        if let Some(s) = pat.strip_prefix("/**/") { pat = s.to_string(); }
        else if let Some(s) = pat.strip_prefix("**/") { pat = s.to_string(); }
        else { break; }
    }
    while pat.contains("/**/**/") { pat = pat.replace("/**/**/", "/**/"); }
    let any_prefix = !pat.starts_with('/');
    let pat = pat.trim_start_matches('/');
    let only_directory = pat.ends_with('/');
    let pat = pat.trim_end_matches('/');
    if pat.is_empty() { return None; }
    Some(CompiledPattern { negate, any_prefix, only_directory,
                           segments: pat.split('/').map(|s| s.to_string()).collect() })
}
fn segments_match(pattern: &[String], path: &[&str]) -> bool {
    if pattern.is_empty() { return path.is_empty(); }
    if pattern[0] == "**" {
        return (0..=path.len()).any(|n| segments_match(&pattern[1..], &path[n..]));
    }
    !path.is_empty() && segment_match(&pattern[0], path[0])
        && segments_match(&pattern[1..], &path[1..])
}
#[derive(Clone, Debug, Default)]
pub struct PathPatternMatch { patterns: Vec<CompiledPattern> }
impl PathPatternMatch {
    pub fn new(path_patterns: &[String]) -> Self {
        Self { patterns: path_patterns.iter().filter_map(|p| compile_pattern(p)).collect() }
    }
    pub fn test_path(&self, path: &str) -> bool {
        assert!(!path.starts_with('/'));
        let is_dir = path.ends_with('/');
        let trimmed = path.trim_end_matches('/');
        let components: Vec<&str> = if trimmed.is_empty() {
            Vec::new()
        } else { trimmed.split('/').collect() };
        let mut result = false;
        for pat in &self.patterns {
            if self.pattern_matches(pat, &components, is_dir) {
                if pat.negate { return false; }
                result = true;
            }
        }
        result
    }
    fn pattern_matches(&self, pat: &CompiledPattern, components: &[&str], is_dir: bool) -> bool {
        let starts: Vec<usize> = if pat.any_prefix {
            (0..=components.len()).collect()
        } else { vec![0] };
        for start in starts {
            let rest = &components[start..];
            if pat.only_directory {
                for end in 1..=rest.len() {
                    if segments_match(&pat.segments, &rest[..end])
                        && (end < rest.len() || is_dir) {
                        return true;
                    }
                }
            } else if segments_match(&pat.segments, rest) {
                return true;
            }
        }
        false
    }
}

// --- Generic filesystem / formatting helpers ------------------------------------
pub fn size_as_fmt_string(mut num: f64, precision: usize) -> String {
    for unit in ["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB"] {
        if num.abs() < 1024.0 {
            return format!("{num:3.precision$}{unit}", precision = precision);
        }
        num /= 1024.0;
    }
    format!("{num:.precision$}YB", precision = precision)
}
pub struct CleanupPathsContext {
    pub files: Vec<PathBuf>, pub directories: Vec<PathBuf>,
}
impl CleanupPathsContext {
    pub fn cleanup(&self) {
        for f in &self.files {
            if f.exists() { let _ = std::fs::remove_file(f); }
        }
        for d in &self.directories {
            if d.exists() { let _ = std::fs::remove_dir_all(d); }
        }
    }
}
impl Drop for CleanupPathsContext {
    fn drop(&mut self) { self.cleanup(); }
}
/// Recursive scan yielding (full path, relative path); symlinks skipped,
/// `filter_fn(relative, is_dir)` gates descent and inclusion.
pub fn scandir_recursive(path: &Path, filter_fn: &dyn Fn(&str, bool) -> bool)
    -> Vec<(PathBuf, String)> {
    fn walk(base: &Path, dir: &Path, filter_fn: &dyn Fn(&str, bool) -> bool,
            out: &mut Vec<(PathBuf, String)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_symlink() { continue; }
            let relative = entry_path.strip_prefix(base).unwrap_or(&entry_path)
                .to_string_lossy().replace('\\', "/");
            let is_dir = entry_path.is_dir();
            if !filter_fn(&relative, is_dir) { continue; }
            if is_dir {
                walk(base, &entry_path, filter_fn, out);
            } else if entry_path.is_file() {
                out.push((entry_path, relative));
            }
        }
    }
    let mut out = Vec::new();
    walk(path, path, filter_fn, &mut out);
    out
}
pub fn rmtree_with_fallback_or_error(path: &Path, remove_file: bool, remove_link: bool)
    -> Option<String> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => None,
        Err(e) => {
            let is_file = path.is_file() && !path.is_symlink();
            let is_link = path.is_symlink();
            if (is_file && remove_file) || (is_link && remove_link) {
                match std::fs::remove_file(path) {
                    Ok(()) => None,
                    Err(e) => Some(e.to_string()),
                }
            } else {
                Some(e.to_string())
            }
        }
    }
}
/// Rename-then-remove so a locked directory never leaves a half-deleted
/// package at the destination name.
pub fn rmtree_with_fallback_or_error_pseudo_atomic(
    path: &Path, temp_prefix_and_suffix: (&str, &str),
    remove_file: bool, remove_link: bool) -> Option<String> {
    let mut target = path.to_path_buf();
    if path.is_dir() {
        let parent = path.parent().unwrap_or(Path::new(""));
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let base = parent.join(format!("{}{}{}",
                                       temp_prefix_and_suffix.0, name, temp_prefix_and_suffix.1));
        let mut test = base.clone();
        let mut count = 0;
        while test.exists() || test.is_symlink() {
            test = PathBuf::from(format!("{}{count}", base.display()));
            count += 1;
            if count > 1000 {
                return Some(format!("Unable to create a new path at: {}", test.display()));
            }
        }
        match std::fs::rename(path, &test) {
            Ok(()) => target = test,
            Err(e) => return Some(e.to_string()),
        }
    }
    rmtree_with_fallback_or_error(&target, remove_file, remove_link)
}
/// Expand a `/`-separated build path list against a source directory.
pub fn build_paths_expand_iter(path: &str, path_list: &[String]) -> Vec<(String, String)> {
    let path_strip = path.trim_end_matches('/');
    path_list.iter().map(|filepath| {
        let mut fp = filepath.clone();
        while fp.contains("//") { fp = fp.replace("//", "/"); }
        while let Some(rest) = fp.strip_prefix("./") { fp = rest.to_string(); }
        (format!("{path_strip}/{}", fp.trim_start_matches('/')), fp)
    }).collect()
}
pub fn filepath_skip_compress(filepath: &str) -> bool {
    let lower = filepath.to_lowercase();
    [".whl", ".bz2", ".gz", ".lz4", ".lzma", ".rar", ".xz", ".zip", ".zst",
     ".tbz2", ".tgz", ".txz", ".tzst"].iter().any(|ext| lower.ends_with(ext))
}
/// SHA-256 of file contents: (size, hex digest with optional prefix).
pub fn sha256_from_file_or_error(filepath: &Path, hash_prefix: bool)
    -> Result<(u64, String), String> {
    let data = std::fs::read(filepath)
        .map_err(|e| format!("error opening file: {e}"))?;
    let digest = sha256_hex(&data);
    Ok((data.len() as u64,
        if hash_prefix { format!("sha256:{digest}") } else { digest }))
}
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1],
                                       chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch)
                .wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(temp1);
            d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}
/// Deterministic pseudo-random ASCII lines (incompressible filler for
/// dummy packages), seeded by string hash.
pub fn random_ascii_lines(seed: &str, width: usize, count: usize) -> Vec<String> {
    let chars_init: Vec<char> =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
    let mut chars = chars_init.clone();
    while chars.len() < width { chars.extend(chars_init.iter()); }
    let mut state: u64 = 1469598103934665603;
    for b in seed.bytes() {
        state ^= b as u64;
        state = state.wrapping_mul(1099511628211);
    }
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    (0..count).map(|_| {
        let mut shuffled = chars.clone();
        for i in (1..shuffled.len()).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            shuffled.swap(i, j);
        }
        shuffled[..width.min(shuffled.len())].iter().collect()
    }).collect()
}

// --- URLs and repository data ---------------------------------------------------
pub fn path_to_url(path: &str) -> String {
    let mut out = String::from("file://");
    if !path.starts_with('/') { out.push('/'); }
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' =>
                out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
pub fn path_from_url(url: &str) -> String {
    let after_scheme = url.split("://").nth(1).unwrap_or(url);
    let (netloc, path) = match after_scheme.find('/') {
        Some(i) => (&after_scheme[..i], &after_scheme[i..]),
        None => (after_scheme, ""),
    };
    let decoded = percent_decode(path);
    if netloc.is_empty() { decoded } else { format!("{netloc}{decoded}") }
}
pub fn url_has_known_prefix(path: &str) -> bool {
    URL_KNOWN_PREFIX.iter().any(|p| path.starts_with(p))
}
pub fn url_is_filesystem(url: &str) -> bool {
    if url.starts_with("file://") { return true; }
    assert!(url_has_known_prefix(url), "unreachable, prefix not known");
    false
}
pub fn remote_url_has_filename_suffix(url: &str) -> bool {
    url.ends_with(&format!("/{PKG_REPO_LIST_FILENAME}"))
}
pub fn remote_url_get(url: &str) -> String {
    if url_is_filesystem(url) {
        if remote_url_has_filename_suffix(url) { return url.to_string(); }
        return format!("{}/{PKG_REPO_LIST_FILENAME}", url.trim_end_matches('/'));
    }
    url.to_string()
}
pub fn remote_url_params_strip(url: &str) -> String {
    let end = url.find(['?', '#', ';']).unwrap_or(url.len());
    url[..end].to_string()
}
pub fn remote_url_validate_or_error(url: &str) -> Option<String> {
    if url_has_known_prefix(url) { None }
    else {
        Some(format!("remote URL doesn't begin with a known prefix: {}",
                     URL_KNOWN_PREFIX.join(" ")))
    }
}
pub fn url_request_headers_create(accept_json: bool, user_agent: &str, access_token: &str)
    -> Vec<(&'static str, String)> {
    let mut headers = Vec::new();
    if accept_json { headers.push(("Accept", "application/json".to_string())); }
    if !user_agent.is_empty() { headers.push(("User-Agent", user_agent.to_string())); }
    if !access_token.is_empty() {
        headers.push(("Authorization", format!("Bearer {access_token}")));
    }
    headers
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RetrieveErrorKind { FileNotFound, Timeout, Http(u16), Url, Other }
pub fn url_retrieve_exception_is_connectivity(kind: RetrieveErrorKind) -> bool {
    matches!(kind, RetrieveErrorKind::FileNotFound | RetrieveErrorKind::Timeout
             | RetrieveErrorKind::Http(_) | RetrieveErrorKind::Url)
}
pub fn url_retrieve_exception_as_message(kind: RetrieveErrorKind, detail: &str,
                                         prefix: &str, url: &str) -> String {
    let stripped = remote_url_params_strip(url);
    match kind {
        RetrieveErrorKind::FileNotFound =>
            format!("{prefix}: file-not-found ({detail}) reading {stripped:?}!"),
        RetrieveErrorKind::Timeout =>
            format!("{prefix}: timeout ({detail}) reading {stripped:?}!"),
        RetrieveErrorKind::Http(403) =>
            format!("{prefix}: HTTP error (403) access token may be incorrect, reading {stripped:?}!"),
        RetrieveErrorKind::Http(_) =>
            format!("{prefix}: HTTP error ({detail}) reading {stripped:?}!"),
        RetrieveErrorKind::Url =>
            format!("{prefix}: URL error ({detail}) reading {stripped:?}!"),
        RetrieveErrorKind::Other =>
            format!("{prefix}: unexpected error ({detail}) reading {stripped:?}!"),
    }
}
pub fn repo_local_private_dir(local_dir: &Path) -> PathBuf {
    local_dir.join(REPO_LOCAL_PRIVATE_DIR)
}
pub fn repo_local_private_dir_ensure(local_dir: &Path) -> Result<PathBuf, String> {
    let dir = repo_local_private_dir(local_dir);
    if !dir.is_dir() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}
pub fn repo_local_private_dir_ensure_with_subdir(local_dir: &Path, subdir: &str)
    -> Result<PathBuf, String> {
    let dir = repo_local_private_dir_ensure(local_dir)?.join(subdir);
    if !dir.is_dir() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}
pub fn pkg_repo_data_from_json_or_error(json_data: &BTreeMap<String, Value>)
    -> Result<PkgRepoData, String> {
    let version = match json_data.get("version") {
        None => "v1".to_string(),
        Some(Value::Str(s)) => s.clone(),
        Some(_) => return Err("expected \"version\" to be a string".into()),
    };
    let blocklist = match json_data.get("blocklist") {
        None => Vec::new(),
        Some(Value::Arr(items)) => {
            let mut out = Vec::new();
            for item in items {
                match item.as_table() {
                    Some(t) => out.push(t.clone()),
                    None => return Err("expected \"blocklist\" contain dictionary items".into()),
                }
            }
            out
        }
        Some(_) => return Err("expected \"blocklist\" to be a list".into()),
    };
    let assetlib_auth_method = match json_data.get("assetlib_auth_method") {
        None => "PER_LIBRARY".to_string(),
        Some(Value::Str(s)) => s.clone(),
        Some(_) => return Err("expected \"assetlib_auth_method\" to be a string".into()),
    };
    let data = match json_data.get("data") {
        None => Vec::new(),
        Some(Value::Arr(items)) => {
            let mut out = Vec::new();
            for item in items {
                match item.as_table() {
                    Some(t) => out.push(t.clone()),
                    None => return Err("expected \"data\" contain dictionary items".into()),
                }
            }
            out
        }
        Some(_) => return Err("expected \"data\" to be a list".into()),
    };
    Ok(PkgRepoData { version, blocklist, assetlib_auth_method, data })
}
pub fn pkg_repo_data_as_info_lines(repo: &PkgRepoData) -> Vec<String> {
    let mut type_from_id: BTreeMap<String, String> = BTreeMap::new();
    for elem in &repo.data {
        if pkg_manifest_skip_for_future_compat(elem) { continue; }
        let id = elem.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let ty = elem.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
        type_from_id.entry(id).or_insert(ty);
    }
    let mut type_count: BTreeMap<String, usize> = BTreeMap::new();
    for ty in type_from_id.values() { *type_count.entry(ty.clone()).or_insert(0) += 1; }
    let mut lines = vec![
        format!("version: {}", repo.version),
        format!("blocklist: {}", repo.blocklist.len()),
        format!("packages: {}", type_from_id.len()),
    ];
    for (ty, count) in &type_count {
        lines.push(format!("  {ty}: {count}"));
    }
    lines.push(format!("assetlib_auth_method: {}", repo.assetlib_auth_method));
    lines
}
pub fn repo_json_is_valid_or_error(data: &Value) -> Option<String> {
    let Some(result) = data.as_table() else {
        return Some(format!("Expected a dictionary, not a {}", data.type_name()));
    };
    match result.get("version") {
        None => return Some("Expected a \"version\" key which was not found".into()),
        Some(Value::Str(_)) => {}
        Some(_) => return Some("Expected \"version\" value to be a version string".into()),
    }
    if let Some(blocklist) = result.get("blocklist") {
        match blocklist.as_arr() {
            None => return Some(format!("Expected \"blocklist\" to be a list, not a {}",
                                        blocklist.type_name())),
            Some(items) => {
                for item in items {
                    if item.as_table().is_none() {
                        return Some(format!(
                            "Expected \"blocklist\" to be a list of dictionaries, found {}",
                            item.type_name()));
                    }
                }
            }
        }
    }
    let Some(items) = result.get("data").and_then(|v| v.as_arr()) else {
        return Some(if result.contains_key("data") {
            "Expected \"data\" value to be a list".into()
        } else {
            "Expected a \"data\" key which was not found".into()
        });
    };
    for (i, item) in items.iter().enumerate() {
        let Some(item) = item.as_table() else {
            return Some(format!("Expected item at index {i} to have an \"id\""));
        };
        let Some(id_value) = item.get("id") else {
            return Some(format!("Expected item at index {i} to have an \"id\""));
        };
        let Some(id) = id_value.as_str() else {
            return Some(format!("Expected item at index {i} to have a string id, not a {}",
                                id_value.type_name()));
        };
        if let Some(e) = pkg_idname_is_valid_or_error(id) {
            return Some(format!(
                "Expected key at index {i} to be an identifier, \"{id}\" failed: {e}"));
        }
        if pkg_manifest_skip_for_future_compat(item) { continue; }
        if let Some(e) = pkg_manifest_is_valid_or_error(item, true, false) {
            return Some(format!("Error at index {i}: {e}"));
        }
    }
    None
}
pub fn pkg_server_repo_config_from_dict(result: &BTreeMap<String, Value>)
    -> Result<PkgServerRepoConfig, String> {
    let schema_version = match result.get("schema_version") {
        Some(Value::Str(s)) if !s.is_empty() => s.clone(),
        _ => return Err("missing \"schema_version\" field".into()),
    };
    let blocklist_items = match result.get("blocklist") {
        Some(Value::Arr(items)) if !items.is_empty() => items.clone(),
        _ => return Err("missing \"blocklist\" field".into()),
    };
    let mut blocklist = Vec::new();
    for item in &blocklist_items {
        let Some(item) = item.as_table() else {
            return Err(format!("blocklist contains non dictionary item, found ({})",
                               item.type_name()));
        };
        if item.get("id").and_then(|v| v.as_str()).is_none() {
            return Err("blocklist items must have a string typed \"id\" entry".into());
        }
        if item.get("reason").and_then(|v| v.as_str()).is_none() {
            return Err("blocklist items must have a string typed \"reason\" entry".into());
        }
        blocklist.push(item.clone());
    }
    Ok(PkgServerRepoConfig { schema_version, blocklist })
}
/// Detect a single wrapping directory containing the manifest in a zip
/// member list; "" for root manifest, None when absent/ambiguous.
pub fn pkg_zipfile_detect_subdir_or_none(member_names: &[String]) -> Option<String> {
    if member_names.iter().any(|n| n == PKG_MANIFEST_FILENAME_TOML) {
        return Some(String::new());
    }
    let suffix = format!("/{PKG_MANIFEST_FILENAME_TOML}");
    let mut base_dir: Option<String> = None;
    for filename in member_names {
        if filename.starts_with('.') { continue; }
        if !filename.ends_with(&suffix) { continue; }
        let dir_part = &filename[..filename.len() - suffix.len()];
        if dir_part.contains('/') { continue; }
        if base_dir.is_some() { return None; }
        base_dir = Some(filename[..filename.len() - PKG_MANIFEST_FILENAME_TOML.len()].to_string());
    }
    base_dir
}
/// Legacy add-on detection over (member name, content) pairs.
pub fn pkg_is_legacy_addon(filepath: &str, members: &[(String, Vec<u8>)]) -> bool {
    if filepath.to_lowercase().ends_with(".py") { return true; }
    let names: Vec<String> = members.iter().map(|(n, _)| n.clone()).collect();
    if pkg_zipfile_detect_subdir_or_none(&names).is_some() { return false; }
    members.iter().any(|(name, content)| {
        !name.starts_with('.') && name.to_lowercase().ends_with(".py")
            && content.windows(7).any(|w| w == b"bl_info")
    })
}
/// Re-root zip members under `root_dir`, dropping everything else.
pub fn zipfile_make_root_directory(members: &[String], root_dir: &str) -> Vec<String> {
    assert!(root_dir.ends_with('/'));
    members.iter().filter_map(|name| {
        let stripped = name.strip_prefix(root_dir)?;
        if stripped.is_empty() { None } else { Some(stripped.to_string()) }
    }).collect()
}

// --- Argument handlers and tables -----------------------------------------------
pub fn arg_handle_int_as_bool(value: &str) -> Result<bool, String> {
    match value.parse::<i64>() {
        Ok(0) => Ok(false),
        Ok(1) => Ok(true),
        _ => Err("Expected a 0 or 1".into()),
    }
}
pub fn arg_handle_str_as_package_names(value: &str) -> Result<Vec<String>, String> {
    let result: Vec<String> = value.split(',').map(|s| s.to_string()).collect();
    for name in &result {
        if let Some(e) = pkg_idname_is_valid_or_error(name) {
            return Err(format!("Invalid name \"{name}\". {e}"));
        }
    }
    Ok(result)
}
pub fn arg_handle_str_as_temp_prefix_and_suffix(value: &str)
    -> Result<(String, String), String> {
    if value.matches('/').count() != 1 && value.len() > 1 {
        return Err("Must contain a \"/\" character with a prefix and/or suffix".into());
    }
    let (a, b) = value.split_once('/').unwrap_or((value, ""));
    Ok((a.to_string(), b.to_string()))
}

#[derive(Clone, Copy, Debug)]
pub struct ArgDef {
    pub flag: &'static str, pub dest: &'static str, pub help: &'static str,
    pub default: &'static str, pub required: bool, pub action: &'static str,
    pub choices: &'static [&'static str], pub metavar: &'static str,
}
const fn arg(flag: &'static str, dest: &'static str, help: &'static str) -> ArgDef {
    ArgDef { flag, dest, help, default: "", required: false, action: "store",
             choices: &[], metavar: "" }
}
pub const ARG_SPLIT_PLATFORMS: ArgDef = ArgDef { action: "store_true", default: "False",
    ..arg("--split-platforms", "split_platforms",
          "Build a separate package for each platform, adding the platform as a file name suffix") };
pub const ARG_VALID_TAGS: ArgDef = ArgDef { metavar: "VALID_TAGS_JSON",
    ..arg("--valid-tags", "valid_tags_filepath",
          "Reference a file path containing valid tags lists (JSON dict of lists keyed by extension type); empty path disables") };
pub const ARG_REPO_CONFIG: ArgDef = ArgDef { metavar: "REPO_CONFIG",
    ..arg("--repo-config", "repo_config",
          "Optional server configuration (defaults to blender_repo.toml in the repository directory), e.g. blocklist entries") };
pub const ARG_ASSETLIB_AUTH_METHOD: ArgDef = ArgDef {
    choices: &["PER_LIBRARY", "FROM_REPOSITORY"], default: "PER_LIBRARY",
    ..arg("--assetlib-auth-method", "assetlib_auth_method",
          "How asset libraries authenticate: PER_LIBRARY (own token) or FROM_REPOSITORY (repository token)") };
pub const ARG_HTML: ArgDef = ArgDef { action: "store_true", default: "False",
    ..arg("--html", "html", "Create index.html as well as the repository JSON") };
pub const ARG_HTML_TEMPLATE: ArgDef = ArgDef { metavar: "HTML_TEMPLATE_FILE",
    ..arg("--html-template", "html_template",
          "HTML template overriding the default; ${body} and ${date} are replaced") };
pub const ARG_PACKAGES: ArgDef = arg("", "packages",
    "The packages to operate on (separated by `,` without spaces).");
pub const ARG_FILES: ArgDef = ArgDef { action: "nargs+",
    ..arg("", "files", "The files to operate on (one or more arguments).") };
pub const ARG_REPO_DIR: ArgDef = ArgDef { required: true,
    ..arg("--repo-dir", "repo_dir", "The remote repository directory.") };
pub const ARG_REMOTE_NAME: ArgDef = arg("--remote-name", "remote_name",
    "The remote repository name.");
pub const ARG_REMOTE_URL: ArgDef = ArgDef { required: true,
    ..arg("--remote-url", "remote_url", "The remote repository URL.") };
pub const ARG_LOCAL_DIR: ArgDef = ArgDef { required: true,
    ..arg("--local-dir", "local_dir", "The local checkout.") };
pub const ARG_USER_DIR: ArgDef = arg("--user-dir", "user_dir",
    "Additional files associated with this package.");
pub const ARG_BLENDER_VERSION: ArgDef = ArgDef { default: "0.0.0",
    ..arg("--blender-version", "blender_version",
          "The version of Blender used for selecting packages.") };
pub const ARG_PYTHON_VERSION: ArgDef = ArgDef { default: "0.0.0",
    ..arg("--python-version", "python_version",
          "The version of Python used for selecting packages.") };
pub const ARG_TEMP_PREFIX_AND_SUFFIX: ArgDef = ArgDef { default: "./.temp",
    ..arg("--temp-prefix-and-suffix", "temp_prefix_and_suffix",
          "Template used when removing files; a slash separates prefix/suffix") };
pub const ARG_SOURCE_PATH: ArgDef = ArgDef { action: "nargs?", default: ".",
    metavar: "SOURCE_PATH",
    ..arg("", "source_path",
          "Package source path (directory or archive) containing a blender_manifest.toml; defaults to current directory") };
pub const ARG_SOURCE_DIR: ArgDef = ArgDef { default: ".",
    ..arg("--source-dir", "source_dir",
          "Package source directory containing a blender_manifest.toml; defaults to current directory") };
pub const ARG_OUTPUT_DIR: ArgDef = ArgDef { default: ".",
    ..arg("--output-dir", "output_dir", "Package output directory; defaults to current directory") };
pub const ARG_OUTPUT_FILEPATH: ArgDef = arg("--output-filepath", "output_filepath",
    "Package output filepath (should include a .zip extension); defaults to {id}-{version}.zip");
pub const ARG_OUTPUT_TYPE: ArgDef = ArgDef { choices: &["TEXT", "JSON", "JSON_0"],
    default: "TEXT",
    ..arg("--output-type", "output_type", "Output type: TEXT, JSON (new-lines), JSON_0 (null bytes)") };
pub const ARG_LOCAL_CACHE: ArgDef = ArgDef { default: "True",
    ..arg("--local-cache", "local_cache",
          "Use local cache; when disabled packages always download from remote") };
pub const ARG_ONLINE_USER_AGENT: ArgDef = arg("--online-user-agent", "online_user_agent",
    "User-agent for web requests; some sites reject requests when unset");
pub const ARG_ACCESS_TOKEN: ArgDef = arg("--access-token", "access_token",
    "Access token for remote repositories which require authorized access");
pub const ARG_VERBOSE: ArgDef = ArgDef { action: "store_true", default: "False",
    ..arg("--verbose", "verbose", "Include verbose output.") };
pub const ARG_TIMEOUT: ArgDef = ArgDef { default: "10.0",
    ..arg("--timeout", "timeout", "Timeout when reading from remote location.") };
pub const ARG_FORCE_EXIT_OK: ArgDef = ArgDef { action: "store_true", default: "False",
    ..arg("--force-exit-ok", "force_exit_ok",
          "Silently ignore broken pipe, use when the caller may disconnect.") };
pub const ARG_DEMOTE_CONNECTION_ERRORS: ArgDef = ArgDef { action: "store_true",
    default: "False",
    ..arg("--demote-connection-errors-to-status", "demote_connection_errors_to_status",
          "Demote connection-failure errors to status updates") };
pub const ARG_EXTENSION_OVERRIDE: ArgDef = arg("--extension-override", "extension_override",
    "Non-standard extension appended to paths written to, leaving the repository file untouched for caller locking");
pub const ARG_PACKAGE_NAMES: ArgDef = ArgDef { required: true,
    ..arg("--package-names", "package_names", "Comma separated list of package names to create (no-spaces).") };
pub const ARG_TIME_DURATION: ArgDef = ArgDef { default: "0.0",
    ..arg("--time-duration", "time_duration", "How long to run the demo for (zero to run forever).") };
pub const ARG_TIME_DELAY: ArgDef = ArgDef { default: "0.05",
    ..arg("--time-delay", "time_delay", "Delay between updates.") };
pub const ARG_STEPS_LIMIT: ArgDef = ArgDef { default: "100",
    ..arg("--steps-limit", "steps_limit", "The number of steps to report") };

#[derive(Clone, Copy, Debug)]
pub struct SubcommandDef {
    pub name: &'static str, pub help: &'static str, pub description: &'static str,
    pub args: &'static [ArgDef], pub internal_only: bool,
    /// `--output-type` is added only when internal args are enabled for
    /// server-generate/build/validate.
    pub output_type_when_internal: bool,
}
pub const SUBCOMMANDS: &[SubcommandDef] = &[
    SubcommandDef { name: "server-generate", help: "Create a listing from all packages.",
        description: "Generate a listing of all packages stored in a directory for static-file hosting.",
        args: &[ARG_REPO_DIR, ARG_REPO_CONFIG, ARG_ASSETLIB_AUTH_METHOD, ARG_HTML, ARG_HTML_TEMPLATE],
        internal_only: false, output_type_when_internal: true },
    SubcommandDef { name: "list", help: "List all available packages.",
        description: "List all available packages.",
        args: &[ARG_REMOTE_URL, ARG_LOCAL_DIR, ARG_ONLINE_USER_AGENT, ARG_ACCESS_TOKEN,
                ARG_OUTPUT_TYPE, ARG_TIMEOUT, ARG_DEMOTE_CONNECTION_ERRORS],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "repo-info", help: "Show repository information.",
        description: "Show high level information about a repository.",
        args: &[ARG_REMOTE_URL, ARG_ONLINE_USER_AGENT, ARG_ACCESS_TOKEN,
                ARG_OUTPUT_TYPE, ARG_TIMEOUT, ARG_DEMOTE_CONNECTION_ERRORS],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "sync", help: "Refresh from the remote repository.",
        description: "Refresh from remote repository (sync).",
        args: &[ARG_REMOTE_URL, ARG_REMOTE_NAME, ARG_LOCAL_DIR, ARG_ONLINE_USER_AGENT,
                ARG_ACCESS_TOKEN, ARG_OUTPUT_TYPE, ARG_TIMEOUT, ARG_FORCE_EXIT_OK,
                ARG_DEMOTE_CONNECTION_ERRORS, ARG_EXTENSION_OVERRIDE],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "install-files", help: "Install package from the file-system.",
        description: "Install packages from the file-system.",
        args: &[ARG_FILES, ARG_LOCAL_DIR, ARG_BLENDER_VERSION, ARG_PYTHON_VERSION,
                ARG_TEMP_PREFIX_AND_SUFFIX, ARG_OUTPUT_TYPE],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "install", help: "Install package.",
        description: "Install the package.",
        args: &[ARG_PACKAGES, ARG_REMOTE_URL, ARG_LOCAL_DIR, ARG_LOCAL_CACHE,
                ARG_ONLINE_USER_AGENT, ARG_BLENDER_VERSION, ARG_PYTHON_VERSION,
                ARG_ACCESS_TOKEN, ARG_TEMP_PREFIX_AND_SUFFIX, ARG_OUTPUT_TYPE, ARG_TIMEOUT],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "uninstall", help: "Uninstall a package.",
        description: "Uninstall the package.",
        args: &[ARG_PACKAGES, ARG_LOCAL_DIR, ARG_USER_DIR,
                ARG_TEMP_PREFIX_AND_SUFFIX, ARG_OUTPUT_TYPE],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "build", help: "Build a package.",
        description: "Build a package in the current directory.",
        args: &[ARG_SOURCE_DIR, ARG_OUTPUT_DIR, ARG_OUTPUT_FILEPATH, ARG_VALID_TAGS,
                ARG_SPLIT_PLATFORMS, ARG_VERBOSE],
        internal_only: false, output_type_when_internal: true },
    SubcommandDef { name: "validate", help: "Validate a package.",
        description: "Validate the package meta-data in the current directory.",
        args: &[ARG_SOURCE_PATH, ARG_VALID_TAGS],
        internal_only: false, output_type_when_internal: true },
    SubcommandDef { name: "dummy-repo", help: "Create a dummy repository.",
        description: "Create a dummy repository, intended for testing.",
        args: &[ARG_PACKAGE_NAMES, ARG_OUTPUT_TYPE, ARG_REPO_DIR],
        internal_only: true, output_type_when_internal: false },
    SubcommandDef { name: "dummy-progress", help: "Dummy progress output.",
        description: "Demo output, included for testing.",
        args: &[ARG_TIME_DURATION, ARG_TIME_DELAY, ARG_STEPS_LIMIT, ARG_OUTPUT_TYPE],
        internal_only: true, output_type_when_internal: false },
];
/// Subcommands visible for the given internal-args mode, in parser order
/// (server, client queries, client actions, dummy, authoring).
pub fn subcommands_for_mode(args_internal: bool) -> Vec<&'static SubcommandDef> {
    let order = ["server-generate", "list", "repo-info", "sync", "install-files",
                 "install", "uninstall", "dummy-repo", "dummy-progress", "build", "validate"];
    order.iter().filter_map(|name| {
        SUBCOMMANDS.iter().find(|s| s.name == *name)
            .filter(|s| args_internal || !s.internal_only)
    }).collect()
}
pub const PARSER_PROG: &str = "blender_ext";
pub const PARSER_DESCRIPTION: &str = "Command for managing Blender extensions.";
/// `--version` anywhere in argv short-circuits before parsing.
pub fn version_requested(argv: &[String]) -> bool {
    argv.iter().any(|a| a == "--version")
}
/// Exit code mapping in `main`: success 0, failure 1, no subcommand
/// prints help and returns 0.
pub fn main_exit_code(result: Option<bool>) -> i32 {
    match result { None => 0, Some(true) => 0, Some(false) => 1 }
}

// --- Subcommand planning ----------------------------------------------------------
/// `list` status lines: `id(version): Name`, sorted by id.
pub fn list_packages_lines(repo: &PkgRepoData) -> Vec<String> {
    let mut items: Vec<&BTreeMap<String, Value>> = repo.data.iter()
        .filter(|item| !pkg_manifest_skip_for_future_compat(item)).collect();
    items.sort_by_key(|item| item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string());
    items.iter().map(|item| format!("{}({}): {}",
        item.get("id").and_then(|v| v.as_str()).unwrap_or(""),
        item.get("version").and_then(|v| v.as_str()).unwrap_or(""),
        item.get("name").and_then(|v| v.as_str()).unwrap_or(""))).collect()
}
/// Blocklist reason for a package id, if blocked.
pub fn blocklist_reason<'a>(repo: &'a PkgRepoData, pkg_idname: &str) -> Option<&'a str> {
    repo.blocklist.iter()
        .find(|item| item.get("id").and_then(|v| v.as_str()) == Some(pkg_idname))
        .and_then(|item| item.get("reason")).and_then(|v| v.as_str())
}
/// Install candidate selection: entries matching the id that pass the
/// compatibility filter; errors mirror the original messages.
pub fn select_install_candidate<'a>(repo: &'a PkgRepoData, pkg_idname: &str,
                                    blender_version: (u32, u32, u32), platform: &str,
                                    python_version: (u32, u32, u32))
    -> Result<&'a BTreeMap<String, Value>, String> {
    if let Some(reason) = blocklist_reason(repo, pkg_idname) {
        return Err(format!("Package \"{pkg_idname}\", is blocked: {reason}"));
    }
    let mut found = false;
    for item in &repo.data {
        if item.get("id").and_then(|v| v.as_str()) != Some(pkg_idname) { continue; }
        found = true;
        match repository_filter_skip(item, blender_version, platform, python_version) {
            FilterOutcome::Keep => return Ok(item),
            FilterOutcome::Skip(_) => continue,
            FilterOutcome::Malformed(e) => {
                return Err(format!("Package malformed meta-data for \"{pkg_idname}\", error: {e}"));
            }
        }
    }
    if found {
        Err(format!("Package \"{pkg_idname}\" is not compatible with this system"))
    } else {
        Err(format!("Package \"{pkg_idname}\", not found"))
    }
}
/// Archive verification messages for install (size then checksum).
pub fn verify_archive(pkg_idname: &str, expected_size: i64, actual_size: i64,
                      expected_hash: &str, actual_hash: &str) -> Option<String> {
    if expected_size != actual_size {
        return Some(format!(
            "Archive size mismatch \"{pkg_idname}\", expected {expected_size}, was {actual_size}"));
    }
    if expected_hash.to_lowercase() != actual_hash.to_lowercase() {
        return Some(format!(
            "Archive checksum mismatch \"{pkg_idname}\", expected {expected_hash}, was {actual_hash}"));
    }
    None
}
/// Uninstall validation for one package name against the local dir.
pub fn uninstall_check(local_dir: &Path, pkg_idname: &str) -> Result<PathBuf, String> {
    if pkg_idname_is_valid_or_error(pkg_idname).is_some() {
        return Err(format!("Package name invalid \"{pkg_idname}\""));
    }
    let path = local_dir.join(pkg_idname);
    if !path.exists() && !path.is_symlink() {
        return Err(format!("Package not found \"{pkg_idname}\""));
    }
    Ok(path)
}
/// Cache file name for a downloaded archive in `.blender_ext/cache`.
pub fn cache_archive_name(pkg_idname: &str, version: &str) -> String {
    format!("{pkg_idname}-{version}{PKG_EXT}")
}

/// Build output file naming (with platform suffix when splitting).
pub fn build_output_filename(manifest: &PkgManifest, platform: &str,
                             output_filepath: &str) -> (String, String) {
    // Returns (directory, filename).
    if !output_filepath.is_empty() {
        let path = Path::new(output_filepath);
        let dir = path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let filename = path.file_name().map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if platform.is_empty() {
            (dir, filename)
        } else {
            let (stem, ext) = match filename.rfind('.') {
                Some(i) => (&filename[..i], &filename[i..]),
                None => (filename.as_str(), ""),
            };
            (dir, format!("{stem}-{}{ext}", platform.replace('-', "_")))
        }
    } else if platform.is_empty() {
        (String::new(), format!("{}-{}{PKG_EXT}", manifest.id, manifest.version))
    } else {
        (String::new(), format!("{}-{}-{}{PKG_EXT}", manifest.id, manifest.version,
                                platform.replace('-', "_")))
    }
}
/// `[build.generated]` suffix appended to the manifest in split builds.
pub fn build_generated_manifest_suffix(platform: &str, wheels: &[String]) -> String {
    let wheel_list = paths_filter_wheels_by_platform(wheels, platform).iter()
        .map(|w| toml_repr_string(w)).collect::<Vec<_>>().join(", ");
    format!("\n\n# BEGIN GENERATED CONTENT.\n# This must not be included in source manifests.\n[build.generated]\nplatforms = [{}]\nwheels = [{wheel_list}]\n# END GENERATED CONTENT.\n",
            toml_repr_string(platform))
}
/// Build-path collection: manifest + wheels first, then literal paths or
/// a filtered recursive scan (exclude patterns or dot-file fallback).
pub fn collect_build_paths(source_dir: &Path, manifest: &PkgManifest,
                           manifest_build: &PkgManifestBuild)
    -> Vec<(String, String)> {
    let wheels = manifest.wheels.clone().unwrap_or_default();
    let mut extra: Vec<String> = vec![PKG_MANIFEST_FILENAME_TOML.to_string()];
    extra.extend(wheels.iter().cloned());
    let mut build_paths: Vec<(String, String)> = Vec::new();
    let source = source_dir.to_string_lossy().into_owned();
    if manifest_build.paths.is_none() {
        build_paths.extend(build_paths_expand_iter(&source, &extra));
    } else {
        build_paths.extend(build_paths_expand_iter(&source, &extra[..1]));
    }
    if let Some(paths) = &manifest_build.paths {
        build_paths.extend(build_paths_expand_iter(&source, paths));
    } else {
        let extra_canonical: BTreeSet<String> = extra.iter()
            .map(|f| normalize_relative_path(f).to_lowercase()).collect();
        let matcher = manifest_build.paths_exclude_pattern.as_ref()
            .map(|patterns| PathPatternMatch::new(patterns));
        let scanned = scandir_recursive(source_dir, &|relative: &str, is_dir: bool| {
            let include = match &matcher {
                Some(matcher) => {
                    let test = if is_dir { format!("{relative}/") } else { relative.to_string() };
                    !matcher.test_path(&test)
                }
                None => !relative.rsplit('/').next().unwrap_or(relative).starts_with('.'),
            };
            include && (is_dir || !extra_canonical.contains(&relative.to_lowercase()))
        });
        build_paths.extend(scanned.into_iter()
            .map(|(full, rel)| (full.to_string_lossy().into_owned(), rel)));
    }
    build_paths
}
/// Add-on packages must contain an `__init__.*` file.
pub fn validate_addon_package_files(manifest: &PkgManifest,
                                    build_paths: &[(String, String)]) -> Option<String> {
    if manifest.pkg_type == "add-on"
        && !build_paths.iter().any(|(_, rel)| rel.starts_with("__init__.")) {
        return Some("Not a Python package: missing \"__init__.*\" file, typically \"__init__.py\""
            .to_string());
    }
    None
}
/// Asset-library table requirement by type (checked in build).
pub fn validate_asset_library_requirement(manifest: &PkgManifest) -> Option<String> {
    if manifest.pkg_type == "asset-library" && manifest.asset_library.is_none() {
        Some("[asset_library] table is required for type = \"asset-library\"".into())
    } else if manifest.pkg_type != "asset-library" && manifest.asset_library.is_some() {
        Some(format!("[asset_library] requires type = \"asset-library\" (found {:?})",
                     manifest.pkg_type))
    } else { None }
}

/// Server-generate entry for one archive: manifest dict plus archive
/// fields and derived python_versions.
pub fn server_generate_entry(manifest: &PkgManifest, archive_url: &str,
                             archive_size: i64, archive_hash: &str)
    -> Result<BTreeMap<String, Value>, String> {
    let mut entry: BTreeMap<String, Value> = BTreeMap::new();
    let put_str = |entry: &mut BTreeMap<String, Value>, k: &str, v: &str| {
        entry.insert(k.to_string(), Value::Str(v.to_string()));
    };
    put_str(&mut entry, "schema_version", &manifest.schema_version);
    put_str(&mut entry, "id", &manifest.id);
    put_str(&mut entry, "name", &manifest.name);
    put_str(&mut entry, "tagline", &manifest.tagline);
    put_str(&mut entry, "version", &manifest.version);
    put_str(&mut entry, "type", &manifest.pkg_type);
    put_str(&mut entry, "maintainer", &manifest.maintainer);
    entry.insert("license".into(), Value::Arr(
        manifest.license.iter().map(|s| Value::Str(s.clone())).collect()));
    put_str(&mut entry, "blender_version_min", &manifest.blender_version_min);
    if let Some(v) = &manifest.blender_version_max { put_str(&mut entry, "blender_version_max", v); }
    if let Some(v) = &manifest.website { put_str(&mut entry, "website", v); }
    if let Some(v) = &manifest.copyright {
        entry.insert("copyright".into(),
                     Value::Arr(v.iter().map(|s| Value::Str(s.clone())).collect()));
    }
    if let Some(v) = &manifest.permissions {
        entry.insert("permissions".into(), Value::Table(
            v.iter().map(|(k, val)| (k.clone(), Value::Str(val.clone()))).collect()));
    }
    if let Some(v) = &manifest.tags {
        entry.insert("tags".into(),
                     Value::Arr(v.iter().map(|s| Value::Str(s.clone())).collect()));
    }
    if let Some(v) = &manifest.platforms {
        entry.insert("platforms".into(),
                     Value::Arr(v.iter().map(|s| Value::Str(s.clone())).collect()));
    }
    if let Some(wheels) = &manifest.wheels {
        entry.insert("wheels".into(),
                     Value::Arr(wheels.iter().map(|s| Value::Str(s.clone())).collect()));
        if !wheels.is_empty() {
            let versions = python_versions_from_wheels(wheels)?;
            let mut sorted: Vec<PythonVersion> = versions.into_iter().collect();
            sorted.sort();
            entry.insert("python_versions".into(), Value::Arr(sorted.iter().map(|v| {
                Value::Str(match v.1 {
                    Some(minor) => format!("{}.{}", v.0, minor),
                    None => format!("{}", v.0),
                })
            }).collect()));
        }
    }
    if let Some(v) = &manifest.asset_library {
        entry.insert("asset_library".into(), Value::Table(v.clone()));
    }
    put_str(&mut entry, "archive_url", archive_url);
    entry.insert("archive_size".into(), Value::Int(archive_size));
    put_str(&mut entry, "archive_hash", archive_hash);
    Ok(entry)
}
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#x27;")
}
/// HTML listing body grouped by type, packages sorted by name; each row
/// links the archive with drag-and-drop query parameters.
pub fn generate_html_body(repo_data: &[BTreeMap<String, Value>]) -> String {
    let mut by_type: BTreeMap<String, Vec<&BTreeMap<String, Value>>> = BTreeMap::new();
    for item in repo_data {
        let ty = item.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
        by_type.entry(ty).or_default().push(item);
    }
    let get = |item: &BTreeMap<String, Value>, key: &str| -> String {
        item.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
    };
    let mut body = String::new();
    for (ty, mut items) in by_type {
        items.sort_by_key(|item| get(item, "name"));
        body.push_str(&format!("<h2>{}</h2>\n<table>\n", html_escape(&ty)));
        for item in items {
            let platforms: Vec<String> = item.get("platforms")
                .and_then(|v| v.as_arr()).map(|a| a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            let python_versions: Vec<String> = item.get("python_versions")
                .and_then(|v| v.as_arr()).map(|a| a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            let mut query: Vec<String> = Vec::new();
            if !get(item, "blender_version_min").is_empty() {
                query.push(format!("blender_version_min={}", get(item, "blender_version_min")));
            }
            if !get(item, "blender_version_max").is_empty() {
                query.push(format!("blender_version_max={}", get(item, "blender_version_max")));
            }
            for p in &platforms { query.push(format!("platforms={p}")); }
            for v in &python_versions { query.push(format!("python_versions={v}")); }
            let href = if query.is_empty() {
                get(item, "archive_url")
            } else {
                format!("{}?{}", get(item, "archive_url"), query.join("&"))
            };
            body.push_str("<tr>\n");
            body.push_str(&format!("    <td><a href=\"{}\">{}</a></td>\n",
                                   html_escape(&href), html_escape(&get(item, "name"))));
            body.push_str(&format!("    <td>{}</td>\n", html_escape(&get(item, "tagline"))));
            body.push_str(&format!("    <td>{}</td>\n", html_escape(&get(item, "version"))));
            let website = get(item, "website");
            if !website.is_empty() {
                body.push_str(&format!("    <td><a href=\"{}\">Website</a></td>\n",
                                       html_escape(&website)));
            }
            body.push_str(&format!("    <td>{}</td>\n",
                html_escape(if platforms.is_empty() { "all".to_string() }
                            else { platforms.join(", ") }.as_str())));
            body.push_str("</tr>\n");
        }
        body.push_str("</table>\n");
    }
    body
}
pub fn render_html_template(template: &str, body: &str, date: &str) -> String {
    template.replace("${body}", body).replace("${date}", date)
}

/// Dummy package manifest/init contents for `dummy-repo`.
pub fn dummy_manifest_toml(pkg_idname: &str) -> String {
    let pkg_name = pkg_idname.split('_').map(|w| {
        let mut chars = w.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ");
    let mut out = format!(
        "# Example\nschema_version = \"1.0.0\"\nid = \"{pkg_idname}\"\nname = \"{pkg_name}\"\ntype = \"add-on\"\ntags = [\"UV\"]\nmaintainer = \"Maintainer Name <username@addr.com>\"\nlicense = [\"SPDX:GPL-2.0-or-later\"]\nversion = \"1.0.0\"\ntagline = \"This is a tagline\"\nblender_version_min = \"0.0.0\"\n[permissions]\n");
    for value in ["files", "network", "clipboard", "camera", "microphone"] {
        out.push_str(&format!("{value} = \"Example text\"\n"));
    }
    out
}
pub fn dummy_init_py(pkg_idname: &str) -> String {
    let mut out = String::from(
        "\ndef register():\n    print(\"Register:\", __name__)\n\ndef unregister():\n    print(\"Unregister:\", __name__)\n# Dummy.\n");
    for line in random_ascii_lines(pkg_idname, 80, 1001) {
        out.push_str(&format!("# {line}\n"));
    }
    out
}
/// Dummy-progress message sequence (steps 0..=limit).
pub fn dummy_progress_messages(steps_limit: i64) -> Vec<(String, Prim)> {
    let limit = steps_limit.max(1);
    let mut out: Vec<(String, Prim)> = (0..=limit).map(|i| {
        ("PROGRESS".to_string(), Prim::Seq(vec![
            Prim::Str("Demo".into()), Prim::Str("BYTE".into()),
            Prim::Int(i), Prim::Int(limit)]))
    }).collect();
    out.push(("DONE".to_string(), Prim::Str(String::new())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest_dict() -> BTreeMap<String, Value> {
        toml_parse(&dummy_manifest_toml("my_pkg")).unwrap()
    }
    #[test]
    fn dummy_manifest_validates() {
        let data = manifest_dict();
        assert_eq!(pkg_manifest_is_valid_or_error(&data, false, true), None);
        let manifest = pkg_manifest_from_dict_and_validate_impl(&data, false, false, true).unwrap();
        assert_eq!(manifest.id, "my_pkg");
        assert_eq!(manifest.name, "My Pkg");
    }
    #[test]
    fn validators_catch_errors() {
        assert!(pkg_idname_is_valid_or_error("a__b").is_some());
        assert!(pkg_idname_is_valid_or_error("_abc").is_some());
        assert!(pkg_idname_is_valid_or_error("abc").is_none());
        assert!(validate_terse_description("Ends with period.").is_some());
        assert!(validate_terse_description("Fine tagline").is_none());
        assert!(validate_archive_hash(&format!("sha256:{}", "a".repeat(64))).is_none());
        assert!(validate_archive_hash("md5:abc").is_some());
        assert!(is_valid_semver("1.2.3-alpha.1+build"));
        assert!(!is_valid_semver("01.2.3"));
    }
    #[test]
    fn wheel_and_platform_logic() {
        assert_eq!(blender_platforms_from_wheel_platform("manylinux_2_28_x86_64"),
                   vec!["linux-x64".to_string()]);
        assert_eq!(blender_platforms_from_wheel_platform("macosx_10_9_universal2"),
                   vec!["macos-x64".to_string(), "macos-arm64".to_string()]);
        assert!(blender_platform_compatible_with_wheel_filepath(
            "windows-x64", "./wheels/x-1.0-cp311-cp311-win_amd64.whl"));
        let versions = python_versions_from_wheels(&[
            "a-1.0-py3-none-any.whl".into(), "b-1.0-cp311-cp311-linux_x86_64.whl".into(),
        ]).unwrap();
        assert_eq!(versions, BTreeSet::from([(3, Some(11))]));
        let abi = python_versions_from_wheel("a-1.0-cp36-abi3-linux_x86_64.whl").unwrap();
        assert_eq!(abi, BTreeSet::from([(3, None)]));
    }
    #[test]
    fn path_patterns_and_sha256() {
        let matcher = PathPatternMatch::new(&["__pycache__/".into(), "*.pyc".into(),
                                              "!keep.pyc".into()]);
        assert!(matcher.test_path("a/__pycache__/x.py"));
        assert!(matcher.test_path("a/b.pyc"));
        assert!(!matcher.test_path("keep.pyc"));
        assert_eq!(sha256_hex(b"abc"),
                   "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(size_as_fmt_string(2048.0, 1), "2.0KB");
    }
    #[test]
    fn repository_filter_and_info() {
        let mut item = manifest_dict();
        item.insert("archive_size".into(), Value::Int(10));
        item.insert("archive_hash".into(),
                    Value::Str(format!("sha256:{}", "b".repeat(64))));
        item.insert("archive_url".into(), Value::Str("my_pkg.zip".into()));
        item.insert("blender_version_min".into(), Value::Str("4.2.0".into()));
        assert_eq!(repository_filter_skip(&item, (4, 1, 0), "linux-x64", (3, 11, 0)),
                   FilterOutcome::Skip(Some(
                       "This Blender version (4.1.0) doesn't meet the minimum supported version (4.2.0)".into())));
        let repo = PkgRepoData { version: "v1".into(), blocklist: Vec::new(),
                                 assetlib_auth_method: "PER_LIBRARY".into(),
                                 data: vec![item] };
        assert_eq!(pkg_repo_data_as_info_lines(&repo),
                   vec!["version: v1", "blocklist: 0", "packages: 1",
                        "  add-on: 1", "assetlib_auth_method: PER_LIBRARY"]);
        assert_eq!(list_packages_lines(&repo), vec!["my_pkg(1.0.0): My Pkg".to_string()]);
    }
    #[test]
    fn arg_tables_complete() {
        assert_eq!(SUBCOMMANDS.len(), 11);
        assert_eq!(subcommands_for_mode(false).len(), 3);
        assert_eq!(subcommands_for_mode(true).len(), 11);
        assert_eq!(arg_handle_str_as_temp_prefix_and_suffix("./.temp").unwrap(),
                   (".".to_string(), ".temp".to_string()));
        assert!(arg_handle_str_as_package_names("a,b__c").is_err());
    }
}
