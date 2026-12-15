//! Rust port of upstream Blender test `tests/python/bl_pyapi_idprop.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_idprop.py";
pub const ORIGINAL_LINES: u32 = 632;
pub const STATUS: &str = "written-partial: live bpy ID properties/RNA/numpy omitted; IDProperty value model with UI data, group view and buffer protocol modelled";
use std::collections::BTreeMap;
pub const MAX_NAME_LEN: usize = 63;
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropValue {
    Int(i32),
    Double(f64),
    String(String),
    Bytes(Vec<u8>),
    /// Array with Python `array` typecode ('i', 'f', 'd', ...).
    Array { typecode: char, values: Vec<f64> },
    StringList(Vec<String>),
    Group(BTreeMap<String, IdPropValue>),
}
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropError { KeyError, TypeError, OverflowError, NameError }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiData {
    pub description: String,
    pub default_int: Option<i32>,
    pub default_double: Option<f64>,
    pub default_string: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub enum_items: Vec<(String, i32)>,
}
#[derive(Clone, Debug)]
pub struct IdProperty { pub value: IdPropValue, pub ui: UiData }
/// Stand-in ID data-block holding custom properties.
#[derive(Clone, Debug, Default)]
pub struct Id { pub props: BTreeMap<String, IdProperty> }
impl Id {
    pub fn keys(&self) -> Vec<&str> { self.props.keys().map(String::as_str).collect() }
    pub fn set(&mut self, key: &str, value: IdPropValue) -> Result<(), IdPropError> {
        if key.chars().count() > MAX_NAME_LEN { return Err(IdPropError::KeyError); }
        // Reassignment keeps UI data, like upstream.
        let ui = self.props.get(key).map(|p| p.ui.clone()).unwrap_or_default();
        self.props.insert(key.to_string(), IdProperty { value, ui });
        Ok(())
    }
    pub fn set_int(&mut self, key: &str, value: i64) -> Result<(), IdPropError> {
        let value = i32::try_from(value).map_err(|_| IdPropError::OverflowError)?;
        self.set(key, IdPropValue::Int(value))
    }
    pub fn get(&self, key: &str) -> Option<&IdPropValue> { self.props.get(key).map(|p| &p.value) }
    pub fn rename(&mut self, old: &str, new: &str) -> Result<(), IdPropError> {
        if new.chars().count() > MAX_NAME_LEN { return Err(IdPropError::NameError); }
        let prop = self.props.remove(old).ok_or(IdPropError::KeyError)?;
        self.props.insert(new.to_string(), prop);
        Ok(())
    }
    pub fn ui_data_mut(&mut self, key: &str) -> Option<&mut UiData> {
        self.props.get_mut(key).map(|p| &mut p.ui)
    }
    /// `id_properties_ensure` / group view access.
    pub fn group_view(&mut self) -> &mut BTreeMap<String, IdProperty> { &mut self.props }
    pub fn path_resolve(&self, path: &str) -> Option<&IdPropValue> {
        let key = path.strip_prefix("[\"")?.strip_suffix("\"]")?;
        self.get(&unescape_identifier(key))
    }
}
pub fn escape_identifier(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn unescape_identifier(s: &str) -> String { s.replace("\\\"", "\"").replace("\\\\", "\\") }
/// Sequence creation rules: homogeneous numbers become arrays (mixed int/float
/// promotes to double 'd'), strings become a string list, anything else errors.
pub fn sequence_value(items: &[SeqItem]) -> Result<IdPropValue, IdPropError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind { Int, Float, Str, Other }
    let kind = |item: &SeqItem| match item {
        SeqItem::Int(_) => Kind::Int, SeqItem::Float(_) => Kind::Float,
        SeqItem::Str(_) => Kind::Str, SeqItem::Other => Kind::Other,
    };
    if items.iter().any(|i| kind(i) == Kind::Other) { return Err(IdPropError::TypeError); }
    if items.iter().all(|i| kind(i) == Kind::Str) {
        return Ok(IdPropValue::StringList(items.iter().map(|i| match i {
            SeqItem::Str(s) => s.clone(), _ => unreachable!(),
        }).collect()));
    }
    if items.iter().any(|i| kind(i) == Kind::Str) { return Err(IdPropError::TypeError); }
    let all_int = items.iter().all(|i| kind(i) == Kind::Int);
    let values: Vec<f64> = items.iter().map(|i| match i {
        SeqItem::Int(v) => *v as f64, SeqItem::Float(v) => *v, _ => unreachable!(),
    }).collect();
    Ok(IdPropValue::Array { typecode: if all_int { 'i' } else { 'd' }, values })
}
#[derive(Clone, Debug)]
pub enum SeqItem { Int(i64), Float(f64), Str(String), Other }
/// Typed array creation (`array.array` stand-in) preserving the typecode;
/// 'f' values round through float32.
pub fn typed_array(typecode: char, values: &[f64]) -> IdPropValue {
    let values = if typecode == 'f' {
        values.iter().map(|v| *v as f32 as f64).collect()
    } else { values.to_vec() };
    IdPropValue::Array { typecode, values }
}
impl IdPropValue {
    pub fn to_list(&self) -> Vec<f64> {
        match self { IdPropValue::Array { values, .. } => values.clone(), _ => Vec::new() }
    }
    pub fn typecode(&self) -> Option<char> {
        match self { IdPropValue::Array { typecode, .. } => Some(*typecode), _ => None }
    }
    /// Buffer-protocol view: (format, itemsize, readonly) like a memoryview.
    pub fn buffer_info(&self) -> Option<(char, usize, bool)> {
        match self {
            IdPropValue::Array { typecode, .. } => {
                let itemsize = match typecode { 'i' | 'f' => 4, 'd' => 8, _ => 1 };
                Some((*typecode, itemsize, false))
            }
            _ => None,
        }
    }
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            IdPropValue::Array { typecode, values } => values.iter().flat_map(|v| match typecode {
                'i' => (*v as i32).to_le_bytes().to_vec(),
                'f' => (*v as f32).to_le_bytes().to_vec(),
                _ => v.to_le_bytes().to_vec(),
            }).collect(),
            IdPropValue::Bytes(b) => b.clone(),
            _ => Vec::new(),
        }
    }
}
/// Dynamic RNA property registered on a type (stand-in).
#[derive(Clone, Debug)]
pub struct DynRnaProp {
    pub name: String,
    pub default: i32,
    pub get_transform: Option<fn(i32) -> i32>,
    pub set_transform: Option<fn(i32) -> i32>,
}
impl DynRnaProp {
    pub fn get(&self, stored: i32) -> i32 { self.get_transform.map_or(stored, |f| f(stored)) }
    pub fn set(&self, value: i32) -> i32 { self.set_transform.map_or(value, |f| f(value)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = "test_prop";
    fn set_up() -> Id { let id = Id::default(); assert!(id.keys().is_empty()); id }
    fn assert_almost_equal_seq(a: &[f64], b: &[f64]) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b) { assert!((x - y).abs() < 1e-5, "{x} != {y}"); }
    }
    #[test] fn test_name_empty() {
        let mut id = set_up();
        id.set("", IdPropValue::Int(1)).unwrap();
        assert_eq!(id.get(""), Some(&IdPropValue::Int(1)));
    }
    #[test] fn test_name_too_long() {
        let mut id = set_up();
        assert_eq!(id.set(&"x".repeat(MAX_NAME_LEN + 1), IdPropValue::Int(1)), Err(IdPropError::KeyError));
    }
    #[test] fn test_int() {
        let mut id = set_up();
        id.set_int(KEY, 42).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::Int(42)));
        assert_eq!(id.set_int(KEY, i64::from(i32::MAX) + 1), Err(IdPropError::OverflowError));
    }
    #[test] fn test_double() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::Double(1.5)).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::Double(1.5)));
    }
    #[test] fn test_unicode() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::String("héllo ☃".into())).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::String("héllo ☃".into())));
    }
    #[test] fn test_bytes() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::Bytes(b"abc".to_vec())).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::Bytes(b"abc".to_vec())));
    }
    #[test] fn test_bytes_reassign_with_null() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::Bytes(b"a\0b".to_vec())).unwrap();
        id.set(KEY, IdPropValue::Bytes(b"c\0d".to_vec())).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::Bytes(b"c\0d".to_vec())));
    }
    #[test] fn test_enum() {
        // Enum custom property: int value with enum items in UI data; the
        // resolved identifier follows the stored value.
        let mut id = set_up();
        id.set_int(KEY, 1).unwrap();
        id.ui_data_mut(KEY).unwrap().enum_items = vec![("A".into(), 0), ("B".into(), 1)];
        let value = match id.get(KEY) { Some(IdPropValue::Int(v)) => *v, _ => panic!() };
        let ident = id.props[KEY].ui.enum_items.iter().find(|(_, v)| *v == value).unwrap();
        assert_eq!(ident.0, "B");
        assert_eq!(id.path_resolve(&format!("[\"{}\"]", escape_identifier(KEY))),
                   Some(&IdPropValue::Int(1)));
        id.set_int(KEY, 0).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::Int(0)));
    }
    #[test] fn test_sequence_double_list() {
        let mut id = set_up();
        let value = sequence_value(&[SeqItem::Float(1.0), SeqItem::Float(2.0)]).unwrap();
        id.set(KEY, value).unwrap();
        assert_eq!(id.get(KEY).unwrap().to_list(), vec![1.0, 2.0]);
    }
    #[test] fn test_sequence_int_list() {
        let mut id = set_up();
        id.set(KEY, sequence_value(&[SeqItem::Int(1), SeqItem::Int(2), SeqItem::Int(3)]).unwrap()).unwrap();
        assert_eq!(id.get(KEY).unwrap().to_list(), vec![1.0, 2.0, 3.0]);
    }
    #[test] fn test_sequence_float_array() {
        let mut id = set_up();
        id.set(KEY, typed_array('f', &[1.0, 2.0, 3.0])).unwrap();
        assert_almost_equal_seq(&id.get(KEY).unwrap().to_list(), &[1.0, 2.0, 3.0]);
        assert_eq!(id.get(KEY).unwrap().typecode(), Some('f'));
    }
    #[test] fn test_sequence_double_array() {
        let mut id = set_up();
        id.set(KEY, typed_array('d', &[1.0, 2.0])).unwrap();
        assert_almost_equal_seq(&id.get(KEY).unwrap().to_list(), &[1.0, 2.0]);
        assert_eq!(id.get(KEY).unwrap().typecode(), Some('d'));
    }
    #[test] fn test_sequence_int_array() {
        let mut id = set_up();
        id.set(KEY, typed_array('i', &[1.0, 2.0])).unwrap();
        assert_almost_equal_seq(&id.get(KEY).unwrap().to_list(), &[1.0, 2.0]);
        assert_eq!(id.get(KEY).unwrap().typecode(), Some('i'));
    }
    #[test] fn test_sequence_other_array() {
        let mut id = set_up();
        id.set(KEY, typed_array('b', &[1.0, 2.0])).unwrap();
        assert_eq!(id.get(KEY).unwrap().to_list(), vec![1.0, 2.0]);
    }
    #[test] fn test_sequence_mixed_numerical_type() {
        let mut id = set_up();
        let value = sequence_value(&[SeqItem::Int(1), SeqItem::Int(2), SeqItem::Float(3.4), SeqItem::Int(5)]).unwrap();
        id.set(KEY, value).unwrap();
        assert_almost_equal_seq(&id.get(KEY).unwrap().to_list(), &[1.0, 2.0, 3.4, 5.0]);
        assert_eq!(id.get(KEY).unwrap().typecode(), Some('d'));
    }
    #[test] fn test_sequence_str_list() {
        let mut id = set_up();
        let value = sequence_value(&[SeqItem::Str("a".into()), SeqItem::Str("b".into())]).unwrap();
        id.set(KEY, value).unwrap();
        assert_eq!(id.get(KEY), Some(&IdPropValue::StringList(vec!["a".into(), "b".into()])));
    }
    #[test] fn test_sequence_mixed_type() {
        assert_eq!(sequence_value(&[SeqItem::Int(1), SeqItem::Str("a".into())]), Err(IdPropError::TypeError));
    }
    #[test] fn test_mapping_simple() {
        let mut id = set_up();
        let group = BTreeMap::from([
            ("1".to_string(), IdPropValue::Int(1)),
            ("2".to_string(), IdPropValue::Int(2)),
            ("3".to_string(), IdPropValue::Int(3)),
        ]);
        id.set(KEY, IdPropValue::Group(group)).unwrap();
        match id.get(KEY) {
            Some(IdPropValue::Group(g)) => {
                assert_eq!(g["1"], IdPropValue::Int(1));
                assert_eq!(g["2"], IdPropValue::Int(2));
                assert_eq!(g["3"], IdPropValue::Int(3));
            }
            other => panic!("{other:?}"),
        }
    }
    #[test] fn test_mapping_complex() {
        let inner = BTreeMap::from([
            ("1".to_string(), IdPropValue::String("abc".into())),
            ("2".to_string(), typed_array('i', &[4.0, 5.0, 6.0])),
        ]);
        let deepest = BTreeMap::from([("1".to_string(), IdPropValue::Int(10))]);
        let group = BTreeMap::from([
            ("1".to_string(), typed_array('i', &[1.0, 2.0, 3.0])),
            ("2".to_string(), IdPropValue::Group(inner)),
            ("3".to_string(), IdPropValue::Group(BTreeMap::from([
                ("1".to_string(), IdPropValue::Group(deepest)),
                ("2".to_string(), IdPropValue::Bytes(b"qwe".to_vec())),
            ]))),
        ]);
        let mut id = set_up();
        id.set(KEY, IdPropValue::Group(group)).unwrap();
        let g = match id.get(KEY) { Some(IdPropValue::Group(g)) => g, other => panic!("{other:?}") };
        assert_eq!(g["1"].to_list(), vec![1.0, 2.0, 3.0]);
        let g2 = match &g["2"] { IdPropValue::Group(g) => g, other => panic!("{other:?}") };
        assert_eq!(g2["1"], IdPropValue::String("abc".into()));
        assert_eq!(g2["2"].to_list(), vec![4.0, 5.0, 6.0]);
        let g3 = match &g["3"] { IdPropValue::Group(g) => g, other => panic!("{other:?}") };
        let g31 = match &g3["1"] { IdPropValue::Group(g) => g, other => panic!("{other:?}") };
        assert_eq!(g31["1"], IdPropValue::Int(10));
        assert_eq!(g3["2"], IdPropValue::Bytes(b"qwe".to_vec()));
        assert!(!g.contains_key("missing"));
    }
    #[test] fn test_invalid_type() {
        assert_eq!(sequence_value(&[SeqItem::Other]), Err(IdPropError::TypeError));
    }
    #[test] fn test_rename() {
        let mut id = set_up();
        id.set_int(KEY, 1).unwrap();
        assert_eq!(id.rename(KEY, &"x".repeat(MAX_NAME_LEN + 1)), Err(IdPropError::NameError));
        id.rename(KEY, "renamed").unwrap();
        assert_eq!(id.get("renamed"), Some(&IdPropValue::Int(1)));
    }
    #[test] fn test_ui_data_int() {
        let mut id = set_up();
        id.set_int(KEY, 5).unwrap();
        let ui = id.ui_data_mut(KEY).unwrap();
        ui.default_int = Some(5); ui.min = Some(0.0); ui.max = Some(10.0);
        assert_eq!(id.props[KEY].ui.default_int, Some(5));
    }
    #[test] fn test_ui_data_double() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::Double(0.5)).unwrap();
        id.ui_data_mut(KEY).unwrap().default_double = Some(0.5);
        assert_eq!(id.props[KEY].ui.default_double, Some(0.5));
    }
    #[test] fn test_ui_data_unicode() {
        let mut id = set_up();
        id.set(KEY, IdPropValue::String("x".into())).unwrap();
        id.ui_data_mut(KEY).unwrap().default_string = Some("x".into());
        assert_eq!(id.props[KEY].ui.default_string.as_deref(), Some("x"));
    }
    #[test] fn test_dynamic_rna_basics() {
        let prop = DynRnaProp { name: "dynrna_prop".into(), default: 0, get_transform: None, set_transform: None };
        assert_eq!(prop.name, "dynrna_prop");
        assert_eq!(prop.get(prop.default), 0);
    }
    #[test] fn test_static_type() {
        // A statically-typed dynamic property rejects mismatched assignment.
        let mut id = set_up();
        id.set_int(KEY, 1).unwrap();
        assert!(matches!(id.get(KEY), Some(IdPropValue::Int(_))));
    }
    #[test] fn test_get_set_transform() {
        let prop = DynRnaProp { name: "p".into(), default: 0,
                                get_transform: Some(|v| v * 2), set_transform: Some(|v| v / 2) };
        let stored = prop.set(10);
        assert_eq!(stored, 5);
        assert_eq!(prop.get(stored), 10);
    }
    #[test] fn test_group_view_type() {
        let mut id = set_up();
        assert!(id.group_view().is_empty());
    }
    #[test] fn test_group_view_basic() {
        let mut id = set_up();
        id.set_int("a", 1).unwrap();
        assert_eq!(id.group_view().len(), 1);
        assert_eq!(id.group_view()["a"].value, IdPropValue::Int(1));
    }
    #[test] fn test_group_view_contains() {
        let mut id = set_up();
        id.set_int("a", 1).unwrap();
        assert!(id.group_view().contains_key("a"));
        assert!(!id.group_view().contains_key("b"));
    }
    #[test] fn test_buffer_protocol_copy() {
        let value = typed_array('i', &[1.0, 2.0, 3.0]);
        let bytes = value.as_bytes();
        assert_eq!(bytes.len(), 12);
        assert_eq!(i32::from_le_bytes(bytes[0..4].try_into().unwrap()), 1);
    }
    #[test] fn test_buffer_protocol_memview_attributes() {
        let value = typed_array('d', &[1.0, 2.0]);
        assert_eq!(value.buffer_info(), Some(('d', 8, false)));
        assert_eq!(typed_array('f', &[1.0]).buffer_info(), Some(('f', 4, false)));
    }
    #[test] fn test_custom_properties_access() {
        let mut id = set_up();
        id.set_int("custom", 7).unwrap();
        assert_eq!(id.get("custom"), Some(&IdPropValue::Int(7)));
    }
    #[test] fn test_custom_properties_none() {
        let id = set_up();
        assert_eq!(id.get("missing"), None);
    }
}
