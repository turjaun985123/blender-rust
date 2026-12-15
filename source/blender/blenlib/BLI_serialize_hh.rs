//! Rust port of upstream Blender file `source/blender/blenlib/BLI_serialize.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Serialization value model: string/int/double/bool/enum/array/dictionary/
//! null, with a Formatter interface and a JSON formatter. The class
//! hierarchy becomes one enum; shared_ptr<Value> becomes Rc<Value> where
//! sharing matters (dictionary/array append returns a handle upstream).

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_serialize.hh";
pub const ORIGINAL_LINES: u32 = 328;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::io::{Read, Write};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueType {
    String,
    Int,
    Array,
    Null,
    Boolean,
    Double,
    Dictionary,
    Enum,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Int(i64),
    Double(f64),
    Boolean(bool),
    Enum(i32),
    Null,
    Array(Vec<Rc<Value>>),
    /// Insertion-ordered key/value pairs (upstream stores a Vector).
    Dictionary(Vec<(String, Rc<Value>)>),
}
impl Value {
    pub fn value_type(&self) -> ValueType {
        match self {
            Value::String(_) => ValueType::String,
            Value::Int(_) => ValueType::Int,
            Value::Array(_) => ValueType::Array,
            Value::Null => ValueType::Null,
            Value::Boolean(_) => ValueType::Boolean,
            Value::Double(_) => ValueType::Double,
            Value::Dictionary(_) => ValueType::Dictionary,
            Value::Enum(_) => ValueType::Enum,
        }
    }
    pub fn as_string(&self) -> Option<&str> {
        if let Value::String(s) = self { Some(s) } else { None }
    }
    pub fn as_int(&self) -> Option<i64> {
        if let Value::Int(v) = self { Some(*v) } else { None }
    }
    pub fn as_double(&self) -> Option<f64> {
        if let Value::Double(v) = self { Some(*v) } else { None }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Value::Boolean(v) = self { Some(*v) } else { None }
    }
    pub fn as_enum(&self) -> Option<i32> {
        if let Value::Enum(v) = self { Some(*v) } else { None }
    }
    pub fn as_array(&self) -> Option<&[Rc<Value>]> {
        if let Value::Array(v) = self { Some(v) } else { None }
    }
    pub fn as_dictionary(&self) -> Option<&[(String, Rc<Value>)]> {
        if let Value::Dictionary(v) = self { Some(v) } else { None }
    }
}

/// Builder for ArrayValue.
#[derive(Clone, Debug, Default)]
pub struct ArrayValue {
    values: Vec<Rc<Value>>,
}
impl ArrayValue {
    pub fn new() -> Self { Self::default() }
    pub fn append(&mut self, value: Rc<Value>) { self.values.push(value); }
    pub fn append_bool(&mut self, v: bool) { self.append(Rc::new(Value::Boolean(v))); }
    pub fn append_int(&mut self, v: i32) { self.append(Rc::new(Value::Int(v as i64))); }
    pub fn append_double(&mut self, v: f64) { self.append(Rc::new(Value::Double(v))); }
    pub fn append_str(&mut self, v: String) { self.append(Rc::new(Value::String(v))); }
    pub fn append_null(&mut self) { self.append(Rc::new(Value::Null)); }
    pub fn elements(&self) -> &[Rc<Value>] { &self.values }
    pub fn into_value(self) -> Value { Value::Array(self.values) }
}

/// Builder/lookup for DictionaryValue.
#[derive(Clone, Debug, Default)]
pub struct DictionaryValue {
    values: Vec<(String, Rc<Value>)>,
}
impl DictionaryValue {
    pub fn new() -> Self { Self::default() }
    pub fn from_value(value: &Value) -> Option<Self> {
        value.as_dictionary().map(|items| Self { values: items.to_vec() })
    }
    pub fn create_lookup(&self) -> HashMap<String, Rc<Value>> {
        self.values.iter().cloned().collect()
    }
    pub fn lookup(&self, key: &str) -> Option<&Rc<Value>> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn lookup_str(&self, key: &str) -> Option<&str> {
        self.lookup(key).and_then(|v| v.as_string())
    }
    pub fn lookup_int(&self, key: &str) -> Option<i64> {
        self.lookup(key).and_then(|v| v.as_int())
    }
    pub fn lookup_bool(&self, key: &str) -> Option<bool> {
        self.lookup(key).and_then(|v| v.as_bool())
    }
    pub fn lookup_double(&self, key: &str) -> Option<f64> {
        self.lookup(key).and_then(|v| v.as_double())
    }
    pub fn lookup_dict(&self, key: &str) -> Option<DictionaryValue> {
        self.lookup(key).and_then(|v| DictionaryValue::from_value(v))
    }
    pub fn lookup_array(&self, key: &str) -> Option<&[Rc<Value>]> {
        self.lookup(key).and_then(|v| v.as_array())
    }
    pub fn elements(&self) -> &[(String, Rc<Value>)] { &self.values }
    pub fn append(&mut self, key: String, value: Rc<Value>) {
        self.values.push((key, value));
    }
    pub fn append_int(&mut self, key: String, v: i64) {
        self.append(key, Rc::new(Value::Int(v)));
    }
    pub fn append_bool(&mut self, key: String, v: bool) {
        self.append(key, Rc::new(Value::Boolean(v)));
    }
    pub fn append_double(&mut self, key: String, v: f64) {
        self.append(key, Rc::new(Value::Double(v)));
    }
    pub fn append_str(&mut self, key: String, v: String) {
        self.append(key, Rc::new(Value::String(v)));
    }
    pub fn into_value(self) -> Value { Value::Dictionary(self.values) }
}

pub trait Formatter {
    fn serialize(&self, out: &mut dyn Write, value: &Value) -> std::io::Result<()>;
    /// None on parse failure.
    fn deserialize(&self, input: &mut dyn Read) -> Option<Value>;
}

/// JSON formatter; indentation_len 0 = compact.
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonFormatter {
    pub indentation_len: i8,
}
impl Formatter for JsonFormatter {
    fn serialize(&self, out: &mut dyn Write, value: &Value) -> std::io::Result<()> {
        out.write_all(to_json(value, self.indentation_len).as_bytes())
    }
    fn deserialize(&self, input: &mut dyn Read) -> Option<Value> {
        let mut text = String::new();
        input.read_to_string(&mut text).ok()?;
        parse_json(&text)
    }
}

pub fn write_json_file(path: &str, value: &Value) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    JsonFormatter::default().serialize(&mut file, value)
}
pub fn read_json_file(path: &str) -> Option<Rc<Value>> {
    let mut file = std::fs::File::open(path).ok()?;
    JsonFormatter::default().deserialize(&mut file).map(Rc::new)
}

fn escape_json_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn to_json(value: &Value, indentation_len: i8) -> String {
    fn write(value: &Value, indent: i8, depth: usize, out: &mut String) {
        let newline = |out: &mut String, depth: usize| {
            if indent > 0 {
                out.push('\n');
                out.push_str(&" ".repeat(indent as usize * depth));
            }
        };
        match value {
            Value::String(s) => escape_json_string(s, out),
            Value::Int(v) => out.push_str(&v.to_string()),
            Value::Enum(v) => out.push_str(&v.to_string()),
            Value::Double(v) => {
                if v.fract() == 0.0 && v.is_finite() {
                    out.push_str(&format!("{v:.1}"));
                } else {
                    out.push_str(&v.to_string());
                }
            }
            Value::Boolean(v) => out.push_str(if *v { "true" } else { "false" }),
            Value::Null => out.push_str("null"),
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    newline(out, depth + 1);
                    write(item, indent, depth + 1, out);
                }
                if !items.is_empty() { newline(out, depth); }
                out.push(']');
            }
            Value::Dictionary(items) => {
                out.push('{');
                for (i, (key, item)) in items.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    newline(out, depth + 1);
                    escape_json_string(key, out);
                    out.push(':');
                    if indent > 0 { out.push(' '); }
                    write(item, indent, depth + 1, out);
                }
                if !items.is_empty() { newline(out, depth); }
                out.push('}');
            }
        }
    }
    let mut out = String::new();
    write(value, indentation_len, 0, &mut out);
    out
}

/// Minimal JSON parser producing the Value model (integers stay Int,
/// numbers with fraction/exponent become Double, as upstream nlohmann).
pub fn parse_json(text: &str) -> Option<Value> {
    struct Parser<'a> { bytes: &'a [u8], pos: usize }
    impl Parser<'_> {
        fn ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.ws();
            self.bytes.get(self.pos).copied()
        }
        fn expect(&mut self, b: u8) -> Option<()> {
            if self.peek() == Some(b) { self.pos += 1; Some(()) } else { None }
        }
        fn literal(&mut self, s: &str) -> Option<()> {
            self.ws();
            if self.bytes[self.pos..].starts_with(s.as_bytes()) {
                self.pos += s.len();
                Some(())
            } else { None }
        }
        fn string(&mut self) -> Option<String> {
            self.expect(b'"')?;
            let mut out = String::new();
            loop {
                let c = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match c {
                    b'"' => return Some(out),
                    b'\\' => {
                        let e = *self.bytes.get(self.pos)?;
                        self.pos += 1;
                        match e {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{8}'),
                            b'f' => out.push('\u{c}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let hex = std::str::from_utf8(
                                    self.bytes.get(self.pos..self.pos + 4)?).ok()?;
                                let mut code = u32::from_str_radix(hex, 16).ok()?;
                                self.pos += 4;
                                if (0xD800..0xDC00).contains(&code) {
                                    // Surrogate pair.
                                    if self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                        let hex2 = std::str::from_utf8(
                                            self.bytes.get(self.pos + 2..self.pos + 6)?).ok()?;
                                        let low = u32::from_str_radix(hex2, 16).ok()?;
                                        code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                        self.pos += 6;
                                    }
                                }
                                out.push(char::from_u32(code)?);
                            }
                            _ => return None,
                        }
                    }
                    _ => {
                        // Copy the full UTF-8 sequence.
                        let start = self.pos - 1;
                        let mut end = self.pos;
                        while end < self.bytes.len() && (self.bytes[end] & 0xC0) == 0x80 {
                            end += 1;
                        }
                        out.push_str(std::str::from_utf8(&self.bytes[start..end]).ok()?);
                        self.pos = end;
                    }
                }
            }
        }
        fn number(&mut self) -> Option<Value> {
            self.ws();
            let start = self.pos;
            if self.bytes.get(self.pos) == Some(&b'-') { self.pos += 1; }
            let mut is_float = false;
            while self.pos < self.bytes.len() {
                match self.bytes[self.pos] {
                    b'0'..=b'9' => self.pos += 1,
                    b'.' | b'e' | b'E' | b'+' | b'-' => {
                        is_float = true;
                        self.pos += 1;
                    }
                    _ => break,
                }
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
            if is_float {
                text.parse::<f64>().ok().map(Value::Double)
            } else {
                text.parse::<i64>().ok().map(Value::Int)
                    .or_else(|| text.parse::<f64>().ok().map(Value::Double))
            }
        }
        fn value(&mut self) -> Option<Value> {
            match self.peek()? {
                b'{' => {
                    self.pos += 1;
                    let mut items = Vec::new();
                    if self.expect(b'}').is_some() {
                        return Some(Value::Dictionary(items));
                    }
                    loop {
                        let key = self.string()?;
                        self.expect(b':')?;
                        let item = self.value()?;
                        items.push((key, Rc::new(item)));
                        if self.expect(b',').is_none() {
                            self.expect(b'}')?;
                            return Some(Value::Dictionary(items));
                        }
                    }
                }
                b'[' => {
                    self.pos += 1;
                    let mut items = Vec::new();
                    if self.expect(b']').is_some() {
                        return Some(Value::Array(items));
                    }
                    loop {
                        items.push(Rc::new(self.value()?));
                        if self.expect(b',').is_none() {
                            self.expect(b']')?;
                            return Some(Value::Array(items));
                        }
                    }
                }
                b'"' => self.string().map(Value::String),
                b't' => self.literal("true").map(|_| Value::Boolean(true)),
                b'f' => self.literal("false").map(|_| Value::Boolean(false)),
                b'n' => self.literal("null").map(|_| Value::Null),
                _ => self.number(),
            }
        }
    }
    let mut parser = Parser { bytes: text.as_bytes(), pos: 0 };
    let value = parser.value()?;
    parser.ws();
    if parser.pos == text.len() { Some(value) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut dict = DictionaryValue::new();
        dict.append_int("n".into(), 42);
        dict.append_str("s".into(), "a\"b\n".into());
        dict.append_bool("b".into(), true);
        let value = dict.into_value();
        let json = to_json(&value, 0);
        assert_eq!(json, r#"{"n":42,"s":"a\"b\n","b":true}"#);
        assert_eq!(parse_json(&json), Some(value));
        assert_eq!(parse_json("[1, 2.5, null, []]"),
                   Some(Value::Array(vec![Rc::new(Value::Int(1)),
                                          Rc::new(Value::Double(2.5)),
                                          Rc::new(Value::Null),
                                          Rc::new(Value::Array(vec![]))])));
        assert_eq!(parse_json("{bad"), None);
        let pretty = to_json(&parse_json("{\"a\":[1]}").unwrap(), 2);
        assert_eq!(pretty, "{\n  \"a\": [\n    1\n  ]\n}");
    }
}
