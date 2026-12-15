//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_idprop.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! IDProperty custom properties: typed values, groups, arrays, UI data, coercion, sync/merge and serialization conversion.
//! Omissions: blend read/write, struct-type registry payloads and RNA; ID pointers are names, serialization is a local value enum.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_idprop.hh";
pub const ORIGINAL_LINES: u32 = 625;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdPropertyType {
    String, Int, Float, Group, Id, Double, IdpArray, Array, Bool,
}
pub const IDP_STRING: u8 = 0;
pub const IDP_INT: u8 = 1;
pub const IDP_FLOAT: u8 = 2;
pub const IDP_GROUP: u8 = 5;
pub const IDP_ID: u8 = 6;
pub const IDP_DOUBLE: u8 = 7;
pub const IDP_IDPARRAY: u8 = 8;
pub const IDP_ARRAY: u8 = 9;
pub const IDP_BOOLEAN: u8 = 10;

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    String(String),
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    Group(Vec<IdProperty>),
    Id(Option<String>),
    IdpArray(Vec<IdProperty>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyUiData {
    pub description: String,
    pub default_int: Option<i32>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub enum_items: Vec<IdPropertyUiDataEnumItem>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyUiDataEnumItem {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub value: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropertyValue,
    pub ui_data: Option<IdPropertyUiData>,
}
impl IdProperty {
    pub fn new(name: impl Into<String>, value: IdPropertyValue) -> Self {
        Self { name: name.into(), value, ui_data: None }
    }
    pub fn type_of(&self) -> IdPropertyType {
        match &self.value {
            IdPropertyValue::String(_) => IdPropertyType::String,
            IdPropertyValue::Int(_) => IdPropertyType::Int,
            IdPropertyValue::Float(_) => IdPropertyType::Float,
            IdPropertyValue::Double(_) => IdPropertyType::Double,
            IdPropertyValue::Bool(_) => IdPropertyType::Bool,
            IdPropertyValue::Group(_) => IdPropertyType::Group,
            IdPropertyValue::Id(_) => IdPropertyType::Id,
            IdPropertyValue::IdpArray(_) => IdPropertyType::IdpArray,
            _ => IdPropertyType::Array,
        }
    }
    pub fn group_children(&self) -> Option<&[IdProperty]> {
        match &self.value { IdPropertyValue::Group(c) => Some(c), _ => None }
    }
    pub fn group_children_mut(&mut self) -> Option<&mut Vec<IdProperty>> {
        match &mut self.value { IdPropertyValue::Group(c) => Some(c), _ => None }
    }
}

pub fn idp_new_string(name: &str, value: &str) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::String(value.to_string()))
}
pub fn idp_new_string_max_size(name: &str, value: &str, max_size: usize) -> IdProperty {
    let truncated: String = value.chars().take(max_size.saturating_sub(1)).collect();
    idp_new_string(name, &truncated)
}
pub fn idp_assign_string(prop: &mut IdProperty, value: &str) {
    prop.value = IdPropertyValue::String(value.to_string());
}
pub fn idp_new_idp_array(name: &str) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::IdpArray(Vec::new()))
}
pub fn idp_append_array(prop: &mut IdProperty, item: IdProperty) {
    if let IdPropertyValue::IdpArray(items) = &mut prop.value { items.push(item); }
}
pub fn idp_get_index_array(prop: &IdProperty, index: usize) -> Option<&IdProperty> {
    match &prop.value { IdPropertyValue::IdpArray(items) => items.get(index), _ => None }
}
pub fn idp_set_index_array(prop: &mut IdProperty, index: usize, item: IdProperty) {
    if let IdPropertyValue::IdpArray(items) = &mut prop.value {
        if index >= items.len() { items.resize_with(index + 1, || item.clone()); }
        items[index] = item;
    }
}
pub fn idp_resize_idp_array(prop: &mut IdProperty, new_len: usize) {
    if let IdPropertyValue::IdpArray(items) = &mut prop.value {
        items.resize_with(new_len, || IdProperty::new("", IdPropertyValue::Int(0)));
    }
}
pub fn idp_resize_array(prop: &mut IdProperty, new_len: usize) {
    match &mut prop.value {
        IdPropertyValue::IntArray(v) => v.resize(new_len, 0),
        IdPropertyValue::FloatArray(v) => v.resize(new_len, 0.0),
        IdPropertyValue::DoubleArray(v) => v.resize(new_len, 0.0),
        IdPropertyValue::BoolArray(v) => v.resize(new_len, false),
        _ => {}
    }
}
pub fn idp_assign_id(prop: &mut IdProperty, id_name: Option<String>) {
    prop.value = IdPropertyValue::Id(id_name);
}

// Typed accessors (upstream IDP_*_get/set macros, checked).
pub fn idp_int_get(prop: &IdProperty) -> i32 {
    match prop.value { IdPropertyValue::Int(v) => v, _ => panic!("IDP_int_get on non-int") }
}
pub fn idp_bool_get(prop: &IdProperty) -> bool {
    match prop.value { IdPropertyValue::Bool(v) => v, _ => panic!("IDP_bool_get on non-bool") }
}
pub fn idp_float_get(prop: &IdProperty) -> f32 {
    match prop.value { IdPropertyValue::Float(v) => v, _ => panic!("IDP_float_get on non-float") }
}
pub fn idp_double_get(prop: &IdProperty) -> f64 {
    match prop.value { IdPropertyValue::Double(v) => v, _ => panic!("IDP_double_get on non-double") }
}
pub fn idp_string_get(prop: &IdProperty) -> &str {
    match &prop.value { IdPropertyValue::String(s) => s, _ => panic!("IDP_string_get on non-string") }
}

// Group operations.
pub fn idp_get_property_from_group<'a>(group: &'a IdProperty, name: &str) -> Option<&'a IdProperty> {
    group.group_children()?.iter().find(|c| c.name == name)
}
pub fn idp_get_property_type_from_group<'a>(
    group: &'a IdProperty, name: &str, ty: IdPropertyType,
) -> Option<&'a IdProperty> {
    idp_get_property_from_group(group, name).filter(|c| c.type_of() == ty)
}
pub fn idp_add_to_group(group: &mut IdProperty, prop: IdProperty) -> bool {
    let Some(children) = group.group_children_mut() else { return false };
    if children.iter().any(|c| c.name == prop.name) { return false; }
    children.push(prop);
    true
}
pub fn idp_remove_from_group(group: &mut IdProperty, name: &str) {
    if let Some(children) = group.group_children_mut() {
        children.retain(|c| c.name != name);
    }
}
pub fn idp_replace_in_group(group: &mut IdProperty, prop: IdProperty) {
    if let Some(children) = group.group_children_mut() {
        if let Some(existing) = children.iter_mut().find(|c| c.name == prop.name) {
            *existing = prop;
        } else {
            children.push(prop);
        }
    }
}
pub fn idp_merge_group(dest: &mut IdProperty, src: &IdProperty, do_overwrite: bool) {
    let Some(src_children) = src.group_children() else { return };
    for child in src_children.to_vec() {
        if do_overwrite || idp_get_property_from_group(dest, &child.name).is_none() {
            idp_replace_in_group(dest, child);
        }
    }
}
/// Make dest's values follow src for matching names/types.
pub fn idp_sync_group_values(dest: &mut IdProperty, src: &IdProperty) {
    let Some(src_children) = src.group_children() else { return };
    for child in src_children.to_vec() {
        if let Some(existing) = dest.group_children_mut()
            .and_then(|c| c.iter_mut().find(|e| e.name == child.name))
        {
            if existing.type_of() == child.type_of() { existing.value = child.value; }
        }
    }
}
/// Make dest's structure follow src (types, optionally array lengths).
pub fn idp_sync_group_types(dest: &mut IdProperty, src: &IdProperty, do_array_len: bool) {
    let Some(src_children) = src.group_children() else { return };
    let src_children = src_children.to_vec();
    let Some(children) = dest.group_children_mut() else { return };
    children.retain(|c| src_children.iter().any(|s| s.name == c.name));
    for src_child in src_children {
        match children.iter_mut().find(|c| c.name == src_child.name) {
            Some(existing) => {
                if existing.type_of() != src_child.type_of() {
                    existing.value = src_child.value;
                } else if do_array_len {
                    let len = match &src_child.value {
                        IdPropertyValue::IntArray(v) => Some(v.len()),
                        IdPropertyValue::FloatArray(v) => Some(v.len()),
                        _ => None,
                    };
                    if let Some(len) = len { idp_resize_array(existing, len); }
                }
            }
            None => children.push(src_child),
        }
    }
}

pub fn idp_copy_property(prop: &IdProperty) -> IdProperty { prop.clone() }
pub fn idp_equals_properties(a: &IdProperty, b: &IdProperty) -> bool {
    a.name == b.name && a.value == b.value
}
pub fn idp_clear_property(prop: &mut IdProperty) {
    prop.value = match &prop.value {
        IdPropertyValue::String(_) => IdPropertyValue::String(String::new()),
        IdPropertyValue::Int(_) => IdPropertyValue::Int(0),
        IdPropertyValue::Float(_) => IdPropertyValue::Float(0.0),
        IdPropertyValue::Double(_) => IdPropertyValue::Double(0.0),
        IdPropertyValue::Bool(_) => IdPropertyValue::Bool(false),
        IdPropertyValue::Group(_) => IdPropertyValue::Group(Vec::new()),
        IdPropertyValue::Id(_) => IdPropertyValue::Id(None),
        IdPropertyValue::IdpArray(_) => IdPropertyValue::IdpArray(Vec::new()),
        IdPropertyValue::IntArray(_) => IdPropertyValue::IntArray(Vec::new()),
        IdPropertyValue::FloatArray(_) => IdPropertyValue::FloatArray(Vec::new()),
        IdPropertyValue::DoubleArray(_) => IdPropertyValue::DoubleArray(Vec::new()),
        IdPropertyValue::BoolArray(_) => IdPropertyValue::BoolArray(Vec::new()),
    };
}
pub fn idp_reset(prop: &mut IdProperty, reference: &IdProperty) {
    prop.value = reference.value.clone();
}

// Lookups and coercion.
pub fn idp_group_lookup_string<'a>(group: &'a IdProperty, name: &str) -> Option<&'a str> {
    match &idp_get_property_from_group(group, name)?.value {
        IdPropertyValue::String(s) => Some(s), _ => None,
    }
}
pub fn idp_group_lookup_int(group: &IdProperty, name: &str) -> Option<i32> {
    match idp_get_property_from_group(group, name)?.value {
        IdPropertyValue::Int(v) => Some(v), _ => None,
    }
}
pub fn idp_group_lookup_float(group: &IdProperty, name: &str) -> Option<f32> {
    match idp_get_property_from_group(group, name)?.value {
        IdPropertyValue::Float(v) => Some(v), _ => None,
    }
}
pub fn idp_group_lookup_bool(group: &IdProperty, name: &str) -> Option<bool> {
    match idp_get_property_from_group(group, name)?.value {
        IdPropertyValue::Bool(v) => Some(v), _ => None,
    }
}
pub fn idp_coerce_to_int_or_zero(prop: Option<&IdProperty>) -> i32 {
    match prop.map(|p| &p.value) {
        Some(IdPropertyValue::Int(v)) => *v,
        Some(IdPropertyValue::Bool(v)) => *v as i32,
        Some(IdPropertyValue::Float(v)) => *v as i32,
        Some(IdPropertyValue::Double(v)) => *v as i32,
        _ => 0,
    }
}
pub fn idp_coerce_to_float_or_zero(prop: Option<&IdProperty>) -> f32 {
    match prop.map(|p| &p.value) {
        Some(IdPropertyValue::Float(v)) => *v,
        Some(IdPropertyValue::Double(v)) => *v as f32,
        Some(IdPropertyValue::Int(v)) => *v as f32,
        Some(IdPropertyValue::Bool(v)) => *v as i32 as f32,
        _ => 0.0,
    }
}
pub fn idp_coerce_to_double_or_zero(prop: Option<&IdProperty>) -> f64 {
    idp_coerce_to_float_or_zero(prop) as f64
}
pub fn idp_type_str(prop: &IdProperty) -> &'static str {
    match prop.type_of() {
        IdPropertyType::String => "string", IdPropertyType::Int => "int",
        IdPropertyType::Float => "float", IdPropertyType::Group => "group",
        IdPropertyType::Id => "ID", IdPropertyType::Double => "double",
        IdPropertyType::IdpArray => "IDProperty array", IdPropertyType::Array => "array",
        IdPropertyType::Bool => "bool",
    }
}
pub fn idp_foreach_property(prop: &mut IdProperty, walk: &mut impl FnMut(&mut IdProperty)) {
    walk(prop);
    let children: Vec<usize> = match &prop.value {
        IdPropertyValue::Group(c) | IdPropertyValue::IdpArray(c) => (0..c.len()).collect(),
        _ => Vec::new(),
    };
    for i in children {
        let child = match &mut prop.value {
            IdPropertyValue::Group(c) | IdPropertyValue::IdpArray(c) => &mut c[i],
            _ => unreachable!(),
        };
        idp_foreach_property(child, walk);
    }
}
pub fn idp_repr(prop: &IdProperty) -> String {
    format!("{}: {} = {:?}", prop.name, idp_type_str(prop), prop.value)
}

// UI data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdPropertyUiDataType { Int, Float, String, Enum }
pub fn idp_ui_data_supported(prop: &IdProperty) -> bool {
    matches!(prop.type_of(), IdPropertyType::Int | IdPropertyType::Float
        | IdPropertyType::String | IdPropertyType::Bool)
}
pub fn idp_ui_data_ensure(prop: &mut IdProperty) -> &mut IdPropertyUiData {
    prop.ui_data.get_or_insert_with(IdPropertyUiData::default)
}
pub fn idp_ui_data_free(prop: &mut IdProperty) { prop.ui_data = None; }
pub fn idp_enum_items_validate(items: &[IdPropertyUiDataEnumItem]) -> bool {
    let mut identifiers: Vec<&str> = Vec::new();
    let mut values: Vec<i32> = Vec::new();
    for item in items {
        if item.identifier.is_empty()
            || identifiers.contains(&item.identifier.as_str())
            || values.contains(&item.value)
        { return false; }
        identifiers.push(&item.identifier);
        values.push(item.value);
    }
    true
}
pub fn idp_enum_item_find<'a>(prop: &'a IdProperty) -> Option<&'a IdPropertyUiDataEnumItem> {
    let value = idp_coerce_to_int_or_zero(Some(prop));
    prop.ui_data.as_ref()?.enum_items.iter().find(|item| item.value == value)
}

// Creation helpers (upstream bke::idprop::create_*).
pub fn create_bool(name: &str, value: bool) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::Bool(value))
}
pub fn create_int(name: &str, value: i32) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::Int(value))
}
pub fn create_float(name: &str, value: f32) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::Float(value))
}
pub fn create_string(name: &str, value: &str) -> IdProperty { idp_new_string(name, value) }
pub fn create_group(name: &str) -> IdProperty {
    IdProperty::new(name, IdPropertyValue::Group(Vec::new()))
}

/// Serializable mirror of a property tree.
#[derive(Clone, Debug, PartialEq)]
pub enum SerializeValue {
    Bool(bool), Int(i64), Float(f64), String(String),
    Array(Vec<SerializeValue>), Group(Vec<(String, SerializeValue)>),
}
pub fn convert_to_serialize_value(prop: &IdProperty) -> SerializeValue {
    match &prop.value {
        IdPropertyValue::Bool(v) => SerializeValue::Bool(*v),
        IdPropertyValue::Int(v) => SerializeValue::Int(*v as i64),
        IdPropertyValue::Float(v) => SerializeValue::Float(*v as f64),
        IdPropertyValue::Double(v) => SerializeValue::Float(*v),
        IdPropertyValue::String(v) => SerializeValue::String(v.clone()),
        IdPropertyValue::Group(children) => SerializeValue::Group(
            children.iter().map(|c| (c.name.clone(), convert_to_serialize_value(c))).collect()),
        IdPropertyValue::IntArray(v) => SerializeValue::Array(
            v.iter().map(|i| SerializeValue::Int(*i as i64)).collect()),
        IdPropertyValue::FloatArray(v) => SerializeValue::Array(
            v.iter().map(|f| SerializeValue::Float(*f as f64)).collect()),
        _ => SerializeValue::String(String::new()),
    }
}
pub fn convert_from_serialize_value(name: &str, value: &SerializeValue) -> IdProperty {
    let converted = match value {
        SerializeValue::Bool(v) => IdPropertyValue::Bool(*v),
        SerializeValue::Int(v) => IdPropertyValue::Int(*v as i32),
        SerializeValue::Float(v) => IdPropertyValue::Float(*v as f32),
        SerializeValue::String(v) => IdPropertyValue::String(v.clone()),
        SerializeValue::Group(children) => IdPropertyValue::Group(
            children.iter().map(|(n, v)| convert_from_serialize_value(n, v)).collect()),
        SerializeValue::Array(items) => IdPropertyValue::IdpArray(
            items.iter().map(|v| convert_from_serialize_value("", v)).collect()),
    };
    IdProperty::new(name, converted)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_ops_and_coerce() {
        let mut group = create_group("props");
        assert!(idp_add_to_group(&mut group, create_int("count", 3)));
        assert!(!idp_add_to_group(&mut group, create_int("count", 4)));
        assert!(idp_add_to_group(&mut group, create_string("label", "hi")));
        assert_eq!(idp_group_lookup_int(&group, "count"), Some(3));
        assert_eq!(idp_group_lookup_string(&group, "label"), Some("hi"));
        assert_eq!(idp_coerce_to_float_or_zero(idp_get_property_from_group(&group, "count")), 3.0);
        let mut other = create_group("props");
        idp_add_to_group(&mut other, create_int("count", 9));
        idp_sync_group_values(&mut group, &other);
        assert_eq!(idp_group_lookup_int(&group, "count"), Some(9));
        let round = convert_from_serialize_value("props", &convert_to_serialize_value(&group));
        assert_eq!(idp_group_lookup_int(&round, "count"), Some(9));
    }
}
