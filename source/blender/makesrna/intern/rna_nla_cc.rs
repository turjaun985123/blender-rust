//! NLA RNA definitions — Rust port of the upstream makesrna file.
//!
//! Registers NlaStrip, NlaTrack and the strip F-Curve / track strip collection structs with their creation and removal functions.
//!
//! The definition surface below (structs, properties, enum item tables,
//! ranges, defaults, flags and update callbacks) mirrors the upstream
//! builder calls in registration order; helper definitions that upstream
//! expands into many structs are expanded here as well. Enum and flag
//! values were resolved against the DNA/RNA headers in the source tree.
//! Runtime accessor/update logic follows the definitions, implemented
//! over local stand-in DNA records.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nla.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1315;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: definition surface complete; runtime callbacks ported over stand-in DNA, but action/slot assignment internals, meta-strip transform flushing, auto-blend state validation and depsgraph/notifier delivery are represented as named effects/inputs rather than executed";

// ---------------------------------------------------------------------------
// Local RNA model.
//
// The upstream file registers struct/property/function definitions with the
// makesrna builder and (in its runtime half) supplies accessor and update
// callbacks. This module keeps the same surface as plain data plus a small
// instance store, so property metadata, enum tables, ranges, defaults,
// flag-bit storage and update notifications behave as declared without
// needing the real RNA runtime, depsgraph or Python layer.
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

/// Kind of an RNA property, mirroring the builder `add_*` entry points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    EnumFlag,
    Pointer,
    Collection,
    BoolArray,
    IntArray,
    FloatArray,
}

/// One entry of an enum property's item table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    /// Numeric value stored in DNA.
    pub value: i64,
    /// Python-facing identifier; empty for separator rows.
    pub identifier: &'static str,
    /// Icon constant name as written upstream (`"0"` for none).
    pub icon: &'static str,
    /// UI label.
    pub name: &'static str,
    /// UI tooltip.
    pub description: &'static str,
}

impl EnumItem {
    pub const fn new(
        value: i64,
        identifier: &'static str,
        icon: &'static str,
        name: &'static str,
        description: &'static str,
    ) -> Self {
        Self { value, identifier, icon, name, description }
    }
    /// Separator rows carry no identifier.
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty()
    }
}

/// Definition of one RNA property (or one function parameter).
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub kind: PropertyKind,
    /// Property subtype constant name (for example `PROP_FACTOR`), or empty.
    pub subtype: &'static str,
    /// Element count for array kinds; 0 when not an array or dynamic.
    pub array_len: i64,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field backing the property, when it has direct SDNA storage.
    pub sdna: &'static str,
    /// Flag-bit expression for boolean properties stored in a bit field.
    pub sdna_flag: &'static str,
    /// Resolved numeric value of `sdna_flag` (0 when there is no flag).
    pub sdna_flag_value: i64,
    /// True when the boolean is the inverse of its flag bit.
    pub sdna_negative: bool,
    /// Hard range; values written through [`Instance::set`] are clamped to it.
    pub range: Option<(f64, f64)>,
    /// Soft (UI slider) range.
    pub soft_range: Option<(f64, f64)>,
    /// UI step, 0 when unspecified.
    pub step: f64,
    /// UI decimal precision, -1 when unspecified.
    pub precision: i64,
    /// Default value expression as written upstream.
    pub default_value: &'static str,
    /// Resolved numeric default when the expression is a plain number or a
    /// known constant.
    pub default_number: Option<f64>,
    /// Remaining builder options, serialized as `name` or `name(args)`.
    pub options: &'static [&'static str],
    /// Update notifier flags and/or callback name, as declared.
    pub update: &'static str,
    /// Accessor callback names from `funcs(...)` (`"nullptr"` for gaps).
    pub funcs: &'static [&'static str],
    /// Enum item table (empty for non-enum kinds and dynamic item lists).
    pub items: &'static [EnumItem],
    /// Name of the upstream enum item table.
    pub items_name: &'static str,
    /// Struct type for pointer/collection properties.
    pub struct_type: &'static str,
    pub translation_context: &'static str,
}

impl PropertyDef {
    pub fn has_option(&self, name: &str) -> bool {
        self.options.iter().any(|o| *o == name || o.starts_with(&format!("{name}(")))
    }
    /// `editable(false)` properties reject writes through the instance store.
    pub fn is_editable(&self) -> bool {
        !self.options.contains(&"editable(false)")
    }
    pub fn is_animatable(&self) -> bool {
        !self.options.contains(&"animatable(false)")
    }
    pub fn is_lib_overridable(&self) -> bool {
        self.has_option("lib_overridable") || self.has_option("overridable_library")
    }
    /// Storage key shared by properties backed by the same DNA field.
    pub fn storage_key(&self) -> &str {
        if self.sdna.is_empty() { self.identifier } else { self.sdna }
    }
    pub fn enum_item(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|i| i.value == value && !i.is_separator())
    }
    pub fn enum_value(&self, identifier: &str) -> Option<i64> {
        self.items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
    }
    /// Whether `value` is a legal stored value for an enum/enum-flag.
    pub fn enum_value_valid(&self, value: i64) -> bool {
        if self.items.is_empty() {
            // Dynamic item list (itemf callback); cannot validate statically.
            return true;
        }
        match self.kind {
            PropertyKind::EnumFlag => {
                let mask: i64 = self.items.iter().fold(0, |acc, i| acc | i.value);
                value & !mask == 0
            }
            _ => self.enum_item(value).is_some(),
        }
    }
    pub fn clamp_int(&self, value: i64) -> i64 {
        match self.range {
            Some((lo, hi)) => value.clamp(lo as i64, hi as i64),
            None => value,
        }
    }
    pub fn clamp_float(&self, value: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
    fn maxlength(&self) -> Option<usize> {
        self.options.iter().find_map(|o| {
            o.strip_prefix("maxlength(")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(|s| s.parse::<usize>().ok())
        })
    }
}

/// Definition of one RNA function on a struct.
#[derive(Clone, Copy, Debug)]
pub struct FunctionDef {
    pub identifier: &'static str,
    /// Runtime callback name; empty for registerable (Python-defined) hooks.
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static [&'static str],
    pub params: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn param(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.params.iter().find(|p| p.identifier == identifier)
    }
    pub fn return_param(&self) -> Option<&'static PropertyDef> {
        self.params.iter().find(|p| p.has_option("function_return"))
    }
}

/// Definition of one RNA struct registered by this file.
#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub identifier: &'static str,
    /// Base struct identifier; may name a struct defined in another file.
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub options: &'static [&'static str],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FunctionDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

/// All structs this file registers, in registration order.
pub fn structs() -> &'static [StructDef] {
    STRUCTS
}

pub fn find_struct(identifier: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.identifier == identifier)
}

/// Look up a property on a struct or, recursively, on bases defined in this
/// same file. Bases from other files stop the search.
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    let mut current = find_struct(struct_name)?;
    loop {
        if let Some(p) = current.property(identifier) {
            return Some(p);
        }
        if current.base.is_empty() {
            return None;
        }
        current = find_struct(current.base)?;
    }
}

/// All properties visible on a struct: base properties first (for bases in
/// this file), with same-named derived properties replacing the base entry.
pub fn all_properties(struct_name: &str) -> Vec<&'static PropertyDef> {
    let mut chain: Vec<&'static StructDef> = Vec::new();
    let mut current = match find_struct(struct_name) {
        Some(s) => s,
        None => return Vec::new(),
    };
    loop {
        chain.push(current);
        if current.base.is_empty() {
            break;
        }
        match find_struct(current.base) {
            Some(b) => current = b,
            None => break,
        }
    }
    let mut out: Vec<&'static PropertyDef> = Vec::new();
    for s in chain.iter().rev() {
        for p in s.properties {
            if let Some(slot) = out.iter_mut().find(|q| q.identifier == p.identifier) {
                *slot = p;
            } else {
                out.push(p);
            }
        }
    }
    out
}

/// A stored property value in the local instance model. Pointers and
/// collections hold the *names* of the referenced stand-in objects.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Enum(i64),
    BoolArray(Vec<bool>),
    IntArray(Vec<i64>),
    FloatArray(Vec<f64>),
    Pointer(Option<String>),
    Collection(Vec<String>),
}

impl Value {
    pub fn as_bool(&self) -> Option<bool> {
        match self { Value::Bool(v) => Some(*v), _ => None }
    }
    pub fn as_int(&self) -> Option<i64> {
        match self { Value::Int(v) | Value::Enum(v) => Some(*v), _ => None }
    }
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(v) => Some(*v),
            Value::Int(v) => Some(*v as f64),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::String(v) => Some(v), _ => None }
    }
}

/// Record of a property write's declared update notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateEffect {
    pub property: String,
    /// Notifier flags and/or update callback name from the definition.
    pub update: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccessError {
    UnknownStruct(String),
    UnknownProperty(String),
    NotEditable(String),
    TypeMismatch { property: String, expected: PropertyKind },
    InvalidEnumValue { property: String, value: i64 },
    ArrayLength { property: String, expected: i64, got: usize },
    StringTooLong { property: String, max: usize },
}

/// A stand-in instance of one registered struct. Storage is keyed by DNA
/// field where the definition declares one, so alias properties and flag
/// booleans sharing a bit field observe each other's writes, as in DNA.
#[derive(Clone, Debug)]
pub struct Instance {
    pub struct_name: String,
    storage: BTreeMap<String, Value>,
    /// Update notifications produced by writes, in order.
    pub effects: Vec<UpdateEffect>,
}

impl Instance {
    pub fn new(struct_name: &str) -> Result<Self, AccessError> {
        if find_struct(struct_name).is_none() {
            return Err(AccessError::UnknownStruct(struct_name.to_string()));
        }
        let mut inst = Self {
            struct_name: struct_name.to_string(),
            storage: BTreeMap::new(),
            effects: Vec::new(),
        };
        for prop in all_properties(struct_name) {
            let key = prop.storage_key().to_string();
            if prop.sdna_flag_value != 0 {
                inst.storage.entry(key).or_insert(Value::Int(0));
            } else if !inst.storage.contains_key(&key) {
                inst.storage.insert(key, default_value(prop));
            }
        }
        Ok(inst)
    }

    fn def(&self, identifier: &str) -> Result<&'static PropertyDef, AccessError> {
        find_property(&self.struct_name, identifier)
            .ok_or_else(|| AccessError::UnknownProperty(identifier.to_string()))
    }

    pub fn get(&self, identifier: &str) -> Result<Value, AccessError> {
        let prop = self.def(identifier)?;
        if prop.sdna_flag_value != 0 {
            let mask = match self.storage.get(prop.storage_key()) {
                Some(Value::Int(v)) => *v,
                _ => 0,
            };
            let set = mask & prop.sdna_flag_value != 0;
            return Ok(Value::Bool(set ^ prop.sdna_negative));
        }
        Ok(self
            .storage
            .get(prop.storage_key())
            .cloned()
            .unwrap_or_else(|| default_value(prop)))
    }

    /// Write a value with RNA semantics: type check, editable check, range
    /// clamping, enum validation, string/array length limits, flag-bit
    /// update, and recording of the declared update notification.
    pub fn set(&mut self, identifier: &str, value: Value) -> Result<UpdateEffect, AccessError> {
        let prop = self.def(identifier)?;
        if !prop.is_editable() {
            return Err(AccessError::NotEditable(identifier.to_string()));
        }
        self.set_unchecked(prop, value)
    }

    /// Like [`Instance::set`] but bypasses the editable check, for the
    /// runtime callbacks in this file that write read-only DNA fields.
    pub fn set_internal(&mut self, identifier: &str, value: Value) -> Result<UpdateEffect, AccessError> {
        let prop = self.def(identifier)?;
        self.set_unchecked(prop, value)
    }

    fn set_unchecked(&mut self, prop: &'static PropertyDef, value: Value) -> Result<UpdateEffect, AccessError> {
        let checked = check_value(prop, value)?;
        if prop.sdna_flag_value != 0 {
            let want = checked.as_bool().unwrap_or(false) ^ prop.sdna_negative;
            let entry = self
                .storage
                .entry(prop.storage_key().to_string())
                .or_insert(Value::Int(0));
            if let Value::Int(mask) = entry {
                if want {
                    *mask |= prop.sdna_flag_value;
                } else {
                    *mask &= !prop.sdna_flag_value;
                }
            }
        } else {
            self.storage.insert(prop.storage_key().to_string(), checked);
        }
        let effect = UpdateEffect {
            property: prop.identifier.to_string(),
            update: prop.update.to_string(),
        };
        self.effects.push(effect.clone());
        Ok(effect)
    }

    pub fn get_bool(&self, identifier: &str) -> bool {
        self.get(identifier).ok().and_then(|v| v.as_bool()).unwrap_or(false)
    }
    pub fn get_int(&self, identifier: &str) -> i64 {
        self.get(identifier).ok().and_then(|v| v.as_int()).unwrap_or(0)
    }
    pub fn get_float(&self, identifier: &str) -> f64 {
        self.get(identifier).ok().and_then(|v| v.as_float()).unwrap_or(0.0)
    }
    pub fn get_string(&self, identifier: &str) -> String {
        self.get(identifier)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }
    /// Raw stored value by DNA field name, for runtime callbacks that work
    /// directly on the stand-in DNA layout.
    pub fn raw(&self, sdna_field: &str) -> Option<&Value> {
        self.storage.get(sdna_field)
    }
    pub fn set_raw(&mut self, sdna_field: &str, value: Value) {
        self.storage.insert(sdna_field.to_string(), value);
    }
}

fn check_value(prop: &PropertyDef, value: Value) -> Result<Value, AccessError> {
    let mismatch = || AccessError::TypeMismatch {
        property: prop.identifier.to_string(),
        expected: prop.kind,
    };
    let out = match (prop.kind, value) {
        (PropertyKind::Bool, Value::Bool(v)) => Value::Bool(v),
        (PropertyKind::Int, Value::Int(v)) => Value::Int(prop.clamp_int(v)),
        (PropertyKind::Float, Value::Float(v)) => Value::Float(prop.clamp_float(v)),
        (PropertyKind::Float, Value::Int(v)) => Value::Float(prop.clamp_float(v as f64)),
        (PropertyKind::String, Value::String(v)) => {
            if let Some(max) = prop.maxlength() {
                // RNA maxlength counts the terminating NUL.
                if v.len() >= max && max > 0 {
                    return Err(AccessError::StringTooLong {
                        property: prop.identifier.to_string(),
                        max,
                    });
                }
            }
            Value::String(v)
        }
        (PropertyKind::Enum, Value::Enum(v)) | (PropertyKind::Enum, Value::Int(v)) => {
            if !prop.enum_value_valid(v) {
                return Err(AccessError::InvalidEnumValue {
                    property: prop.identifier.to_string(),
                    value: v,
                });
            }
            Value::Enum(v)
        }
        (PropertyKind::EnumFlag, Value::Enum(v)) | (PropertyKind::EnumFlag, Value::Int(v)) => {
            if !prop.enum_value_valid(v) {
                return Err(AccessError::InvalidEnumValue {
                    property: prop.identifier.to_string(),
                    value: v,
                });
            }
            Value::Enum(v)
        }
        (PropertyKind::Pointer, Value::Pointer(v)) => {
            if v.is_none() && prop.has_option("never_null") {
                return Err(mismatch());
            }
            Value::Pointer(v)
        }
        (PropertyKind::Collection, Value::Collection(v)) => Value::Collection(v),
        (PropertyKind::BoolArray, Value::BoolArray(v)) => {
            check_len(prop, v.len())?;
            Value::BoolArray(v)
        }
        (PropertyKind::IntArray, Value::IntArray(v)) => {
            check_len(prop, v.len())?;
            Value::IntArray(v.into_iter().map(|x| prop.clamp_int(x)).collect())
        }
        (PropertyKind::FloatArray, Value::FloatArray(v)) => {
            check_len(prop, v.len())?;
            Value::FloatArray(v.into_iter().map(|x| prop.clamp_float(x)).collect())
        }
        _ => return Err(mismatch()),
    };
    Ok(out)
}

fn check_len(prop: &PropertyDef, got: usize) -> Result<(), AccessError> {
    if prop.array_len > 0 && got as i64 != prop.array_len {
        return Err(AccessError::ArrayLength {
            property: prop.identifier.to_string(),
            expected: prop.array_len,
            got,
        });
    }
    Ok(())
}

/// The value a fresh instance holds for `prop`: the declared default when
/// there is one, otherwise the zero value for the kind (clamped to range;
/// for enums, 0 when that is a valid item, else the first item).
pub fn default_value(prop: &PropertyDef) -> Value {
    let num = prop.default_number;
    match prop.kind {
        PropertyKind::Bool => Value::Bool(num.map(|v| v != 0.0).unwrap_or(false)),
        PropertyKind::Int => Value::Int(prop.clamp_int(num.map(|v| v as i64).unwrap_or(0))),
        PropertyKind::Float => Value::Float(prop.clamp_float(num.unwrap_or(0.0))),
        PropertyKind::String => {
            let raw = prop.default_value.trim_matches('"');
            if prop.default_value.starts_with('"') {
                Value::String(raw.to_string())
            } else {
                Value::String(String::new())
            }
        }
        PropertyKind::Enum | PropertyKind::EnumFlag => {
            if let Some(v) = num {
                Value::Enum(v as i64)
            } else if prop.enum_item(0).is_some() || prop.items.is_empty() {
                Value::Enum(0)
            } else {
                Value::Enum(prop.items.iter().find(|i| !i.is_separator()).map(|i| i.value).unwrap_or(0))
            }
        }
        PropertyKind::Pointer => Value::Pointer(None),
        PropertyKind::Collection => Value::Collection(Vec::new()),
        PropertyKind::BoolArray => {
            Value::BoolArray(vec![num.map(|v| v != 0.0).unwrap_or(false); prop.array_len.max(0) as usize])
        }
        PropertyKind::IntArray => {
            Value::IntArray(vec![prop.clamp_int(num.map(|v| v as i64).unwrap_or(0)); prop.array_len.max(0) as usize])
        }
        PropertyKind::FloatArray => {
            // Array defaults are written as `{a, b, c}` upstream.
            let parsed: Vec<f64> = prop
                .default_value
                .trim()
                .trim_start_matches('{')
                .trim_end_matches('}')
                .split(',')
                .filter_map(|s| s.trim().trim_end_matches('f').parse::<f64>().ok())
                .collect();
            if !parsed.is_empty() {
                Value::FloatArray(parsed.into_iter().map(|v| prop.clamp_float(v)).collect())
            } else {
                Value::FloatArray(vec![prop.clamp_float(num.unwrap_or(0.0)); prop.array_len.max(0) as usize])
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Registered structs, in upstream registration order.
// ---------------------------------------------------------------------------

pub static STRUCTS: &[StructDef] = &[
    StructDef {
        identifier: "NlaTrack",
        base: "",
        label: "NLA Track",
        description: "An animation layer containing Actions referenced as NLA strips",
        sdna: "",
        icon: "ICON_NLA",
        options: &["path_func(\"rna_NlaTrack_path\")"],
        properties: &[
            PropertyDef {
                identifier: "strips",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "NLA Strips",
                description: "NLA Strips on this NLA-track",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["overridable_library", "srna(NlaStrips)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "NlaStrips",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_override_data",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Override Track",
                description: "In a local override data, whether this NLA track comes from the linked reference data, or is local to the override",
                sdna: "flag",
                sdna_flag: "NLATRACK_OVERRIDELIBRARY_LOCAL",
                sdna_flag_value: 65536,
                sdna_negative: true,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "name",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Name",
                description: "",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "name_property"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "active",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Active",
                description: "NLA Track is active",
                sdna: "flag",
                sdna_flag: "NLATRACK_ACTIVE",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "editable(false)"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_solo",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Solo",
                description: "NLA Track is evaluated itself (i.e. active Action and all other NLA Tracks in the same AnimData block are disabled)",
                sdna: "flag",
                sdna_flag: "NLATRACK_SOLO",
                sdna_flag_value: 8,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaTrack_solo_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "select",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Select",
                description: "NLA Track is selected",
                sdna: "flag",
                sdna_flag: "NLATRACK_SELECTED",
                sdna_flag_value: 2,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "mute",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Muted",
                description: "Disable NLA Track evaluation",
                sdna: "flag",
                sdna_flag: "NLATRACK_MUTED",
                sdna_flag_value: 4,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "lock",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Locked",
                description: "NLA Track is locked",
                sdna: "flag",
                sdna_flag: "NLATRACK_PROTECTED",
                sdna_flag_value: 16,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NlaStrips",
        base: "",
        label: "NLA Strips",
        description: "Collection of NLA Strips",
        sdna: "NlaTrack",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[
            FunctionDef {
                identifier: "new",
                callback: "rna_NlaStrip_new_clip",
                description: "Add a new Action-Clip strip to the track",
                options: &["use_self_id", "use_main", "use_context", "use_reports"],
                params: &[
                PropertyDef {
                    identifier: "name",
                    kind: PropertyKind::String,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "Name for the NLA Strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "\"NlaStrip\"",
                    default_number: None,
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "start",
                    kind: PropertyKind::Int,
                    subtype: "",
                    array_len: 0,
                    label: "Start Frame",
                    description: "Start frame for this strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((-2147483648.0, 2147483647.0)),
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "action",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "Action to assign to this strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["never_null", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Action",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "strip",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "New NLA Strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["never_null", "function_return"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "NlaStrip",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "new_sound",
                callback: "rna_NlaStrip_new_sound",
                description: "Add a new Sound strip to the track",
                options: &["use_self_id", "use_main", "use_context", "use_reports"],
                params: &[
                PropertyDef {
                    identifier: "name",
                    kind: PropertyKind::String,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "Name for the NLA Strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "\"NlaStrip\"",
                    default_number: None,
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "start",
                    kind: PropertyKind::Int,
                    subtype: "",
                    array_len: 0,
                    label: "Start Frame",
                    description: "Start frame for this strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((-2147483648.0, 2147483647.0)),
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "strip",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "New NLA Strip",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["never_null", "function_return"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "NlaStrip",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "remove",
                callback: "rna_NlaStrip_remove",
                description: "Remove a NLA Strip",
                options: &["use_self_id", "use_main", "use_context", "use_reports"],
                params: &[
                PropertyDef {
                    identifier: "strip",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "NLA Strip to remove",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["never_null", "required", "rna_pointer_ref"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "NlaStrip",
                    translation_context: "",
                },
                ],
            },
        ],
    },
    StructDef {
        identifier: "NlaStrip",
        base: "",
        label: "NLA Strip",
        description: "A container referencing an existing Action",
        sdna: "",
        icon: "ICON_NLA",
        options: &["path_func(\"rna_NlaStrip_path\")"],
        properties: &[
            PropertyDef {
                identifier: "name",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Name",
                description: "",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "name_property"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &["nullptr", "nullptr", "rna_NlaStrip_name_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Type",
                description: "Type of NLA Strip",
                sdna: "type",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "editable(false)"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "CLIP", "0", "Action Clip", "NLA Strip references some Action"),
                    EnumItem::new(1, "TRANSITION", "0", "Transition", "NLA Strip 'transitions' between adjacent strips"),
                    EnumItem::new(2, "META", "0", "Meta", "NLA Strip acts as a container for adjacent strips"),
                    EnumItem::new(3, "SOUND", "0", "Sound Clip", "NLA Strip representing a sound event for speakers"),
                ],
                items_name: "prop_type_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_ID_ACTION",
            },
            PropertyDef {
                identifier: "extrapolation",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Extrapolation",
                description: "Action to take for gaps past the strip extents",
                sdna: "extendmode",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(2, "NOTHING", "0", "Nothing", "Strip has no influence past its extents"),
                    EnumItem::new(0, "HOLD", "0", "Hold", "Hold the first frame if no previous strips in track, and always hold last frame"),
                    EnumItem::new(1, "HOLD_FORWARD", "0", "Hold Forward", "Only hold last frame"),
                ],
                items_name: "rna_enum_nla_mode_extend_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "blend_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Blending",
                description: "Method used for combining strip's result with accumulated result",
                sdna: "blendmode",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "REPLACE", "0", "Replace", "The strip values replace the accumulated results by amount specified by influence"),
                    EnumItem::new(4, "COMBINE", "0", "Combine", "The strip values are combined with accumulated results by appropriately using addition, multiplication, or quaternion math, based on channel type"),
                    EnumItem::new(1, "ADD", "0", "Add", "Weighted result of strip is added to the accumulated results"),
                    EnumItem::new(2, "SUBTRACT", "0", "Subtract", "Weighted result of strip is removed from the accumulated results"),
                    EnumItem::new(3, "MULTIPLY", "0", "Multiply", "Weighted result of strip is multiplied with the accumulated results"),
                ],
                items_name: "rna_enum_nla_mode_blend_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Start Frame",
                description: "",
                sdna: "start",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "override_no_comparison"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_start_frame_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_end",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "End Frame",
                description: "",
                sdna: "end",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "override_no_comparison"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_end_frame_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start_raw",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Start Frame (raw value)",
                description: "Same as frame_start, except that any value can be set, including ones that create an invalid state",
                sdna: "start",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_end_raw",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "End Frame (raw value)",
                description: "Same as frame_end, except that any value can be set, including ones that create an invalid state",
                sdna: "end",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start_ui",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Start Frame (manipulated from UI)",
                description: "Start frame of the NLA strip. Note: changing this value also updates the value of the strip's end frame. If only the start frame should be changed, see the \"frame_start\" property instead.",
                sdna: "start",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "override_ignore"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_frame_start_ui_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_end_ui",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "End Frame (manipulated from UI)",
                description: "End frame of the NLA strip. Note: changing this value also updates the value of the strip's repeats or its action's end frame. If only the end frame should be changed, see the \"frame_end\" property instead.",
                sdna: "end",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "override_ignore"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_frame_end_ui_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "blend_in",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Blend In",
                description: "Number of frames at start of strip to fade in influence",
                sdna: "blendin",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaStrip_blend_in_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "blend_out",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Blend Out",
                description: "",
                sdna: "blendout",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaStrip_blend_out_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_auto_blend",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Auto Blend In/Out",
                description: "Number of frames for Blending In/Out is automatically determined from overlapping strips",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_AUTO_BLENDS",
                sdna_flag_value: 1024,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaStrip_use_auto_blend_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Action",
                description: "Action referenced by this strip",
                sdna: "act",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "editable", "editable_func(\"rna_NlaStrip_action_editable\")"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_dependency_update\"",
                funcs: &["nullptr", "rna_NlaStrip_action_set", "nullptr", "rna_Action_id_poll"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action_slot_handle",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Action Slot Handle",
                description: "A number that identifies which sub-set of the Action is considered to be for this NLA strip",
                sdna: "action_slot_handle",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "overridable_library", "override_funcs(\"rna_NlaStrip_action_slot_handle_override_diff\", nullptr, nullptr)"],
                update: "NC_ANIMATION | ND_NLA_ACTCHANGE, \"rna_NlaStrip_dependency_update\"",
                funcs: &["nullptr", "rna_NlaStrip_action_slot_handle_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "last_slot_identifier",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Last Action Slot Identifier",
                description: "The identifier of the most recently assigned action slot. The slot identifies which sub-set of the Action is considered to be for this strip, and its identifier is used to find the right slot when assigning an Action.",
                sdna: "last_slot_identifier",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action_slot",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Action Slot",
                description: "The slot identifies which sub-set of the Action is considered to be for this strip, and its name is used to find the right slot when assigning another Action",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "editable", "animatable(false)", "override_ignore"],
                update: "NC_ANIMATION | ND_NLA_ACTCHANGE, \"rna_NlaStrip_dependency_update\"",
                funcs: &["rna_NlaStrip_action_slot_get", "rna_NlaStrip_action_slot_set"],
                items: &[],
                items_name: "",
                struct_type: "ActionSlot",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action_suitable_slots",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "Action Slots",
                description: "The list of action slots suitable for this NLA strip",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "",
                funcs: &["rna_iterator_nlastrip_action_suitable_slots_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_dereference_get"],
                items: &[],
                items_name: "",
                struct_type: "ActionSlot",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action_frame_start",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Action Start Frame",
                description: "First frame from action to use",
                sdna: "actstart",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_action_start_frame_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "action_frame_end",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Action End Frame",
                description: "Last frame from action to use",
                sdna: "actend",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_action_end_frame_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "repeat",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Repeat",
                description: "Number of times to repeat the action range",
                sdna: "repeat",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.1, 1000.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1.0f",
                default_number: Some(1.0),
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_repeat_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "scale",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Scale",
                description: "Scaling factor for action",
                sdna: "scale",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0001, 1000.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1.0f",
                default_number: Some(1.0),
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &["nullptr", "rna_NlaStrip_scale_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "fcurves",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "F-Curves",
                description: "F-Curves for controlling the strip's influence and timing",
                sdna: "fcurves",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "srna(NlaStripFCurves)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "NlaStripFCurves",
                translation_context: "",
            },
            PropertyDef {
                identifier: "modifiers",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "Modifiers",
                description: "Modifiers affecting all the F-Curves in the referenced Action",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "FModifier",
                translation_context: "",
            },
            PropertyDef {
                identifier: "strips",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "NLA Strips",
                description: "NLA Strips that this strip acts as a container for (if it is of type Meta)",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "NlaStrip",
                translation_context: "",
            },
            PropertyDef {
                identifier: "influence",
                kind: PropertyKind::Float,
                subtype: "PROP_FACTOR",
                array_len: 0,
                label: "Influence",
                description: "Amount the strip contributes to the current result",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 1.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "strip_time",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Strip Time",
                description: "Frame of referenced Action to evaluate",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_animated_influence",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Animated Influence",
                description: "Influence setting is controlled by an F-Curve rather than automatically determined",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_USR_INFLUENCE",
                sdna_flag_value: 32,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaStrip_animated_influence_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_animated_time",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Animated Strip Time",
                description: "Strip time is controlled by an F-Curve rather than automatically determined",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_USR_TIME",
                sdna_flag_value: 64,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &["nullptr", "rna_NlaStrip_animated_time_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_animated_time_cyclic",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Cyclic Strip Time",
                description: "Cycle the animated time within the action start and end",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_USR_TIME_CYCLIC",
                sdna_flag_value: 128,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_transform_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "active",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Active",
                description: "NLA Strip is active",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_ACTIVE",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "editable(false)"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "select",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Select",
                description: "NLA Strip is selected",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_SELECT",
                sdna_flag_value: 2,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "mute",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Mute",
                description: "Disable NLA Strip evaluation",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_MUTED",
                sdna_flag_value: 4096,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable", "icon(ICON_CHECKBOX_HLT)"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_reverse",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Reversed",
                description: "NLA Strip is played back in reverse order (only when timing is automatically determined)",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_REVERSE",
                sdna_flag_value: 2048,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_sync_length",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Sync Action Length",
                description: "Update range of frames referenced from action after tweaking strip and its keyframes",
                sdna: "flag",
                sdna_flag: "NLASTRIP_FLAG_SYNC_LENGTH",
                sdna_flag_value: 512,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_ANIMATION | ND_NLA | NA_EDITED, \"rna_NlaStrip_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NlaStripFCurves",
        base: "",
        label: "NLA-Strip F-Curves",
        description: "Collection of NLA strip F-Curves",
        sdna: "NlaStrip",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[
            FunctionDef {
                identifier: "find",
                callback: "rna_NlaStrip_fcurve_find",
                description: "Find an F-Curve. Note that this function performs a linear scan of all F-Curves in the NLA strip.",
                options: &["use_reports"],
                params: &[
                PropertyDef {
                    identifier: "data_path",
                    kind: PropertyKind::String,
                    subtype: "",
                    array_len: 0,
                    label: "Data Path",
                    description: "F-Curve data path",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["lib_overridable", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "index",
                    kind: PropertyKind::Int,
                    subtype: "",
                    array_len: 0,
                    label: "Index",
                    description: "Array index",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 2147483647.0)),
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["lib_overridable"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "fcurve",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "The found F-Curve, or None if it doesn't exist",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "",
                    default_number: None,
                    options: &["lib_overridable", "function_return"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "FCurve",
                    translation_context: "",
                },
                ],
            },
        ],
    },
];

/// Every runtime callback name the definitions reference (accessors,
/// update functions, item generators, polls and function callbacks).
pub static CALLBACKS: &[&str] = &[
    "rna_Action_id_poll",
    "rna_NlaStrip_action_editable",
    "rna_NlaStrip_action_end_frame_set",
    "rna_NlaStrip_action_set",
    "rna_NlaStrip_action_slot_get",
    "rna_NlaStrip_action_slot_handle_override_diff",
    "rna_NlaStrip_action_slot_handle_set",
    "rna_NlaStrip_action_slot_set",
    "rna_NlaStrip_action_start_frame_set",
    "rna_NlaStrip_animated_influence_set",
    "rna_NlaStrip_animated_time_set",
    "rna_NlaStrip_blend_in_set",
    "rna_NlaStrip_blend_out_set",
    "rna_NlaStrip_dependency_update",
    "rna_NlaStrip_end_frame_set",
    "rna_NlaStrip_fcurve_find",
    "rna_NlaStrip_frame_end_ui_set",
    "rna_NlaStrip_frame_start_ui_set",
    "rna_NlaStrip_name_set",
    "rna_NlaStrip_new_clip",
    "rna_NlaStrip_new_sound",
    "rna_NlaStrip_path",
    "rna_NlaStrip_remove",
    "rna_NlaStrip_repeat_set",
    "rna_NlaStrip_scale_set",
    "rna_NlaStrip_start_frame_set",
    "rna_NlaStrip_transform_update",
    "rna_NlaStrip_update",
    "rna_NlaStrip_use_auto_blend_set",
    "rna_NlaTrack_path",
    "rna_NlaTrack_solo_set",
    "rna_iterator_array_dereference_get",
    "rna_iterator_array_end",
    "rna_iterator_array_next",
    "rna_iterator_nlastrip_action_suitable_slots_begin",
    "rna_pointer_ref",
];

/// Classify a referenced callback by the role its name declares.
pub fn callback_kind(name: &str) -> &'static str {
    if name.ends_with("_itemf") {
        "enum-items"
    } else if name.ends_with("_update") || name.contains("_update_") {
        "update"
    } else if name.ends_with("_get") || name.ends_with("_length") {
        "getter"
    } else if name.ends_with("_set") {
        "setter"
    } else if name.ends_with("_poll") {
        "poll"
    } else if name.ends_with("_path") {
        "path"
    } else if name.ends_with("_refine") {
        "refine"
    } else if name.contains("_range") || name.contains("_precision") {
        "range"
    } else if name.ends_with("_default") {
        "default"
    } else {
        "function"
    }
}


// ---------------------------------------------------------------------------
// Runtime callbacks (stand-in DNA).
//
// A track is a Vec of strips; neighbour limits that upstream computes from
// the linked list are derived from the same ordering here. Depsgraph and
// notifier side effects are returned as named tags.
// ---------------------------------------------------------------------------

/// Minimum strip length the frame setters preserve.
pub const NLASTRIP_MIN_LEN_THRESH: f32 = 0.1;
/// Strip type values (`NLASTRIP_TYPE_*`).
pub const NLASTRIP_TYPE_CLIP: i64 = 0;
pub const NLASTRIP_TYPE_TRANSITION: i64 = 1;
pub const NLASTRIP_TYPE_META: i64 = 2;
pub const NLASTRIP_TYPE_SOUND: i64 = 3;
/// Frame limits (`MINAFRAME` / `MAXFRAME`).
pub const MINAFRAME: f32 = -1_048_574.0;
pub const MAXFRAME: f32 = 1_048_574.0;

/// Stand-in `NlaStrip`.
#[derive(Clone, Debug)]
pub struct NlaStripData {
    pub name: String,
    pub strip_type: i64,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub scale: f32,
    pub repeat: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub use_auto_blends: bool,
    pub animated_influence: bool,
    pub animated_time: bool,
    /// Name of the assigned action, if any.
    pub action: Option<String>,
    pub action_slot_handle: i64,
    pub last_slot_identifier: String,
    /// F-Curves as `(data_path, array_index)` pairs.
    pub fcurves: Vec<(String, i64)>,
}

impl Default for NlaStripData {
    fn default() -> Self {
        Self {
            name: String::new(),
            strip_type: NLASTRIP_TYPE_CLIP,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            scale: 1.0,
            repeat: 1.0,
            blendin: 0.0,
            blendout: 0.0,
            use_auto_blends: false,
            animated_influence: false,
            animated_time: false,
            action: None,
            action_slot_handle: 0,
            last_slot_identifier: String::new(),
            fcurves: Vec::new(),
        }
    }
}

/// Stand-in `NlaTrack`.
#[derive(Clone, Debug, Default)]
pub struct NlaTrackData {
    pub name: String,
    pub solo: bool,
    pub strips: Vec<NlaStripData>,
}

/// Escape a name for embedding in an RNA path (quotes and backslashes).
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Make `name` unique among `existing` by appending `.001`, `.002`, ...
/// (the uniquename step the name setters run after copying).
pub fn uniquename(existing: &[String], name: &str) -> String {
    if !existing.iter().any(|n| n == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|n| n == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// `rna_NlaStrip_name_set`: copy, then validate uniqueness across all
/// tracks of the owner when owner info is available.
pub fn nla_strip_name_set(tracks: &mut [NlaTrackData], track: usize, strip: usize, value: &str) {
    tracks[track].strips[strip].name = value.to_string();
    let others: Vec<String> = tracks
        .iter()
        .enumerate()
        .flat_map(|(ti, t)| {
            t.strips.iter().enumerate().filter_map(move |(si, s)| {
                if ti == track && si == strip { None } else { Some(s.name.clone()) }
            })
        })
        .collect();
    let unique = uniquename(&others, value);
    tracks[track].strips[strip].name = unique;
}

/// `rna_NlaStrip_path`: empty when the strip is not found in the tracks.
pub fn nla_strip_path(tracks: &[NlaTrackData], strip_name: &str) -> String {
    for track in tracks {
        for strip in &track.strips {
            if strip.name == strip_name {
                return format!(
                    "animation_data.nla_tracks[\"{}\"].strips[\"{}\"]",
                    escape_path_name(&track.name),
                    escape_path_name(&strip.name)
                );
            }
        }
    }
    String::new()
}

/// `rna_NlaTrack_path`.
pub fn nla_track_path(track_name: &str, has_animdata: bool) -> String {
    if !has_animdata {
        return String::new();
    }
    format!("animation_data.nla_tracks[\"{}\"]", escape_path_name(track_name))
}

/// Frame limit from the previous strip: its end, or the global minimum.
/// Transition neighbours glue to the strip, which the setters handle by
/// moving the transition's far edge.
fn limit_from_previous(strips: &[NlaStripData], index: usize) -> f32 {
    if index == 0 {
        MINAFRAME
    } else {
        strips[index - 1].end
    }
}
fn limit_to_next(strips: &[NlaStripData], index: usize) -> f32 {
    if index + 1 >= strips.len() {
        MAXFRAME
    } else {
        strips[index + 1].start
    }
}

/// `rna_NlaStrip_start_frame_set`.
pub fn nla_strip_start_frame_set(strips: &mut [NlaStripData], index: usize, value: f32) {
    let limit_prev = limit_from_previous(strips, index);
    let limit_next = limit_to_next(strips, index);
    let mut value = value.clamp(limit_prev, limit_next);
    strips[index].start = value;
    if strips[index].start > strips[index].end - NLASTRIP_MIN_LEN_THRESH {
        if strips[index].start + NLASTRIP_MIN_LEN_THRESH > limit_next {
            strips[index].end = limit_next;
            value = strips[index].end - NLASTRIP_MIN_LEN_THRESH;
            strips[index].start = value;
        }
    }
    if index > 0 && strips[index - 1].strip_type == NLASTRIP_TYPE_TRANSITION {
        let start = strips[index].start;
        strips[index - 1].end = start;
    }
}

/// `rna_NlaStrip_frame_start_ui_set`: translate, preserving length
/// (except transitions, whose end stays).
pub fn nla_strip_frame_start_ui_set(strips: &mut [NlaStripData], index: usize, value: f32) {
    let striplen = strips[index].end - strips[index].start;
    let limit_prev = limit_from_previous(strips, index);
    let limit_next = limit_to_next(strips, index) - striplen;
    let value = value.clamp(limit_prev, limit_next);
    strips[index].start = value;
    if strips[index].strip_type != NLASTRIP_TYPE_TRANSITION {
        strips[index].end = strips[index].start + striplen;
    }
    if index > 0 && strips[index - 1].strip_type == NLASTRIP_TYPE_TRANSITION {
        let start = strips[index].start;
        strips[index - 1].end = start;
    }
    if index + 1 < strips.len() && strips[index + 1].strip_type == NLASTRIP_TYPE_TRANSITION {
        let end = strips[index].end;
        strips[index + 1].start = end;
    }
}

/// `rna_NlaStrip_end_frame_set`.
pub fn nla_strip_end_frame_set(strips: &mut [NlaStripData], index: usize, value: f32) {
    let limit_prev = limit_from_previous(strips, index);
    let limit_next = limit_to_next(strips, index);
    let value = value.clamp(limit_prev, limit_next);
    strips[index].end = value;
    if strips[index].end < strips[index].start + NLASTRIP_MIN_LEN_THRESH {
        if strips[index].end - NLASTRIP_MIN_LEN_THRESH < limit_prev {
            strips[index].start = limit_prev;
            strips[index].end = strips[index].start + NLASTRIP_MIN_LEN_THRESH;
        }
    }
    if index + 1 < strips.len() && strips[index + 1].strip_type == NLASTRIP_TYPE_TRANSITION {
        let end = strips[index].end;
        strips[index + 1].start = end;
    }
}

/// `rna_NlaStrip_frame_end_ui_set`: resize, adjusting the action range
/// (repeat 1) or the repeat count (otherwise) for clip/sound strips.
pub fn nla_strip_frame_end_ui_set(strips: &mut [NlaStripData], index: usize, value: f32) {
    let old_end = strips[index].end;
    let limit_prev = strips[index].start + NLASTRIP_MIN_LEN_THRESH;
    let limit_next = limit_to_next(strips, index);
    let value = value.clamp(limit_prev, limit_next);
    strips[index].end = value;
    if index + 1 < strips.len() && strips[index + 1].strip_type == NLASTRIP_TYPE_TRANSITION {
        strips[index + 1].start = value;
    }
    let strip = &mut strips[index];
    if strip.strip_type == NLASTRIP_TYPE_CLIP || strip.strip_type == NLASTRIP_TYPE_SOUND {
        // Non-zero action length, as the upstream helper guarantees.
        let actlen = (strip.actend - strip.actstart).abs().max(1.0);
        let action_length_delta = (old_end - strip.end) / strip.scale;
        if (strip.repeat - 1.0).abs() < f32::EPSILON {
            if (action_length_delta - actlen).abs() < f32::EPSILON {
                strip.actend = strip.actstart + 1.0;
                strip.end += 1.0;
            } else if action_length_delta < actlen {
                strip.actend -= action_length_delta;
            }
        } else {
            strip.repeat -= action_length_delta / actlen;
        }
    }
}

/// Recalculate strip bounds from action range, scale and repeat:
/// `end = start + (actend - actstart) * scale * repeat`. This is the
/// invariant the scale/repeat/action-frame setters restore upstream.
pub fn nla_strip_recalculate_bounds(strip: &mut NlaStripData) {
    let action_len = (strip.actend - strip.actstart).abs();
    strip.end = strip.start + action_len * strip.scale * strip.repeat;
}

/// `rna_NlaStrip_scale_set` (clamped to the definition's range).
pub fn nla_strip_scale_set(strip: &mut NlaStripData, value: f32) {
    strip.scale = value.clamp(0.0001, 1000.0);
    nla_strip_recalculate_bounds(strip);
}

/// `rna_NlaStrip_repeat_set`.
pub fn nla_strip_repeat_set(strip: &mut NlaStripData, value: f32) {
    strip.repeat = value.clamp(0.01, 1000.0);
    nla_strip_recalculate_bounds(strip);
}

/// `rna_NlaStrip_blend_in_set`: limited by strip length minus blend-out.
pub fn nla_strip_blend_in_set(strip: &mut NlaStripData, value: f32) {
    let len = (strip.end - strip.start) - strip.blendout;
    strip.blendin = value.clamp(0.0, len.max(0.0));
}

/// `rna_NlaStrip_blend_out_set`: limited by length and blend-in overlap.
pub fn nla_strip_blend_out_set(strip: &mut NlaStripData, value: f32) {
    let len = strip.end - strip.start;
    let mut value = value.clamp(0.0, len.max(0.0));
    if len - value < strip.blendin {
        value = len - strip.blendin;
    }
    strip.blendout = value;
}

/// `rna_NlaStrip_use_auto_blend_set`: disabling also clears both blends.
/// Returns whether state validation must run (enabling with an owner).
pub fn nla_strip_use_auto_blend_set(strip: &mut NlaStripData, value: bool, has_owner: bool) -> bool {
    if value {
        strip.use_auto_blends = true;
        has_owner
    } else {
        strip.use_auto_blends = false;
        strip.blendin = 0.0;
        strip.blendout = 0.0;
        false
    }
}

/// `rna_NlaStrip_action_set`: `None` unassigns; assignment can fail when
/// the action is unsuitable, reported by the caller.
pub fn nla_strip_action_set(
    strip: &mut NlaStripData,
    action: Option<String>,
    assignable: bool,
) -> Result<(), String> {
    match action {
        None => {
            strip.action = None;
            strip.action_slot_handle = 0;
            Ok(())
        }
        Some(name) => {
            if assignable {
                strip.action = Some(name);
                Ok(())
            } else {
                Err(format!("Could not assign action {name} to NLA strip {}", strip.name))
            }
        }
    }
}

/// `rna_NlaStrip_action_editable`: tweak mode or a tweak-user strip makes
/// the action read-only.
pub fn nla_strip_action_editable(
    tweak_mode_on: bool,
    has_active_strip: bool,
    has_temp_action: bool,
    tweak_user: bool,
) -> bool {
    !(tweak_mode_on || has_active_strip || has_temp_action || tweak_user)
}

/// `rna_NlaStrip_action_start_frame_set` / `_end_frame_set`.
pub fn nla_strip_action_start_frame_set(strip: &mut NlaStripData, value: f32) {
    strip.actstart = value.clamp(MINAFRAME, strip.actend);
    nla_strip_recalculate_bounds(strip);
}
pub fn nla_strip_action_end_frame_set(strip: &mut NlaStripData, value: f32) {
    strip.actend = value.clamp(strip.actstart, MAXFRAME);
    nla_strip_recalculate_bounds(strip);
}

/// `rna_NlaStrip_animated_influence_set` / `_animated_time_set`:
/// enabling ensures the corresponding F-Curve exists.
pub fn nla_strip_animated_influence_set(strip: &mut NlaStripData, value: bool) {
    strip.animated_influence = value;
    if value && !strip.fcurves.iter().any(|(p, _)| p == "influence") {
        strip.fcurves.push(("influence".to_string(), 0));
    }
}
pub fn nla_strip_animated_time_set(strip: &mut NlaStripData, value: bool) {
    strip.animated_time = value;
    if value && !strip.fcurves.iter().any(|(p, _)| p == "strip_time") {
        strip.fcurves.push(("strip_time".to_string(), 0));
    }
}

/// `rna_NlaStrip_fcurve_find`: empty path is an error, missing is `None`.
pub fn nla_strip_fcurve_find<'a>(
    strip: &'a NlaStripData,
    data_path: &str,
    index: i64,
) -> Result<Option<&'a (String, i64)>, String> {
    if data_path.is_empty() {
        return Err("F-Curve data path empty, invalid argument".to_string());
    }
    Ok(strip.fcurves.iter().find(|(p, i)| p == data_path && *i == index))
}

/// Insert a new strip shifted so it starts at `start`, keeping its length;
/// fails when it would overlap an existing strip (no room in the track).
/// Shared tail of the `new` / `new_sound` collection functions.
pub fn nla_strip_new_post(
    track: &mut NlaTrackData,
    mut strip: NlaStripData,
    name: &str,
    start: i64,
) -> Result<usize, String> {
    strip.end += start as f32 - strip.start;
    strip.start = start as f32;
    let overlaps = track
        .strips
        .iter()
        .any(|s| strip.start < s.end && s.start < strip.end);
    if overlaps {
        return Err(
            "Unable to add strip (the track does not have any space to accommodate this new strip)"
                .to_string(),
        );
    }
    let existing: Vec<String> = track.strips.iter().map(|s| s.name.clone()).collect();
    strip.name = uniquename(&existing, name);
    let pos = track
        .strips
        .iter()
        .position(|s| s.start > strip.start)
        .unwrap_or(track.strips.len());
    track.strips.insert(pos, strip);
    Ok(pos)
}

/// `rna_NlaStrip_new_sound` gate: only speaker objects support it.
pub fn nla_strip_new_sound_allowed(owner_object_type: &str) -> Result<(), String> {
    if owner_object_type == "SPEAKER" {
        Ok(())
    } else {
        Err("Only Speaker objects support Sound NLA strips".to_string())
    }
}

/// `rna_NlaStrip_remove`.
pub fn nla_strip_remove(track: &mut NlaTrackData, strip_name: &str) -> Result<NlaStripData, String> {
    match track.strips.iter().position(|s| s.name == strip_name) {
        Some(pos) => Ok(track.strips.remove(pos)),
        None => Err(format!("NLA strip '{strip_name}' not found in track '{}'", track.name)),
    }
}

/// `rna_NlaTrack_solo_set`: clear solo everywhere, then set it on the
/// chosen track and mirror the state into the AnimData flag (returned).
pub fn nla_track_solo_set(tracks: &mut [NlaTrackData], index: usize, value: bool) -> bool {
    for track in tracks.iter_mut() {
        track.solo = false;
    }
    if value {
        if let Some(track) = tracks.get_mut(index) {
            track.solo = true;
        }
        true
    } else {
        false
    }
}

/// Update-callback tags, in upstream composition order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NlaUpdateEffect {
    AnimIdUpdate,
    RelationsTag,
    MetaFlushTransforms,
    ValidateState,
    RecalculateBlend,
}

pub fn nla_strip_update() -> [NlaUpdateEffect; 1] {
    [NlaUpdateEffect::AnimIdUpdate]
}
pub fn nla_strip_dependency_update() -> [NlaUpdateEffect; 2] {
    [NlaUpdateEffect::RelationsTag, NlaUpdateEffect::AnimIdUpdate]
}
pub fn nla_strip_transform_update(auto_blends: bool, has_owner: bool) -> Vec<NlaUpdateEffect> {
    let mut effects = vec![NlaUpdateEffect::MetaFlushTransforms];
    if auto_blends && has_owner {
        effects.push(NlaUpdateEffect::ValidateState);
    }
    effects.push(NlaUpdateEffect::RecalculateBlend);
    effects.push(NlaUpdateEffect::AnimIdUpdate);
    effects
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    fn strip(name: &str, start: f32, end: f32) -> NlaStripData {
        NlaStripData { name: name.into(), start, end, actstart: 0.0, actend: end - start, ..Default::default() }
    }

    #[test]
    fn start_frame_clamps_to_neighbours_and_glues_transition() {
        let mut strips = vec![
            strip("A", 0.0, 10.0),
            NlaStripData { strip_type: NLASTRIP_TYPE_TRANSITION, ..strip("T", 10.0, 20.0) },
            strip("B", 20.0, 30.0),
        ];
        nla_strip_start_frame_set(&mut strips, 2, 5.0);
        assert_eq!(strips[2].start, 20.0);
        nla_strip_start_frame_set(&mut strips, 2, 25.0);
        assert_eq!(strips[1].end, 25.0);
    }

    #[test]
    fn ui_start_preserves_length() {
        let mut strips = vec![strip("A", 10.0, 30.0)];
        nla_strip_frame_start_ui_set(&mut strips, 0, 40.0);
        assert_eq!((strips[0].start, strips[0].end), (40.0, 60.0));
    }

    #[test]
    fn blend_limits() {
        let mut s = strip("A", 0.0, 10.0);
        nla_strip_blend_out_set(&mut s, 4.0);
        nla_strip_blend_in_set(&mut s, 99.0);
        assert_eq!(s.blendin, 6.0);
        nla_strip_use_auto_blend_set(&mut s, false, true);
        assert_eq!((s.blendin, s.blendout), (0.0, 0.0));
    }

    #[test]
    fn scale_and_repeat_recalculate_bounds() {
        let mut s = strip("A", 5.0, 15.0);
        nla_strip_scale_set(&mut s, 2.0);
        assert_eq!(s.end, 25.0);
        nla_strip_repeat_set(&mut s, 0.5);
        assert_eq!(s.end, 15.0);
    }

    #[test]
    fn new_strip_rejects_overlap_and_uniquifies() {
        let mut track = NlaTrackData { name: "Track".into(), solo: false, strips: vec![strip("A", 0.0, 10.0)] };
        assert!(nla_strip_new_post(&mut track, strip("", 0.0, 5.0), "B", 5).is_err());
        let pos = nla_strip_new_post(&mut track, strip("", 0.0, 5.0), "A", 10).unwrap();
        assert_eq!(track.strips[pos].name, "A.001");
        assert_eq!(nla_strip_path(&[track.clone()], "A.001"),
                   "animation_data.nla_tracks[\"Track\"].strips[\"A.001\"]");
        assert!(nla_strip_remove(&mut track, "missing").is_err());
    }

    #[test]
    fn solo_is_exclusive() {
        let mut tracks = vec![NlaTrackData::default(), NlaTrackData::default()];
        assert!(nla_track_solo_set(&mut tracks, 1, true));
        assert!(!tracks[0].solo && tracks[1].solo);
        assert!(!nla_track_solo_set(&mut tracks, 1, false));
        assert!(!tracks[1].solo);
    }
}

#[cfg(test)]
mod definition_tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(structs().len(), 4);
        let total: usize = structs().iter().map(|s| s.properties.len()).sum();
        assert_eq!(total, 43);
        for s in structs() {
            assert!(!s.identifier.is_empty());
            let mut seen = std::collections::BTreeSet::new();
            for p in s.properties {
                assert!(seen.insert(p.identifier), "duplicate {} on {}", p.identifier, s.identifier);
                if p.kind == PropertyKind::Enum {
                    for item in p.items {
                        if !item.is_separator() {
                            assert_eq!(p.enum_value(item.identifier), Some(item.value));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn flag_bool_round_trip() {
        let mut inst = Instance::new("NlaTrack").unwrap();
        let before = inst.get_bool("is_solo");
        inst.set("is_solo", Value::Bool(!before)).unwrap();
        assert_eq!(inst.get_bool("is_solo"), !before);
        assert_eq!(inst.effects.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut inst = Instance::new("NlaStrip").unwrap();
        inst.set("extrapolation", Value::Enum(2)).unwrap();
        assert_eq!(inst.get_int("extrapolation"), 2);
        let bad = inst.set("extrapolation", Value::Enum(i64::MIN + 12345));
        assert!(matches!(bad, Err(AccessError::InvalidEnumValue { .. })));
    }

    #[test]
    fn range_clamping() {
        let mut inst = Instance::new("NlaStrip").unwrap();
        inst.set("repeat", Value::Float(2000.0)).unwrap();
        assert_eq!(inst.get_float("repeat"), 1000.0);
        inst.set("repeat", Value::Float(-999.9)).unwrap();
        assert_eq!(inst.get_float("repeat"), 0.1);
    }
}
