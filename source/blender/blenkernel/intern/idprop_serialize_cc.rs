//! Rust conversion of `idprop_serialize.cc`: IDProperty <-> generic
//! serialize `Value` tree (the shape JSON asset metadata uses).
//! Self-contained: property model and value tree duplicated locally.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idprop_serialize.cc";
pub const ORIGINAL_LINES: u32 = 935;
pub const STATUS: &str = "written";

// eIDPropertyType values (DNA_ID_enums.h).
pub const IDP_STRING: i8 = 0;
pub const IDP_INT: i8 = 1;
pub const IDP_FLOAT: i8 = 2;
pub const IDP_ARRAY: i8 = 5;
pub const IDP_GROUP: i8 = 6;
pub const IDP_ID: i8 = 7;
pub const IDP_DOUBLE: i8 = 8;
pub const IDP_IDPARRAY: i8 = 9;
pub const IDP_BOOLEAN: i8 = 10;

pub const IDP_KEY_NAME: &str = "name";
pub const IDP_KEY_TYPE: &str = "type";
pub const IDP_KEY_SUBTYPE: &str = "subtype";
/// Legacy spelling still accepted on read.
pub const IDP_KEY_ITEMTYPE: &str = "itemtype";
pub const IDP_KEY_VALUE: &str = "value";

/// Generic serialize value (blender::io::serialize::Value subset used here).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String),
    Bool(bool),
    Int(i32),
    Double(f64),
    Array(Vec<Value>),
    /// Insertion-ordered dictionary.
    Dictionary(Vec<(String, Value)>),
}

impl Value {
    pub fn dict_get<'a>(&'a self, key: &str) -> Option<&'a Value> {
        match self {
            Value::Dictionary(entries) => {
                entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
            }
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropValue {
    Str(String),
    /// Byte-subtype string; serialized as a C string (stops at first NUL).
    Bytes(Vec<u8>),
    Bool(bool),
    Int(i32),
    Float(f32),
    Double(f64),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    /// Array of group properties (serialize-only upstream).
    GroupArray(Vec<IdProperty>),
    Group(Vec<IdProperty>),
    /// Types with no serializer (ID, IDPArray, struct types, ...).
    Unsupported(i8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropValue,
}

impl IdProperty {
    pub fn new(name: &str, value: IdPropValue) -> Self {
        Self { name: name.to_string(), value }
    }
    pub fn type_code(&self) -> i8 {
        match &self.value {
            IdPropValue::Str(_) | IdPropValue::Bytes(_) => IDP_STRING,
            IdPropValue::Bool(_) => IDP_BOOLEAN,
            IdPropValue::Int(_) => IDP_INT,
            IdPropValue::Float(_) => IDP_FLOAT,
            IdPropValue::Double(_) => IDP_DOUBLE,
            IdPropValue::IntArray(_)
            | IdPropValue::FloatArray(_)
            | IdPropValue::DoubleArray(_)
            | IdPropValue::BoolArray(_)
            | IdPropValue::GroupArray(_) => IDP_ARRAY,
            IdPropValue::Group(_) => IDP_GROUP,
            IdPropValue::Unsupported(code) => *code,
        }
    }
}

/// One serializer per supported type, plus the unknown sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serializer {
    Str,
    Bool,
    Int,
    Float,
    Double,
    Array,
    Group,
    Unknown,
}

impl Serializer {
    pub fn type_name(self) -> &'static str {
        match self {
            Serializer::Str => "IDP_STRING",
            Serializer::Bool => "IDP_BOOL",
            Serializer::Int => "IDP_INT",
            Serializer::Float => "IDP_FLOAT",
            Serializer::Double => "IDP_DOUBLE",
            Serializer::Array => "IDP_ARRAY",
            Serializer::Group => "IDP_GROUP",
            Serializer::Unknown => "IDP_UNKNOWN",
        }
    }
    pub fn property_type(self) -> Option<i8> {
        match self {
            Serializer::Str => Some(IDP_STRING),
            Serializer::Bool => Some(IDP_BOOLEAN),
            Serializer::Int => Some(IDP_INT),
            Serializer::Float => Some(IDP_FLOAT),
            Serializer::Double => Some(IDP_DOUBLE),
            Serializer::Array => Some(IDP_ARRAY),
            Serializer::Group => Some(IDP_GROUP),
            Serializer::Unknown => None,
        }
    }
    pub fn supports_serializing(self) -> bool {
        self != Serializer::Unknown
    }
}

pub fn serializer_for_type(property_type: i8) -> Serializer {
    match property_type {
        IDP_STRING => Serializer::Str,
        IDP_BOOLEAN => Serializer::Bool,
        IDP_INT => Serializer::Int,
        IDP_FLOAT => Serializer::Float,
        IDP_DOUBLE => Serializer::Double,
        IDP_ARRAY => Serializer::Array,
        IDP_GROUP => Serializer::Group,
        _ => Serializer::Unknown,
    }
}

pub fn serializer_for_name(typename: &str) -> Serializer {
    match typename {
        "IDP_STRING" => Serializer::Str,
        "IDP_BOOL" => Serializer::Bool,
        "IDP_INT" => Serializer::Int,
        "IDP_FLOAT" => Serializer::Float,
        "IDP_DOUBLE" => Serializer::Double,
        "IDP_ARRAY" => Serializer::Array,
        "IDP_GROUP" => Serializer::Group,
        _ => Serializer::Unknown,
    }
}

fn base_dictionary(prop: &IdProperty, serializer: Serializer) -> Vec<(String, Value)> {
    vec![
        (IDP_KEY_NAME.to_string(), Value::Str(prop.name.clone())),
        (IDP_KEY_TYPE.to_string(), Value::Str(serializer.type_name().to_string())),
    ]
}

/// `idprop_to_dictionary` dispatch. `None` for unsupported types.
pub fn idprop_to_dictionary(prop: &IdProperty) -> Option<Value> {
    let serializer = serializer_for_type(prop.type_code());
    if !serializer.supports_serializing() {
        return None;
    }
    let mut dict = base_dictionary(prop, serializer);
    match &prop.value {
        IdPropValue::Str(s) => dict.push((IDP_KEY_VALUE.into(), Value::Str(s.clone()))),
        IdPropValue::Bytes(b) => {
            let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Str(String::from_utf8_lossy(&b[..end]).into_owned()),
            ));
        }
        IdPropValue::Bool(v) => dict.push((IDP_KEY_VALUE.into(), Value::Bool(*v))),
        IdPropValue::Int(v) => dict.push((IDP_KEY_VALUE.into(), Value::Int(*v))),
        IdPropValue::Float(v) => {
            dict.push((IDP_KEY_VALUE.into(), Value::Double(*v as f64)))
        }
        IdPropValue::Double(v) => dict.push((IDP_KEY_VALUE.into(), Value::Double(*v))),
        IdPropValue::IntArray(a) => {
            dict.push((IDP_KEY_SUBTYPE.into(), Value::Str("IDP_INT".into())));
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(a.iter().map(|v| Value::Int(*v)).collect()),
            ));
        }
        IdPropValue::FloatArray(a) => {
            dict.push((IDP_KEY_SUBTYPE.into(), Value::Str("IDP_FLOAT".into())));
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(a.iter().map(|v| Value::Double(*v as f64)).collect()),
            ));
        }
        IdPropValue::DoubleArray(a) => {
            dict.push((IDP_KEY_SUBTYPE.into(), Value::Str("IDP_DOUBLE".into())));
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(a.iter().map(|v| Value::Double(*v)).collect()),
            ));
        }
        IdPropValue::BoolArray(a) => {
            dict.push((IDP_KEY_SUBTYPE.into(), Value::Str("IDP_BOOL".into())));
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(a.iter().map(|v| Value::Bool(*v)).collect()),
            ));
        }
        IdPropValue::GroupArray(groups) => {
            dict.push((IDP_KEY_SUBTYPE.into(), Value::Str("IDP_GROUP".into())));
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(groups.iter().filter_map(idprop_to_dictionary).collect()),
            ));
        }
        IdPropValue::Group(children) => {
            dict.push((
                IDP_KEY_VALUE.into(),
                Value::Array(children.iter().filter_map(idprop_to_dictionary).collect()),
            ));
        }
        IdPropValue::Unsupported(_) => return None,
    }
    Some(Value::Dictionary(dict))
}

/// `convert_to_serialize_values`: linked-list of properties -> array of
/// dictionaries, skipping unsupported types.
pub fn convert_to_serialize_values(properties: &[IdProperty]) -> Value {
    Value::Array(properties.iter().filter_map(idprop_to_dictionary).collect())
}

/// Typed accessors over one dictionary entry (`DictionaryEntryParser`).
pub struct DictionaryEntryParser<'a> {
    dict: &'a Value,
}

impl<'a> DictionaryEntryParser<'a> {
    pub fn new(dict: &'a Value) -> Self {
        Self { dict }
    }
    fn type_from_key(&self, key: &str) -> Option<i8> {
        let name = self.dict.dict_get(key)?.as_str()?;
        serializer_for_name(name).property_type()
    }
    pub fn get_type(&self) -> Option<i8> {
        self.type_from_key(IDP_KEY_TYPE)
    }
    pub fn get_subtype(&self) -> Option<i8> {
        self.type_from_key(IDP_KEY_SUBTYPE)
            .or_else(|| self.type_from_key(IDP_KEY_ITEMTYPE))
    }
    pub fn get_name(&self) -> Option<&'a str> {
        self.dict.dict_get(IDP_KEY_NAME)?.as_str()
    }
    fn value(&self) -> Option<&'a Value> {
        self.dict.dict_get(IDP_KEY_VALUE)
    }
    pub fn get_string_value(&self) -> Option<&'a str> {
        self.value()?.as_str()
    }
    pub fn get_bool_value(&self) -> Option<bool> {
        match self.value()? {
            Value::Bool(v) => Some(*v),
            _ => None,
        }
    }
    pub fn get_int_value(&self) -> Option<i32> {
        match self.value()? {
            Value::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn get_double_value(&self) -> Option<f64> {
        match self.value()? {
            Value::Double(v) => Some(*v),
            _ => None,
        }
    }
    pub fn get_float_value(&self) -> Option<f32> {
        self.get_double_value().map(|v| v as f32)
    }
    pub fn get_array_value(&self) -> Option<&'a [Value]> {
        match self.value()? {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }
    /// Homogeneous primitive array; any element of the wrong kind fails.
    fn get_array_primitive<T>(
        &self,
        extract: impl Fn(&Value) -> Option<T>,
    ) -> Option<Vec<T>> {
        self.get_array_value()?.iter().map(extract).collect()
    }
    pub fn get_array_int_value(&self) -> Option<Vec<i32>> {
        self.get_array_primitive(|v| match v {
            Value::Int(x) => Some(*x),
            _ => None,
        })
    }
    pub fn get_array_float_value(&self) -> Option<Vec<f32>> {
        self.get_array_primitive(|v| match v {
            Value::Double(x) => Some(*x as f32),
            _ => None,
        })
    }
    pub fn get_array_double_value(&self) -> Option<Vec<f64>> {
        self.get_array_primitive(|v| match v {
            Value::Double(x) => Some(*x),
            _ => None,
        })
    }
    pub fn get_array_bool_value(&self) -> Option<Vec<bool>> {
        self.get_array_primitive(|v| match v {
            Value::Bool(x) => Some(*x),
            _ => None,
        })
    }
}

/// `entry_to_idprop` dispatch for one dictionary.
pub fn idprop_from_dictionary(dict: &Value) -> Option<IdProperty> {
    let parser = DictionaryEntryParser::new(dict);
    let property_type = parser.get_type()?;
    let name = parser.get_name()?.to_string();
    let value = match property_type {
        IDP_STRING => IdPropValue::Str(parser.get_string_value()?.to_string()),
        IDP_BOOLEAN => IdPropValue::Bool(parser.get_bool_value()?),
        IDP_INT => IdPropValue::Int(parser.get_int_value()?),
        IDP_FLOAT => IdPropValue::Float(parser.get_float_value()?),
        IDP_DOUBLE => IdPropValue::Double(parser.get_double_value()?),
        IDP_ARRAY => match parser.get_subtype()? {
            IDP_INT => IdPropValue::IntArray(parser.get_array_int_value()?),
            IDP_FLOAT => IdPropValue::FloatArray(parser.get_array_float_value()?),
            IDP_DOUBLE => IdPropValue::DoubleArray(parser.get_array_double_value()?),
            IDP_BOOLEAN => IdPropValue::BoolArray(parser.get_array_bool_value()?),
            // Group arrays serialize but do not deserialize upstream.
            _ => return None,
        },
        IDP_GROUP => {
            let mut children: Vec<IdProperty> = Vec::new();
            for element in parser.get_array_value()? {
                if !matches!(element, Value::Dictionary(_)) {
                    continue;
                }
                if let Some(child) = idprop_from_dictionary(element) {
                    // Duplicate names are rejected by the group.
                    if !children.iter().any(|c| c.name == child.name) {
                        children.push(child);
                    }
                }
            }
            IdPropValue::Group(children)
        }
        _ => return None,
    };
    Some(IdProperty { name, value })
}

/// `convert_from_serialize_value`: top level must be an array; non-dict
/// and unparsable elements are skipped, order preserved.
pub fn convert_from_serialize_value(value: &Value) -> Option<Vec<IdProperty>> {
    let elements = match value {
        Value::Array(a) => a,
        _ => return None,
    };
    let props: Vec<IdProperty> = elements
        .iter()
        .filter(|e| matches!(e, Value::Dictionary(_)))
        .filter_map(idprop_from_dictionary)
        .collect();
    if props.is_empty() {
        None
    } else {
        Some(props)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str, v: IdPropValue) -> IdProperty {
        IdProperty::new(name, v)
    }

    #[test]
    fn scalar_roundtrip() {
        let props = vec![
            p("s", IdPropValue::Str("hello".into())),
            p("b", IdPropValue::Bool(true)),
            p("i", IdPropValue::Int(42)),
            p("f", IdPropValue::Float(0.25)),
            p("d", IdPropValue::Double(0.125)),
        ];
        let value = convert_to_serialize_values(&props);
        assert_eq!(convert_from_serialize_value(&value), Some(props));
    }

    #[test]
    fn dictionary_shape() {
        let value = convert_to_serialize_values(&[p("mykey", IdPropValue::Int(0))]);
        let Value::Array(items) = &value else { panic!("array") };
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].dict_get("name"), Some(&Value::Str("mykey".into())));
        assert_eq!(items[0].dict_get("type"), Some(&Value::Str("IDP_INT".into())));
        assert_eq!(items[0].dict_get("value"), Some(&Value::Int(0)));
    }

    #[test]
    fn arrays_and_group_roundtrip() {
        let props = vec![
            p("ints", IdPropValue::IntArray(vec![-1, 0, 1])),
            p("floats", IdPropValue::FloatArray(vec![0.5, -0.5])),
            p("bools", IdPropValue::BoolArray(vec![true, false])),
            p(
                "group",
                IdPropValue::Group(vec![p("dims", IdPropValue::FloatArray(vec![2.0; 3]))]),
            ),
        ];
        let value = convert_to_serialize_values(&props);
        assert_eq!(convert_from_serialize_value(&value), Some(props));
    }

    #[test]
    fn unsupported_skipped() {
        let props = vec![
            p("id", IdPropValue::Unsupported(IDP_ID)),
            p("ok", IdPropValue::Int(1)),
        ];
        let Value::Array(items) = convert_to_serialize_values(&props) else { panic!() };
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn invalid_inputs() {
        // Top level not an array.
        assert_eq!(convert_from_serialize_value(&Value::Int(1)), None);
        // Mixed-type int array fails the whole property.
        let mixed = Value::Array(vec![Value::Dictionary(vec![
            ("name".into(), Value::Str("a".into())),
            ("type".into(), Value::Str("IDP_ARRAY".into())),
            ("subtype".into(), Value::Str("IDP_INT".into())),
            ("value".into(), Value::Array(vec![Value::Int(42), Value::Double(24.0)])),
        ])]);
        assert_eq!(convert_from_serialize_value(&mixed), None);
        // Unknown type name.
        let unknown = Value::Array(vec![Value::Dictionary(vec![
            ("name".into(), Value::Str("a".into())),
            ("type".into(), Value::Str("IDP_NOPE".into())),
            ("value".into(), Value::Int(1)),
        ])]);
        assert_eq!(convert_from_serialize_value(&unknown), None);
    }

    #[test]
    fn legacy_itemtype_key() {
        let value = Value::Array(vec![Value::Dictionary(vec![
            ("name".into(), Value::Str("a".into())),
            ("type".into(), Value::Str("IDP_ARRAY".into())),
            ("itemtype".into(), Value::Str("IDP_FLOAT".into())),
            ("value".into(), Value::Array(vec![Value::Double(1.5)])),
        ])]);
        assert_eq!(
            convert_from_serialize_value(&value),
            Some(vec![p("a", IdPropValue::FloatArray(vec![1.5]))])
        );
    }

    #[test]
    fn group_duplicate_names_dropped() {
        let group = p(
            "g",
            IdPropValue::Group(vec![
                p("a", IdPropValue::Int(1)),
                p("a", IdPropValue::Int(2)),
            ]),
        );
        let back = convert_from_serialize_value(&convert_to_serialize_values(&[group]))
            .unwrap();
        assert_eq!(
            back,
            vec![p("g", IdPropValue::Group(vec![p("a", IdPropValue::Int(1))]))]
        );
    }
}
