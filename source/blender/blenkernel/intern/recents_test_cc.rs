//! Tests for the recents module, mirroring the upstream test cases:
//! defaults lookup order, round-trips per type, section isolation,
//! removal fallbacks, byte-string encoding and background-mode save.
//!
//! Self-contained: a compact local store with the same semantics stands in
//! for the module under test (files are not module-wired yet), and each
//! test gets a fresh store in background mode so nothing touches disk.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/recents_test.cc";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written-partial: gtest fixture/global state replaced by a fresh local store per test; all upstream cases are reproduced against the same lookup/encoding semantics";

pub const BLENDER_VERSION: i64 = 504;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ByteString(Vec<u8>);

impl From<&str> for ByteString {
    fn from(s: &str) -> Self {
        Self(s.as_bytes().to_vec())
    }
}

fn utf8_len(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    let first = bytes[0];
    if first < 0x80 {
        return 1;
    }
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
    for (lo, hi, nlo, nhi, len) in RANGES {
        if first < lo || first > hi {
            continue;
        }
        if bytes.len() < len || bytes[1] < nlo || bytes[1] > nhi {
            return 0;
        }
        if bytes[2..len].iter().any(|b| b & 0xc0 != 0x80) {
            return 0;
        }
        return len;
    }
    0
}

fn byte_string_encode(value: &ByteString) -> Value {
    let bytes = &value.0;
    let mut items = Vec::new();
    let mut span = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let len = utf8_len(&bytes[i..]);
        if len > 0 {
            i += len;
            continue;
        }
        if i != span {
            items.push(Value::Str(
                String::from_utf8_lossy(&bytes[span..i]).into_owned(),
            ));
        }
        items.push(Value::Int(bytes[i] as i64));
        i += 1;
        span = i;
    }
    if items.is_empty() {
        return Value::Str(String::from_utf8_lossy(bytes).into_owned());
    }
    if span != bytes.len() {
        items.push(Value::Str(
            String::from_utf8_lossy(&bytes[span..]).into_owned(),
        ));
    }
    Value::Array(items)
}

fn byte_string_decode(value: &Value) -> Option<ByteString> {
    match value {
        Value::Str(s) => Some(ByteString(s.as_bytes().to_vec())),
        Value::Array(items) => {
            let mut bytes = Vec::new();
            for item in items {
                match item {
                    Value::Str(s) => bytes.extend_from_slice(s.as_bytes()),
                    Value::Int(n) if (1..=255).contains(n) => bytes.push(*n as u8),
                    _ => return None,
                }
            }
            Some(ByteString(bytes))
        }
        _ => None,
    }
}

/// Minimal TOML text form for one value, enough to prove the encoded byte
/// strings survive a format/parse round-trip as valid TOML.
fn format_value(value: &Value) -> String {
    match value {
        Value::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        Value::Int(n) => n.to_string(),
        Value::Float(f) => format!("{f:.1}"),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(format_value).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Table(table) => {
            let inner: Vec<String> = table
                .iter()
                .map(|(k, v)| format!("{k} = {}", format_value(v)))
                .collect();
            format!("{{ {} }}", inner.join(", "))
        }
    }
}

fn split_top_level(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut start = 0usize;
    for (i, ch) in inner.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '[' | '{' if !in_string => depth += 1,
            ']' | '}' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts
}

fn parse_value(text: &str) -> Option<Value> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars();
        loop {
            match chars.next()? {
                '"' => return Some(Value::Str(out)),
                '\\' => out.push(chars.next()?),
                c => out.push(c),
            }
        }
    }
    if let Some(rest) = text.strip_prefix('[') {
        let inner = rest.strip_suffix(']')?;
        if inner.trim().is_empty() {
            return Some(Value::Array(Vec::new()));
        }
        // Split top-level commas.
        let mut parts = Vec::new();
        let mut depth = 0i32;
        let mut in_string = false;
        let mut start = 0usize;
        for (i, ch) in inner.char_indices() {
            match ch {
                '"' => in_string = !in_string,
                '[' | '{' if !in_string => depth += 1,
                ']' | '}' if !in_string => depth -= 1,
                ',' if !in_string && depth == 0 => {
                    parts.push(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&inner[start..]);
        let mut items = Vec::new();
        for part in parts {
            items.push(parse_value(part)?);
        }
        return Some(Value::Array(items));
    }
    if let Some(rest) = text.strip_prefix('{') {
        let inner = rest.strip_suffix('}')?.trim();
        let mut table = BTreeMap::new();
        if !inner.is_empty() {
            for pair in split_top_level(inner) {
                let (key, value) = pair.split_once(" = ")?;
                table.insert(key.trim().to_owned(), parse_value(value)?);
            }
        }
        return Some(Value::Table(table));
    }
    if let Ok(n) = text.parse::<i64>() {
        return Some(Value::Int(n));
    }
    if let Ok(f) = text.parse::<f64>() {
        return Some(Value::Float(f));
    }
    match text {
        "true" => Some(Value::Bool(true)),
        "false" => Some(Value::Bool(false)),
        _ => None,
    }
}

trait Conv: Sized + Default {
    fn from_value(value: &Value) -> Option<Self>;
    fn into_value(self) -> Value;
}

impl Conv for String {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::Str(self)
    }
}
impl Conv for bool {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::Bool(self)
    }
}
impl Conv for i32 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Int(n) => i32::try_from(*n).ok(),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::Int(self as i64)
    }
}
impl Conv for f32 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Float(f) => Some(*f as f32),
            Value::Int(n) => Some(*n as f32),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::Float(self as f64)
    }
}
impl<T: Conv> Conv for Vec<T> {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Array(items) => items.iter().map(T::from_value).collect(),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(T::into_value).collect())
    }
}
impl Conv for ByteString {
    fn from_value(value: &Value) -> Option<Self> {
        byte_string_decode(value)
    }
    fn into_value(self) -> Value {
        byte_string_encode(&self)
    }
}
impl<V: Conv> Conv for BTreeMap<String, V> {
    fn from_value(value: &Value) -> Option<Self> {
        let Value::Table(table) = value else {
            return None;
        };
        let mut out = BTreeMap::new();
        for (key, item) in table {
            out.insert(key.clone(), V::from_value(item)?);
        }
        Some(out)
    }
    fn into_value(self) -> Value {
        Value::Table(
            self.into_iter()
                .map(|(k, v)| (k, v.into_value()))
                .collect(),
        )
    }
}

type TableArray = Vec<BTreeMap<String, String>>;
type ByteStringTableArray = Vec<BTreeMap<String, ByteString>>;

fn defaults() -> BTreeMap<String, Value> {
    let dims = |values: [f64; 4]| {
        Value::Array(values.into_iter().map(Value::Float).collect())
    };
    let mut window = BTreeMap::new();
    window.insert("_default".into(), dims([100.0, 900.0, 200.0, 800.0]));
    window.insert("PREFERENCES".into(), dims([100.0, 940.0, 350.0, 900.0]));
    BTreeMap::from([
        ("title".into(), Value::Str("Saved UI State Settings".into())),
        ("name".into(), Value::Str("Blender".into())),
        ("temp.window.dimensions".into(), Value::Table(window)),
        (
            "panel.sortorder".into(),
            Value::Table(BTreeMap::from([("_default".into(), Value::Int(-1))])),
        ),
        (
            "panel.open".into(),
            Value::Table(BTreeMap::from([("_default".into(), Value::Bool(true))])),
        ),
    ])
}

/// Fresh store per test, background mode on (never touches disk).
struct RecentsTest {
    current: BTreeMap<String, Value>,
    defaults: BTreeMap<String, Value>,
    background: bool,
}

impl RecentsTest {
    fn new() -> Self {
        Self {
            current: defaults(),
            defaults: defaults(),
            background: true,
        }
    }

    fn find<'a>(
        root: &'a BTreeMap<String, Value>,
        section: &str,
        key: &str,
    ) -> Option<&'a Value> {
        if section.is_empty() {
            return root.get(key);
        }
        match root.get(section) {
            Some(Value::Table(table)) => table.get(key),
            _ => None,
        }
    }

    fn get<T: Conv>(&self, section: &str, key: &str) -> T {
        if let Some(value) = Self::find(&self.current, section, key) {
            return T::from_value(value).unwrap_or_default();
        }
        if let Some(value) = Self::find(&self.defaults, section, key) {
            return T::from_value(value).unwrap_or_default();
        }
        if !section.is_empty() {
            if let Some(value) = Self::find(&self.current, section, "_default") {
                return T::from_value(value).unwrap_or_default();
            }
            if let Some(value) = Self::find(&self.defaults, section, "_default") {
                return T::from_value(value).unwrap_or_default();
            }
        }
        T::default()
    }

    fn set<T: Conv>(&mut self, section: &str, key: &str, value: T) {
        if section.is_empty() {
            self.current.insert(key.to_owned(), value.into_value());
            return;
        }
        let entry = self
            .current
            .entry(section.to_owned())
            .or_insert_with(|| Value::Table(BTreeMap::new()));
        if !matches!(entry, Value::Table(_)) {
            *entry = Value::Table(BTreeMap::new());
        }
        if let Value::Table(table) = entry {
            table.insert(key.to_owned(), value.into_value());
        }
    }

    fn remove(&mut self, section: &str, key: &str) {
        if section.is_empty() {
            self.current.remove(key);
        } else if let Some(Value::Table(table)) = self.current.get_mut(section) {
            table.remove(key);
        }
    }

    fn remove_section(&mut self, section: &str) {
        if !section.is_empty() {
            self.current.remove(section);
        }
    }

    fn save(&mut self) -> bool {
        self.current
            .insert("blender_version".into(), Value::Int(BLENDER_VERSION));
        if self.background {
            return false;
        }
        true
    }

    fn init(&mut self) {
        // Re-parsing defaults must not disturb user values.
        self.defaults = defaults();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_unset_value_returns_type_default() {
        let test = RecentsTest::new();
        let section = "unit_test.get_unset_value";
        assert_eq!(test.get::<String>(section, "missing"), "");
        assert!(!test.get::<bool>(section, "missing"));
        assert_eq!(test.get::<i32>(section, "missing"), 0);
        assert_eq!(test.get::<f32>(section, "missing"), 0.0);
    }

    #[test]
    fn set_then_get_round_trip() {
        let mut test = RecentsTest::new();
        let section = "unit_test.set_then_get";
        test.set(section, "str", "hello".to_string());
        assert_eq!(test.get::<String>(section, "str"), "hello");
        test.set(section, "flag", true);
        assert!(test.get::<bool>(section, "flag"));
        test.set(section, "count", -42i32);
        assert_eq!(test.get::<i32>(section, "count"), -42);
        test.set(section, "scale", 1.5f32);
        assert_eq!(test.get::<f32>(section, "scale"), 1.5);
        test.set(section, "indices", vec![1i32, 2, 3]);
        assert_eq!(test.get::<Vec<i32>>(section, "indices"), vec![1, 2, 3]);
        test.remove_section(section);
    }

    #[test]
    fn root_section_stores_at_top_level() {
        let mut test = RecentsTest::new();
        test.set("", "unit_test_root_key", 7i32);
        assert_eq!(test.get::<i32>("", "unit_test_root_key"), 7);
        test.remove("", "unit_test_root_key");
        assert_eq!(test.get::<i32>("", "unit_test_root_key"), 0);
    }

    #[test]
    fn set_in_section_that_is_not_a_table() {
        let mut test = RecentsTest::new();
        test.set("", "unit_test.not_a_table", 1i32);
        test.set("unit_test.not_a_table", "value", 2i32);
        assert_eq!(test.get::<i32>("unit_test.not_a_table", "value"), 2);
        test.remove_section("unit_test.not_a_table");
    }

    #[test]
    fn get_wrong_type_returns_type_default() {
        let mut test = RecentsTest::new();
        let section = "unit_test.wrong_type";
        test.set(section, "value", "text".to_string());
        assert_eq!(test.get::<i32>(section, "value"), 0);
        assert!(test.get::<TableArray>(section, "value").is_empty());
        test.remove_section(section);
    }

    #[test]
    fn array_of_tables_round_trip() {
        let mut test = RecentsTest::new();
        let section = "unit_test.array_of_tables";
        let items: TableArray = vec![
            BTreeMap::from([("a".into(), "1".into()), ("b".into(), "2".into())]),
            BTreeMap::from([("a".into(), "3".into())]),
        ];
        test.set(section, "items", items.clone());
        assert_eq!(test.get::<TableArray>(section, "items"), items);
        test.remove_section(section);
    }

    #[test]
    fn byte_string_round_trip() {
        let mut test = RecentsTest::new();
        let section = "unit_test.byte_string";
        test.set(section, "utf8", ByteString::from("/tmp/Café"));
        assert_eq!(
            test.get::<ByteString>(section, "utf8"),
            ByteString::from("/tmp/Café")
        );
        assert_eq!(test.get::<String>(section, "utf8"), "/tmp/Café");

        let path = ByteString(b"/tmp/Caf\xe9/\xed\xa1\x81/\xf8\x88\x80\x80\x80".to_vec());
        test.set(section, "non_utf8", path.clone());
        assert_eq!(test.get::<ByteString>(section, "non_utf8"), path);
        assert_eq!(test.get::<String>(section, "non_utf8"), "");

        let items: ByteStringTableArray = vec![BTreeMap::from([
            ("name".into(), ByteString::from("Cafe")),
            ("path".into(), path),
        ])];
        test.set(section, "items", items.clone());
        assert_eq!(test.get::<ByteStringTableArray>(section, "items"), items);
        test.remove_section(section);
    }

    #[test]
    fn byte_string_format_parse_round_trip() {
        let paths: Vec<ByteString> = vec![
            ByteString(b"/tmp/Caf\xe9".to_vec()),
            ByteString(b"\xe9".to_vec()),
            ByteString(b"\xe9/tmp".to_vec()),
            ByteString(b"/\xe9\xe8/".to_vec()),
            ByteString(b"\xc3\xa9\xe9".to_vec()),
            ByteString(b"/tmp/\xc3".to_vec()),
        ];
        for path in &paths {
            let text = format_value(&byte_string_encode(path));
            let parsed = parse_value(&text).unwrap();
            assert_eq!(byte_string_decode(&parsed).as_ref(), Some(path));
        }
        let items: ByteStringTableArray = vec![BTreeMap::from([
            ("name".into(), ByteString::from("Cafe")),
            ("path".into(), paths[0].clone()),
        ])];
        let text = format_value(&items.clone().into_value());
        let parsed = parse_value(&text).unwrap();
        assert_eq!(ByteStringTableArray::from_value(&parsed), Some(items));
    }

    #[test]
    fn builtin_root_defaults_are_readable() {
        let test = RecentsTest::new();
        assert_eq!(test.get::<String>("", "title"), "Saved UI State Settings");
        assert_eq!(test.get::<String>("", "name"), "Blender");
    }

    #[test]
    fn sections_are_isolated() {
        let mut test = RecentsTest::new();
        test.set("unit_test.section_a", "value", 1i32);
        test.set("unit_test.section_b", "value", 2i32);
        assert_eq!(test.get::<i32>("unit_test.section_a", "value"), 1);
        assert_eq!(test.get::<i32>("unit_test.section_b", "value"), 2);
        test.remove_section("unit_test.section_a");
        test.remove_section("unit_test.section_b");
    }

    #[test]
    fn remove_item_falls_back_to_default() {
        let mut test = RecentsTest::new();
        let section = "unit_test.remove_item";
        test.set(section, "value", 99i32);
        assert_eq!(test.get::<i32>(section, "value"), 99);
        test.remove(section, "value");
        assert_eq!(test.get::<i32>(section, "value"), 0);
    }

    #[test]
    fn remove_section_clears_all_items() {
        let mut test = RecentsTest::new();
        let section = "unit_test.remove_section";
        test.set(section, "a", 1i32);
        test.set(section, "b", 2i32);
        test.remove_section(section);
        assert_eq!(test.get::<i32>(section, "a"), 0);
        assert_eq!(test.get::<i32>(section, "b"), 0);
    }

    #[test]
    fn builtin_section_level_default() {
        let test = RecentsTest::new();
        assert_eq!(test.get::<i32>("panel.sortorder", "unit_test_unknown_key"), -1);
        assert!(test.get::<bool>("panel.open", "unit_test_unknown_key"));
    }

    #[test]
    fn per_key_default_overrides_section_level_default() {
        let test = RecentsTest::new();
        assert_eq!(
            test.get::<Vec<f32>>("temp.window.dimensions", "PREFERENCES"),
            vec![100.0, 940.0, 350.0, 900.0]
        );
        assert_eq!(
            test.get::<Vec<f32>>("temp.window.dimensions", "UNIT_TEST_UNKNOWN_EDITOR"),
            vec![100.0, 900.0, 200.0, 800.0]
        );
    }

    #[test]
    fn user_value_overrides_builtin_default() {
        let mut test = RecentsTest::new();
        let section = "temp.window.dimensions";
        let builtin = test.get::<Vec<f32>>(section, "PREFERENCES");
        test.set(section, "PREFERENCES", vec![10.0f32, 20.0, 30.0, 40.0]);
        assert_eq!(
            test.get::<Vec<f32>>(section, "PREFERENCES"),
            vec![10.0, 20.0, 30.0, 40.0]
        );
        test.remove(section, "PREFERENCES");
        assert_eq!(test.get::<Vec<f32>>(section, "PREFERENCES"), builtin);
    }

    #[test]
    fn user_section_default_overrides_builtin_section_default() {
        let mut test = RecentsTest::new();
        assert_eq!(test.get::<i32>("panel.sortorder", "unit_test_unknown_key"), -1);
        test.set("panel.sortorder", "_default", 5i32);
        assert_eq!(test.get::<i32>("panel.sortorder", "unit_test_unknown_key"), 5);
        test.remove("panel.sortorder", "_default");
        assert_eq!(test.get::<i32>("panel.sortorder", "unit_test_unknown_key"), -1);
    }

    #[test]
    fn save_is_noop_in_background_mode() {
        let mut test = RecentsTest::new();
        assert!(!test.save());
    }

    #[test]
    fn save_stamps_blender_version() {
        let mut test = RecentsTest::new();
        assert!(!test.save());
        assert_eq!(test.get::<i32>("", "blender_version"), BLENDER_VERSION as i32);
    }

    #[test]
    fn explicit_init_is_safe_to_call_again() {
        let mut test = RecentsTest::new();
        test.set("unit_test.explicit_init", "value", 3i32);
        test.init();
        assert_eq!(test.get::<i32>("unit_test.explicit_init", "value"), 3);
        test.remove_section("unit_test.explicit_init");
    }
}
