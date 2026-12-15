//! Typed constructors for IDProperties (custom properties): one
//! `create_*` per storable value kind, arrays included. Ownership is
//! plain `Box`/value ownership here instead of a deleter-guarded
//! unique pointer.
//!
//! Self-contained: the property representation is duplicated locally
//! (module wiring/dedupe is a later phase). Type/flag constants are
//! verified against DNA_ID_enums.h.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idprop_create.cc";
pub const ORIGINAL_LINES: usize = 178;
pub const STATUS: &str = "written";

/// `eIDPropertyType` values (DNA_ID_enums.h). Note the gaps: 3 and 4
/// are retired types.
pub mod idp_type {
    pub const STRING: i8 = 0;
    pub const INT: i8 = 1;
    pub const FLOAT: i8 = 2;
    pub const ARRAY: i8 = 5;
    pub const GROUP: i8 = 6;
    pub const ID: i8 = 7;
    pub const DOUBLE: i8 = 8;
    pub const IDPARRAY: i8 = 9;
    pub const BOOLEAN: i8 = 10;
}

/// `eIDPropertyFlag` bits used by constructors.
pub mod idp_flag {
    pub const OVERRIDABLE_LIBRARY: i16 = 1 << 0;
}

/// `ID_FLAG_EMBEDDED_DATA` guard for ID-valued properties is the
/// caller's concern in this model; see `create_id_checked`.
pub const MAX_IDPROP_NAME: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    String(String),
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    /// Opaque ID handle; `None` is a null ID pointer.
    Id(Option<u64>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    Group(Vec<IdProperty>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub flag: i16,
    pub value: IdPropertyValue,
}

impl IdProperty {
    fn new(name: &str, flag: i16, value: IdPropertyValue) -> Box<Self> {
        Box::new(Self { name: truncate_name(name), flag, value })
    }
    /// DNA type code; arrays report ARRAY with `subtype()` element type.
    pub fn type_code(&self) -> i8 {
        match &self.value {
            IdPropertyValue::String(_) => idp_type::STRING,
            IdPropertyValue::Int(_) => idp_type::INT,
            IdPropertyValue::Float(_) => idp_type::FLOAT,
            IdPropertyValue::Double(_) => idp_type::DOUBLE,
            IdPropertyValue::Bool(_) => idp_type::BOOLEAN,
            IdPropertyValue::Id(_) => idp_type::ID,
            IdPropertyValue::Group(_) => idp_type::GROUP,
            _ => idp_type::ARRAY,
        }
    }
    pub fn subtype(&self) -> i8 {
        match &self.value {
            IdPropertyValue::IntArray(_) => idp_type::INT,
            IdPropertyValue::FloatArray(_) => idp_type::FLOAT,
            IdPropertyValue::DoubleArray(_) => idp_type::DOUBLE,
            IdPropertyValue::BoolArray(_) => idp_type::BOOLEAN,
            _ => 0,
        }
    }
    /// Element count for arrays/groups, byte length for strings.
    pub fn len(&self) -> usize {
        match &self.value {
            IdPropertyValue::String(s) => s.len(),
            IdPropertyValue::IntArray(v) => v.len(),
            IdPropertyValue::FloatArray(v) => v.len(),
            IdPropertyValue::DoubleArray(v) => v.len(),
            IdPropertyValue::BoolArray(v) => v.len(),
            IdPropertyValue::Group(v) => v.len(),
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub fn truncate_name(name: &str) -> String {
    let mut end = name.len().min(MAX_IDPROP_NAME - 1);
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

pub fn create_int(name: &str, value: i32, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Int(value))
}
pub fn create_bool(name: &str, value: bool, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Bool(value))
}
pub fn create_float(name: &str, value: f32, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Float(value))
}
pub fn create_double(name: &str, value: f64, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Double(value))
}
pub fn create_string(name: &str, value: &str, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::String(value.to_string()))
}
pub fn create_id(name: &str, value: Option<u64>, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Id(value))
}
/// Embedded IDs must not be stored in IDProperties; returns `None`
/// instead of asserting when the caller flags the ID as embedded.
pub fn create_id_checked(
    name: &str,
    value: Option<u64>,
    is_embedded: bool,
    flag: i16,
) -> Option<Box<IdProperty>> {
    if value.is_some() && is_embedded {
        return None;
    }
    Some(create_id(name, value, flag))
}
pub fn create_group(name: &str, flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::Group(Vec::new()))
}

/// Element types storable in an IDProperty array, mirroring the
/// upstream template's restricted primitive set.
pub trait ArrayElement: Copy {
    fn subtype() -> i8;
    fn into_value(values: Vec<Self>) -> IdPropertyValue;
}
impl ArrayElement for i32 {
    fn subtype() -> i8 {
        idp_type::INT
    }
    fn into_value(values: Vec<Self>) -> IdPropertyValue {
        IdPropertyValue::IntArray(values)
    }
}
impl ArrayElement for f32 {
    fn subtype() -> i8 {
        idp_type::FLOAT
    }
    fn into_value(values: Vec<Self>) -> IdPropertyValue {
        IdPropertyValue::FloatArray(values)
    }
}
impl ArrayElement for f64 {
    fn subtype() -> i8 {
        idp_type::DOUBLE
    }
    fn into_value(values: Vec<Self>) -> IdPropertyValue {
        IdPropertyValue::DoubleArray(values)
    }
}

/// Generic array constructor. Upstream asserts a non-empty span;
/// empty input still produces a valid empty array here rather than
/// aborting, which callers can check with `is_empty()`.
pub fn create_array<T: ArrayElement>(name: &str, values: &[T], flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, T::into_value(values.to_vec()))
}

pub fn create_int_array(name: &str, values: &[i32], flag: i16) -> Box<IdProperty> {
    create_array(name, values, flag)
}
pub fn create_float_array(name: &str, values: &[f32], flag: i16) -> Box<IdProperty> {
    create_array(name, values, flag)
}
pub fn create_double_array(name: &str, values: &[f64], flag: i16) -> Box<IdProperty> {
    create_array(name, values, flag)
}
/// Bool arrays are stored as bytes upstream; values normalise to
/// plain bools here.
pub fn create_bool_array(name: &str, values: &[bool], flag: i16) -> Box<IdProperty> {
    IdProperty::new(name, flag, IdPropertyValue::BoolArray(values.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_constructors_and_type_codes() {
        assert_eq!(create_int("a", 3, 0).type_code(), idp_type::INT);
        assert_eq!(create_bool("a", true, 0).type_code(), idp_type::BOOLEAN);
        assert_eq!(create_float("a", 1.5, 0).type_code(), idp_type::FLOAT);
        assert_eq!(create_double("a", 1.5, 0).type_code(), idp_type::DOUBLE);
        assert_eq!(create_string("a", "x", 0).type_code(), idp_type::STRING);
        assert_eq!(create_id("a", None, 0).type_code(), idp_type::ID);
        assert_eq!(create_group("a", 0).type_code(), idp_type::GROUP);
        let p = create_int("flagged", 1, idp_flag::OVERRIDABLE_LIBRARY);
        assert_eq!(p.flag, 1);
    }

    #[test]
    fn array_constructors_copy_values() {
        let ints = create_int_array("v", &[1, 2, 3], 0);
        assert_eq!(ints.type_code(), idp_type::ARRAY);
        assert_eq!(ints.subtype(), idp_type::INT);
        assert_eq!(ints.len(), 3);
        assert_eq!(create_float_array("v", &[0.5], 0).subtype(), idp_type::FLOAT);
        assert_eq!(create_double_array("v", &[0.5], 0).subtype(), idp_type::DOUBLE);
        let bools = create_bool_array("v", &[true, false], 0);
        assert_eq!(bools.subtype(), idp_type::BOOLEAN);
        assert_eq!(bools.value, IdPropertyValue::BoolArray(vec![true, false]));
        assert!(create_int_array("v", &[], 0).is_empty());
    }

    #[test]
    fn name_truncation_and_embedded_guard() {
        let long = "n".repeat(100);
        assert_eq!(create_int(&long, 0, 0).name.len(), MAX_IDPROP_NAME - 1);
        assert!(create_id_checked("a", Some(5), true, 0).is_none());
        assert!(create_id_checked("a", Some(5), false, 0).is_some());
        assert!(create_id_checked("a", None, true, 0).is_some());
    }
}
