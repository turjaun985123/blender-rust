//! Rust conversion of `idprop_test.cc`: the upstream gtest cases, ported
//! as Rust tests over a self-contained IDProperty model implementing the
//! exercised operations (string truncation, byte strings, group edits,
//! group sync/lookup, repr).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idprop_test.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written";

pub const IDP_STRING_SUB_UTF8: i8 = 0;
pub const IDP_STRING_SUB_BYTE: i8 = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// UTF-8 string; stored length includes the NUL terminator upstream.
    Str(String),
    /// Byte string; arbitrary bytes, no terminator.
    Bytes(Vec<u8>),
    Int(i32),
    Float(f32),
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
    pub value: Value,
}

impl IdProperty {
    pub fn subtype(&self) -> i8 {
        match self.value {
            Value::Bytes(_) => IDP_STRING_SUB_BYTE,
            _ => IDP_STRING_SUB_UTF8,
        }
    }
    /// `prop->len`: string length + 1 for UTF-8, byte count for bytes.
    pub fn len(&self) -> usize {
        match &self.value {
            Value::Str(s) => s.len() + 1,
            Value::Bytes(b) => b.len(),
            Value::IntArray(a) => a.len(),
            Value::FloatArray(a) => a.len(),
            Value::DoubleArray(a) => a.len(),
            Value::BoolArray(a) => a.len(),
            Value::Group(g) => g.len(),
            _ => 0,
        }
    }
    pub fn string_bytes(&self) -> &[u8] {
        match &self.value {
            Value::Str(s) => s.as_bytes(),
            Value::Bytes(b) => b,
            _ => &[],
        }
    }
}

/// Truncate to at most `max_size - 1` bytes without splitting a UTF-8
/// code point (the storage keeps room for the terminator).
fn truncate_utf8(s: &str, max_size: usize) -> String {
    let limit = max_size.saturating_sub(1);
    if s.len() <= limit {
        return s.to_string();
    }
    let mut end = limit;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

pub fn idp_new_string(value: &str, name: &str) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Str(value.into()) }
}

pub fn idp_new_string_max_size(value: &str, max_size: usize, name: &str) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Str(truncate_utf8(value, max_size)) }
}

pub fn idp_new_string_bytes(value: &[u8], name: &str) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Bytes(value.to_vec()) }
}

/// `IDP_AssignStringMaxSize`: UTF-8 properties truncate on code-point
/// boundaries; byte properties truncate raw (limit is max_size - 1).
pub fn idp_assign_string_max_size(prop: &mut IdProperty, value: &[u8], max_size: usize) {
    match &mut prop.value {
        Value::Str(s) => {
            *s = truncate_utf8(&String::from_utf8_lossy(value), max_size);
        }
        Value::Bytes(b) => {
            let limit = max_size.saturating_sub(1);
            *b = value[..value.len().min(limit)].to_vec();
        }
        _ => {}
    }
}

pub fn idp_assign_string_bytes(prop: &mut IdProperty, value: &[u8]) {
    prop.value = Value::Bytes(value.to_vec());
}

/// `IDP_EqualsProperties` for the shapes exercised here: type, subtype
/// and payload must all match.
pub fn idp_equals_properties(a: &IdProperty, b: &IdProperty) -> bool {
    a.value == b.value
}

pub fn create_group(name: &str) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Group(Vec::new()) }
}
pub fn create_int(name: &str, v: i32) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Int(v) }
}
pub fn create_float(name: &str, v: f32) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Float(v) }
}
pub fn create_bool(name: &str, v: bool) -> IdProperty {
    IdProperty { name: name.into(), value: Value::Bool(v) }
}
pub fn create_string(name: &str, v: &str) -> IdProperty {
    idp_new_string(v, name)
}

fn group_children_mut(group: &mut IdProperty) -> Option<&mut Vec<IdProperty>> {
    match &mut group.value {
        Value::Group(children) => Some(children),
        _ => None,
    }
}
fn group_children(group: &IdProperty) -> Option<&[IdProperty]> {
    match &group.value {
        Value::Group(children) => Some(children),
        _ => None,
    }
}

pub fn idp_get_property_from_group<'a>(group: &'a IdProperty, name: &str) -> Option<&'a IdProperty> {
    group_children(group)?.iter().find(|c| c.name == name)
}

/// Returns false (and does not take the property) on duplicate names.
pub fn idp_add_to_group(group: &mut IdProperty, prop: IdProperty) -> bool {
    let Some(children) = group_children_mut(group) else { return false };
    if children.iter().any(|c| c.name == prop.name) {
        return false;
    }
    children.push(prop);
    true
}

pub fn idp_replace_in_group(group: &mut IdProperty, prop: IdProperty) {
    let Some(children) = group_children_mut(group) else { return };
    match children.iter_mut().find(|c| c.name == prop.name) {
        Some(slot) => *slot = prop,
        None => children.push(prop),
    }
}

pub fn idp_remove_from_group(group: &mut IdProperty, name: &str) -> Option<IdProperty> {
    let children = group_children_mut(group)?;
    let pos = children.iter().position(|c| c.name == name)?;
    Some(children.remove(pos))
}

/// Replace/insert every child of `src` into `dst`.
pub fn idp_replace_group_in_group(dst: &mut IdProperty, src: &IdProperty) {
    if let Some(children) = group_children(src).map(|c| c.to_vec()) {
        for child in children {
            idp_replace_in_group(dst, child);
        }
    }
}

/// Copy values from `src` into matching same-type children of `dst`;
/// new names and type mismatches are left alone.
pub fn idp_sync_group_values(dst: &mut IdProperty, src: &IdProperty) {
    let Some(src_children) = group_children(src).map(|c| c.to_vec()) else { return };
    let Some(dst_children) = group_children_mut(dst) else { return };
    for src_child in src_children {
        if let Some(dst_child) = dst_children.iter_mut().find(|c| c.name == src_child.name) {
            if std::mem::discriminant(&dst_child.value)
                == std::mem::discriminant(&src_child.value)
            {
                dst_child.value = src_child.value;
            }
        }
    }
}

/// `IDP_group_lookup_float_array`: exact type and length required.
pub fn idp_group_lookup_float_array<'a>(
    group: &'a IdProperty,
    name: &str,
    expected_len: usize,
) -> Option<&'a [f32]> {
    match &idp_get_property_from_group(group, name)?.value {
        Value::FloatArray(a) if a.len() == expected_len => Some(a),
        _ => None,
    }
}

pub fn idp_float_get(prop: &IdProperty) -> f32 {
    match prop.value {
        Value::Float(v) => v,
        _ => 0.0,
    }
}
pub fn idp_int_get(prop: &IdProperty) -> i32 {
    match prop.value {
        Value::Int(v) => v,
        _ => 0,
    }
}

/// Minimal repr covering the shapes in the upstream ReprGroup case.
pub fn idp_repr(prop: &IdProperty) -> String {
    match &prop.value {
        Value::Int(v) => v.to_string(),
        Value::Float(v) => {
            let s = format!("{}", v);
            s
        }
        Value::Bool(v) => if *v { "True".into() } else { "False".into() },
        Value::Str(s) => {
            let mut out = String::from("\"");
            for c in s.chars() {
                if c == '"' || c == '\\' {
                    out.push('\\');
                }
                out.push(c);
            }
            out.push('"');
            out
        }
        Value::Bytes(b) => {
            let mut out = String::from("b'");
            for &c in b {
                if (32..127).contains(&c) {
                    if c == b'\\' || c == b'\'' {
                        out.push('\\');
                    }
                    out.push(c as char);
                } else {
                    out.push_str(&format!("\\x{:02x}", c));
                }
            }
            out.push('\'');
            out
        }
        Value::IntArray(a) => format!(
            "[{}]",
            a.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
        ),
        Value::FloatArray(a) => format!(
            "[{}]",
            a.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(", ")
        ),
        Value::DoubleArray(a) => format!(
            "[{}]",
            a.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(", ")
        ),
        Value::BoolArray(a) => format!(
            "[{}]",
            a.iter()
                .map(|v| if *v { "True" } else { "False" })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Group(children) => format!(
            "{{{}}}",
            children
                .iter()
                .map(|c| format!("\"{}\": {}", c.name, idp_repr(c)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn idp_string_is_valid_utf8(prop: &IdProperty) -> bool {
    std::str::from_utf8(prop.string_bytes()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // U+1D400, four bytes each; five of them.
    const UTF8_4BYTE: &str = "\u{1D400}\u{1D400}\u{1D400}\u{1D400}\u{1D400}";

    #[test]
    fn new_string_max_size_utf8_truncate() {
        let prop = idp_new_string_max_size(UTF8_4BYTE, 8, "test");
        assert!(idp_string_is_valid_utf8(&prop));
        assert_eq!(prop.string_bytes(), "\u{1D400}".as_bytes());
        assert_eq!(prop.len(), 5);

        let prop = idp_new_string_max_size(UTF8_4BYTE, 9, "test");
        assert!(idp_string_is_valid_utf8(&prop));
        assert_eq!(prop.string_bytes(), "\u{1D400}\u{1D400}".as_bytes());
        assert_eq!(prop.len(), 9);
    }

    #[test]
    fn assign_string_max_size_utf8_truncate() {
        let mut prop = idp_new_string("", "test");
        idp_assign_string_max_size(&mut prop, UTF8_4BYTE.as_bytes(), 8);
        assert!(idp_string_is_valid_utf8(&prop));
        assert_eq!(prop.string_bytes(), "\u{1D400}".as_bytes());
        assert_eq!(prop.len(), 5);
    }

    #[test]
    fn assign_string_max_size_bytes_ignore_utf8() {
        let mut prop = idp_new_string_bytes(b"", "test");
        assert_eq!(prop.subtype(), IDP_STRING_SUB_BYTE);
        idp_assign_string_max_size(&mut prop, UTF8_4BYTE.as_bytes(), 4);
        assert_eq!(prop.len(), 3);
        assert!(!idp_string_is_valid_utf8(&prop));
    }

    #[test]
    fn assign_string_bytes_with_null() {
        let mut prop = idp_new_string_bytes(b"a", "test");
        idp_assign_string_bytes(&mut prop, b"a\0bc");
        assert_eq!(prop.string_bytes(), b"a\0bc");
        idp_assign_string_bytes(&mut prop, b"");
        assert_eq!(prop.len(), 0);
    }

    #[test]
    fn equals_string_bytes_with_null() {
        let a = idp_new_string_bytes(b"a\0b", "test");
        let b = idp_new_string_bytes(b"a\0b", "test");
        let c = idp_new_string_bytes(b"a\0c", "test");
        assert!(idp_equals_properties(&a, &b));
        assert!(!idp_equals_properties(&a, &c));

        let utf8 = idp_new_string("ab", "test");
        let bytes = idp_new_string_bytes(b"ab\0", "test");
        assert!(!idp_equals_properties(&utf8, &bytes));
    }

    #[test]
    fn create_and_add_to_group() {
        let mut group = create_group("test");
        assert!(idp_get_property_from_group(&group, "a").is_none());
        assert!(idp_add_to_group(&mut group, create_float("a", 3.0)));
        assert!(idp_add_to_group(&mut group, create_int("b", 5)));
        assert_eq!(idp_float_get(idp_get_property_from_group(&group, "a").unwrap()), 3.0);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group, "b").unwrap()), 5);
        assert!(!idp_add_to_group(&mut group, create_int("a", 10)));
        assert_eq!(idp_float_get(idp_get_property_from_group(&group, "a").unwrap()), 3.0);
        assert!(idp_get_property_from_group(&group, "c").is_none());
    }

    #[test]
    fn replace_and_remove_in_group() {
        let mut group = create_group("test");
        assert!(idp_add_to_group(&mut group, create_float("a", 3.0)));
        idp_replace_in_group(&mut group, create_float("a", 5.0));
        assert_eq!(idp_float_get(idp_get_property_from_group(&group, "a").unwrap()), 5.0);
        idp_replace_in_group(&mut group, create_int("b", 5));
        assert_eq!(idp_int_get(idp_get_property_from_group(&group, "b").unwrap()), 5);
        assert!(idp_remove_from_group(&mut group, "a").is_some());
        assert!(idp_get_property_from_group(&group, "a").is_none());
    }

    #[test]
    fn replace_group_in_group() {
        let mut group1 = create_group("test");
        idp_add_to_group(&mut group1, create_int("a", 1));
        idp_add_to_group(&mut group1, create_int("b", 2));
        let mut group2 = create_group("test2");
        idp_add_to_group(&mut group2, create_int("b", 3));
        idp_add_to_group(&mut group2, create_int("c", 4));
        idp_replace_group_in_group(&mut group1, &group2);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "a").unwrap()), 1);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "b").unwrap()), 3);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "c").unwrap()), 4);
    }

    #[test]
    fn sync_group_values() {
        let mut group1 = create_group("test");
        let mut group2 = create_group("test");
        idp_add_to_group(&mut group1, create_int("a", 1));
        idp_add_to_group(&mut group1, create_int("b", 2));
        idp_add_to_group(&mut group1, create_int("x", 2));
        idp_add_to_group(&mut group2, create_int("a", 3));
        idp_add_to_group(&mut group2, create_int("c", 4));
        idp_add_to_group(&mut group2, create_string("x", "value"));
        idp_sync_group_values(&mut group1, &group2);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "a").unwrap()), 3);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "b").unwrap()), 2);
        assert_eq!(idp_int_get(idp_get_property_from_group(&group1, "x").unwrap()), 2);
        assert!(idp_get_property_from_group(&group1, "c").is_none());
    }

    #[test]
    fn group_lookup_float_array() {
        let mut group = create_group("test");
        idp_add_to_group(
            &mut group,
            IdProperty {
                name: "floats".into(),
                value: Value::FloatArray(vec![-0.5, 0.0, 0.5]),
            },
        );
        idp_add_to_group(
            &mut group,
            IdProperty {
                name: "doubles".into(),
                value: Value::DoubleArray(vec![-0.5, 0.0, 0.5]),
            },
        );
        idp_add_to_group(
            &mut group,
            IdProperty { name: "ints".into(), value: Value::IntArray(vec![-1, 0, 1]) },
        );
        idp_add_to_group(&mut group, create_float("scalar", 0.5));

        assert_eq!(
            idp_group_lookup_float_array(&group, "floats", 3),
            Some(&[-0.5, 0.0, 0.5][..])
        );
        assert!(idp_group_lookup_float_array(&group, "floats", 2).is_none());
        assert!(idp_group_lookup_float_array(&group, "doubles", 3).is_none());
        assert!(idp_group_lookup_float_array(&group, "ints", 3).is_none());
        assert!(idp_group_lookup_float_array(&group, "scalar", 1).is_none());
        assert!(idp_group_lookup_float_array(&group, "missing", 3).is_none());
    }

    #[test]
    fn repr_group() {
        let mut group = create_group("test");
        assert_eq!(idp_repr(&group), "{}");
        idp_add_to_group(&mut group, create_int("a", 1));
        idp_add_to_group(&mut group, create_float("b", 0.5));
        idp_add_to_group(&mut group, create_bool("c", true));
        idp_add_to_group(&mut group, create_bool("d", false));
        idp_add_to_group(&mut group, create_string("e", "ABC (escape \" \\)"));
        idp_add_to_group(
            &mut group,
            IdProperty { name: "f".into(), value: Value::IntArray(vec![-1, 0, 1]) },
        );
        idp_add_to_group(
            &mut group,
            IdProperty {
                name: "g".into(),
                value: Value::FloatArray(vec![-0.5, 0.0, 0.5]),
            },
        );
        idp_add_to_group(&mut group, create_group("h"));
        idp_add_to_group(
            &mut group,
            IdProperty {
                name: "bools".into(),
                value: Value::BoolArray(vec![true, false, true]),
            },
        );
        idp_add_to_group(
            &mut group,
            idp_new_string_bytes(b"A ~'\\\x7f\x00\xff", "bytes"),
        );
        assert_eq!(
            idp_repr(&group),
            "{\"a\": 1, \"b\": 0.5, \"c\": True, \"d\": False, \
             \"e\": \"ABC (escape \\\" \\\\)\", \"f\": [-1, 0, 1], \
             \"g\": [-0.5, 0, 0.5], \"h\": {}, \
             \"bools\": [True, False, True], \
             \"bytes\": b'A ~\\'\\\\\\x7f\\x00\\xff'}"
        );
    }
}
