//! Rust conversion of `idprop_serialize_test.cc`: upstream gtest cases
//! ported as Rust tests over a self-contained serialize value tree, a
//! minimal JSON reader/writer, and the IDProperty conversion logic.

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/idprop_serialize_test.cc";
pub const ORIGINAL_LINES: u32 = 455;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String),
    Bool(bool),
    Int(i32),
    Double(f64),
    Array(Vec<Value>),
    Dictionary(Vec<(String, Value)>),
}

impl Value {
    pub fn dict_get<'a>(&'a self, key: &str) -> Option<&'a Value> {
        match self {
            Value::Dictionary(e) => e.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn dict_len(&self) -> usize {
        match self {
            Value::Dictionary(e) => e.len(),
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    Str(String),
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    Group(Vec<IdProperty>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: PropValue,
}

impl IdProperty {
    fn new(name: &str, value: PropValue) -> Self {
        Self { name: name.into(), value }
    }
    fn type_name(&self) -> &'static str {
        match self.value {
            PropValue::Str(_) => "IDP_STRING",
            PropValue::Int(_) => "IDP_INT",
            PropValue::Float(_) => "IDP_FLOAT",
            PropValue::Double(_) => "IDP_DOUBLE",
            PropValue::Bool(_) => "IDP_BOOL",
            PropValue::IntArray(_)
            | PropValue::FloatArray(_)
            | PropValue::DoubleArray(_)
            | PropValue::BoolArray(_) => "IDP_ARRAY",
            PropValue::Group(_) => "IDP_GROUP",
        }
    }
}

fn prop_to_dict(prop: &IdProperty) -> Value {
    let mut dict = vec![
        ("name".to_string(), Value::Str(prop.name.clone())),
        ("type".to_string(), Value::Str(prop.type_name().into())),
    ];
    match &prop.value {
        PropValue::Str(s) => dict.push(("value".into(), Value::Str(s.clone()))),
        PropValue::Int(v) => dict.push(("value".into(), Value::Int(*v))),
        PropValue::Float(v) => dict.push(("value".into(), Value::Double(*v as f64))),
        PropValue::Double(v) => dict.push(("value".into(), Value::Double(*v))),
        PropValue::Bool(v) => dict.push(("value".into(), Value::Bool(*v))),
        PropValue::IntArray(a) => {
            dict.push(("subtype".into(), Value::Str("IDP_INT".into())));
            dict.push(("value".into(), Value::Array(a.iter().map(|v| Value::Int(*v)).collect())));
        }
        PropValue::FloatArray(a) => {
            dict.push(("subtype".into(), Value::Str("IDP_FLOAT".into())));
            dict.push((
                "value".into(),
                Value::Array(a.iter().map(|v| Value::Double(*v as f64)).collect()),
            ));
        }
        PropValue::DoubleArray(a) => {
            dict.push(("subtype".into(), Value::Str("IDP_DOUBLE".into())));
            dict.push((
                "value".into(),
                Value::Array(a.iter().map(|v| Value::Double(*v)).collect()),
            ));
        }
        PropValue::BoolArray(a) => {
            dict.push(("subtype".into(), Value::Str("IDP_BOOL".into())));
            dict.push((
                "value".into(),
                Value::Array(a.iter().map(|v| Value::Bool(*v)).collect()),
            ));
        }
        PropValue::Group(children) => {
            dict.push((
                "value".into(),
                Value::Array(children.iter().map(prop_to_dict).collect()),
            ));
        }
    }
    Value::Dictionary(dict)
}

pub fn convert_to_serialize_values(props: &[IdProperty]) -> Value {
    Value::Array(props.iter().map(prop_to_dict).collect())
}

fn dict_to_prop(dict: &Value) -> Option<IdProperty> {
    let name = match dict.dict_get("name")? {
        Value::Str(s) => s.clone(),
        _ => return None,
    };
    let type_name = match dict.dict_get("type")? {
        Value::Str(s) => s.as_str(),
        _ => return None,
    };
    let value = dict.dict_get("value")?;
    let prop_value = match (type_name, value) {
        ("IDP_STRING", Value::Str(s)) => PropValue::Str(s.clone()),
        ("IDP_INT", Value::Int(v)) => PropValue::Int(*v),
        ("IDP_FLOAT", Value::Double(v)) => PropValue::Float(*v as f32),
        ("IDP_DOUBLE", Value::Double(v)) => PropValue::Double(*v),
        ("IDP_BOOL", Value::Bool(v)) => PropValue::Bool(*v),
        ("IDP_ARRAY", Value::Array(items)) => {
            let subtype = match dict.dict_get("subtype").or_else(|| dict.dict_get("itemtype"))? {
                Value::Str(s) => s.as_str(),
                _ => return None,
            };
            match subtype {
                "IDP_INT" => PropValue::IntArray(
                    items
                        .iter()
                        .map(|v| match v {
                            Value::Int(x) => Some(*x),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
                "IDP_FLOAT" => PropValue::FloatArray(
                    items
                        .iter()
                        .map(|v| match v {
                            Value::Double(x) => Some(*x as f32),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
                "IDP_DOUBLE" => PropValue::DoubleArray(
                    items
                        .iter()
                        .map(|v| match v {
                            Value::Double(x) => Some(*x),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
                "IDP_BOOL" => PropValue::BoolArray(
                    items
                        .iter()
                        .map(|v| match v {
                            Value::Bool(x) => Some(*x),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
                _ => return None,
            }
        }
        ("IDP_GROUP", Value::Array(items)) => {
            let mut children: Vec<IdProperty> = Vec::new();
            for item in items {
                if let Some(child) = dict_to_prop(item) {
                    if !children.iter().any(|c| c.name == child.name) {
                        children.push(child);
                    }
                }
            }
            PropValue::Group(children)
        }
        _ => return None,
    };
    Some(IdProperty { name, value: prop_value })
}

pub fn convert_from_serialize_value(value: &Value) -> Option<Vec<IdProperty>> {
    let Value::Array(items) = value else { return None };
    let props: Vec<IdProperty> = items
        .iter()
        .filter(|i| matches!(i, Value::Dictionary(_)))
        .filter_map(dict_to_prop)
        .collect();
    if props.is_empty() {
        None
    } else {
        Some(props)
    }
}

/// Minimal JSON reader: objects, arrays, strings, numbers (int when no
/// fraction/exponent), booleans, null (mapped to an empty string slot is
/// avoided — null is rejected, matching the exercised inputs).
pub fn parse_json(input: &str) -> Option<Value> {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    let value = parse_value(bytes, &mut pos)?;
    skip_ws(bytes, &mut pos);
    if pos == bytes.len() {
        Some(value)
    } else {
        None
    }
}

fn skip_ws(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

fn parse_value(b: &[u8], pos: &mut usize) -> Option<Value> {
    skip_ws(b, pos);
    match *b.get(*pos)? {
        b'{' => {
            *pos += 1;
            let mut entries = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&b'}') {
                *pos += 1;
                return Some(Value::Dictionary(entries));
            }
            loop {
                let key = match parse_value(b, pos)? {
                    Value::Str(s) => s,
                    _ => return None,
                };
                skip_ws(b, pos);
                if b.get(*pos) != Some(&b':') {
                    return None;
                }
                *pos += 1;
                let value = parse_value(b, pos)?;
                entries.push((key, value));
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b'}') => {
                        *pos += 1;
                        return Some(Value::Dictionary(entries));
                    }
                    _ => return None,
                }
            }
        }
        b'[' => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&b']') {
                *pos += 1;
                return Some(Value::Array(items));
            }
            loop {
                items.push(parse_value(b, pos)?);
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b']') => {
                        *pos += 1;
                        return Some(Value::Array(items));
                    }
                    _ => return None,
                }
            }
        }
        b'"' => parse_string(b, pos).map(Value::Str),
        b't' => expect_lit(b, pos, "true").map(|_| Value::Bool(true)),
        b'f' => expect_lit(b, pos, "false").map(|_| Value::Bool(false)),
        _ => parse_number(b, pos),
    }
}

fn expect_lit(b: &[u8], pos: &mut usize, lit: &str) -> Option<()> {
    if b[*pos..].starts_with(lit.as_bytes()) {
        *pos += lit.len();
        Some(())
    } else {
        None
    }
}

fn parse_string(b: &[u8], pos: &mut usize) -> Option<String> {
    if b.get(*pos) != Some(&b'"') {
        return None;
    }
    *pos += 1;
    let mut out = String::new();
    loop {
        let c = *b.get(*pos)?;
        *pos += 1;
        match c {
            b'"' => return Some(out),
            b'\\' => {
                let esc = *b.get(*pos)?;
                *pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    b'r' => out.push('\r'),
                    b'b' => out.push('\u{8}'),
                    b'f' => out.push('\u{c}'),
                    b'u' => {
                        let hex = std::str::from_utf8(b.get(*pos..*pos + 4)?).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        *pos += 4;
                        out.push(char::from_u32(code)?);
                    }
                    _ => return None,
                }
            }
            _ => {
                // Reassemble UTF-8: collect the full sequence.
                let start = *pos - 1;
                let mut end = *pos;
                while end < b.len() && (b[end] & 0xC0) == 0x80 {
                    end += 1;
                }
                out.push_str(std::str::from_utf8(&b[start..end]).ok()?);
                *pos = end;
            }
        }
    }
}

fn parse_number(b: &[u8], pos: &mut usize) -> Option<Value> {
    let start = *pos;
    while *pos < b.len()
        && matches!(b[*pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
    {
        *pos += 1;
    }
    let text = std::str::from_utf8(&b[start..*pos]).ok()?;
    if text.contains(['.', 'e', 'E']) {
        text.parse::<f64>().ok().map(Value::Double)
    } else {
        text.parse::<i32>().ok().map(Value::Int)
    }
}

/// Compact JSON writer; doubles use Rust's shortest round-trip form,
/// with `.0` kept for integral values (as the upstream formatter does
/// for the exercised round-trip input).
pub fn to_json(value: &Value) -> String {
    let mut out = String::new();
    write_json(value, &mut out);
    out
}

fn write_json(value: &Value, out: &mut String) {
    match value {
        Value::Str(s) => {
            out.push('"');
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\t' => out.push_str("\\t"),
                    '\r' => out.push_str("\\r"),
                    c if (c as u32) < 0x20 => {
                        out.push_str(&format!("\\u{:04x}", c as u32))
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Value::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
        Value::Int(v) => out.push_str(&v.to_string()),
        Value::Double(v) => {
            let s = format!("{}", v);
            out.push_str(&s);
            if !s.contains(['.', 'e', 'E']) && v.is_finite() {
                out.push_str(".0");
            }
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Value::Dictionary(entries) => {
            out.push('{');
            for (i, (k, v)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(&Value::Str(k.clone()), out);
                out.push(':');
                write_json(v, out);
            }
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_container(value: &Value) -> &Value {
        let Value::Array(items) = value else { panic!("expected array") };
        assert_eq!(items.len(), 1);
        assert!(matches!(items[0], Value::Dictionary(_)));
        &items[0]
    }

    fn check_attr(dict: &Value, key: &str, expected: &Value) {
        assert_eq!(dict.dict_get(key), Some(expected), "key {key}");
    }

    #[test]
    fn convert_string_to_value() {
        let value = convert_to_serialize_values(&[IdProperty::new(
            "mykey",
            PropValue::Str("mycontent".into()),
        )]);
        let dict = check_container(&value);
        assert_eq!(dict.dict_len(), 3);
        check_attr(dict, "name", &Value::Str("mykey".into()));
        check_attr(dict, "type", &Value::Str("IDP_STRING".into()));
        check_attr(dict, "value", &Value::Str("mycontent".into()));
    }

    #[test]
    fn convert_int_to_value() {
        let value =
            convert_to_serialize_values(&[IdProperty::new("mykey", PropValue::Int(0))]);
        let dict = check_container(&value);
        assert_eq!(dict.dict_len(), 3);
        check_attr(dict, "type", &Value::Str("IDP_INT".into()));
        check_attr(dict, "value", &Value::Int(0));
    }

    #[test]
    fn convert_float_and_double_to_value() {
        let value = convert_to_serialize_values(&[IdProperty::new(
            "mykey",
            PropValue::Float(0.2),
        )]);
        let dict = check_container(&value);
        check_attr(dict, "type", &Value::Str("IDP_FLOAT".into()));
        check_attr(dict, "value", &Value::Double(0.2f32 as f64));

        let value = convert_to_serialize_values(&[IdProperty::new(
            "mykey",
            PropValue::Double(0.2),
        )]);
        let dict = check_container(&value);
        check_attr(dict, "type", &Value::Str("IDP_DOUBLE".into()));
        check_attr(dict, "value", &Value::Double(0.2));
    }

    #[test]
    fn convert_arrays_to_value() {
        let cases: Vec<(IdProperty, Vec<Value>)> = vec![
            (
                IdProperty::new(
                    "my_integer_array",
                    PropValue::IntArray(vec![-16, -8, -4, -2, -1, 0, 1, 2, 4, 8, 16]),
                ),
                vec![-16, -8, -4, -2, -1, 0, 1, 2, 4, 8, 16]
                    .into_iter()
                    .map(Value::Int)
                    .collect(),
            ),
            (
                IdProperty::new(
                    "my_bool_array",
                    PropValue::BoolArray(vec![true, true, false, true, false, false, true]),
                ),
                vec![true, true, false, true, false, false, true]
                    .into_iter()
                    .map(Value::Bool)
                    .collect(),
            ),
        ];
        for (prop, expected) in cases {
            let value = convert_to_serialize_values(&[prop]);
            let dict = check_container(&value);
            assert_eq!(dict.dict_len(), 4);
            check_attr(dict, "type", &Value::Str("IDP_ARRAY".into()));
            check_attr(dict, "value", &Value::Array(expected));
        }
        // Float/double arrays store doubles.
        let value = convert_to_serialize_values(&[IdProperty::new(
            "my_float_array",
            PropValue::FloatArray(vec![-16.8, 0.0, 16.8]),
        )]);
        let dict = check_container(&value);
        check_attr(
            dict,
            "value",
            &Value::Array(vec![
                Value::Double(-16.8f32 as f64),
                Value::Double(0.0),
                Value::Double(16.8f32 as f64),
            ]),
        );
    }

    fn from_json(input: &str) -> Option<Vec<IdProperty>> {
        convert_from_serialize_value(&parse_json(input)?)
    }

    #[test]
    fn convert_scalars_from_value() {
        assert_eq!(
            from_json(r#"[{"name":"MyStringName","type":"IDP_STRING","value":"MyString"}]"#),
            Some(vec![IdProperty::new("MyStringName", PropValue::Str("MyString".into()))])
        );
        assert_eq!(
            from_json(r#"[{"name":"MyIntegerName","type":"IDP_INT","value":42}]"#),
            Some(vec![IdProperty::new("MyIntegerName", PropValue::Int(42))])
        );
        assert_eq!(
            from_json(r#"[{"name":"MyFloatName","type":"IDP_FLOAT","value":42.24}]"#),
            Some(vec![IdProperty::new("MyFloatName", PropValue::Float(42.24))])
        );
        assert_eq!(
            from_json(r#"[{"name":"MyDoubleName","type":"IDP_DOUBLE","value":42.24}]"#),
            Some(vec![IdProperty::new("MyDoubleName", PropValue::Double(42.24))])
        );
    }

    #[test]
    fn convert_arrays_from_value() {
        assert_eq!(
            from_json(
                r#"[{"name":"MyArrayName","type":"IDP_ARRAY","subtype":"IDP_INT","value":[42, 24, 35]}]"#
            ),
            Some(vec![IdProperty::new("MyArrayName", PropValue::IntArray(vec![42, 24, 35]))])
        );
        assert_eq!(
            from_json(
                r#"[{"name":"MyArrayName","type":"IDP_ARRAY","subtype":"IDP_FLOAT","value":[42.0, 24.4, 35.2]}]"#
            ),
            Some(vec![IdProperty::new(
                "MyArrayName",
                PropValue::FloatArray(vec![42.0, 24.4, 35.2])
            )])
        );
        assert_eq!(
            from_json(
                r#"[{"name":"MyArrayName","type":"IDP_ARRAY","subtype":"IDP_DOUBLE","value":[42.43,24.5,35.8]}]"#
            ),
            Some(vec![IdProperty::new(
                "MyArrayName",
                PropValue::DoubleArray(vec![42.43, 24.5, 35.8])
            )])
        );
        // Mixed int/float elements are rejected.
        assert_eq!(
            from_json(
                r#"[{"name":"MyArrayName","type":"IDP_ARRAY","subtype":"IDP_INT","value":[42, 24.0, 35]}]"#
            ),
            None
        );
    }

    #[test]
    fn convert_multiple_from_value() {
        let props = from_json(
            r#"[{"name":"MyIntegerName","type":"IDP_INT","value":42},{"name":"MyStringName","type":"IDP_STRING","value":"MyString"},{"name":"MyFloatName","type":"IDP_FLOAT","value":42.24},{"name":"MyDoubleName","type":"IDP_DOUBLE","value":42.24}]"#,
        )
        .unwrap();
        assert_eq!(props.len(), 4);
        assert_eq!(props[0], IdProperty::new("MyIntegerName", PropValue::Int(42)));
        assert_eq!(
            props[1],
            IdProperty::new("MyStringName", PropValue::Str("MyString".into()))
        );
        assert_eq!(props[2], IdProperty::new("MyFloatName", PropValue::Float(42.24)));
        assert_eq!(props[3], IdProperty::new("MyDoubleName", PropValue::Double(42.24)));
    }

    #[test]
    fn convert_multiple_roundtrip() {
        let input = r#"[{"name":"MyIntegerName","type":"IDP_INT","value":42},{"name":"MyStringName","type":"IDP_STRING","value":"MyString"},{"name":"MyFloatName","type":"IDP_FLOAT","value":42.2400016784668},{"name":"MyDoubleName","type":"IDP_DOUBLE","value":42.24}]"#;
        let props = from_json(input).unwrap();
        let output = to_json(&convert_to_serialize_values(&props));
        assert_eq!(input, output);
    }

    #[test]
    fn convert_group_from_value() {
        let props = from_json(
            r#"[{"name":"AssetMetaData.properties","type":"IDP_GROUP","value":[{"name":"dimensions","type":"IDP_ARRAY","subtype":"IDP_FLOAT","value":[2.0,2.0,2.0]}]}]"#,
        )
        .unwrap();
        assert_eq!(props.len(), 1);
        assert_eq!(
            props[0],
            IdProperty::new(
                "AssetMetaData.properties",
                PropValue::Group(vec![IdProperty::new(
                    "dimensions",
                    PropValue::FloatArray(vec![2.0, 2.0, 2.0])
                )])
            )
        );
    }
}
