//! JSON value, parser, serializer, JSON Pointer and JSON Patch.
//! Third-party: nlohmann/json 3.11.3 (Niels Lohmann), MIT License.
//! Reimplemented in Rust from the public API/behaviour; no verbatim C++.
//!
//! Ported: the `basic_json` value model (null, boolean, signed/unsigned/
//! float numbers kept distinct, string, array, object, binary, discarded),
//! RFC 8259 parsing with comments/BOM options and position-carrying
//! errors, `dump` with indentation/ASCII/error-handler options, type
//! checks and accessors, `operator[]`-style indexing, comparison with
//! nlohmann's type ordering, `accept`, `meta`, flatten/unflatten,
//! JSON Pointer (RFC 6901), JSON Patch (RFC 6902) with `diff`, and
//! JSON Merge Patch (RFC 7386). Object key order is insertion order
//! (nlohmann's `ordered_json`); the default `basic_json` sorts keys.
pub const ORIGINAL_PATH: &str = "extern/json/include/json.hpp";
pub const ORIGINAL_LINES: u32 = 24765;
pub const STATUS: &str =
    "written-partial: CBOR/MessagePack/UBJSON/BJData binary formats, streaming SAX input adapters, ADL serializer customization, diagnostics/JSON-pointer-in-error-messages, and Grisu2 float formatting (Rust shortest-roundtrip used) unported";

pub const VERSION_MAJOR: u32 = 3;
pub const VERSION_MINOR: u32 = 11;
pub const VERSION_PATCH: u32 = 3;

/// Error type mirroring nlohmann's exception hierarchy by category:
/// parse errors (id 1xx), type errors (3xx), out-of-range (4xx),
/// other (5xx). `byte` is the 1-based input position for parse errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub id: u32,
    pub message: String,
    pub byte: usize,
}

impl Error {
    pub fn parse(message: impl Into<String>, byte: usize) -> Self {
        Self { id: 101, message: message.into(), byte }
    }
    pub fn type_error(message: impl Into<String>) -> Self {
        Self { id: 302, message: message.into(), byte: 0 }
    }
    pub fn out_of_range(message: impl Into<String>) -> Self {
        Self { id: 403, message: message.into(), byte: 0 }
    }
    pub fn other(message: impl Into<String>) -> Self {
        Self { id: 501, message: message.into(), byte: 0 }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.byte > 0 {
            write!(f, "[json.exception.{}] parse error at byte {}: {}",
                   self.id, self.byte, self.message)
        } else {
            write!(f, "[json.exception.{}] {}", self.id, self.message)
        }
    }
}
impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Binary subtype value (`value_t::binary`), as used by the binary formats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Binary {
    pub bytes: Vec<u8>,
    pub subtype: Option<u64>,
}

/// The JSON value (`basic_json`). Numbers keep the signed/unsigned/float
/// distinction of the original: `1`, `1u` and `1.0` dump differently but
/// compare equal.
#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    NumberInt(i64),
    NumberUnsigned(u64),
    NumberFloat(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
    Binary(Binary),
    Discarded,
}

impl Default for Value {
    fn default() -> Self {
        Value::Null
    }
}

/// `value_t` discriminants in the original's declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueType {
    Null,
    Object,
    Array,
    String,
    Boolean,
    NumberInteger,
    NumberUnsigned,
    NumberFloat,
    Binary,
    Discarded,
}

impl Value {
    pub fn null() -> Self { Value::Null }
    pub fn discarded() -> Self { Value::Discarded }
    pub fn array() -> Self { Value::Array(Vec::new()) }
    pub fn object() -> Self { Value::Object(Vec::new()) }
    pub fn binary(bytes: Vec<u8>, subtype: Option<u64>) -> Self {
        Value::Binary(Binary { bytes, subtype })
    }

    pub fn value_type(&self) -> ValueType {
        match self {
            Value::Null => ValueType::Null,
            Value::Object(_) => ValueType::Object,
            Value::Array(_) => ValueType::Array,
            Value::String(_) => ValueType::String,
            Value::Bool(_) => ValueType::Boolean,
            Value::NumberInt(_) => ValueType::NumberInteger,
            Value::NumberUnsigned(_) => ValueType::NumberUnsigned,
            Value::NumberFloat(_) => ValueType::NumberFloat,
            Value::Binary(_) => ValueType::Binary,
            Value::Discarded => ValueType::Discarded,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::NumberInt(_) | Value::NumberUnsigned(_) | Value::NumberFloat(_) => "number",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
            Value::Binary(_) => "binary",
            Value::Discarded => "discarded",
        }
    }

    pub fn is_null(&self) -> bool { matches!(self, Value::Null) }
    pub fn is_boolean(&self) -> bool { matches!(self, Value::Bool(_)) }
    pub fn is_number(&self) -> bool {
        matches!(self, Value::NumberInt(_) | Value::NumberUnsigned(_) | Value::NumberFloat(_))
    }
    pub fn is_number_integer(&self) -> bool {
        matches!(self, Value::NumberInt(_) | Value::NumberUnsigned(_))
    }
    pub fn is_number_unsigned(&self) -> bool { matches!(self, Value::NumberUnsigned(_)) }
    pub fn is_number_float(&self) -> bool { matches!(self, Value::NumberFloat(_)) }
    pub fn is_string(&self) -> bool { matches!(self, Value::String(_)) }
    pub fn is_array(&self) -> bool { matches!(self, Value::Array(_)) }
    pub fn is_object(&self) -> bool { matches!(self, Value::Object(_)) }
    pub fn is_binary(&self) -> bool { matches!(self, Value::Binary(_)) }
    pub fn is_discarded(&self) -> bool { matches!(self, Value::Discarded) }
    pub fn is_primitive(&self) -> bool {
        !matches!(self, Value::Array(_) | Value::Object(_))
    }
    pub fn is_structured(&self) -> bool {
        matches!(self, Value::Array(_) | Value::Object(_))
    }

    /// Numeric value as f64 (lossy for large integers, as in `get<double>`).
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::NumberInt(v) => Some(*v as f64),
            Value::NumberUnsigned(v) => Some(*v as f64),
            Value::NumberFloat(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::NumberInt(v) => Some(*v),
            Value::NumberUnsigned(v) => i64::try_from(*v).ok(),
            Value::NumberFloat(v) => Some(*v as i64),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::NumberUnsigned(v) => Some(*v),
            Value::NumberInt(v) => u64::try_from(*v).ok(),
            Value::NumberFloat(v) if *v >= 0.0 => Some(*v as u64),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self { Value::Bool(b) => Some(*b), _ => None }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::String(s) => Some(s), _ => None }
    }
    pub fn as_array(&self) -> Option<&[Value]> {
        match self { Value::Array(a) => Some(a), _ => None }
    }
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        match self { Value::Array(a) => Some(a), _ => None }
    }
    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self { Value::Object(o) => Some(o), _ => None }
    }
    pub fn as_object_mut(&mut self) -> Option<&mut Vec<(String, Value)>> {
        match self { Value::Object(o) => Some(o), _ => None }
    }
    pub fn as_binary(&self) -> Option<&Binary> {
        match self { Value::Binary(b) => Some(b), _ => None }
    }

    /// `size()`: elements for array/object, 0 for null, 1 otherwise
    /// (binary counts its bytes).
    pub fn size(&self) -> usize {
        match self {
            Value::Null | Value::Discarded => 0,
            Value::Array(a) => a.len(),
            Value::Object(o) => o.len(),
            Value::Binary(b) => b.bytes.len(),
            _ => 1,
        }
    }
    pub fn empty(&self) -> bool {
        match self {
            Value::Null | Value::Discarded => true,
            Value::Array(a) => a.is_empty(),
            Value::Object(o) => o.is_empty(),
            Value::Binary(b) => b.bytes.is_empty(),
            _ => false,
        }
    }
    pub fn clear(&mut self) {
        match self {
            Value::Array(a) => a.clear(),
            Value::Object(o) => o.clear(),
            Value::String(s) => s.clear(),
            Value::Binary(b) => b.bytes.clear(),
            _ => *self = Value::Null,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Object(o) => o.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn get_index(&self, index: usize) -> Option<&Value> {
        match self {
            Value::Array(a) => a.get(index),
            _ => None,
        }
    }
    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub fn count(&self, key: &str) -> usize {
        if self.contains(key) { 1 } else { 0 }
    }
    pub fn keys(&self) -> Vec<&str> {
        match self {
            Value::Object(o) => o.iter().map(|(k, _)| k.as_str()).collect(),
            _ => Vec::new(),
        }
    }

    /// `at(key)`: object access that errors instead of returning null.
    pub fn at(&self, key: &str) -> Result<&Value> {
        if !self.is_object() {
            return Err(Error::type_error(format!(
                "cannot use at() with {}", self.type_name())));
        }
        self.get(key).ok_or_else(|| {
            Error::out_of_range(format!("key '{key}' not found"))
        })
    }
    pub fn at_index(&self, index: usize) -> Result<&Value> {
        if !self.is_array() {
            return Err(Error::type_error(format!(
                "cannot use at() with {}", self.type_name())));
        }
        self.get_index(index).ok_or_else(|| {
            Error::out_of_range(format!("array index {index} is out of range"))
        })
    }

    /// `value(key, default)`: typed access with fallback.
    pub fn value<T: FromJson + Clone>(&self, key: &str, default: T) -> T {
        self.get(key).and_then(|v| T::from_json(v)).unwrap_or(default)
    }

    /// Insert/replace an object member; a null value becomes an object
    /// first (matching `operator[]` assignment). Other types error.
    pub fn insert(&mut self, key: impl Into<String>, value: Value) -> Result<()> {
        if self.is_null() {
            *self = Value::object();
        }
        match self {
            Value::Object(o) => {
                let key = key.into();
                if let Some(slot) = o.iter_mut().find(|(k, _)| *k == key) {
                    slot.1 = value;
                } else {
                    o.push((key, value));
                }
                Ok(())
            }
            _ => Err(Error::type_error(format!(
                "cannot use operator[] with {}", self.type_name()))),
        }
    }

    /// `push_back`: appends to an array; null becomes a one-element array.
    pub fn push_back(&mut self, value: Value) -> Result<()> {
        if self.is_null() {
            *self = Value::array();
        }
        match self {
            Value::Array(a) => { a.push(value); Ok(()) }
            _ => Err(Error::type_error(format!(
                "cannot use push_back() with {}", self.type_name()))),
        }
    }

    /// `erase(key)` / `erase(index)`; returns elements removed.
    pub fn erase_key(&mut self, key: &str) -> usize {
        match self {
            Value::Object(o) => {
                let before = o.len();
                o.retain(|(k, _)| k != key);
                before - o.len()
            }
            _ => 0,
        }
    }
    pub fn erase_index(&mut self, index: usize) -> Result<Value> {
        match self {
            Value::Array(a) if index < a.len() => Ok(a.remove(index)),
            Value::Array(_) => Err(Error::out_of_range(
                format!("array index {index} is out of range"))),
            _ => Err(Error::type_error(format!(
                "cannot use erase() with {}", self.type_name()))),
        }
    }

    /// `update(other, merge_objects)`: shallow object merge; with
    /// `merge_objects` nested objects merge recursively instead of
    /// being replaced.
    pub fn update(&mut self, other: &Value, merge_objects: bool) -> Result<()> {
        let other_obj = other.as_object().ok_or_else(|| {
            Error::type_error(format!(
                "cannot use update() with {}", other.type_name()))
        })?.to_vec();
        if self.is_null() {
            *self = Value::object();
        }
        if !self.is_object() {
            return Err(Error::type_error(format!(
                "cannot use update() with {}", self.type_name())));
        }
        for (k, v) in other_obj {
            if merge_objects && v.is_object() {
                if let Some(existing) = self.get_mut(&k) {
                    if existing.is_object() {
                        existing.update(&v, true)?;
                        continue;
                    }
                }
            }
            self.insert(k, v)?;
        }
        Ok(())
    }

    /// Sort object keys recursively (the default `basic_json` order).
    pub fn sort_keys(&mut self) {
        match self {
            Value::Object(o) => {
                o.sort_by(|a, b| a.0.cmp(&b.0));
                for (_, v) in o.iter_mut() { v.sort_keys(); }
            }
            Value::Array(a) => for v in a.iter_mut() { v.sort_keys(); },
            _ => {}
        }
    }

    /// `meta()`: library name/version/copyright as a JSON object.
    pub fn meta() -> Value {
        let mut copyright = Value::object();
        let _ = copyright.insert("name", Value::from("Niels Lohmann"));
        let _ = copyright.insert("url", Value::from("https://nlohmann.me"));
        let mut version = Value::object();
        let _ = version.insert("major", Value::from(VERSION_MAJOR as u64));
        let _ = version.insert("minor", Value::from(VERSION_MINOR as u64));
        let _ = version.insert("patch", Value::from(VERSION_PATCH as u64));
        let _ = version.insert("string", Value::from("3.11.3"));
        let mut m = Value::object();
        let _ = m.insert("copyright", copyright);
        let _ = m.insert("name", Value::from("JSON for Modern C++"));
        let _ = m.insert("platform", Value::from("rust"));
        let _ = m.insert("url", Value::from("https://github.com/nlohmann/json"));
        let _ = m.insert("version", version);
        m
    }
}

/// Typed extraction, the `get<T>()` family.
pub trait FromJson: Sized {
    fn from_json(v: &Value) -> Option<Self>;
}
impl FromJson for bool {
    fn from_json(v: &Value) -> Option<Self> { v.as_bool() }
}
impl FromJson for i64 {
    fn from_json(v: &Value) -> Option<Self> { v.as_i64() }
}
impl FromJson for u64 {
    fn from_json(v: &Value) -> Option<Self> { v.as_u64() }
}
impl FromJson for f64 {
    fn from_json(v: &Value) -> Option<Self> { v.as_f64() }
}
impl FromJson for String {
    fn from_json(v: &Value) -> Option<Self> { v.as_str().map(str::to_string) }
}
impl FromJson for Value {
    fn from_json(v: &Value) -> Option<Self> { Some(v.clone()) }
}

macro_rules! from_impl {
    ($($t:ty => $variant:expr),* $(,)?) => {$(
        impl From<$t> for Value {
            fn from(v: $t) -> Self { $variant(v) }
        }
    )*};
}
from_impl! {
    bool => Value::Bool,
    i64 => Value::NumberInt,
    u64 => Value::NumberUnsigned,
    f64 => Value::NumberFloat,
    String => Value::String,
}
impl From<i32> for Value {
    fn from(v: i32) -> Self { Value::NumberInt(v as i64) }
}
impl From<u32> for Value {
    fn from(v: u32) -> Self { Value::NumberUnsigned(v as u64) }
}
impl From<usize> for Value {
    fn from(v: usize) -> Self { Value::NumberUnsigned(v as u64) }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self { Value::NumberFloat(v as f64) }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self { Value::String(v.to_string()) }
}
impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self { Value::Array(v) }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        match v { Some(x) => x.into(), None => Value::Null }
    }
}

/// `operator[](key)` (const): missing key or non-object yields null in the
/// original only for objects; other types assert. Here: null fallback.
impl std::ops::Index<&str> for Value {
    type Output = Value;
    fn index(&self, key: &str) -> &Value {
        static NULL: Value = Value::Null;
        self.get(key).unwrap_or(&NULL)
    }
}
impl std::ops::Index<usize> for Value {
    type Output = Value;
    fn index(&self, index: usize) -> &Value {
        static NULL: Value = Value::Null;
        self.get_index(index).unwrap_or(&NULL)
    }
}
/// `operator[](key)` (mutable): null becomes an object, missing keys are
/// created as null. Panics on non-objects, like the original's assert in
/// debug / UB in release; use `insert` for the checked path.
impl std::ops::IndexMut<&str> for Value {
    fn index_mut(&mut self, key: &str) -> &mut Value {
        if self.is_null() {
            *self = Value::object();
        }
        match self {
            Value::Object(o) => {
                if let Some(pos) = o.iter().position(|(k, _)| k == key) {
                    &mut o[pos].1
                } else {
                    o.push((key.to_string(), Value::Null));
                    let last = o.len() - 1;
                    &mut o[last].1
                }
            }
            _ => panic!("cannot use operator[] with {}", self.type_name()),
        }
    }
}
impl std::ops::IndexMut<usize> for Value {
    fn index_mut(&mut self, index: usize) -> &mut Value {
        if self.is_null() {
            *self = Value::array();
        }
        match self {
            Value::Array(a) => {
                if index >= a.len() {
                    a.resize(index + 1, Value::Null);
                }
                &mut a[index]
            }
            _ => panic!("cannot use operator[] with {}", self.type_name()),
        }
    }
}

// ---- comparison -------------------------------------------------------------
/// nlohmann's type ordering for `<`: null < boolean < number < object <
/// array < string < binary < discarded.
fn type_order(v: &Value) -> u8 {
    match v {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::NumberInt(_) | Value::NumberUnsigned(_) | Value::NumberFloat(_) => 2,
        Value::Object(_) => 3,
        Value::Array(_) => 4,
        Value::String(_) => 5,
        Value::Binary(_) => 6,
        Value::Discarded => 7,
    }
}

fn numbers_equal(a: &Value, b: &Value) -> bool {
    // Exact integer comparison where possible, float otherwise; this is
    // the original's cross-type numeric equality (1 == 1.0 == 1u).
    match (a, b) {
        (Value::NumberInt(x), Value::NumberInt(y)) => x == y,
        (Value::NumberUnsigned(x), Value::NumberUnsigned(y)) => x == y,
        (Value::NumberInt(x), Value::NumberUnsigned(y)) => {
            *x >= 0 && (*x as u64) == *y
        }
        (Value::NumberUnsigned(x), Value::NumberInt(y)) => {
            *y >= 0 && *x == (*y as u64)
        }
        _ => match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        },
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        if self.is_number() && other.is_number() {
            return numbers_equal(self, other);
        }
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Discarded, Value::Discarded) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Binary(a), Value::Binary(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => {
                // Object equality ignores key order.
                a.len() == b.len()
                    && a.iter().all(|(k, v)| {
                        b.iter().find(|(bk, _)| bk == k).map(|(_, bv)| bv == v)
                            .unwrap_or(false)
                    })
            }
            _ => false,
        }
    }
}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        use std::cmp::Ordering;
        let (oa, ob) = (type_order(self), type_order(other));
        if oa != ob {
            return Some(oa.cmp(&ob));
        }
        Some(match (self, other) {
            (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
            (Value::String(a), Value::String(b)) => a.cmp(b),
            (Value::Array(a), Value::Array(b)) => {
                for (x, y) in a.iter().zip(b.iter()) {
                    match x.partial_cmp(y) {
                        Some(Ordering::Equal) | None => {}
                        Some(ord) => return Some(ord),
                    }
                }
                a.len().cmp(&b.len())
            }
            (Value::Object(a), Value::Object(b)) => {
                // Compare as sorted key/value sequences.
                let mut ka: Vec<&(String, Value)> = a.iter().collect();
                let mut kb: Vec<&(String, Value)> = b.iter().collect();
                ka.sort_by(|x, y| x.0.cmp(&y.0));
                kb.sort_by(|x, y| x.0.cmp(&y.0));
                for (x, y) in ka.iter().zip(kb.iter()) {
                    match x.0.cmp(&y.0) {
                        Ordering::Equal => match x.1.partial_cmp(&y.1) {
                            Some(Ordering::Equal) | None => {}
                            Some(ord) => return Some(ord),
                        },
                        ord => return Some(ord),
                    }
                }
                ka.len().cmp(&kb.len())
            }
            (Value::Binary(a), Value::Binary(b)) => a.bytes.cmp(&b.bytes),
            _ if self.is_number() && other.is_number() => {
                if numbers_equal(self, other) {
                    Ordering::Equal
                } else {
                    match (self.as_f64(), other.as_f64()) {
                        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                        _ => Ordering::Equal,
                    }
                }
            }
            _ => Ordering::Equal,
        })
    }
}

// ---- serializer -------------------------------------------------------------
/// `error_handler_t` for invalid UTF-8 during `dump`. Rust strings are
/// always valid UTF-8, so this only documents the option surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ErrorHandler {
    #[default]
    Strict,
    Replace,
    Ignore,
}

#[derive(Clone, Copy, Debug)]
pub struct DumpOptions {
    /// `None` = compact; `Some(n)` = pretty with n spaces per level
    /// (n = 0 still puts each element on its own line).
    pub indent: Option<usize>,
    pub indent_char: char,
    pub ensure_ascii: bool,
    pub error_handler: ErrorHandler,
}

impl Default for DumpOptions {
    fn default() -> Self {
        Self { indent: None, indent_char: ' ', ensure_ascii: false,
               error_handler: ErrorHandler::Strict }
    }
}

fn escape_string(s: &str, ensure_ascii: bool, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c if ensure_ascii && (c as u32) > 0x7e => {
                let cp = c as u32;
                if cp <= 0xffff {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    let v = cp - 0x10000;
                    out.push_str(&format!("\\u{:04x}\\u{:04x}",
                        0xd800 + (v >> 10), 0xdc00 + (v & 0x3ff)));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Float formatting: shortest round-trip (Rust `Display`), always with a
/// decimal point or exponent so `1.0` does not dump as `1`; non-finite
/// values dump as `null`, as in the original.
fn dump_float(v: f64, out: &mut String) {
    if !v.is_finite() {
        out.push_str("null");
        return;
    }
    let s = format!("{v}");
    out.push_str(&s);
    if !s.contains(['.', 'e', 'E']) {
        out.push_str(".0");
    }
}

fn dump_value(v: &Value, opts: &DumpOptions, level: usize, out: &mut String) {
    match v {
        Value::Null | Value::Discarded => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::NumberInt(n) => out.push_str(&n.to_string()),
        Value::NumberUnsigned(n) => out.push_str(&n.to_string()),
        Value::NumberFloat(n) => dump_float(*n, out),
        Value::String(s) => escape_string(s, opts.ensure_ascii, out),
        Value::Binary(b) => {
            // Binary dumps as {"bytes":[...],"subtype":n|null}.
            let bytes: Vec<Value> =
                b.bytes.iter().map(|&x| Value::NumberUnsigned(x as u64)).collect();
            let mut obj = Value::object();
            let _ = obj.insert("bytes", Value::Array(bytes));
            let _ = obj.insert("subtype", match b.subtype {
                Some(s) => Value::NumberUnsigned(s),
                None => Value::Null,
            });
            dump_value(&obj, opts, level, out);
        }
        Value::Array(a) => {
            if a.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, el) in a.iter().enumerate() {
                if i > 0 { out.push(','); }
                if let Some(indent) = opts.indent {
                    out.push('\n');
                    for _ in 0..indent * (level + 1) { out.push(opts.indent_char); }
                }
                dump_value(el, opts, level + 1, out);
            }
            if let Some(indent) = opts.indent {
                out.push('\n');
                for _ in 0..indent * level { out.push(opts.indent_char); }
            }
            out.push(']');
        }
        Value::Object(o) => {
            if o.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (k, val)) in o.iter().enumerate() {
                if i > 0 { out.push(','); }
                if let Some(indent) = opts.indent {
                    out.push('\n');
                    for _ in 0..indent * (level + 1) { out.push(opts.indent_char); }
                }
                escape_string(k, opts.ensure_ascii, out);
                out.push(':');
                if opts.indent.is_some() { out.push(' '); }
                dump_value(val, opts, level + 1, out);
            }
            if let Some(indent) = opts.indent {
                out.push('\n');
                for _ in 0..indent * level { out.push(opts.indent_char); }
            }
            out.push('}');
        }
    }
}

impl Value {
    /// `dump(indent, indent_char, ensure_ascii, error_handler)`.
    pub fn dump_with(&self, opts: &DumpOptions) -> String {
        let mut out = String::new();
        dump_value(self, opts, 0, &mut out);
        out
    }
    /// Compact `dump()`.
    pub fn dump(&self) -> String {
        self.dump_with(&DumpOptions::default())
    }
    /// Pretty `dump(indent)`.
    pub fn dump_pretty(&self, indent: usize) -> String {
        self.dump_with(&DumpOptions { indent: Some(indent), ..Default::default() })
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.dump())
    }
}

// ---- parser -----------------------------------------------------------------
#[derive(Clone, Copy, Debug, Default)]
pub struct ParseOptions {
    /// Allow `//` and `/* */` comments (`ignore_comments`).
    pub ignore_comments: bool,
    /// On error return `Value::Discarded` instead of `Err`
    /// (`allow_exceptions = false`).
    pub allow_exceptions: bool,
}

impl ParseOptions {
    pub fn strict() -> Self {
        Self { ignore_comments: false, allow_exceptions: true }
    }
}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
    ignore_comments: bool,
    depth: usize,
}

/// Recursion guard; the original is likewise recursive (stack depth).
const MAX_DEPTH: usize = 512;

impl<'a> Parser<'a> {
    fn error(&self, msg: &str) -> Error {
        Error::parse(msg.to_string(), self.pos + 1)
    }
    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<u8> {
        let c = self.peek();
        if c.is_some() { self.pos += 1; }
        c
    }

    fn skip_ws(&mut self) -> Result<()> {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n' | b'\r') => { self.pos += 1; }
                Some(b'/') if self.ignore_comments => {
                    match self.input.get(self.pos + 1) {
                        Some(b'/') => {
                            while let Some(c) = self.peek() {
                                if c == b'\n' { break; }
                                self.pos += 1;
                            }
                        }
                        Some(b'*') => {
                            self.pos += 2;
                            loop {
                                match self.peek() {
                                    None => return Err(self.error("unterminated comment")),
                                    Some(b'*')
                                        if self.input.get(self.pos + 1) == Some(&b'/') =>
                                    {
                                        self.pos += 2;
                                        break;
                                    }
                                    Some(_) => { self.pos += 1; }
                                }
                            }
                        }
                        _ => return Ok(()),
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn expect_literal(&mut self, lit: &str) -> Result<()> {
        if self.input[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(self.error(&format!("expected '{lit}'")))
        }
    }

    fn parse_value(&mut self) -> Result<Value> {
        self.skip_ws()?;
        if self.depth > MAX_DEPTH {
            return Err(self.error("excessive nesting depth"));
        }
        match self.peek() {
            None => Err(self.error("unexpected end of input")),
            Some(b'n') => { self.expect_literal("null")?; Ok(Value::Null) }
            Some(b't') => { self.expect_literal("true")?; Ok(Value::Bool(true)) }
            Some(b'f') => { self.expect_literal("false")?; Ok(Value::Bool(false)) }
            Some(b'"') => Ok(Value::String(self.parse_string()?)),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(self.error(&format!(
                "unexpected character '{}'", c as char))),
        }
    }

    fn parse_array(&mut self) -> Result<Value> {
        self.bump(); // [
        self.depth += 1;
        let mut items = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(b']') {
            self.bump();
            self.depth -= 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws()?;
            match self.bump() {
                Some(b',') => {}
                Some(b']') => break,
                _ => return Err(self.error("expected ',' or ']' in array")),
            }
        }
        self.depth -= 1;
        Ok(Value::Array(items))
    }

    fn parse_object(&mut self) -> Result<Value> {
        self.bump(); // {
        self.depth += 1;
        let mut entries: Vec<(String, Value)> = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(b'}') {
            self.bump();
            self.depth -= 1;
            return Ok(Value::Object(entries));
        }
        loop {
            self.skip_ws()?;
            if self.peek() != Some(b'"') {
                return Err(self.error("expected string key in object"));
            }
            let key = self.parse_string()?;
            self.skip_ws()?;
            if self.bump() != Some(b':') {
                return Err(self.error("expected ':' in object"));
            }
            let value = self.parse_value()?;
            // Duplicate keys: last wins (map insertion semantics).
            if let Some(slot) = entries.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                entries.push((key, value));
            }
            self.skip_ws()?;
            match self.bump() {
                Some(b',') => {}
                Some(b'}') => break,
                _ => return Err(self.error("expected ',' or '}' in object")),
            }
        }
        self.depth -= 1;
        Ok(Value::Object(entries))
    }

    fn parse_hex4(&mut self) -> Result<u32> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let c = self.bump().ok_or_else(|| self.error("unterminated \\u escape"))?;
            let digit = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => return Err(self.error("invalid hex digit in \\u escape")),
            };
            v = v * 16 + digit as u32;
        }
        Ok(v)
    }

    fn parse_string(&mut self) -> Result<String> {
        self.bump(); // opening quote
        let mut out = String::new();
        loop {
            let c = self.bump().ok_or_else(|| self.error("unterminated string"))?;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.bump()
                        .ok_or_else(|| self.error("unterminated escape"))?;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            if (0xd800..0xdc00).contains(&hi) {
                                // High surrogate: a low one must follow.
                                if self.bump() != Some(b'\\') || self.bump() != Some(b'u') {
                                    return Err(self.error(
                                        "missing low surrogate in \\u escape"));
                                }
                                let lo = self.parse_hex4()?;
                                if !(0xdc00..0xe000).contains(&lo) {
                                    return Err(self.error(
                                        "invalid low surrogate in \\u escape"));
                                }
                                let cp = 0x10000 + ((hi - 0xd800) << 10) + (lo - 0xdc00);
                                out.push(char::from_u32(cp)
                                    .ok_or_else(|| self.error("invalid code point"))?);
                            } else if (0xdc00..0xe000).contains(&hi) {
                                return Err(self.error("unexpected low surrogate"));
                            } else {
                                out.push(char::from_u32(hi)
                                    .ok_or_else(|| self.error("invalid code point"))?);
                            }
                        }
                        _ => return Err(self.error("invalid escape character")),
                    }
                }
                0x00..=0x1f => {
                    return Err(self.error("control character in string"));
                }
                _ => {
                    // Copy the full UTF-8 sequence (input is &str, valid).
                    let start = self.pos - 1;
                    let len = utf8_len(c);
                    let end = start + len;
                    let s = std::str::from_utf8(&self.input[start..end])
                        .map_err(|_| self.error("invalid UTF-8 in string"))?;
                    out.push_str(s);
                    self.pos = end;
                }
            }
        }
    }

    fn parse_number(&mut self) -> Result<Value> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        // Integer part: 0, or [1-9][0-9]*
        match self.peek() {
            Some(b'0') => { self.pos += 1; }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
            }
            _ => return Err(self.error("invalid number")),
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("expected digit after decimal point"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) { self.pos += 1; }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("expected digit in exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) { self.pos += 1; }
        }
        let text = std::str::from_utf8(&self.input[start..self.pos])
            .map_err(|_| self.error("invalid number"))?;
        if is_float {
            return text.parse::<f64>()
                .map(Value::NumberFloat)
                .map_err(|_| self.error("number out of range"));
        }
        if let Some(neg) = text.strip_prefix('-') {
            if neg == "0" {
                // -0 parses as float -0.0 in the original.
                return Ok(Value::NumberFloat(-0.0));
            }
            if let Ok(v) = text.parse::<i64>() {
                return Ok(Value::NumberInt(v));
            }
        } else if let Ok(v) = text.parse::<u64>() {
            // Non-negative integers that fit in i64 are signed in the
            // original only when they came from a signed context; parsed
            // JSON yields unsigned for > i64::MAX, signed otherwise is
            // also accepted there. Keep unsigned above i64::MAX, signed
            // at or below it, matching dump round-trips either way.
            return Ok(if v <= i64::MAX as u64 {
                Value::NumberInt(v as i64)
            } else {
                Value::NumberUnsigned(v)
            });
        }
        // Integer overflow: fall back to float, as the original does.
        text.parse::<f64>()
            .map(Value::NumberFloat)
            .map_err(|_| self.error("number out of range"))
    }
}

fn utf8_len(first: u8) -> usize {
    if first < 0x80 { 1 } else if first >> 5 == 0b110 { 2 }
    else if first >> 4 == 0b1110 { 3 } else { 4 }
}

impl Value {
    /// `json::parse(input, ignore_comments, allow_exceptions)`.
    pub fn parse_with(input: &str, opts: ParseOptions) -> Result<Value> {
        // Skip a UTF-8 BOM, as the original's lexer does.
        let input = input.strip_prefix('\u{feff}').unwrap_or(input);
        let mut p = Parser {
            input: input.as_bytes(), pos: 0,
            ignore_comments: opts.ignore_comments, depth: 0,
        };
        let result = (|| {
            let v = p.parse_value()?;
            p.skip_ws()?;
            if p.pos != p.input.len() {
                return Err(p.error("unexpected trailing characters"));
            }
            Ok(v)
        })();
        match result {
            Ok(v) => Ok(v),
            Err(e) if !opts.allow_exceptions => {
                let _ = e;
                Ok(Value::Discarded)
            }
            Err(e) => Err(e),
        }
    }
    pub fn parse(input: &str) -> Result<Value> {
        Self::parse_with(input, ParseOptions::strict())
    }
    /// `json::accept`: validate without building a value (here: parse and
    /// discard, same acceptance set).
    pub fn accept(input: &str, ignore_comments: bool) -> bool {
        Self::parse_with(input, ParseOptions {
            ignore_comments, allow_exceptions: true,
        }).is_ok()
    }
}

/// SAX event sink (`json_sax` interface), fed from a parsed value.
/// Streaming input adapters are among the named omissions.
pub trait SaxHandler {
    fn null(&mut self) -> bool;
    fn boolean(&mut self, val: bool) -> bool;
    fn number_integer(&mut self, val: i64) -> bool;
    fn number_unsigned(&mut self, val: u64) -> bool;
    fn number_float(&mut self, val: f64) -> bool;
    fn string(&mut self, val: &str) -> bool;
    fn binary(&mut self, val: &Binary) -> bool;
    fn start_object(&mut self, elements: usize) -> bool;
    fn key(&mut self, val: &str) -> bool;
    fn end_object(&mut self) -> bool;
    fn start_array(&mut self, elements: usize) -> bool;
    fn end_array(&mut self) -> bool;
    fn parse_error(&mut self, byte: usize, message: &str) -> bool;
}

fn sax_walk<H: SaxHandler>(v: &Value, h: &mut H) -> bool {
    match v {
        Value::Null | Value::Discarded => h.null(),
        Value::Bool(b) => h.boolean(*b),
        Value::NumberInt(n) => h.number_integer(*n),
        Value::NumberUnsigned(n) => h.number_unsigned(*n),
        Value::NumberFloat(n) => h.number_float(*n),
        Value::String(s) => h.string(s),
        Value::Binary(b) => h.binary(b),
        Value::Array(a) => {
            if !h.start_array(a.len()) { return false; }
            for el in a {
                if !sax_walk(el, h) { return false; }
            }
            h.end_array()
        }
        Value::Object(o) => {
            if !h.start_object(o.len()) { return false; }
            for (k, val) in o {
                if !h.key(k) || !sax_walk(val, h) { return false; }
            }
            h.end_object()
        }
    }
}

pub fn sax_parse<H: SaxHandler>(input: &str, handler: &mut H) -> bool {
    match Value::parse(input) {
        Ok(v) => sax_walk(&v, handler),
        Err(e) => handler.parse_error(e.byte, &e.message),
    }
}

// ---- JSON Pointer (RFC 6901) ------------------------------------------------
/// A parsed JSON Pointer: reference tokens, unescaped (`~1` -> `/`,
/// `~0` -> `~`). The empty pointer addresses the whole document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JsonPointer {
    tokens: Vec<String>,
}

impl JsonPointer {
    pub fn parse(s: &str) -> Result<Self> {
        if s.is_empty() {
            return Ok(Self::default());
        }
        if !s.starts_with('/') {
            return Err(Error::other(format!(
                "JSON pointer must be empty or start with '/': '{s}'")));
        }
        let mut tokens = Vec::new();
        for raw in s[1..].split('/') {
            tokens.push(unescape_token(raw)?);
        }
        Ok(Self { tokens })
    }
    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
    /// Append a token (`operator/=` in the original).
    pub fn push(&mut self, token: impl Into<String>) {
        self.tokens.push(token.into());
    }
    pub fn parent(&self) -> Option<JsonPointer> {
        if self.tokens.is_empty() {
            None
        } else {
            Some(JsonPointer { tokens: self.tokens[..self.tokens.len() - 1].to_vec() })
        }
    }
    pub fn to_string_escaped(&self) -> String {
        let mut out = String::new();
        for t in &self.tokens {
            out.push('/');
            out.push_str(&escape_token(t));
        }
        out
    }
}

fn escape_token(t: &str) -> String {
    t.replace('~', "~0").replace('/', "~1")
}
fn unescape_token(t: &str) -> Result<String> {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars();
    while let Some(c) = chars.next() {
        if c == '~' {
            match chars.next() {
                Some('0') => out.push('~'),
                Some('1') => out.push('/'),
                _ => return Err(Error::other(
                    "invalid escape in JSON pointer token")),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

/// Array index token: `-` means "past the end" (append position);
/// leading zeros are rejected by RFC 6901 implementations.
fn parse_index(token: &str) -> Result<Option<usize>> {
    if token == "-" {
        return Ok(None);
    }
    if token.is_empty()
        || !token.bytes().all(|b| b.is_ascii_digit())
        || (token.len() > 1 && token.starts_with('0'))
    {
        return Err(Error::out_of_range(format!(
            "invalid array index '{token}' in JSON pointer")));
    }
    token.parse::<usize>()
        .map(Some)
        .map_err(|_| Error::out_of_range("array index out of range"))
}

impl Value {
    /// `at(json_pointer)` / `value[json_pointer]` (checked form).
    pub fn at_pointer(&self, ptr: &JsonPointer) -> Result<&Value> {
        let mut cur = self;
        for token in ptr.tokens() {
            cur = match cur {
                Value::Object(_) => cur.get(token).ok_or_else(|| {
                    Error::out_of_range(format!("key '{token}' not found"))
                })?,
                Value::Array(a) => {
                    let idx = parse_index(token)?.ok_or_else(|| {
                        Error::out_of_range("'-' is not a valid array index here")
                    })?;
                    a.get(idx).ok_or_else(|| {
                        Error::out_of_range(format!(
                            "array index {idx} is out of range"))
                    })?
                }
                _ => return Err(Error::type_error(format!(
                    "cannot resolve JSON pointer into {}", cur.type_name()))),
            };
        }
        Ok(cur)
    }

    pub fn contains_pointer(&self, ptr: &JsonPointer) -> bool {
        self.at_pointer(ptr).is_ok()
    }

    fn at_pointer_mut(&mut self, tokens: &[String]) -> Result<&mut Value> {
        let mut cur = self;
        for token in tokens {
            cur = match cur {
                Value::Object(o) => {
                    let pos = o.iter().position(|(k, _)| k == token)
                        .ok_or_else(|| Error::out_of_range(
                            format!("key '{token}' not found")))?;
                    &mut o[pos].1
                }
                Value::Array(a) => {
                    let idx = parse_index(token)?.ok_or_else(|| {
                        Error::out_of_range("'-' is not a valid array index here")
                    })?;
                    if idx >= a.len() {
                        return Err(Error::out_of_range(format!(
                            "array index {idx} is out of range")));
                    }
                    &mut a[idx]
                }
                _ => return Err(Error::type_error(format!(
                    "cannot resolve JSON pointer into {}", cur.type_name()))),
            };
        }
        Ok(cur)
    }

    /// `erase(json_pointer)`: remove the addressed member/element.
    pub fn erase_pointer(&mut self, ptr: &JsonPointer) -> Result<Value> {
        if ptr.is_empty() {
            return Ok(std::mem::replace(self, Value::Null));
        }
        let (last, parents) = ptr.tokens().split_last().unwrap();
        let parent = self.at_pointer_mut(parents)?;
        match parent {
            Value::Object(o) => {
                let pos = o.iter().position(|(k, _)| k == last)
                    .ok_or_else(|| Error::out_of_range(
                        format!("key '{last}' not found")))?;
                Ok(o.remove(pos).1)
            }
            Value::Array(a) => {
                let idx = parse_index(last)?.ok_or_else(|| {
                    Error::out_of_range("'-' is not a valid array index here")
                })?;
                if idx >= a.len() {
                    return Err(Error::out_of_range(format!(
                        "array index {idx} is out of range")));
                }
                Ok(a.remove(idx))
            }
            _ => Err(Error::type_error(format!(
                "cannot erase from {}", parent.type_name()))),
        }
    }

    /// `flatten()`: object mapping JSON pointers to leaf values; empty
    /// containers are leaves. The root leaf uses the empty pointer.
    pub fn flatten(&self) -> Value {
        let mut out = Value::object();
        fn walk(v: &Value, ptr: &mut JsonPointer, out: &mut Value) {
            match v {
                Value::Object(o) if !o.is_empty() => {
                    for (k, val) in o {
                        ptr.push(k.clone());
                        walk(val, ptr, out);
                        ptr.tokens.pop();
                    }
                }
                Value::Array(a) if !a.is_empty() => {
                    for (i, val) in a.iter().enumerate() {
                        ptr.push(i.to_string());
                        walk(val, ptr, out);
                        ptr.tokens.pop();
                    }
                }
                leaf => {
                    let _ = out.insert(ptr.to_string_escaped(), leaf.clone());
                }
            }
        }
        walk(self, &mut JsonPointer::default(), &mut out);
        out
    }

    /// `unflatten()`: inverse of `flatten`.
    pub fn unflatten(&self) -> Result<Value> {
        let obj = self.as_object().ok_or_else(|| {
            Error::type_error("unflatten() requires an object")
        })?;
        let mut root = Value::Null;
        let mut root_set = false;
        for (k, v) in obj {
            let ptr = JsonPointer::parse(k)?;
            if ptr.is_empty() {
                root = v.clone();
                root_set = true;
                continue;
            }
            if !root_set {
                // First token decides the root container kind.
                root = if parse_index(&ptr.tokens()[0]).map(|i| i.is_some())
                    .unwrap_or(false)
                {
                    Value::array()
                } else {
                    Value::object()
                };
                root_set = true;
            }
            insert_at_pointer(&mut root, ptr.tokens(), v.clone())?;
        }
        Ok(root)
    }
}

fn insert_at_pointer(root: &mut Value, tokens: &[String], value: Value) -> Result<()> {
    if tokens.is_empty() {
        *root = value;
        return Ok(());
    }
    let token = &tokens[0];
    // Decide/convert container kind from the token when still null.
    if root.is_null() {
        *root = if parse_index(token).map(|i| i.is_some()).unwrap_or(false) {
            Value::array()
        } else {
            Value::object()
        };
    }
    match root {
        Value::Object(o) => {
            let pos = match o.iter().position(|(k, _)| k == token) {
                Some(p) => p,
                None => {
                    o.push((token.clone(), Value::Null));
                    o.len() - 1
                }
            };
            insert_at_pointer(&mut o[pos].1, &tokens[1..], value)
        }
        Value::Array(a) => {
            let idx = parse_index(token)?.unwrap_or(a.len());
            if idx >= a.len() {
                a.resize(idx + 1, Value::Null);
            }
            insert_at_pointer(&mut a[idx], &tokens[1..], value)
        }
        _ => Err(Error::type_error(format!(
            "cannot insert into {}", root.type_name()))),
    }
}

// ---- JSON Patch (RFC 6902), diff, Merge Patch (RFC 7386) --------------------
fn patch_op(op: &str, path: &JsonPointer, extra: &[(&str, Value)]) -> Value {
    let mut o = Value::object();
    let _ = o.insert("op", Value::from(op));
    let _ = o.insert("path", Value::from(path.to_string_escaped().as_str()));
    for (k, v) in extra {
        let _ = o.insert(*k, v.clone());
    }
    o
}

impl Value {
    /// `patch(patch_doc)`: apply RFC 6902 operations to a copy; the
    /// original is unchanged (the original also returns a new value).
    /// A failed `test` or missing target is an out-of-range error and
    /// no partial result is returned.
    pub fn patch(&self, patch_doc: &Value) -> Result<Value> {
        let ops = patch_doc.as_array().ok_or_else(|| {
            Error::type_error("JSON patch document must be an array")
        })?;
        let mut doc = self.clone();
        for op in ops {
            let op_name = op.get("op").and_then(Value::as_str)
                .ok_or_else(|| Error::other("patch operation missing 'op'"))?;
            let path_str = op.get("path").and_then(Value::as_str)
                .ok_or_else(|| Error::other("patch operation missing 'path'"))?;
            let path = JsonPointer::parse(path_str)?;
            match op_name {
                "add" => {
                    let value = op.get("value").cloned()
                        .ok_or_else(|| Error::other("add operation missing 'value'"))?;
                    doc.patch_add(&path, value)?;
                }
                "remove" => {
                    doc.erase_pointer(&path)?;
                }
                "replace" => {
                    let value = op.get("value").cloned()
                        .ok_or_else(|| Error::other("replace operation missing 'value'"))?;
                    if path.is_empty() {
                        doc = value;
                    } else {
                        // Target must exist.
                        doc.at_pointer(&path)?;
                        let slot = doc.at_pointer_mut(path.tokens())?;
                        *slot = value;
                    }
                }
                "move" | "copy" => {
                    let from_str = op.get("from").and_then(Value::as_str)
                        .ok_or_else(|| Error::other("move/copy operation missing 'from'"))?;
                    let from = JsonPointer::parse(from_str)?;
                    if op_name == "move"
                        && path.tokens().len() > from.tokens().len()
                        && path.tokens()[..from.tokens().len()] == from.tokens()[..]
                    {
                        return Err(Error::other(
                            "cannot move a value into its own child"));
                    }
                    let value = if op_name == "move" {
                        doc.erase_pointer(&from)?
                    } else {
                        doc.at_pointer(&from)?.clone()
                    };
                    doc.patch_add(&path, value)?;
                }
                "test" => {
                    let expected = op.get("value")
                        .ok_or_else(|| Error::other("test operation missing 'value'"))?;
                    let actual = doc.at_pointer(&path)?;
                    if actual != expected {
                        return Err(Error::out_of_range(format!(
                            "test operation failed at '{path_str}'")));
                    }
                }
                other => {
                    return Err(Error::other(format!(
                        "unknown patch operation '{other}'")));
                }
            }
        }
        Ok(doc)
    }

    fn patch_add(&mut self, path: &JsonPointer, value: Value) -> Result<()> {
        if path.is_empty() {
            *self = value;
            return Ok(());
        }
        let (last, parents) = path.tokens().split_last().unwrap();
        let parent = self.at_pointer_mut(parents)?;
        match parent {
            Value::Object(_) => parent.insert(last.clone(), value),
            Value::Array(a) => {
                match parse_index(last)? {
                    None => { a.push(value); Ok(()) }
                    Some(idx) if idx <= a.len() => { a.insert(idx, value); Ok(()) }
                    Some(idx) => Err(Error::out_of_range(format!(
                        "array index {idx} is out of range"))),
                }
            }
            _ => Err(Error::type_error(format!(
                "cannot add into {}", parent.type_name()))),
        }
    }

    /// `diff(source, target)`: a patch that turns `self` into `target`.
    /// Objects diff per key; arrays diff index-wise with tail add/remove
    /// (valid, though not always minimal like the original's LCS form).
    pub fn diff(&self, target: &Value) -> Value {
        let mut ops = Vec::new();
        diff_into(self, target, &mut JsonPointer::default(), &mut ops);
        Value::Array(ops)
    }

    /// `merge_patch(patch_doc)` (RFC 7386): null deletes, objects merge
    /// recursively, anything else replaces. Applied in place, as in the
    /// original.
    pub fn merge_patch(&mut self, patch_doc: &Value) {
        match patch_doc {
            Value::Object(patch_obj) => {
                if !self.is_object() {
                    *self = Value::object();
                }
                for (k, v) in patch_obj {
                    if v.is_null() {
                        self.erase_key(k);
                    } else {
                        if !self.contains(k) {
                            let _ = self.insert(k.clone(), Value::Null);
                        }
                        if let Some(slot) = self.get_mut(k) {
                            slot.merge_patch(v);
                        }
                    }
                }
            }
            other => {
                *self = other.clone();
            }
        }
    }
}

fn diff_into(source: &Value, target: &Value, path: &mut JsonPointer, ops: &mut Vec<Value>) {
    if source == target {
        return;
    }
    match (source, target) {
        (Value::Object(s), Value::Object(t)) => {
            for (k, sv) in s {
                path.push(k.clone());
                match t.iter().find(|(tk, _)| tk == k) {
                    Some((_, tv)) => diff_into(sv, tv, path, ops),
                    None => ops.push(patch_op("remove", path, &[])),
                }
                path.tokens.pop();
            }
            for (k, tv) in t {
                if !s.iter().any(|(sk, _)| sk == k) {
                    path.push(k.clone());
                    ops.push(patch_op("add", path, &[("value", tv.clone())]));
                    path.tokens.pop();
                }
            }
        }
        (Value::Array(s), Value::Array(t)) => {
            let common = s.len().min(t.len());
            for i in 0..common {
                path.push(i.to_string());
                diff_into(&s[i], &t[i], path, ops);
                path.tokens.pop();
            }
            if t.len() > s.len() {
                for (i, tv) in t.iter().enumerate().skip(s.len()) {
                    path.push(i.to_string());
                    ops.push(patch_op("add", path, &[("value", tv.clone())]));
                    path.tokens.pop();
                }
            } else if s.len() > t.len() {
                // Remove from the tail backwards so indices stay valid.
                for i in (t.len()..s.len()).rev() {
                    path.push(i.to_string());
                    ops.push(patch_op("remove", path, &[]));
                    path.tokens.pop();
                }
            }
        }
        _ => {
            ops.push(patch_op("replace", path, &[("value", target.clone())]));
        }
    }
}

// ---- binary formats: named omissions -----------------------------------------
/// The original also serializes CBOR, MessagePack, UBJSON and BJData.
/// Those codecs are not ported (see STATUS); these entry points exist so
/// callers get a named error instead of a missing symbol.
pub fn to_cbor(_v: &Value) -> Result<Vec<u8>> {
    Err(Error::other("CBOR serialization not ported"))
}
pub fn from_cbor(_bytes: &[u8]) -> Result<Value> {
    Err(Error::other("CBOR parsing not ported"))
}
pub fn to_msgpack(_v: &Value) -> Result<Vec<u8>> {
    Err(Error::other("MessagePack serialization not ported"))
}
pub fn from_msgpack(_bytes: &[u8]) -> Result<Value> {
    Err(Error::other("MessagePack parsing not ported"))
}
pub fn to_ubjson(_v: &Value) -> Result<Vec<u8>> {
    Err(Error::other("UBJSON serialization not ported"))
}
pub fn from_ubjson(_bytes: &[u8]) -> Result<Value> {
    Err(Error::other("UBJSON parsing not ported"))
}
pub fn to_bjdata(_v: &Value) -> Result<Vec<u8>> {
    Err(Error::other("BJData serialization not ported"))
}
pub fn from_bjdata(_bytes: &[u8]) -> Result<Value> {
    Err(Error::other("BJData parsing not ported"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_dump_roundtrip() {
        let v = Value::parse(
            r#"{"a":[1,2.5,true,null,"x\n"],"b":{"c":-3},"big":18446744073709551615}"#)
            .unwrap();
        assert_eq!(v["a"][0], Value::from(1i64));
        assert_eq!(v["a"][1].as_f64(), Some(2.5));
        assert_eq!(v["b"]["c"].as_i64(), Some(-3));
        assert!(v["big"].is_number_unsigned());
        let dumped = v.dump();
        assert_eq!(Value::parse(&dumped).unwrap(), v);
        assert_eq!(Value::from(1.0f64).dump(), "1.0");
        assert_eq!(Value::from(f64::NAN).dump(), "null");
        assert_eq!(Value::parse("\"\\u0041\\ud83d\\ude00\"").unwrap(),
                   Value::from("A\u{1f600}"));
    }

    #[test]
    fn parse_errors_and_options() {
        assert!(Value::parse("{").is_err());
        assert!(Value::parse("[1,]").is_err());
        assert!(Value::parse("01").is_err());
        assert!(Value::parse("\"bad\\q\"").is_err());
        assert!(Value::parse("1 2").is_err());
        assert!(!Value::accept("[1,]", false));
        assert!(Value::accept("[1,2]", false));
        let commented = Value::parse_with(
            "[1, // two\n 2 /* three */]",
            ParseOptions { ignore_comments: true, allow_exceptions: true }).unwrap();
        assert_eq!(commented.size(), 2);
        let discarded = Value::parse_with(
            "nope",
            ParseOptions { ignore_comments: false, allow_exceptions: false }).unwrap();
        assert!(discarded.is_discarded());
        let err = Value::parse("[1, x]").unwrap_err();
        assert_eq!(err.id, 101);
        assert!(err.byte > 1);
    }

    #[test]
    fn pretty_and_ascii_dump() {
        let v = Value::parse(r#"{"a":[1,2]}"#).unwrap();
        assert_eq!(v.dump_pretty(2), "{\n  \"a\": [\n    1,\n    2\n  ]\n}");
        let u = Value::from("caf\u{e9} \u{1f600}");
        let ascii = u.dump_with(&DumpOptions { ensure_ascii: true, ..Default::default() });
        assert_eq!(ascii, "\"caf\\u00e9 \\ud83d\\ude00\"");
        assert_eq!(Value::parse(&ascii).unwrap(), u);
    }

    #[test]
    fn comparison_ordering() {
        assert_eq!(Value::from(1i64), Value::from(1.0f64));
        assert_eq!(Value::from(1u64), Value::from(1i64));
        assert!(Value::Null < Value::Bool(false));
        assert!(Value::Bool(true) < Value::from(0i64));
        assert!(Value::from(999i64) < Value::object());
        assert!(Value::array() < Value::from(""));
        let a = Value::parse(r#"{"x":1,"y":2}"#).unwrap();
        let b = Value::parse(r#"{"y":2,"x":1}"#).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn pointer_patch_diff_merge() {
        let doc = Value::parse(r#"{"a/b":{"~key":[10,20]},"arr":[1,2,3]}"#).unwrap();
        let ptr = JsonPointer::parse("/a~1b/~0key/1").unwrap();
        assert_eq!(doc.at_pointer(&ptr).unwrap(), &Value::from(20i64));
        assert!(doc.contains_pointer(&ptr));
        assert_eq!(ptr.to_string_escaped(), "/a~1b/~0key/1");

        let patch = Value::parse(
            r#"[{"op":"replace","path":"/arr/0","value":9},
                {"op":"add","path":"/arr/-","value":4},
                {"op":"test","path":"/arr/1","value":2},
                {"op":"copy","from":"/arr/2","path":"/copied"},
                {"op":"remove","path":"/a~1b"}]"#).unwrap();
        let out = doc.patch(&patch).unwrap();
        assert_eq!(out["arr"].dump(), "[9,2,3,4]");
        assert_eq!(out["copied"], Value::from(3i64));
        assert!(!out.contains("a/b"));

        let target = Value::parse(r#"{"arr":[9,2],"new":true}"#).unwrap();
        let d = doc.diff(&target);
        assert_eq!(doc.patch(&d).unwrap(), target);

        let mut merged = Value::parse(r#"{"a":{"b":1,"c":2},"d":3}"#).unwrap();
        merged.merge_patch(&Value::parse(r#"{"a":{"c":null,"e":4},"d":null}"#).unwrap());
        assert_eq!(merged, Value::parse(r#"{"a":{"b":1,"e":4}}"#).unwrap());
    }

    #[test]
    fn flatten_unflatten_and_meta() {
        let v = Value::parse(r#"{"a":[1,{"b":2}],"c":{}}"#).unwrap();
        let flat = v.flatten();
        assert_eq!(flat["/a/0"], Value::from(1i64));
        assert_eq!(flat["/a/1/b"], Value::from(2i64));
        assert_eq!(flat.unflatten().unwrap(), v);
        assert_eq!(Value::meta()["version"]["string"], Value::from("3.11.3"));
        let mut m = Value::Null;
        m["created"] = Value::from(7i64);
        assert_eq!(m.dump(), "{\"created\":7}");
        assert_eq!(m.value::<i64>("created", 0), 7);
        assert_eq!(m.value::<i64>("missing", 42), 42);
    }
}
