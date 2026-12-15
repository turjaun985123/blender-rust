//! `IDPropertyUIManager`: RNA UI data for custom properties.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and RNA/IDProperty storage are named omissions in `STATUS`;
//! no upstream C++ is copied. Updates are keyword-only and are applied
//! to a temporary copy first, so a parse failure leaves the original
//! untouched.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/idprop_py_ui_api.cc";
pub const ORIGINAL_LINES: u32 = 1193;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); RNA enum tables and IDProperty UI-data storage (IDP_ui_data_*)";

pub const TYPE_NAME: &str = "IDPropertyUIManager";
pub const METHODS: &[&str] = &["update", "as_dict", "clear", "update_from"];
pub const UPDATE_KEYWORDS: &[&str] = &[
    "subtype", "min", "max", "soft_min", "soft_max", "precision", "step",
    "default", "id_type", "items", "description",
];
pub const ERROR_PREFIX: &str = "IDPropertyUIManager.update";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiDataType { Int, Boolean, Float, String, Id, Unsupported }

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnumItem {
    pub identifier: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon: i32,
    pub value: i32,
}
/// One enum item as passed from Python: 3, 4 or 5 tuple elements, or
/// `None` for a separator. Element 4 of 5 may be an icon name or number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnumItemInput {
    None,
    Tuple(Vec<EnumField>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnumField { Str(String), Int(i32) }
fn field_str(f: &EnumField) -> Option<&str> {
    if let EnumField::Str(s) = f { Some(s) } else { None }
}
fn field_int(f: &EnumField) -> Option<i32> {
    if let EnumField::Int(i) = f { Some(*i) } else { None }
}
/// Parse one item; `icon_from_name` resolves icon names (RNA table).
pub fn try_parse_enum_item(input: &EnumItemInput, index: i32,
                           icon_from_name: &dyn Fn(&str) -> Option<i32>)
    -> Option<EnumItem>
{
    let fields = match input { EnumItemInput::Tuple(f) => f, _ => return None };
    if !(3..=5).contains(&fields.len()) { return None; }
    let identifier = field_str(&fields[0])?;
    let name = field_str(&fields[1])?;
    let description = field_str(&fields[2])?;
    let mut item = EnumItem {
        identifier: Some(identifier.to_string()),
        name: Some(name.to_string()),
        description: if description.is_empty() { None }
                     else { Some(description.to_string()) },
        icon: 0, value: index,
    };
    match fields.len() {
        3 => {}
        4 => item.value = field_int(&fields[3])?,
        _ => {
            if let Some(icon) = field_int(&fields[3]) { item.icon = icon; }
            else if let Some(icon_name) = field_str(&fields[3]) {
                if let Some(icon) = icon_from_name(icon_name) { item.icon = icon; }
            } else { return None; }
            item.value = field_int(&fields[4])?;
        }
    }
    Some(item)
}
pub fn enum_items_from_py(inputs: &[EnumItemInput],
                          icon_from_name: &dyn Fn(&str) -> Option<i32>)
    -> Result<Vec<EnumItem>, String>
{
    let mut out = Vec::with_capacity(inputs.len());
    for (i, input) in inputs.iter().enumerate() {
        if matches!(input, EnumItemInput::None) {
            out.push(EnumItem::default());
        } else if let Some(item) = try_parse_enum_item(input, i as i32, icon_from_name) {
            out.push(item);
        } else {
            return Err("expected a tuple containing (identifier, name, \
                        description) and optionally an icon name and unique \
                        number".to_string());
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataBase {
    pub rna_subtype: i32,
    pub subtype_id: String,
    pub description: Option<String>,
}
/// Shared `subtype`/`description` handling. Subtype identifiers resolve
/// through the RNA property-subtype table (stand-in closure here).
pub fn update_base(base: &mut UiDataBase, subtype: Option<&str>,
                   description: Option<&str>,
                   subtype_from_id: &dyn Fn(&str) -> Option<i32>)
    -> Result<(), String>
{
    if let Some(s) = subtype {
        base.rna_subtype = subtype_from_id(s).ok_or_else(|| {
            format!("{ERROR_PREFIX}: '{s:.200}' not found in enum")
        })?;
        base.subtype_id = s.to_string();
    }
    if let Some(d) = description { base.description = Some(d.to_string()); }
    Ok(())
}

/// Range clamping shared by int and float updates, in upstream order:
/// min raises soft_min and max; max lowers soft_max and min; soft_min
/// is clamped into range and raises soft_max; soft_max likewise.
pub fn clamp_range<T: PartialOrd + Copy>(
    min: &mut T, max: &mut T, soft_min: &mut T, soft_max: &mut T,
    new_min: Option<T>, new_max: Option<T>,
    new_soft_min: Option<T>, new_soft_max: Option<T>)
{
    fn mx<T: PartialOrd + Copy>(a: T, b: T) -> T { if a > b { a } else { b } }
    fn mn<T: PartialOrd + Copy>(a: T, b: T) -> T { if a < b { a } else { b } }
    if let Some(v) = new_min { *min = v; *soft_min = mx(*soft_min, *min);
                                *max = mx(*min, *max); }
    if let Some(v) = new_max { *max = v; *soft_max = mn(*soft_max, *max);
                                *min = mn(*min, *max); }
    if let Some(v) = new_soft_min { *soft_min = mx(v, *min);
                                     *soft_max = mx(*soft_min, *soft_max); }
    if let Some(v) = new_soft_max { *soft_max = mn(v, *max);
                                     *soft_min = mn(*soft_min, *soft_max); }
}

/// A default value: scalar, or a sequence (array properties only).
#[derive(Debug, Clone, PartialEq)]
pub enum DefaultValue<T> { Scalar(T), Array(Vec<T>) }
fn check_array_default<T>(is_array: bool, d: &DefaultValue<T>) -> Result<(), String> {
    if matches!(d, DefaultValue::Array(_)) && !is_array {
        Err("Only array properties can have array default values".to_string())
    } else { Ok(()) }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataInt {
    pub base: UiDataBase,
    pub min: i32, pub max: i32, pub soft_min: i32, pub soft_max: i32,
    pub step: i32,
    pub default_value: i32,
    pub default_array: Option<Vec<i32>>,
    pub enum_items: Vec<EnumItem>,
}
#[derive(Debug, Default, Clone, PartialEq)]
pub struct IntUpdate {
    pub min: Option<i32>, pub max: Option<i32>,
    pub soft_min: Option<i32>, pub soft_max: Option<i32>,
    pub step: Option<i32>,
    pub default: Option<DefaultValue<i32>>,
    /// `None` outer = not passed (clears items upstream when the
    /// argument is absent or `None`); see `update_int`.
    pub items: Option<Vec<EnumItemInput>>,
    pub subtype: Option<String>, pub description: Option<String>,
}
pub const INT_KEYWORDS: &[&str] = &[
    "min", "max", "soft_min", "soft_max", "step", "default", "items",
    "subtype", "description",
];
pub fn update_int(data: &UiDataInt, is_array: bool, upd: &IntUpdate,
                  subtype_from_id: &dyn Fn(&str) -> Option<i32>,
                  icon_from_name: &dyn Fn(&str) -> Option<i32>,
                  validate_items: &dyn Fn(&[EnumItem]) -> Result<(), String>)
    -> Result<UiDataInt, String>
{
    let mut out = data.clone();
    update_base(&mut out.base, upd.subtype.as_deref(),
                upd.description.as_deref(), subtype_from_id)?;
    clamp_range(&mut out.min, &mut out.max, &mut out.soft_min,
                &mut out.soft_max, upd.min, upd.max, upd.soft_min,
                upd.soft_max);
    if let Some(step) = upd.step { out.step = step; }
    if let Some(d) = &upd.default {
        check_array_default(is_array, d)?;
        match d {
            DefaultValue::Array(a) => out.default_array = Some(a.clone()),
            // Scalar default clears any array default, even for arrays.
            DefaultValue::Scalar(v) => {
                out.default_array = None; out.default_value = *v;
            }
        }
    }
    match &upd.items {
        Some(inputs) => {
            let items = enum_items_from_py(inputs, icon_from_name)?;
            validate_items(&items)?;
            out.enum_items = items;
        }
        // Absent/`None` items clears existing enum items upstream.
        None => out.enum_items.clear(),
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataBool {
    pub base: UiDataBase,
    pub default_value: bool,
    pub default_array: Option<Vec<bool>>,
}
pub const BOOL_KEYWORDS: &[&str] = &["default", "subtype", "description"];
pub fn update_bool(data: &UiDataBool, is_array: bool,
                   default: Option<&DefaultValue<bool>>,
                   subtype: Option<&str>, description: Option<&str>,
                   subtype_from_id: &dyn Fn(&str) -> Option<i32>)
    -> Result<UiDataBool, String>
{
    let mut out = data.clone();
    update_base(&mut out.base, subtype, description, subtype_from_id)?;
    if let Some(d) = default {
        check_array_default(is_array, d)?;
        match d {
            DefaultValue::Array(a) => out.default_array = Some(a.clone()),
            DefaultValue::Scalar(v) => {
                out.default_array = None; out.default_value = *v;
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataFloat {
    pub base: UiDataBase,
    pub min: f64, pub max: f64, pub soft_min: f64, pub soft_max: f64,
    pub step: f32,
    pub precision: i32,
    pub default_value: f64,
    pub default_array: Option<Vec<f64>>,
}
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FloatUpdate {
    pub min: Option<f64>, pub max: Option<f64>,
    pub soft_min: Option<f64>, pub soft_max: Option<f64>,
    pub step: Option<f64>, pub precision: Option<i32>,
    pub default: Option<DefaultValue<f64>>,
    pub subtype: Option<String>, pub description: Option<String>,
}
pub const FLOAT_KEYWORDS: &[&str] = &[
    "min", "max", "soft_min", "soft_max", "step", "precision", "default",
    "subtype", "description",
];
pub fn update_float(data: &UiDataFloat, is_array: bool, upd: &FloatUpdate,
                    subtype_from_id: &dyn Fn(&str) -> Option<i32>)
    -> Result<UiDataFloat, String>
{
    let mut out = data.clone();
    update_base(&mut out.base, upd.subtype.as_deref(),
                upd.description.as_deref(), subtype_from_id)?;
    clamp_range(&mut out.min, &mut out.max, &mut out.soft_min,
                &mut out.soft_max, upd.min, upd.max, upd.soft_min,
                upd.soft_max);
    if let Some(step) = upd.step { out.step = step as f32; }
    if let Some(p) = upd.precision { out.precision = p; }
    if let Some(d) = &upd.default {
        check_array_default(is_array, d)?;
        match d {
            DefaultValue::Array(a) => out.default_array = Some(a.clone()),
            DefaultValue::Scalar(v) => {
                out.default_array = None; out.default_value = *v;
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataString {
    pub base: UiDataBase,
    pub default_value: Option<String>,
}
pub const STRING_KEYWORDS: &[&str] = &["default", "subtype", "description"];
pub fn update_string(data: &UiDataString, default: Option<&str>,
                     subtype: Option<&str>, description: Option<&str>,
                     subtype_from_id: &dyn Fn(&str) -> Option<i32>)
    -> Result<UiDataString, String>
{
    let mut out = data.clone();
    update_base(&mut out.base, subtype, description, subtype_from_id)?;
    if let Some(d) = default { out.default_value = Some(d.to_string()); }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDataId {
    pub base: UiDataBase,
    pub id_type: i16,
}
pub const ID_KEYWORDS: &[&str] = &["subtype", "description", "id_type"];
pub fn update_id(data: &UiDataId, subtype: Option<&str>,
                 description: Option<&str>, id_type: Option<&str>,
                 subtype_from_id: &dyn Fn(&str) -> Option<i32>,
                 id_type_from_id: &dyn Fn(&str) -> Option<i32>)
    -> Result<UiDataId, String>
{
    let mut out = data.clone();
    update_base(&mut out.base, subtype, description, subtype_from_id)?;
    if let Some(t) = id_type {
        out.id_type = id_type_from_id(t)
            .ok_or_else(|| format!("{ERROR_PREFIX}: '{t:.200}' not found in enum"))?
            as i16;
    }
    Ok(out)
}

/// Dispatch on property type; unsupported types raise `TypeError`.
pub fn update_dispatch(kind: UiDataType, property_name: &str)
    -> Result<UiDataType, String>
{
    match kind {
        UiDataType::Unsupported => Err(format!(
            "IDProperty \"{property_name}\" does not support RNA data")),
        other => Ok(other),
    }
}

/// `as_dict` value model.
#[derive(Debug, Clone, PartialEq)]
pub enum DictValue {
    Int(i32), Float(f64), Bool(bool), Str(String),
    IntList(Vec<i32>), FloatList(Vec<f64>), BoolList(Vec<bool>),
    Items(Vec<(String, String, String, i32, i32)>),
}
fn base_dict(base: &UiDataBase, subtype_id: &str) -> Vec<(String, DictValue)> {
    let mut d = vec![("subtype".to_string(),
                      DictValue::Str(subtype_id.to_string()))];
    if let Some(desc) = &base.description {
        d.push(("description".to_string(), DictValue::Str(desc.clone())));
    }
    d
}
pub fn to_dict_int(data: &UiDataInt, is_array: bool, subtype_id: &str)
    -> Vec<(String, DictValue)>
{
    let mut d = base_dict(&data.base, subtype_id);
    for (k, v) in [("min", data.min), ("max", data.max),
                   ("soft_min", data.soft_min), ("soft_max", data.soft_max),
                   ("step", data.step)] {
        d.push((k.to_string(), DictValue::Int(v)));
    }
    d.push(("default".to_string(), match (&data.default_array, is_array) {
        (Some(a), true) => DictValue::IntList(a.clone()),
        _ => DictValue::Int(data.default_value),
    }));
    if !data.enum_items.is_empty() {
        let items = data.enum_items.iter().map(|i| (
            i.identifier.clone().unwrap_or_default(),
            i.name.clone().unwrap_or_default(),
            i.description.clone().unwrap_or_default(),
            i.icon, i.value)).collect();
        d.push(("items".to_string(), DictValue::Items(items)));
    }
    d
}
pub fn to_dict_bool(data: &UiDataBool, is_array: bool, subtype_id: &str)
    -> Vec<(String, DictValue)>
{
    let mut d = base_dict(&data.base, subtype_id);
    d.push(("default".to_string(), match (&data.default_array, is_array) {
        (Some(a), true) => DictValue::BoolList(a.clone()),
        _ => DictValue::Bool(data.default_value),
    }));
    d
}
pub fn to_dict_float(data: &UiDataFloat, is_array: bool, subtype_id: &str)
    -> Vec<(String, DictValue)>
{
    let mut d = base_dict(&data.base, subtype_id);
    for (k, v) in [("min", data.min), ("max", data.max),
                   ("soft_min", data.soft_min), ("soft_max", data.soft_max),
                   ("step", data.step as f64)] {
        d.push((k.to_string(), DictValue::Float(v)));
    }
    // Upstream quirk: precision is stored via PyLong_FromDouble.
    d.push(("precision".to_string(), DictValue::Int(data.precision)));
    d.push(("default".to_string(), match (&data.default_array, is_array) {
        (Some(a), true) => DictValue::FloatList(a.clone()),
        _ => DictValue::Float(data.default_value),
    }));
    d
}
pub fn to_dict_string(data: &UiDataString, subtype_id: &str)
    -> Vec<(String, DictValue)>
{
    let mut d = base_dict(&data.base, subtype_id);
    d.push(("default".to_string(), DictValue::Str(
        data.default_value.clone().unwrap_or_default())));
    d
}
/// ID `as_dict`: a zero/unknown id type falls back to the referenced
/// ID's type, else Object (`ID_OB`).
pub fn to_dict_id(data: &UiDataId, subtype_id: &str,
                  referenced_id_type: Option<i16>,
                  id_type_identifier: &dyn Fn(i16) -> Option<String>,
                  id_ob: i16) -> Vec<(String, DictValue)>
{
    let mut d = base_dict(&data.base, subtype_id);
    let mut value = data.id_type;
    if value == 0 { value = referenced_id_type.unwrap_or(id_ob); }
    let id = id_type_identifier(value)
        .or_else(|| id_type_identifier(id_ob)).unwrap_or_default();
    d.push(("id_type".to_string(), DictValue::Str(id)));
    d
}

/// The manager object: property identity plus optional UI data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiManager {
    pub property_name: String,
    pub property_type: i32,
    pub property_subtype: i32,
    pub has_ui_data: bool,
}
impl UiManager {
    /// `clear()`: remove UI data; missing property is a `RuntimeError`.
    pub fn clear(&mut self, has_property: bool) -> Result<(), String> {
        if !has_property {
            return Err("IDPropertyUIManager missing property".to_string());
        }
        self.has_ui_data = false;
        Ok(())
    }
    /// `update_from()`: types must match; source without UI data resets
    /// the target.
    pub fn update_from(&mut self, source: &UiManager) -> Result<(), String> {
        if self.property_type != source.property_type
            || self.property_subtype != source.property_subtype {
            return Err("Properties type does not match.".to_string());
        }
        self.has_ui_data = source.has_ui_data;
        Ok(())
    }
    pub fn repr(&self, address: usize) -> String {
        format!("<bpy id prop ui manager: name=\"{}\", address={:#x}>",
                self.property_name, address)
    }
    /// Hash is the property pointer upstream.
    pub fn hash(&self, address: usize) -> usize { address }
}
#[cfg(test)]
mod tests { use super::*;
    fn subtype(s: &str) -> Option<i32> { if s == "NONE" { Some(0) } else { None } }
    #[test] fn enum_items() {
        let inputs = vec![
            EnumItemInput::Tuple(vec![EnumField::Str("A".into()),
                EnumField::Str("Alpha".into()), EnumField::Str("".into())]),
            EnumItemInput::None,
            EnumItemInput::Tuple(vec![EnumField::Str("B".into()),
                EnumField::Str("Beta".into()), EnumField::Str("d".into()),
                EnumField::Str("ICON".into()), EnumField::Int(7)]),
        ];
        let items = enum_items_from_py(&inputs, &|n| (n == "ICON").then_some(3)).unwrap();
        assert_eq!(items[0].value, 0);
        assert!(items[1].identifier.is_none());
        assert_eq!((items[2].icon, items[2].value), (3, 7));
        assert!(enum_items_from_py(&[EnumItemInput::Tuple(vec![])],
                                    &|_| None).is_err());
    }
    #[test] fn int_update_clamps() {
        let data = UiDataInt { min: 0, max: 10, soft_min: 0, soft_max: 10,
                               ..Default::default() };
        let upd = IntUpdate { min: Some(5), soft_max: Some(3),
                              default: Some(DefaultValue::Scalar(6)),
                              ..Default::default() };
        let out = update_int(&data, false, &upd, &subtype, &|_| None,
                             &|_| Ok(())).unwrap();
        assert_eq!((out.min, out.soft_min, out.soft_max), (5, 3, 3));
        assert_eq!(out.default_value, 6);
        let bad = IntUpdate { default: Some(DefaultValue::Array(vec![1])),
                              ..Default::default() };
        assert!(update_int(&data, false, &bad, &subtype, &|_| None,
                           &|_| Ok(())).is_err());
    }
    #[test] fn dict_and_manager() {
        let data = UiDataString::default();
        let d = to_dict_string(&data, "NONE");
        assert_eq!(d[1].1, DictValue::Str(String::new()));
        let mut m = UiManager { property_name: "x".into(), has_ui_data: true,
                                ..Default::default() };
        m.clear(true).unwrap();
        assert!(!m.has_ui_data);
        assert!(update_dispatch(UiDataType::Unsupported, "x").is_err());
    }
}
