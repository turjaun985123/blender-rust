//! Conversion of upstream Blender file `source/blender/python/intern/bpy_props.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_props.cc";
pub const ORIGINAL_LINES: u32 = 6047;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); RNA definition/registration machinery, deferred-annotation evaluation, callback invocation into Python";

use std::collections::{BTreeMap, BTreeSet};

/// Deferred property: the `bpy.props` function plus its keywords, stored
/// unevaluated until class registration (`BPy_PropDeferred`).
#[derive(Clone, Debug, PartialEq)]
pub struct PropDeferred { pub function: String, pub keywords: BTreeMap<String, String> }
impl PropDeferred {
    pub fn repr(&self) -> String { format!("<built-in function {}>", self.function) }
    /// Calling a deferred property is an error upstream (it is a marker).
    pub fn call(&self) -> Result<(), String> {
        Err("bpy.props deferred property cannot be called".into())
    }
}
pub const DEFERRED_GETSETTERS: &[&str] = &["function", "keywords"];

/// Callback slots a property definition may carry, with required arities
/// (`bpy_prop_callback_check`): update/get/set/get_transform/set_transform,
/// plus poll (2) and search (3: self, context, edit_text).
pub const CALLBACK_ARITIES: &[(&str, usize)] = &[
    ("update", 2), ("get", 1), ("set", 2),
    ("get_transform", 3), ("set_transform", 4), ("poll", 2), ("search", 3),
    ("items", 2),
];
pub fn check_callback(name: &str, arity: Option<usize>) -> Result<(), String> {
    let Some(want) = CALLBACK_ARITIES.iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
        else { return Err(format!("unknown callback '{name}'")); };
    match arity {
        None => Ok(()), // not supplied
        Some(a) if a == want => Ok(()),
        Some(a) => Err(format!("'{name}' callback expected {want} arguments, not {a}")),
    }
}

/// Common definition fields shared by every property kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropCommon {
    pub attr: Option<String>, pub name: String, pub description: String,
    pub translation_context: Option<String>,
    pub options: Option<BTreeSet<String>>, pub override_flags: Option<BTreeSet<String>>,
    pub tags: Option<BTreeSet<String>>, pub subtype: String,
    pub callbacks: BTreeMap<String, usize>,
}
impl PropCommon {
    pub fn validate_callbacks(&self) -> Result<(), String> {
        for (name, arity) in &self.callbacks { check_callback(name, Some(*arity))?; }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropKind {
    Bool { default: bool },
    BoolVector { default: Vec<bool>, size: usize },
    Int { default: i32, min: i32, max: i32, soft_min: i32, soft_max: i32, step: i32 },
    IntVector { default: Vec<i32>, min: i32, max: i32, soft_min: i32, soft_max: i32, step: i32, size: usize },
    Float { default: f32, min: f32, max: f32, soft_min: f32, soft_max: f32, step: f32, precision: i32, unit: String },
    FloatVector { default: Vec<f32>, min: f32, max: f32, soft_min: f32, soft_max: f32, step: f32, precision: i32, size: usize },
    String { default: String, maxlen: usize, encoding: StringEncoding, search_options: BTreeSet<String> },
    Enum { items: EnumItems, default: EnumDefault, flag: bool },
    Pointer { type_name: String, poll: bool },
    Collection { type_name: String },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StringEncoding { Str, Bytes }
#[derive(Clone, Debug, PartialEq)]
pub enum EnumItems {
    Static(Vec<EnumItem>),
    /// Callable items(self, context); default may then only be an integer.
    Callable { arity: usize },
}
#[derive(Clone, Debug, PartialEq)]
pub struct EnumItem { pub identifier: String, pub name: String, pub description: String,
                      pub icon: i32, pub value: i32 }
#[derive(Clone, Debug, PartialEq)]
pub enum EnumDefault { None, Identifier(String), Value(i32), Set(BTreeSet<String>) }

#[derive(Clone, Debug, PartialEq)]
pub struct PropDef { pub common: PropCommon, pub kind: PropKind }

fn soft_clamp_i(soft_min: i32, soft_max: i32, min: i32, max: i32) -> (i32, i32) {
    (soft_min.max(min), soft_max.min(max))
}
fn soft_clamp_f(soft_min: f32, soft_max: f32, min: f32, max: f32) -> (f32, f32) {
    (soft_min.max(min), soft_max.min(max))
}
fn check_size(size: usize, default_len: usize, what: &str) -> Result<(), String> {
    if size == 0 { return Err(format!("{what}: size must be at least 1")); }
    if default_len != 0 && default_len != size {
        return Err(format!("{what}(default=sequence): expected {size} items, not {default_len}"));
    }
    Ok(())
}

/// Builders mirroring each `BPy_*Property` function's defaults/validation.
/// Upstream defaults: options unset (RNA default ANIMATABLE), subtype NONE.
pub fn bool_property(common: PropCommon, default: bool) -> Result<PropDef, String> {
    common.validate_callbacks()?;
    Ok(PropDef { common, kind: PropKind::Bool { default } })
}
pub fn bool_vector_property(common: PropCommon, default: Vec<bool>, size: usize)
    -> Result<PropDef, String> {
    common.validate_callbacks()?; check_size(size, default.len(), "BoolVectorProperty")?;
    let default = if default.is_empty() { vec![false; size] } else { default };
    Ok(PropDef { common, kind: PropKind::BoolVector { default, size } })
}
pub fn int_property(common: PropCommon, default: i32, min: i32, max: i32,
                    soft_min: i32, soft_max: i32, step: i32) -> Result<PropDef, String> {
    common.validate_callbacks()?;
    let (soft_min, soft_max) = soft_clamp_i(soft_min, soft_max, min, max);
    Ok(PropDef { common, kind: PropKind::Int { default, min, max, soft_min, soft_max, step } })
}
pub fn int_vector_property(common: PropCommon, default: Vec<i32>, min: i32, max: i32,
                           soft_min: i32, soft_max: i32, step: i32, size: usize)
    -> Result<PropDef, String> {
    common.validate_callbacks()?; check_size(size, default.len(), "IntVectorProperty")?;
    let (soft_min, soft_max) = soft_clamp_i(soft_min, soft_max, min, max);
    let default = if default.is_empty() { vec![0; size] } else { default };
    Ok(PropDef { common, kind: PropKind::IntVector { default, min, max, soft_min, soft_max, step, size } })
}
#[allow(clippy::too_many_arguments)]
pub fn float_property(common: PropCommon, default: f32, min: f32, max: f32,
                      soft_min: f32, soft_max: f32, step: f32, precision: i32, unit: &str)
    -> Result<PropDef, String> {
    common.validate_callbacks()?;
    let (soft_min, soft_max) = soft_clamp_f(soft_min, soft_max, min, max);
    Ok(PropDef { common, kind: PropKind::Float { default, min, max, soft_min, soft_max,
                                                 step, precision, unit: unit.to_owned() } })
}
#[allow(clippy::too_many_arguments)]
pub fn float_vector_property(common: PropCommon, default: Vec<f32>, min: f32, max: f32,
                             soft_min: f32, soft_max: f32, step: f32, precision: i32, size: usize)
    -> Result<PropDef, String> {
    common.validate_callbacks()?; check_size(size, default.len(), "FloatVectorProperty")?;
    let (soft_min, soft_max) = soft_clamp_f(soft_min, soft_max, min, max);
    let default = if default.is_empty() { vec![0.0; size] } else { default };
    Ok(PropDef { common, kind: PropKind::FloatVector { default, min, max, soft_min, soft_max,
                                                       step, precision, size } })
}
pub fn string_property(common: PropCommon, default: &str, maxlen: usize,
                       encoding: StringEncoding) -> Result<PropDef, String> {
    common.validate_callbacks()?;
    if default.contains('\0') {
        return Err("StringProperty(...): 'default' must not contain null characters".into());
    }
    Ok(PropDef { common, kind: PropKind::String {
        default: default.to_owned(), maxlen, encoding,
        search_options: BTreeSet::from(["SUGGESTION".to_string()]) } })
}

/// Enum validation: item tuples carry 3..=5 fields upstream; identifiers
/// unique; flag enums take a set default, plain enums str/int; a callable
/// items source requires arity 2 and an integer (or no) default.
pub fn enum_property(common: PropCommon, items: EnumItems, default: EnumDefault, flag: bool)
    -> Result<PropDef, String> {
    common.validate_callbacks()?;
    match &items {
        EnumItems::Callable { arity } => {
            if *arity != 2 {
                return Err(format!("EnumProperty(...): expected 'items' function to take 2 arguments, not {arity}"));
            }
            if matches!(default, EnumDefault::Identifier(_) | EnumDefault::Set(_)) {
                return Err("EnumProperty(...): 'default' can only be an integer when 'items' is a function".into());
            }
        }
        EnumItems::Static(list) => {
            let mut seen = BTreeSet::new();
            for item in list {
                if !seen.insert(item.identifier.clone()) {
                    return Err(format!("EnumProperty(...): duplicate identifier '{}'", item.identifier));
                }
            }
            match &default {
                EnumDefault::Identifier(id) if !flag => {
                    if !list.iter().any(|i| &i.identifier == id) {
                        return Err(format!("EnumProperty(..., default='{id}'): not found in enum members"));
                    }
                }
                EnumDefault::Value(v) if !flag => {
                    if !list.iter().any(|i| i.value == *v) {
                        return Err(format!("EnumProperty(..., default={v}): not found in enum members"));
                    }
                }
                EnumDefault::Set(ids) if flag => {
                    for id in ids {
                        if !list.iter().any(|i| &i.identifier == id) {
                            return Err(format!("EnumProperty(..., default={{...}}): '{id}' not found in enum members"));
                        }
                    }
                }
                EnumDefault::Set(_) => return Err(
                    "EnumProperty(...): default option must be a 'str' or 'int'".into()),
                EnumDefault::Identifier(_) | EnumDefault::Value(_) if flag => return Err(
                    "EnumProperty(...): default option must be a 'set'".into()),
                _ => {}
            }
        }
    }
    Ok(PropDef { common, kind: PropKind::Enum { items, default, flag } })
}

/// Pointer/collection target checks: pointer needs an ID or PropertyGroup
/// derived type (or supported struct); collection needs PropertyGroup.
pub fn pointer_property(common: PropCommon, type_name: &str, derived_from: &[&str], poll: bool)
    -> Result<PropDef, String> {
    common.validate_callbacks()?;
    if poll { check_callback("poll", Some(2))?; }
    if !derived_from.contains(&"ID") && !derived_from.contains(&"PropertyGroup") {
        return Err(format!("PointerProperty(...) expected an RNA type derived from ID or PropertyGroup, got {type_name}"));
    }
    Ok(PropDef { common, kind: PropKind::Pointer { type_name: type_name.to_owned(), poll } })
}
pub fn collection_property(common: PropCommon, type_name: &str, derived_from: &[&str])
    -> Result<PropDef, String> {
    common.validate_callbacks()?;
    if !derived_from.contains(&"PropertyGroup") {
        return Err(format!("CollectionProperty(...) expected an RNA type derived from PropertyGroup, got {type_name}"));
    }
    Ok(PropDef { common, kind: PropKind::Collection { type_name: type_name.to_owned() } })
}

/// Upstream scalar defaults, for callers constructing definitions.
pub mod defaults {
    pub const BOOL: bool = false;
    pub const INT: i32 = 0; pub const INT_MIN: i32 = i32::MIN; pub const INT_MAX: i32 = i32::MAX;
    pub const INT_STEP: i32 = 1;
    pub const FLOAT: f32 = 0.0; pub const FLOAT_STEP: f32 = 3.0; pub const FLOAT_PRECISION: i32 = 2;
    pub const VECTOR_SIZE: usize = 3;
    pub const STRING_MAXLEN: usize = 0; // 0 = unbounded
}

/// `RemoveProperty(cls, attr)`: one positional class arg, `attr` keyword;
/// only dynamically defined properties can be removed.
pub fn remove_property(positional: usize, attr: Option<&str>, dynamic: &mut BTreeSet<String>)
    -> Result<(), String> {
    if positional > 1 {
        return Err("RemoveProperty: expected one positional arg, one keyword arg".into());
    }
    let attr = attr.ok_or("RemoveProperty: 'attr' keyword required")?;
    if dynamic.remove(attr) { Ok(()) }
    else { Err(format!("RemoveProperty: '{attr}' not a defined dynamic property")) }
}

/// Store of live property callback users (`BPyPropStore` list); clearing
/// all on exit disables the RNA callback before Python shutdown.
#[derive(Clone, Debug, Default)]
pub struct PropStore { pub users: Vec<String>, pub callback_enabled: bool }
impl PropStore {
    pub fn clear_all(&mut self) { self.users.clear(); self.callback_enabled = false; }
}

pub const MODULE_DOC: &str = "This module defines properties to extend Blender's internal data.";
pub const METHODS: &[&str] = &[
    "BoolProperty", "BoolVectorProperty", "IntProperty", "IntVectorProperty",
    "FloatProperty", "FloatVectorProperty", "StringProperty", "EnumProperty",
    "PointerProperty", "CollectionProperty", "RemoveProperty",
];
/// Keyword lists per function, upstream order (first entry may be `attr`).
pub fn keywords(function: &str) -> &'static [&'static str] {
    match function {
        "BoolProperty" => &["attr","name","description","translation_context","default","options","override","tags","subtype","update","get","set","get_transform","set_transform"],
        "BoolVectorProperty" => &["attr","name","description","translation_context","default","options","override","tags","subtype","size","update","get","set","get_transform","set_transform"],
        "IntProperty" => &["attr","name","description","translation_context","default","min","max","soft_min","soft_max","step","options","override","tags","subtype","update","get","set","get_transform","set_transform"],
        "IntVectorProperty" => &["attr","name","description","translation_context","default","min","max","soft_min","soft_max","step","options","override","tags","subtype","size","update","get","set","get_transform","set_transform"],
        "FloatProperty" => &["attr","name","description","translation_context","default","min","max","soft_min","soft_max","step","precision","options","override","tags","subtype","unit","update","get","set","get_transform","set_transform"],
        "FloatVectorProperty" => &["attr","name","description","translation_context","default","min","max","soft_min","soft_max","step","precision","options","override","tags","subtype","unit","size","update","get","set","get_transform","set_transform"],
        "StringProperty" => &["attr","name","description","translation_context","default","maxlen","options","override","tags","subtype","update","get","set","search","search_options"],
        "EnumProperty" => &["attr","items","name","description","translation_context","default","options","override","tags","update","get","set"],
        "PointerProperty" => &["attr","type","name","description","translation_context","options","override","tags","poll","update"],
        "CollectionProperty" => &["attr","type","name","description","translation_context","options","override","tags"],
        "RemoveProperty" => &["attr"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(id: &str, v: i32) -> EnumItem {
        EnumItem { identifier: id.into(), name: id.into(), description: String::new(), icon: 0, value: v }
    }
    #[test] fn numeric_defaults_and_soft_clamp() {
        let p = int_property(PropCommon::default(), 0, 0, 10, -5, 99, defaults::INT_STEP).unwrap();
        match p.kind { PropKind::Int { soft_min, soft_max, .. } =>
            assert_eq!((soft_min, soft_max), (0, 10)), _ => panic!() }
        assert_eq!(defaults::FLOAT_STEP, 3.0); assert_eq!(defaults::FLOAT_PRECISION, 2);
    }
    #[test] fn vector_size_checked() {
        assert!(float_vector_property(PropCommon::default(), vec![0.0, 0.0], -1.0, 1.0,
                                      -1.0, 1.0, 3.0, 2, 3).is_err());
        assert!(bool_vector_property(PropCommon::default(), vec![], 3).is_ok());
    }
    #[test] fn enum_rules() {
        let items = EnumItems::Static(vec![item("A", 0), item("B", 1)]);
        assert!(enum_property(PropCommon::default(), items.clone(),
                              EnumDefault::Identifier("C".into()), false).is_err());
        assert!(enum_property(PropCommon::default(), items.clone(),
                              EnumDefault::Set(BTreeSet::from(["A".into()])), false).is_err());
        assert!(enum_property(PropCommon::default(), items,
                              EnumDefault::Set(BTreeSet::from(["A".into()])), true).is_ok());
        assert!(enum_property(PropCommon::default(), EnumItems::Callable { arity: 1 },
                              EnumDefault::None, false).is_err());
        assert!(enum_property(PropCommon::default(), EnumItems::Callable { arity: 2 },
                              EnumDefault::Identifier("A".into()), false).is_err());
    }
    #[test] fn pointer_collection_and_remove() {
        assert!(pointer_property(PropCommon::default(), "Object", &["ID"], false).is_ok());
        assert!(collection_property(PropCommon::default(), "Object", &["ID"]).is_err());
        let mut dyn_props = BTreeSet::from(["x".to_string()]);
        assert!(remove_property(1, Some("x"), &mut dyn_props).is_ok());
        assert!(remove_property(1, Some("x"), &mut dyn_props).is_err());
        assert_eq!(METHODS.len(), 11);
    }
    #[test] fn callback_arity() {
        assert!(check_callback("update", Some(2)).is_ok());
        assert!(check_callback("get_transform", Some(2)).is_err());
        assert!(string_property(PropCommon::default(), "a\0b", 0, StringEncoding::Str).is_err());
    }
}
