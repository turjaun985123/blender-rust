//! CPython utility declarations: parsing, packing, exceptions, flags.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.
//! Implementations live in the `.cc` companion.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/py_capi_utils.hh";
pub const ORIGINAL_LINES: u32 = 544;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// A Python value as modelled for the `O&` converters.
#[derive(Debug, Clone, PartialEq)]
pub enum PyValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    Seq(Vec<PyValue>),
    Set(Vec<PyValue>),
    Other(String),
}
impl PyValue {
    pub fn type_name(&self) -> &str {
        match self {
            PyValue::None => "NoneType",
            PyValue::Bool(_) => "bool",
            PyValue::Int(_) => "int",
            PyValue::Float(_) => "float",
            PyValue::Str(_) => "str",
            PyValue::Bytes(_) => "bytes",
            PyValue::Seq(_) => "tuple",
            PyValue::Set(_) => "set",
            PyValue::Other(t) => t,
        }
    }
    pub fn is_none(&self) -> bool { matches!(self, PyValue::None) }
}

/// `PyC_UnicodeAsBytesAndSize_Data`: initialize empty; the coerced bytes
/// must be released after use and `value` not accessed afterwards.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnicodeAsBytesData {
    pub value_coerce: Option<Vec<u8>>,
    pub value: Option<Vec<u8>>,
    pub value_len: isize,
}
impl UnicodeAsBytesData {
    pub fn new() -> Self { Self::default() }
    pub fn is_clear(&self) -> bool {
        self.value_coerce.is_none() && self.value.is_none()
            && self.value_len == 0
    }
}

/// `PyC_FlagSet`: one flag value and its identifier; tables are
/// null-identifier terminated upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagSetItem { pub value: i32, pub identifier: &'static str }

/// `PyC_TypeOrNone`: an `O!` converter that also accepts `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeOrNone {
    pub type_name: &'static str,
    pub value: Option<String>,
}
impl TypeOrNone {
    pub fn new(type_name: &'static str) -> Self {
        Self { type_name, value: None }
    }
    /// Returns 1 on success upstream, 0 with `TypeError` otherwise.
    /// `None` leaves the pointer null.
    pub fn parse(&mut self, value: Option<&str>) -> Result<(), String> {
        match value {
            None => { self.value = None; Ok(()) }
            Some(t) if t == self.type_name => {
                self.value = Some(t.to_string()); Ok(())
            }
            Some(t) => Err(format!("expected {:.200} or None, not {:.200}",
                                   self.type_name, t)),
        }
    }
}

/// `PyC_StringEnumItems` / `PyC_StringEnum`: string-enum table and the
/// value found by the `O&` converter (`-1` until set).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringEnumItem { pub value: i32, pub id: &'static str }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringEnum {
    pub items: &'static [StringEnumItem],
    pub value_found: i32,
}
impl StringEnum {
    pub fn new(items: &'static [StringEnumItem], default: i32) -> Self {
        Self { items, value_found: default }
    }
    pub fn parse(&mut self, value: &PyValue) -> Result<(), String> {
        let s = match value {
            PyValue::Str(s) => s,
            other => return Err(format!("expected a string, got {}",
                                        other.type_name())),
        };
        for item in self.items {
            if item.id == s { self.value_found = item.value; return Ok(()); }
        }
        self.value_found = -1;
        let ids: Vec<&str> = self.items.iter().map(|i| i.id).collect();
        Err(format!("expected a string in {ids:?}, got '{s}'"))
    }
    pub fn find_id_from_value(items: &[StringEnumItem], value: i32)
        -> Option<&'static str>
    {
        items.iter().find(|i| i.value == value).map(|i| i.id)
    }
}

/// Rectangle `((x1, y1), (x2, y2))` parsed into an `rcti`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }

/// Inline integer converters declared in the header.
pub fn long_as_i32(value: i64) -> i32 { value as i32 }
pub fn long_as_i64(value: i64) -> i64 { value }
/// Span pack helpers forward to the array packers.
pub fn tuple_pack_f32(values: &[f32]) -> Vec<f64> {
    values.iter().map(|v| *v as f64).collect()
}
pub fn tuple_pack_i32_from_bool(values: &[i32]) -> Vec<bool> {
    values.iter().map(|v| *v != 0).collect()
}
/// Declared function groups, for cross-checking the `.cc` companion.
pub const FUNCTION_GROUPS: &[&str] = &[
    "debug spit", "exception buffer", "array packing", "unicode bytes",
    "namespace", "flag set", "run string", "O& parsers",
    "integer conversion", "struct format", "dict keys",
    "owned memoryview",
];
#[cfg(test)]
mod tests { use super::*;
    const ITEMS: &[StringEnumItem] = &[
        StringEnumItem { value: 1, id: "BYTE" },
        StringEnumItem { value: 32, id: "FLOAT" },
    ];
    #[test] fn converters() {
        let mut e = StringEnum::new(ITEMS, -1);
        e.parse(&PyValue::Str("FLOAT".into())).unwrap();
        assert_eq!(e.value_found, 32);
        assert!(e.parse(&PyValue::Str("X".into())).is_err());
        assert_eq!(e.value_found, -1);
        assert_eq!(StringEnum::find_id_from_value(ITEMS, 1), Some("BYTE"));
        let mut t = TypeOrNone::new("GPUShader");
        assert!(t.parse(None).is_ok());
        assert!(t.parse(Some("int")).is_err());
        assert!(UnicodeAsBytesData::new().is_clear());
    }
}
