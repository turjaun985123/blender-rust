//! MovieClip RNA definitions — Rust port of the upstream makesrna file.
//!
//! Registers MovieClip, its proxy settings, the clip user record and the scopes placeholder struct.
//!
//! The definition surface below (structs, properties, enum item tables,
//! ranges, defaults, flags and update callbacks) mirrors the upstream
//! builder calls in registration order; helper definitions that upstream
//! expands into many structs are expanded here as well. Enum and flag
//! values were resolved against the DNA/RNA headers in the source tree.
//! Runtime accessor/update logic follows the definitions, implemented
//! over local stand-in DNA records.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_movieclip.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 403;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: definition surface complete; runtime callbacks ported over stand-in DNA, but movie-file reading (fps/metadata detection), depsgraph tagging, cache clearing and sequencer invalidation are represented as named effects/inputs rather than executed";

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
        identifier: "MovieClip",
        base: "ID",
        label: "MovieClip",
        description: "MovieClip data-block referencing an external movie file",
        sdna: "",
        icon: "ICON_SEQUENCE",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "filepath",
                kind: PropertyKind::String,
                subtype: "PROP_FILEPATH",
                array_len: 0,
                label: "File Path",
                description: "Filename of the movie or sequence file",
                sdna: "filepath",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["path_supports_blend_relative"],
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClip_reload_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "tracking",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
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
                options: &["never_null"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieTracking",
                translation_context: "",
            },
            PropertyDef {
                identifier: "proxy",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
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
                options: &["never_null"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClipProxy",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_proxy",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Use Proxy",
                description: "Use a preview proxy for this clip",
                sdna: "flag",
                sdna_flag: "MCLIP_USE_PROXY",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClip_use_proxy_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "size",
                kind: PropertyKind::IntArray,
                subtype: "PROP_XYZ",
                array_len: 2,
                label: "Size",
                description: "Width and height in pixels, zero when image data cannot be loaded",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: Some((0.0, 0.0)),
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable(false)"],
                update: "",
                funcs: &["rna_MovieClip_size_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "display_aspect",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_XYZ",
                array_len: 2,
                label: "Display Aspect",
                description: "Display Aspect for this clip, does not affect rendering",
                sdna: "aspx",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.1, 3.4028235e+38)),
                soft_range: Some((0.1, 5000.0)),
                step: 1.0,
                precision: 2,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "NC_MOVIECLIP | ND_DISPLAY",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "source",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Source",
                description: "Where the clip comes from",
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
                options: &["editable(false)"],
                update: "",
                funcs: &[],
                items: &[
                    EnumItem::new(1, "SEQUENCE", "0", "Image Sequence", "Multiple image files, as a sequence"),
                    EnumItem::new(2, "MOVIE", "0", "Movie File", "Movie file"),
                ],
                items_name: "clip_source_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_proxy_custom_directory",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Proxy Custom Directory",
                description: "Create proxy images in a custom directory (default is movie location)",
                sdna: "flag",
                sdna_flag: "MCLIP_USE_PROXY_CUSTOM_DIR",
                sdna_flag_value: 2,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClip_reload_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "annotation",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Annotation",
                description: "Annotation data for this movie clip",
                sdna: "gpd",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "id_refcount"],
                update: "NC_MOVIECLIP | ND_DISPLAY",
                funcs: &["nullptr", "nullptr", "nullptr", "rna_GPencil_datablocks_annotations_poll"],
                items: &[],
                items_name: "",
                struct_type: "Annotation",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Start Frame",
                description: "Global scene frame number at which this movie starts playing (affects all data associated with a clip)",
                sdna: "start_frame",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_MOVIECLIP | ND_DISPLAY",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_offset",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Frame Offset",
                description: "Offset of footage first frame relative to its file name (affects only how footage is loading, does not change data associated with a clip)",
                sdna: "frame_offset",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_MOVIECLIP | ND_DISPLAY",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_duration",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Duration",
                description: "Detected duration of movie clip in frames",
                sdna: "len",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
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
                identifier: "fps",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Frame Rate",
                description: "Detected frame rate of the movie clip in frames per second",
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
                options: &["editable(false)"],
                update: "",
                funcs: &["rna_MovieClip_fps_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "colorspace_settings",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Color Space Settings",
                description: "Input color space settings",
                sdna: "colorspace_settings",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["never_null"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "ColorManagedInputColorspaceSettings",
                translation_context: "",
            },
            PropertyDef {
                identifier: "animation_data",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Animation Data",
                description: "Animation data for this data-block",
                sdna: "adt",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable(false)", "overridable_library", "override_funcs(nullptr, nullptr, \"rna_AnimaData_override_apply\")"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[
            FunctionDef {
                identifier: "metadata",
                callback: "rna_MovieClip_metadata_get",
                description: "Retrieve metadata of the movie file",
                options: &[],
                params: &[
                PropertyDef {
                    identifier: "metadata",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "",
                    description: "Dict-like object containing the metadata",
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
                    options: &["rna_pointer", "function_return"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "IDPropertyWrapPtr",
                    translation_context: "",
                },
                ],
            },
        ],
    },
    StructDef {
        identifier: "MovieClipProxy",
        base: "",
        label: "Movie Clip Proxy",
        description: "Proxy parameters for a movie clip",
        sdna: "MovieClipProxy",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "build_25",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "25%",
                description: "Build proxy resolution 25% of the original footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_SIZE_25",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_50",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "50%",
                description: "Build proxy resolution 50% of the original footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_SIZE_50",
                sdna_flag_value: 2,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_75",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "75%",
                description: "Build proxy resolution 75% of the original footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_SIZE_75",
                sdna_flag_value: 4,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_100",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "100%",
                description: "Build proxy resolution 100% of the original footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_SIZE_100",
                sdna_flag_value: 8,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_undistorted_25",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "25%",
                description: "Build proxy resolution 25% of the original undistorted footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_UNDISTORTED_SIZE_25",
                sdna_flag_value: 16,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_undistorted_50",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "50%",
                description: "Build proxy resolution 50% of the original undistorted footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_UNDISTORTED_SIZE_50",
                sdna_flag_value: 32,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_undistorted_75",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "75%",
                description: "Build proxy resolution 75% of the original undistorted footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_UNDISTORTED_SIZE_75",
                sdna_flag_value: 64,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "build_undistorted_100",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "100%",
                description: "Build proxy resolution 100% of the original undistorted footage dimension",
                sdna: "build_size_flag",
                sdna_flag: "MCLIP_PROXY_UNDISTORTED_SIZE_100",
                sdna_flag_value: 128,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "quality",
                kind: PropertyKind::Int,
                subtype: "PROP_UNSIGNED",
                array_len: 0,
                label: "Quality",
                description: "JPEG quality of proxy images",
                sdna: "quality",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: Some((1.0, 100.0)),
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "directory",
                kind: PropertyKind::String,
                subtype: "PROP_DIRPATH",
                array_len: 0,
                label: "Directory",
                description: "Location to store the proxy files",
                sdna: "dir",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["path_supports_blend_relative", "animatable(false)"],
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClip_reload_update\"",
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
        identifier: "MovieClipUser",
        base: "",
        label: "Movie Clip User",
        description: "Parameters defining how a MovieClip data-block is used by another data-block",
        sdna: "",
        icon: "",
        options: &["path_func(\"rna_MovieClipUser_path\")"],
        properties: &[
            PropertyDef {
                identifier: "frame_current",
                kind: PropertyKind::Int,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "Current Frame",
                description: "Current frame number in movie or image sequence",
                sdna: "framenr",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-1048574.0, 1048574.0)),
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
                identifier: "proxy_render_size",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Proxy Render Size",
                description: "Display preview using full resolution or different proxy resolutions",
                sdna: "render_size",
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
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClipUser_proxy_render_settings_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(1, "PROXY_25", "0", "25%", ""),
                    EnumItem::new(2, "PROXY_50", "0", "50%", ""),
                    EnumItem::new(3, "PROXY_75", "0", "75%", ""),
                    EnumItem::new(4, "PROXY_100", "0", "100%", ""),
                    EnumItem::new(0, "FULL", "0", "None, full render", ""),
                ],
                items_name: "clip_render_size_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_render_undistorted",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Render Undistorted",
                description: "Render preview using undistorted proxy",
                sdna: "render_flag",
                sdna_flag: "MCLIP_PROXY_RENDER_UNDISTORT",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["lib_overridable"],
                update: "NC_MOVIECLIP | ND_DISPLAY, \"rna_MovieClipUser_proxy_render_settings_update\"",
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
        identifier: "MovieClipScopes",
        base: "",
        label: "MovieClipScopes",
        description: "Scopes for statistical view of a movie clip",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
];

/// Every runtime callback name the definitions reference (accessors,
/// update functions, item generators, polls and function callbacks).
pub static CALLBACKS: &[&str] = &[
    "rna_AnimaData_override_apply",
    "rna_GPencil_datablocks_annotations_poll",
    "rna_MovieClipUser_path",
    "rna_MovieClipUser_proxy_render_settings_update",
    "rna_MovieClip_fps_get",
    "rna_MovieClip_metadata_get",
    "rna_MovieClip_reload_update",
    "rna_MovieClip_size_get",
    "rna_MovieClip_use_proxy_update",
    "rna_pointer",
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
// Upstream these run against a real MovieClip data-block, the depsgraph and
// the sequencer. Here the clip is a local record and side effects are
// returned as named tags the caller would apply.
// ---------------------------------------------------------------------------

/// Side effects the upstream update callbacks trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipEffect {
    /// Tag the clip ID for source recalculation (`ID_RECALC_SOURCE`).
    TagSourceRecalc,
    /// Drop the clip's image cache.
    ClearCache,
    /// Invalidate sequencer strips referencing the clip.
    InvalidateSequencerStrips,
}

/// Stand-in for the parts of `MovieClip` the callbacks touch.
#[derive(Clone, Debug, Default)]
pub struct MovieClipData {
    pub filepath: String,
    /// Last loaded frame size (`lastsize`); zero when nothing is loaded.
    pub lastsize: [i32; 2],
    /// Frame rate reported by the movie reader; 0 when unknown.
    pub fps: f32,
    pub use_proxy: bool,
    /// Whether a movie reader is open (`anim != nullptr`).
    pub has_anim: bool,
    /// Metadata dictionary entries, when the reader provides them.
    pub metadata: Option<Vec<(String, String)>>,
}

/// `rna_MovieClip_size_get`: width/height of the last loaded frame.
pub fn movieclip_size_get(clip: &MovieClipData) -> [i32; 2] {
    clip.lastsize
}

/// `rna_MovieClip_fps_get`: detected frame rate.
pub fn movieclip_fps_get(clip: &MovieClipData) -> f32 {
    clip.fps
}

/// `rna_MovieClip_reload_update`: filepath / proxy directory changes only
/// tag the ID; the actual reload happens on depsgraph evaluation.
pub fn movieclip_reload_update() -> [ClipEffect; 1] {
    [ClipEffect::TagSourceRecalc]
}

/// `rna_MovieClip_use_proxy_update`: toggling proxy use clears the cache
/// and invalidates sequencer strips using the clip.
pub fn movieclip_use_proxy_update() -> [ClipEffect; 2] {
    [ClipEffect::ClearCache, ClipEffect::InvalidateSequencerStrips]
}

/// `rna_MovieClip_metadata_get`: no reader or no metadata means no dict.
pub fn movieclip_metadata_get(clip: &MovieClipData) -> Option<&[(String, String)]> {
    if !clip.has_anim {
        return None;
    }
    clip.metadata.as_deref()
}

/// One clip-editor area's user record, for the proxy-render-settings scan.
#[derive(Clone, Debug)]
pub struct ClipSpaceUser {
    /// Identity of the `MovieClipUser` embedded in the space.
    pub user_id: usize,
    /// Clip shown in the space, if any.
    pub clip: Option<MovieClipData>,
}

/// `rna_MovieClipUser_proxy_render_settings_update`: when the changed user
/// belongs to a clip-editor space whose clip uses proxies, that clip's
/// cache is cleared and its sequencer strips invalidated. Users owned by
/// anything other than a screen (`ID_SCR`) do nothing.
pub fn movieclip_user_proxy_render_settings_update(
    owner_is_screen: bool,
    changed_user_id: usize,
    spaces: &[ClipSpaceUser],
) -> Vec<ClipEffect> {
    if !owner_is_screen {
        return Vec::new();
    }
    for space in spaces {
        if space.user_id == changed_user_id {
            if let Some(clip) = &space.clip {
                if clip.use_proxy {
                    return vec![ClipEffect::ClearCache, ClipEffect::InvalidateSequencerStrips];
                }
            }
            break;
        }
    }
    Vec::new()
}

/// `rna_MovieClipUser_path`: only camera background images have a path;
/// every other owner yields the empty path.
pub fn movieclip_user_path(owner_id_type: &str, camera_background_path: &str) -> String {
    // ID_CA is the camera data-block code.
    if owner_id_type == "CA" {
        camera_background_path.to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    #[test]
    fn size_and_fps_come_from_loaded_clip() {
        let clip = MovieClipData { lastsize: [1920, 1080], fps: 24.0, ..Default::default() };
        assert_eq!(movieclip_size_get(&clip), [1920, 1080]);
        assert_eq!(movieclip_fps_get(&clip), 24.0);
    }

    #[test]
    fn metadata_needs_open_reader() {
        let mut clip = MovieClipData {
            metadata: Some(vec![("title".into(), "shot".into())]),
            ..Default::default()
        };
        assert!(movieclip_metadata_get(&clip).is_none());
        clip.has_anim = true;
        assert_eq!(movieclip_metadata_get(&clip).unwrap().len(), 1);
    }

    #[test]
    fn proxy_render_update_only_for_matching_proxy_clip() {
        let spaces = vec![ClipSpaceUser {
            user_id: 7,
            clip: Some(MovieClipData { use_proxy: true, ..Default::default() }),
        }];
        assert_eq!(movieclip_user_proxy_render_settings_update(true, 7, &spaces).len(), 2);
        assert!(movieclip_user_proxy_render_settings_update(true, 8, &spaces).is_empty());
        assert!(movieclip_user_proxy_render_settings_update(false, 7, &spaces).is_empty());
    }

    #[test]
    fn user_path_only_for_camera() {
        assert_eq!(movieclip_user_path("CA", "background_images[0].clip_user"), "background_images[0].clip_user");
        assert_eq!(movieclip_user_path("SC", "ignored"), "");
    }
}

#[cfg(test)]
mod definition_tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(structs().len(), 4);
        let total: usize = structs().iter().map(|s| s.properties.len()).sum();
        assert_eq!(total, 28);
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
        let mut inst = Instance::new("MovieClip").unwrap();
        let before = inst.get_bool("use_proxy");
        inst.set("use_proxy", Value::Bool(!before)).unwrap();
        assert_eq!(inst.get_bool("use_proxy"), !before);
        assert_eq!(inst.effects.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut inst = Instance::new("MovieClipUser").unwrap();
        inst.set("proxy_render_size", Value::Enum(1)).unwrap();
        assert_eq!(inst.get_int("proxy_render_size"), 1);
        let bad = inst.set("proxy_render_size", Value::Enum(i64::MIN + 12345));
        assert!(matches!(bad, Err(AccessError::InvalidEnumValue { .. })));
    }
}
