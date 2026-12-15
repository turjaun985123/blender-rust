//! Compositor node RNA definitions — Rust port of the upstream makesrna file.
//!
//! Registers every compositor node struct on the CompositorNode base, with the extra properties of the image, render-layers, file-output, color, cryptomatte and tracking nodes, plus the file-output item collection structs.
//!
//! The definition surface below (structs, properties, enum item tables,
//! ranges, defaults, flags and update callbacks) mirrors the upstream
//! builder calls in registration order; helper definitions that upstream
//! expands into many structs are expanded here as well. Enum and flag
//! values were resolved against the DNA/RNA headers in the source tree.
//! Runtime accessor/update logic follows the definitions, implemented
//! over local stand-in DNA records.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodes_compositor.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1295;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: definition surface complete; runtime callbacks ported over stand-in DNA, but render-result/image data, color-management name and whitepoint conversion, cryptomatte matte-ID encoding and depsgraph/notifier delivery are represented as named effects/inputs rather than executed";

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
        identifier: "CompositorNodeAlphaOver",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeAntiAliasing",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBilateralblur",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBlankImage",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBlur",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBokehBlur",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBokehImage",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBoxMask",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeBrightContrast",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeChannelMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeChromaMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeColorBalance",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "input_whitepoint",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Input White Point",
                description: "The color which gets mapped to white (automatically converted to/from temperature and tint)",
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
                options: &[],
                update: "NC_WINDOW, \"rna_Node_update\"",
                funcs: &["rna_NodeColorBalance_input_whitepoint_get", "rna_NodeColorBalance_input_whitepoint_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "output_whitepoint",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Output White Point",
                description: "The color which gets white gets mapped to (automatically converted to/from temperature and tint)",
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
                options: &[],
                update: "NC_WINDOW, \"rna_Node_update\"",
                funcs: &["rna_NodeColorBalance_output_whitepoint_get", "rna_NodeColorBalance_output_whitepoint_set"],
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
        identifier: "CompositorNodeColorCorrection",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeColorMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeColorSpill",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeConvolve",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeCombineColor",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeCMPCombSepColor,storage)"],
        properties: &[
            PropertyDef {
                identifier: "mode",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Mode",
                description: "Mode of color processing",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "RGB", "ICON_NONE", "RGB", "Use RGB (Red, Green, Blue) color processing"),
                    EnumItem::new(1, "HSV", "ICON_NONE", "HSV", "Use HSV (Hue, Saturation, Value) color processing"),
                    EnumItem::new(2, "HSL", "ICON_NONE", "HSL", "Use HSL (Hue, Saturation, Lightness) color processing"),
                    EnumItem::new(3, "YCC", "ICON_NONE", "YCbCr", "Use YCbCr (Y - luma, Cb - blue-difference chroma, Cr - red-difference chroma) color processing"),
                    EnumItem::new(4, "YUV", "ICON_NONE", "YUV", "Use YUV (Y - luma, U V - chroma) color processing"),
                ],
                items_name: "mode_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "ycc_mode",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Color Space",
                description: "Color space used for YCbCrA processing",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1",
                default_number: Some(1.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "ITUBT601", "0", "ITU 601", ""),
                    EnumItem::new(1, "ITUBT709", "0", "ITU 709", ""),
                    EnumItem::new(2, "JFIF", "0", "JPEG", ""),
                ],
                items_name: "node_ycc_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeConvertColorSpace",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeConvertColorSpace,storage)"],
        properties: &[
            PropertyDef {
                identifier: "from_color_space",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "From",
                description: "Color space of the input image",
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
                options: &["enum_no_context"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeConvertColorSpace_from_color_space_get", "rna_NodeConvertColorSpace_from_color_space_set", "rna_NodeConvertColorSpace_color_space_itemf"],
                items: &[
                    EnumItem::new(0, "NONE", "0", "None", "Do not perform any color transform on load, treat colors as in scene linear space already"),
                ],
                items_name: "rna_enum_color_space_convert_default_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_COLOR_MANAGEMENT",
            },
            PropertyDef {
                identifier: "from_interop_id",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "From Interop ID",
                description: "Interop ID of the input color space",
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
                options: &["enum_no_context"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeConvertColorSpace_from_interop_id_get", "rna_NodeConvertColorSpace_from_interop_id_set", "rna_NodeConvertColorSpace_interop_id_itemf"],
                items: &[
                    EnumItem::new(-1, "NONE", "0", "None", "The color space has no interop ID"),
                ],
                items_name: "rna_enum_color_space_interop_id_default_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "to_color_space",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "To",
                description: "Color space of the output image",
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
                options: &["enum_no_context"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeConvertColorSpace_to_color_space_get", "rna_NodeConvertColorSpace_to_color_space_set", "rna_NodeConvertColorSpace_color_space_itemf"],
                items: &[
                    EnumItem::new(0, "NONE", "0", "None", "Do not perform any color transform on load, treat colors as in scene linear space already"),
                ],
                items_name: "rna_enum_color_space_convert_default_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_COLOR_MANAGEMENT",
            },
            PropertyDef {
                identifier: "to_interop_id",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "To Interop ID",
                description: "Interop ID of the output color space",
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
                options: &["enum_no_context"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeConvertColorSpace_to_interop_id_get", "rna_NodeConvertColorSpace_to_interop_id_set", "rna_NodeConvertColorSpace_interop_id_itemf"],
                items: &[
                    EnumItem::new(-1, "NONE", "0", "None", "The color space has no interop ID"),
                ],
                items_name: "rna_enum_color_space_interop_id_default_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeConvertToDisplay",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeConvertToDisplay,storage)"],
        properties: &[
            PropertyDef {
                identifier: "view_settings",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "View Settings",
                description: "Color management view transform settings",
                sdna: "view_settings",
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
                struct_type: "ColorManagedViewSettings",
                translation_context: "",
            },
            PropertyDef {
                identifier: "display_settings",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Display Settings",
                description: "Color management display device settings",
                sdna: "display_settings",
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
                struct_type: "ColorManagedDisplaySettings",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeCornerPin",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeCrop",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeCryptomatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeCryptomatte,storage)"],
        properties: &[
            PropertyDef {
                identifier: "matte_id",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Matte Objects",
                description: "List of object and material crypto IDs to include in matte",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeCryptomatte_matte_get", "rna_NodeCryptomatte_matte_length", "rna_NodeCryptomatte_matte_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "add",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Add",
                description: "Add object or material to matte, by picking a color from the Pick output",
                sdna: "runtime.add",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-3.4028235e+38, 3.4028235e+38)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeCryptomatte_update_add\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_OPERATOR_DEFAULT",
            },
            PropertyDef {
                identifier: "remove",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Remove",
                description: "Remove object or material from matte, by picking a color from the Pick output",
                sdna: "runtime.remove",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-3.4028235e+38, 3.4028235e+38)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeCryptomatte_update_remove\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_OPERATOR_DEFAULT",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeCryptomatteV2",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeCryptomatte,storage)", "sdna_from(ImageUser,storage)"],
        properties: &[
            PropertyDef {
                identifier: "source",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Source",
                description: "Where the Cryptomatte passes are loaded from",
                sdna: "custom1",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["nullptr", "rna_NodeCryptomatte_source_set"],
                items: &[
                    EnumItem::new(0, "RENDER", "0", "Render", "Use Cryptomatte passes from a render"),
                    EnumItem::new(1, "IMAGE", "0", "Image", "Use Cryptomatte passes from an image"),
                ],
                items_name: "cryptomatte_source_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "scene",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Scene",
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
                options: &["editable", "id_refcount", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["rna_NodeCryptomatte_scene_get", "rna_NodeCryptomatte_scene_set"],
                items: &[],
                items_name: "",
                struct_type: "Scene",
                translation_context: "",
            },
            PropertyDef {
                identifier: "image",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Image",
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
                options: &["editable", "id_refcount", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["rna_NodeCryptomatte_image_get", "rna_NodeCryptomatte_image_set", "nullptr", "rna_NodeCryptomatte_image_poll"],
                items: &[],
                items_name: "",
                struct_type: "Image",
                translation_context: "",
            },
            PropertyDef {
                identifier: "matte_id",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Matte Objects",
                description: "List of object and material crypto IDs to include in matte",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeCryptomatte_matte_get", "rna_NodeCryptomatte_matte_length", "rna_NodeCryptomatte_matte_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "add",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Add",
                description: "Add object or material to matte, by picking a color from the Pick output",
                sdna: "runtime.add",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-3.4028235e+38, 3.4028235e+38)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeCryptomatte_update_add\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_OPERATOR_DEFAULT",
            },
            PropertyDef {
                identifier: "remove",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 3,
                label: "Remove",
                description: "Remove object or material from matte, by picking a color from the Pick output",
                sdna: "runtime.remove",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-3.4028235e+38, 3.4028235e+38)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeCryptomatte_update_remove\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_OPERATOR_DEFAULT",
            },
            PropertyDef {
                identifier: "layer_name",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Cryptomatte Layer",
                description: "What Cryptomatte layer is used",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeCryptomatte_layer_name_get", "rna_NodeCryptomatte_layer_name_set", "rna_NodeCryptomatte_layer_name_itemf"],
                items: &[
                    EnumItem::new(0, "CryptoObject", "0", "Object", "Use Object layer"),
                    EnumItem::new(1, "CryptoMaterial", "0", "Material", "Use Material layer"),
                    EnumItem::new(2, "CryptoAsset", "0", "Asset", "Use Asset layer"),
                ],
                items_name: "node_cryptomatte_layer_name_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "entries",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "Mattes",
                description: "",
                sdna: "entries",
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
                struct_type: "CryptomatteEntry",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_duration",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Frames",
                description: "Number of images of a movie to use",
                sdna: "frames",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Start Frame",
                description: "Global starting frame of the movie/sequence, assuming first picture has a #1",
                sdna: "sfra",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-1048574.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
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
                label: "Offset",
                description: "Offset the number of the frame to use in the animation",
                sdna: "offset",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-1048574.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_cyclic",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Cyclic",
                description: "Cycle the images in the movie",
                sdna: "cycl",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_auto_refresh",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Auto-Refresh",
                description: "Always refresh image on frame changes",
                sdna: "flag",
                sdna_flag: "IMA_ANIM_ALWAYS",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "layer",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Layer",
                description: "",
                sdna: "layer",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["enum_no_translate"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_image_layer_view_update\"",
                funcs: &["nullptr", "nullptr", "rna_Node_image_layer_itemf"],
                items: &[
                    EnumItem::new(0, "PLACEHOLDER", "0", "Placeholder", ""),
                ],
                items_name: "prop_image_layer_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "has_layers",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Has Layers",
                description: "True if this image has any named layer",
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
                funcs: &["rna_Node_image_has_layers_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "view",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "View",
                description: "",
                sdna: "view",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["enum_no_translate"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_image_layer_view_update\"",
                funcs: &["nullptr", "nullptr", "rna_Node_image_view_itemf"],
                items: &[
                    EnumItem::new(0, "ALL", "0", "All", ""),
                ],
                items_name: "prop_image_view_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "has_views",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Has View",
                description: "True if this image has multiple views",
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
                funcs: &["rna_Node_image_has_views_get"],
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
        identifier: "CompositorNodeCurveRGB",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "mapping",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Mapping",
                description: "",
                sdna: "storage",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "CurveMapping",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDBlur",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDefocus",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeDefocus,storage)"],
        properties: &[
            PropertyDef {
                identifier: "scene",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Scene",
                description: "Scene from which to select the active camera (render scene if undefined)",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "id_refcount", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["nullptr", "rna_Node_scene_set"],
                items: &[],
                items_name: "",
                struct_type: "Scene",
                translation_context: "",
            },
            PropertyDef {
                identifier: "bokeh",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Bokeh Type",
                description: "",
                sdna: "bktype",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(8, "OCTAGON", "0", "Octagonal", "8 sides"),
                    EnumItem::new(7, "HEPTAGON", "0", "Heptagonal", "7 sides"),
                    EnumItem::new(6, "HEXAGON", "0", "Hexagonal", "6 sides"),
                    EnumItem::new(5, "PENTAGON", "0", "Pentagonal", "5 sides"),
                    EnumItem::new(4, "SQUARE", "0", "Square", "4 sides"),
                    EnumItem::new(3, "TRIANGLE", "0", "Triangular", "3 sides"),
                    EnumItem::new(0, "CIRCLE", "0", "Circular", ""),
                ],
                items_name: "bokeh_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "angle",
                kind: PropertyKind::Float,
                subtype: "PROP_ANGLE",
                array_len: 0,
                label: "Angle",
                description: "Bokeh shape rotation offset",
                sdna: "rotation",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 1.5707963267948966)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "f_stop",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "F-Stop",
                description: "Amount of focal blur, 128 (infinity) is perfect focus, half the value doubles the blur radius",
                sdna: "fstop",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 128.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "128.0f",
                default_number: Some(128.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "blur_max",
                kind: PropertyKind::Float,
                subtype: "PROP_PIXEL",
                array_len: 0,
                label: "Max Blur",
                description: "Blur limit, maximum CoC radius",
                sdna: "maxblur",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 10000.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "16.0f",
                default_number: Some(16.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_zbuffer",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Use Z-Buffer",
                description: "Disable when using an image as input instead of actual z-buffer (auto enabled if node not image based, eg. time node)",
                sdna: "no_zbuf",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: true,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "z_scale",
                kind: PropertyKind::Float,
                subtype: "",
                array_len: 0,
                label: "Z-Scale",
                description: "Scale the Z input when not using a z-buffer, controls maximum blur designated by the color white or input value 1",
                sdna: "scale",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 1000.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1.0f",
                default_number: Some(1.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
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
        identifier: "CompositorNodeDenoise",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDespeckle",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDiffMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDilateErode",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDisplace",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDistanceMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeDoubleEdgeMask",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeEllipseMask",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeExposure",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeFilter",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeFlip",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeGamma",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeGlare",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeHueCorrect",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "mapping",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Mapping",
                description: "",
                sdna: "storage",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "CurveMapping",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeHueSat",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeIDMask",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeImage",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(ImageUser,storage)"],
        properties: &[
            PropertyDef {
                identifier: "image",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Image",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Image_Node_update_id\"",
                funcs: &["nullptr", "nullptr", "nullptr", "rna_Image_no_renderresult_or_viewer_poll"],
                items: &[],
                items_name: "",
                struct_type: "Image",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_duration",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Frames",
                description: "Number of images of a movie to use",
                sdna: "frames",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((0.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "frame_start",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Start Frame",
                description: "Global starting frame of the movie/sequence, assuming first picture has a #1",
                sdna: "sfra",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-1048574.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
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
                label: "Offset",
                description: "Offset the number of the frame to use in the animation",
                sdna: "offset",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((-1048574.0, 1048574.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_cyclic",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Cyclic",
                description: "Cycle the images in the movie",
                sdna: "cycl",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_auto_refresh",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Auto-Refresh",
                description: "Always refresh image on frame changes",
                sdna: "flag",
                sdna_flag: "IMA_ANIM_ALWAYS",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "layer",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Layer",
                description: "",
                sdna: "layer",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["enum_no_translate"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_image_layer_view_update\"",
                funcs: &["nullptr", "nullptr", "rna_Node_image_layer_itemf"],
                items: &[
                    EnumItem::new(0, "PLACEHOLDER", "0", "Placeholder", ""),
                ],
                items_name: "prop_image_layer_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "has_layers",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Has Layers",
                description: "True if this image has any named layer",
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
                funcs: &["rna_Node_image_has_layers_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "view",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "View",
                description: "",
                sdna: "view",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["enum_no_translate"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_image_layer_view_update\"",
                funcs: &["nullptr", "nullptr", "rna_Node_image_view_itemf"],
                items: &[
                    EnumItem::new(0, "ALL", "0", "All", ""),
                ],
                items_name: "prop_image_view_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "has_views",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Has View",
                description: "True if this image has multiple views",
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
                funcs: &["rna_Node_image_has_views_get"],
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
        identifier: "CompositorNodeImageCoordinates",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeImageInfo",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeInpaint",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeInvert",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeKeying",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeKeyingScreen",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeKeyingScreenData,storage)"],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
            PropertyDef {
                identifier: "tracking_object",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Tracking Object",
                description: "",
                sdna: "tracking_object",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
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
        identifier: "CompositorNodeKuwahara",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeLensdist",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeLevels",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeLumaMatte",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeMapUV",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeMask",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "mask",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Mask",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Mask",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeMovieClip",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(MovieClipUser,storage)"],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeMovieDistortion",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeNormal",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeNormalize",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeOutputFile",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeCompositorFileOutput,storage)"],
        properties: &[
            PropertyDef {
                identifier: "file_output_items",
                kind: PropertyKind::Collection,
                subtype: "",
                array_len: 0,
                label: "Items",
                description: "",
                sdna: "items",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["srna(NodeCompositorFileOutputItems)", "sdna_len_field(items_count)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "NodeCompositorFileOutputItems",
                translation_context: "",
            },
            PropertyDef {
                identifier: "active_item_index",
                kind: PropertyKind::Int,
                subtype: "PROP_UNSIGNED",
                array_len: 0,
                label: "Active Item Index",
                description: "Index of the active item",
                sdna: "active_item_index",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)", "no_deg_update"],
                update: "NC_NODE | NA_EDITED",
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
                description: "The directory where the image will be written",
                sdna: "directory",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["path_output", "path_supports_blend_relative", "path_supports_templates", "path_template_type(PROP_VARIABLES_RENDER_OUTPUT)"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "file_name",
                kind: PropertyKind::String,
                subtype: "PROP_FILEPATH",
                array_len: 0,
                label: "File Name",
                description: "The base name of the file. Other information might be included in the final file name depending on the node options",
                sdna: "file_name",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["path_output", "path_supports_templates", "path_template_type(PROP_VARIABLES_RENDER_OUTPUT)"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "format",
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
                struct_type: "ImageFormatSettings",
                translation_context: "",
            },
            PropertyDef {
                identifier: "save_as_render",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Save as Render",
                description: "Apply render part of display transform when saving byte image",
                sdna: "save_as_render",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "true",
                default_number: Some(1.0),
                options: &[],
                update: "NC_NODE | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "use_file_extension",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "File Extensions",
                description: "Add the file format extensions to the saved file name (eg: filename + .jpg)",
                sdna: "use_file_extension",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "true",
                default_number: Some(1.0),
                options: &[],
                update: "NC_NODE | NA_EDITED",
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
        identifier: "NodeCompositorFileOutputItem",
        base: "",
        label: "File Output Item",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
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
                options: &["name_property"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FileOutputItemsAccessor>\"",
                funcs: &["nullptr", "nullptr", "rna_Node_ItemArray_item_name_set<FileOutputItemsAccessor>"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "socket_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Socket Type",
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
                options: &["animatable(false)"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FileOutputItemsAccessor>\"",
                funcs: &["nullptr", "nullptr", "rna_Node_ItemArray_socket_type_itemf<FileOutputItemsAccessor>"],
                items: &[
                    EnumItem::new(0, "FLOAT", "ICON_NODE_SOCKET_FLOAT", "Float", ""),
                    EnumItem::new(6, "INT", "ICON_NODE_SOCKET_INT", "Integer", ""),
                    EnumItem::new(4, "BOOLEAN", "ICON_NODE_SOCKET_BOOLEAN", "Boolean", ""),
                    EnumItem::new(1, "VECTOR", "ICON_NODE_SOCKET_VECTOR", "Vector", ""),
                    EnumItem::new(2, "RGBA", "ICON_NODE_SOCKET_RGBA", "Color", ""),
                    EnumItem::new(14, "ROTATION", "ICON_NODE_SOCKET_ROTATION", "Rotation", ""),
                    EnumItem::new(16, "MATRIX", "ICON_NODE_SOCKET_MATRIX", "Matrix", ""),
                    EnumItem::new(7, "STRING", "ICON_NODE_SOCKET_STRING", "String", ""),
                    EnumItem::new(15, "MENU", "ICON_NODE_SOCKET_MENU", "Menu", ""),
                    EnumItem::new(3, "SHADER", "ICON_NODE_SOCKET_SHADER", "Shader", ""),
                    EnumItem::new(8, "OBJECT", "ICON_NODE_SOCKET_OBJECT", "Object", ""),
                    EnumItem::new(9, "IMAGE", "ICON_NODE_SOCKET_IMAGE", "Image", ""),
                    EnumItem::new(10, "GEOMETRY", "ICON_NODE_SOCKET_GEOMETRY", "Geometry", ""),
                    EnumItem::new(11, "COLLECTION", "ICON_NODE_SOCKET_COLLECTION", "Collection", ""),
                    EnumItem::new(12, "TEXTURE", "ICON_NODE_SOCKET_TEXTURE", "Texture", ""),
                    EnumItem::new(13, "MATERIAL", "ICON_NODE_SOCKET_MATERIAL", "Material", ""),
                    EnumItem::new(17, "BUNDLE", "ICON_NODE_SOCKET_BUNDLE", "Bundle", ""),
                    EnumItem::new(18, "CLOSURE", "ICON_NODE_SOCKET_CLOSURE", "Closure", ""),
                    EnumItem::new(19, "FONT", "ICON_NODE_SOCKET_FONT", "Font", ""),
                    EnumItem::new(20, "SCENE", "ICON_NODE_SOCKET_SCENE", "Scene", ""),
                    EnumItem::new(21, "TEXT", "ICON_NODE_SOCKET_TEXT", "Text", ""),
                    EnumItem::new(22, "MASK", "ICON_NODE_SOCKET_MASK", "Mask", ""),
                    EnumItem::new(23, "SOUND", "ICON_NODE_SOCKET_SOUND", "Sound", ""),
                    EnumItem::new(24, "INT_VECTOR", "ICON_NODE_SOCKET_INT_VECTOR", "Integer Vector", ""),
                    EnumItem::new(25, "DYNAMIC", "ICON_NODE_SOCKET_DYNAMIC", "Dynamic", ""),
                ],
                items_name: "rna_enum_node_socket_data_type_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "vector_socket_dimensions",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Dimensions",
                description: "Dimensions of the vector socket",
                sdna: "vector_socket_dimensions",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((2.0, 4.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FileOutputItemsAccessor>\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "color",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR_GAMMA",
                array_len: 4,
                label: "Color",
                description: "Color of the corresponding socket type in the node editor",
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
                funcs: &["rna_Node_ItemArray_item_color_get<FileOutputItemsAccessor>"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "override_node_format",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Override Node Format",
                description: "Use a different format instead of the node format for this file",
                sdna: "override_node_format",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "save_as_render",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Save as Render",
                description: "Apply render part of display transform when saving byte image",
                sdna: "save_as_render",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "format",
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
                struct_type: "ImageFormatSettings",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeCompositorFileOutputItems",
        base: "",
        label: "Items",
        description: "Collection of file output items",
        sdna: "bNode",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[
            FunctionDef {
                identifier: "new",
                callback: "rna_Node_ItemArray_new_with_socket_and_name<FileOutputItemsAccessor>",
                description: "Add an item at the end",
                options: &["use_self_id", "use_main", "use_reports"],
                params: &[
                PropertyDef {
                    identifier: "socket_type",
                    kind: PropertyKind::Enum,
                    subtype: "",
                    array_len: 0,
                    label: "Socket Type",
                    description: "Socket type of the item",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: None,
                    soft_range: None,
                    step: 0.0,
                    precision: -1,
                    default_value: "SOCK_GEOMETRY",
                    default_number: Some(10.0),
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[
                        EnumItem::new(0, "FLOAT", "ICON_NODE_SOCKET_FLOAT", "Float", ""),
                        EnumItem::new(6, "INT", "ICON_NODE_SOCKET_INT", "Integer", ""),
                        EnumItem::new(4, "BOOLEAN", "ICON_NODE_SOCKET_BOOLEAN", "Boolean", ""),
                        EnumItem::new(1, "VECTOR", "ICON_NODE_SOCKET_VECTOR", "Vector", ""),
                        EnumItem::new(2, "RGBA", "ICON_NODE_SOCKET_RGBA", "Color", ""),
                        EnumItem::new(14, "ROTATION", "ICON_NODE_SOCKET_ROTATION", "Rotation", ""),
                        EnumItem::new(16, "MATRIX", "ICON_NODE_SOCKET_MATRIX", "Matrix", ""),
                        EnumItem::new(7, "STRING", "ICON_NODE_SOCKET_STRING", "String", ""),
                        EnumItem::new(15, "MENU", "ICON_NODE_SOCKET_MENU", "Menu", ""),
                        EnumItem::new(3, "SHADER", "ICON_NODE_SOCKET_SHADER", "Shader", ""),
                        EnumItem::new(8, "OBJECT", "ICON_NODE_SOCKET_OBJECT", "Object", ""),
                        EnumItem::new(9, "IMAGE", "ICON_NODE_SOCKET_IMAGE", "Image", ""),
                        EnumItem::new(10, "GEOMETRY", "ICON_NODE_SOCKET_GEOMETRY", "Geometry", ""),
                        EnumItem::new(11, "COLLECTION", "ICON_NODE_SOCKET_COLLECTION", "Collection", ""),
                        EnumItem::new(12, "TEXTURE", "ICON_NODE_SOCKET_TEXTURE", "Texture", ""),
                        EnumItem::new(13, "MATERIAL", "ICON_NODE_SOCKET_MATERIAL", "Material", ""),
                        EnumItem::new(17, "BUNDLE", "ICON_NODE_SOCKET_BUNDLE", "Bundle", ""),
                        EnumItem::new(18, "CLOSURE", "ICON_NODE_SOCKET_CLOSURE", "Closure", ""),
                        EnumItem::new(19, "FONT", "ICON_NODE_SOCKET_FONT", "Font", ""),
                        EnumItem::new(20, "SCENE", "ICON_NODE_SOCKET_SCENE", "Scene", ""),
                        EnumItem::new(21, "TEXT", "ICON_NODE_SOCKET_TEXT", "Text", ""),
                        EnumItem::new(22, "MASK", "ICON_NODE_SOCKET_MASK", "Mask", ""),
                        EnumItem::new(23, "SOUND", "ICON_NODE_SOCKET_SOUND", "Sound", ""),
                        EnumItem::new(24, "INT_VECTOR", "ICON_NODE_SOCKET_INT_VECTOR", "Integer Vector", ""),
                        EnumItem::new(25, "DYNAMIC", "ICON_NODE_SOCKET_DYNAMIC", "Dynamic", ""),
                    ],
                    items_name: "rna_enum_node_socket_data_type_items",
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
                    options: &["maxlength(64)", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "item",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Item",
                    description: "New item",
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
                    struct_type: "NodeCompositorFileOutputItem",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "remove",
                callback: "rna_Node_ItemArray_remove<FileOutputItemsAccessor>",
                description: "Remove an item",
                options: &["use_self_id", "use_main", "use_reports"],
                params: &[
                PropertyDef {
                    identifier: "item",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Item",
                    description: "The item to remove",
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
                    struct_type: "NodeCompositorFileOutputItem",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "clear",
                callback: "rna_Node_ItemArray_clear<FileOutputItemsAccessor>",
                description: "Remove all items",
                options: &["use_self_id", "use_main"],
                params: &[

                ],
            },
            FunctionDef {
                identifier: "move",
                callback: "rna_Node_ItemArray_move<FileOutputItemsAccessor>",
                description: "Move an item to another position",
                options: &["use_self_id", "use_main"],
                params: &[
                PropertyDef {
                    identifier: "from_index",
                    kind: PropertyKind::Int,
                    subtype: "",
                    array_len: 0,
                    label: "From Index",
                    description: "Index of the item to move",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 2147483647.0)),
                    soft_range: Some((0.0, 10000.0)),
                    step: 0.0,
                    precision: -1,
                    default_value: "-1",
                    default_number: Some(-1.0),
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "to_index",
                    kind: PropertyKind::Int,
                    subtype: "",
                    array_len: 0,
                    label: "To Index",
                    description: "Target index for the item",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 2147483647.0)),
                    soft_range: Some((0.0, 10000.0)),
                    step: 0.0,
                    precision: -1,
                    default_value: "-1",
                    default_number: Some(-1.0),
                    options: &["required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                ],
            },
        ],
    },
    StructDef {
        identifier: "CompositorNodePixelate",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodePlaneTrackDeform",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodePlaneTrackDeformData,storage)"],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
            PropertyDef {
                identifier: "tracking_object",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Tracking Object",
                description: "",
                sdna: "tracking_object",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "plane_track_name",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Plane Track",
                description: "",
                sdna: "plane_track_name",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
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
        identifier: "CompositorNodePosterize",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodePremulKey",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeRelativeToPixel",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeRGB",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeRGBToBW",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeRLayers",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "scene",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Scene",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "id_refcount", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["nullptr", "rna_Node_scene_set"],
                items: &[],
                items_name: "",
                struct_type: "Scene",
                translation_context: "",
            },
            PropertyDef {
                identifier: "layer",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Layer",
                description: "",
                sdna: "custom1",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["enum_no_translate"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &["nullptr", "nullptr", "rna_Node_view_layer_itemf"],
                items: &[
                    EnumItem::new(0, "PLACEHOLDER", "0", "Placeholder", ""),
                ],
                items_name: "prop_view_layer_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeRotate",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeScale",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSceneTime",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSeparateColor",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeCMPCombSepColor,storage)"],
        properties: &[
            PropertyDef {
                identifier: "mode",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Mode",
                description: "Mode of color processing",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "RGB", "ICON_NONE", "RGB", "Use RGB (Red, Green, Blue) color processing"),
                    EnumItem::new(1, "HSV", "ICON_NONE", "HSV", "Use HSV (Hue, Saturation, Value) color processing"),
                    EnumItem::new(2, "HSL", "ICON_NONE", "HSL", "Use HSL (Hue, Saturation, Lightness) color processing"),
                    EnumItem::new(3, "YCC", "ICON_NONE", "YCbCr", "Use YCbCr (Y - luma, Cb - blue-difference chroma, Cr - red-difference chroma) color processing"),
                    EnumItem::new(4, "YUV", "ICON_NONE", "YUV", "Use YUV (Y - luma, U V - chroma) color processing"),
                ],
                items_name: "mode_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "ycc_mode",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Color Space",
                description: "Color space used for YCbCrA processing",
                sdna: "",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1",
                default_number: Some(1.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "ITUBT601", "0", "ITU 601", ""),
                    EnumItem::new(1, "ITUBT709", "0", "ITU 709", ""),
                    EnumItem::new(2, "JFIF", "0", "JPEG", ""),
                ],
                items_name: "node_ycc_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSetAlpha",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeMaskToSDF",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSplit",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeStabilize",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSequencerStripInfo",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeStringToImage",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSwitch",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeSwitchView",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeTime",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "curve",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Curve",
                description: "",
                sdna: "storage",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "CurveMapping",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeTonemap",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeTrackPos",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeTrackPosData,storage)"],
        properties: &[
            PropertyDef {
                identifier: "clip",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Movie Clip",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "MovieClip",
                translation_context: "",
            },
            PropertyDef {
                identifier: "tracking_object",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Tracking Object",
                description: "",
                sdna: "tracking_object",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "track_name",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Track",
                description: "",
                sdna: "track_name",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_ID_MOVIECLIP",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeTransform",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeTranslate",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeVecBlur",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeViewer",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "ui_shortcut",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "custom1",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "NODE_VIEWER_SHORTCUT_NONE",
                default_number: Some(0.0),
                options: &["animatable(false)", "override_ignore"],
                update: "NC_NODE | ND_DISPLAY",
                funcs: &["nullptr", "rna_Node_Viewer_shortcut_node_set"],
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
        identifier: "CompositorNodeZcombine",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "CompositorNodeGroup",
        base: "CompositorNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "node_tree",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Node Tree",
                description: "",
                sdna: "id",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["editable", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeGroup_update\"",
                funcs: &["nullptr", "rna_NodeGroup_node_tree_set", "nullptr", "rna_NodeGroup_node_tree_poll"],
                items: &[],
                items_name: "",
                struct_type: "NodeTree",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
];

/// Every runtime callback name the definitions reference (accessors,
/// update functions, item generators, polls and function callbacks).
pub static CALLBACKS: &[&str] = &[
    "rna_Image_Node_update_id",
    "rna_Image_no_renderresult_or_viewer_poll",
    "rna_NodeColorBalance_input_whitepoint_get",
    "rna_NodeColorBalance_input_whitepoint_set",
    "rna_NodeColorBalance_output_whitepoint_get",
    "rna_NodeColorBalance_output_whitepoint_set",
    "rna_NodeConvertColorSpace_color_space_itemf",
    "rna_NodeConvertColorSpace_from_color_space_get",
    "rna_NodeConvertColorSpace_from_color_space_set",
    "rna_NodeConvertColorSpace_from_interop_id_get",
    "rna_NodeConvertColorSpace_from_interop_id_set",
    "rna_NodeConvertColorSpace_interop_id_itemf",
    "rna_NodeConvertColorSpace_to_color_space_get",
    "rna_NodeConvertColorSpace_to_color_space_set",
    "rna_NodeConvertColorSpace_to_interop_id_get",
    "rna_NodeConvertColorSpace_to_interop_id_set",
    "rna_NodeCryptomatte_image_get",
    "rna_NodeCryptomatte_image_poll",
    "rna_NodeCryptomatte_image_set",
    "rna_NodeCryptomatte_layer_name_get",
    "rna_NodeCryptomatte_layer_name_itemf",
    "rna_NodeCryptomatte_layer_name_set",
    "rna_NodeCryptomatte_matte_get",
    "rna_NodeCryptomatte_matte_length",
    "rna_NodeCryptomatte_matte_set",
    "rna_NodeCryptomatte_scene_get",
    "rna_NodeCryptomatte_scene_set",
    "rna_NodeCryptomatte_source_set",
    "rna_NodeCryptomatte_update_add",
    "rna_NodeCryptomatte_update_remove",
    "rna_NodeGroup_node_tree_poll",
    "rna_NodeGroup_node_tree_set",
    "rna_NodeGroup_update",
    "rna_Node_ItemArray_clear",
    "rna_Node_ItemArray_item_color_get",
    "rna_Node_ItemArray_item_name_set",
    "rna_Node_ItemArray_item_update",
    "rna_Node_ItemArray_move",
    "rna_Node_ItemArray_new_with_socket_and_name",
    "rna_Node_ItemArray_remove",
    "rna_Node_ItemArray_socket_type_itemf",
    "rna_Node_Viewer_shortcut_node_set",
    "rna_Node_image_has_layers_get",
    "rna_Node_image_has_views_get",
    "rna_Node_image_layer_itemf",
    "rna_Node_image_layer_view_update",
    "rna_Node_image_view_itemf",
    "rna_Node_scene_set",
    "rna_Node_socket_update",
    "rna_Node_update",
    "rna_Node_update_relations",
    "rna_Node_view_layer_itemf",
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
// Nodes are represented by the fields these callbacks touch: the ID pointer
// (`node->id`, held here as a name plus a user count), the legacy type and
// `custom1` source selector for Cryptomatte, and storage records for the
// Cryptomatte and color-space nodes.
// ---------------------------------------------------------------------------

/// Cryptomatte source selectors (`CMP_NODE_CRYPTOMATTE_SOURCE_*`).
pub const CRYPTOMATTE_SOURCE_RENDER: i64 = 0;
pub const CRYPTOMATTE_SOURCE_IMAGE: i64 = 1;

/// Stand-in node header shared by the callbacks below.
#[derive(Clone, Debug, Default)]
pub struct NodeData {
    /// Name of the referenced ID (scene/image/clip/...), if any.
    pub id: Option<String>,
    /// User count adjustments applied to referenced IDs, in order:
    /// `(id_name, delta)` for `id_us_plus` / `id_us_min`.
    pub id_user_deltas: Vec<(String, i64)>,
    pub is_cryptomatte: bool,
    /// `custom1`: Cryptomatte source selector.
    pub custom1: i64,
}

impl NodeData {
    fn id_us_min(&mut self) {
        if let Some(id) = &self.id {
            self.id_user_deltas.push((id.clone(), -1));
        }
    }
    fn id_us_plus(&mut self, id: &str) {
        self.id_user_deltas.push((id.to_string(), 1));
    }
}

/// `rna_Node_scene_set`: replace the ID pointer, adjusting user counts.
/// Note the upstream order: the old ID is released and cleared first, then
/// the new one stored and counted (even when it is the same ID).
pub fn node_scene_set(node: &mut NodeData, value: Option<String>) {
    if node.id.is_some() {
        node.id_us_min();
        node.id = None;
    }
    if let Some(id) = &value {
        node.id_us_plus(id);
    }
    node.id = value;
}

/// Whether image layer/view callbacks apply: for Cryptomatte nodes only
/// when the source is an image.
fn image_callbacks_apply(node: &NodeData) -> bool {
    !node.is_cryptomatte || node.custom1 == CRYPTOMATTE_SOURCE_IMAGE
}

/// Stand-in render result: layer and view names.
#[derive(Clone, Debug, Default)]
pub struct RenderResultData {
    pub layers: Vec<String>,
    pub views: Vec<String>,
}

/// Dynamic enum item produced by the itemf callbacks:
/// `(value, identifier, name)`; empty names display as a single space so
/// the row stays selectable in a drop-down.
pub type DynamicItem = (i64, String, String);

fn named_items(names: &[String], first_value: i64) -> Vec<DynamicItem> {
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let display = if name.is_empty() { " ".to_string() } else { name.clone() };
            (first_value + i as i64, name.clone(), display)
        })
        .collect()
}

/// `rna_Node_image_layer_itemf`.
pub fn image_layer_items(node: &NodeData, image: Option<&RenderResultData>) -> Vec<DynamicItem> {
    if !image_callbacks_apply(node) {
        return Vec::new();
    }
    match image {
        None => Vec::new(),
        Some(rr) => named_items(&rr.layers, 0),
    }
}

/// `rna_Node_image_has_layers_get`: true when any layer carries a name.
pub fn image_has_layers(node: &NodeData, image: Option<&RenderResultData>) -> bool {
    if !image_callbacks_apply(node) {
        return false;
    }
    match image {
        None => false,
        Some(rr) => rr.layers.iter().any(|n| !n.is_empty()),
    }
}

/// `rna_Node_image_has_views_get`: more than one view.
pub fn image_has_views(node: &NodeData, image: Option<&RenderResultData>) -> bool {
    if !image_callbacks_apply(node) {
        return false;
    }
    match image {
        None => false,
        Some(rr) => rr.views.len() > 1,
    }
}

/// `renderresult_views_add_enum` + `rna_Node_image_view_itemf`: an "ALL"
/// entry at value 0, then views numbered from 1.
pub fn image_view_items(node: &NodeData, image: Option<&RenderResultData>) -> Vec<DynamicItem> {
    if !image_callbacks_apply(node) {
        return Vec::new();
    }
    match image {
        None => Vec::new(),
        Some(rr) => {
            let mut items = vec![(0, "ALL".to_string(), "All".to_string())];
            items.extend(named_items(&rr.views, 1));
            items
        }
    }
}

/// `rna_Node_view_layer_itemf`: the scene's view layers, by index.
pub fn view_layer_items(scene_view_layers: Option<&[String]>) -> Vec<DynamicItem> {
    match scene_view_layers {
        None => Vec::new(),
        Some(layers) => named_items(layers, 0),
    }
}

/// `rna_Node_image_layer_view_update` effects, in upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageUpdateEffect {
    /// Recompute the multilayer index in the image user.
    MultilayerIndex,
    /// Signal a source change to the image (`IMA_SIGNAL_SRC_CHANGE`).
    SignalSourceChange,
    /// Generic node update.
    NodeUpdate,
}

pub fn image_layer_view_update(node: &NodeData) -> Vec<ImageUpdateEffect> {
    if !image_callbacks_apply(node) {
        return Vec::new();
    }
    vec![
        ImageUpdateEffect::MultilayerIndex,
        ImageUpdateEffect::SignalSourceChange,
        ImageUpdateEffect::NodeUpdate,
    ]
}

/// `rna_Image_Node_update_id` effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdUpdateEffect {
    TagNodeId,
    UpdateRelations,
}

pub fn image_node_update_id() -> [IdUpdateEffect; 2] {
    [IdUpdateEffect::TagNodeId, IdUpdateEffect::UpdateRelations]
}

/// White-balance socket values. Upstream converts between temperature/tint
/// and an RGB whitepoint through the color-management library; that
/// conversion is outside this file, so the stand-in keeps the socket pair
/// and exposes the get/set routing (input vs output sockets) exactly.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorBalanceData {
    pub input_temperature: f32,
    pub input_tint: f32,
    pub output_temperature: f32,
    pub output_tint: f32,
}

/// Which whitepoint a callback addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhitepointSide {
    Input,
    Output,
}

pub fn color_balance_whitepoint_get(
    data: &ColorBalanceData,
    side: WhitepointSide,
    convert: impl Fn(f32, f32) -> [f32; 3],
) -> [f32; 3] {
    match side {
        WhitepointSide::Input => convert(data.input_temperature, data.input_tint),
        WhitepointSide::Output => convert(data.output_temperature, data.output_tint),
    }
}

pub fn color_balance_whitepoint_set(
    data: &mut ColorBalanceData,
    side: WhitepointSide,
    value: [f32; 3],
    convert: impl Fn([f32; 3]) -> (f32, f32),
) {
    let (temperature, tint) = convert(value);
    match side {
        WhitepointSide::Input => {
            data.input_temperature = temperature;
            data.input_tint = tint;
        }
        WhitepointSide::Output => {
            data.output_temperature = temperature;
            data.output_tint = tint;
        }
    }
}

/// Stand-in `NodeCryptomatte` storage.
#[derive(Clone, Debug, Default)]
pub struct CryptomatteData {
    pub layer_name: String,
    /// Runtime layer list discovered from the source.
    pub layers: Vec<String>,
    /// Matte entries (hashed names) as strings.
    pub entries: Vec<String>,
}

/// `rna_NodeCryptomatte_source_set`: switching source drops the ID.
pub fn cryptomatte_source_set(node: &mut NodeData, value: i64) {
    if node.id.is_some() && node.custom1 != value {
        node.id_us_min();
        node.id = None;
    }
    node.custom1 = value;
}

/// `rna_NodeCryptomatte_layer_name_get`: index of the stored layer name in
/// the runtime list, or 0 when absent. Comparison is bounded by the DNA
/// field size upstream; names here are already field-sized.
pub fn cryptomatte_layer_name_get(data: &CryptomatteData) -> i64 {
    data.layers
        .iter()
        .position(|n| n == &data.layer_name)
        .map(|i| i as i64)
        .unwrap_or(0)
}

/// `rna_NodeCryptomatte_layer_name_set`: copy the indexed layer's name;
/// out-of-range indices leave the stored name untouched.
pub fn cryptomatte_layer_name_set(data: &mut CryptomatteData, new_value: i64) {
    if new_value >= 0 {
        if let Some(name) = data.layers.get(new_value as usize) {
            data.layer_name = name.clone();
        }
    }
}

/// `rna_NodeCryptomatte_layer_name_itemf`.
pub fn cryptomatte_layer_name_items(data: &CryptomatteData) -> Vec<DynamicItem> {
    named_items(&data.layers, 0)
}

/// `rna_NodeCryptomatte_scene_get` / `_image_get`: the ID is only exposed
/// through the property matching the current source.
pub fn cryptomatte_scene_get(node: &NodeData) -> Option<&str> {
    if node.custom1 == CRYPTOMATTE_SOURCE_RENDER {
        node.id.as_deref()
    } else {
        None
    }
}
pub fn cryptomatte_image_get(node: &NodeData) -> Option<&str> {
    if node.custom1 == CRYPTOMATTE_SOURCE_IMAGE {
        node.id.as_deref()
    } else {
        None
    }
}

/// `rna_NodeCryptomatte_scene_set`: ignored unless source is render.
pub fn cryptomatte_scene_set(node: &mut NodeData, value: Option<String>) {
    if node.custom1 == CRYPTOMATTE_SOURCE_RENDER {
        node_scene_set(node, value);
    }
}

/// `rna_NodeCryptomatte_image_set`: ignored unless source is image. Unlike
/// the scene setter it counts the new ID before storing it and does not
/// clear the pointer between release and store.
pub fn cryptomatte_image_set(node: &mut NodeData, value: Option<String>) {
    if node.custom1 == CRYPTOMATTE_SOURCE_IMAGE {
        if node.id.is_some() {
            node.id_us_min();
        }
        if let Some(id) = &value {
            node.id_us_plus(id);
        }
        node.id = value;
    }
}

/// `rna_NodeCryptomatte_image_poll`: only multilayer images qualify.
/// `image_type` is the DNA `IMA_TYPE_*` value; multilayer is 1 in this
/// tree (verified in `DNA_image_types.h`).
pub const IMA_TYPE_MULTILAYER: i64 = 1;
pub fn cryptomatte_image_poll(image_type: i64) -> bool {
    image_type == IMA_TYPE_MULTILAYER
}

/// Matte ID string form: entries joined for display/editing. The exact
/// upstream encoding lives in the cryptomatte library; the stand-in uses
/// comma separation and round-trips through the setter.
pub fn cryptomatte_matte_get(data: &CryptomatteData) -> String {
    data.entries.join(",")
}
pub fn cryptomatte_matte_length(data: &CryptomatteData) -> usize {
    cryptomatte_matte_get(data).len()
}
pub fn cryptomatte_matte_set(data: &mut CryptomatteData, value: &str) {
    data.entries = if value.is_empty() {
        Vec::new()
    } else {
        value.split(',').map(str::to_string).collect()
    };
}

/// `rna_NodeCryptomatte_update_add` / `_update_remove` effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CryptomatteSyncEffect {
    EnsureViewLayersSynced,
    SyncFromAdd,
    SyncFromRemove,
    NodeUpdate,
}

pub fn cryptomatte_update_add() -> [CryptomatteSyncEffect; 3] {
    [
        CryptomatteSyncEffect::EnsureViewLayersSynced,
        CryptomatteSyncEffect::SyncFromAdd,
        CryptomatteSyncEffect::NodeUpdate,
    ]
}
pub fn cryptomatte_update_remove() -> [CryptomatteSyncEffect; 2] {
    [CryptomatteSyncEffect::SyncFromRemove, CryptomatteSyncEffect::NodeUpdate]
}

/// Stand-in `NodeConvertColorSpace` storage: color-space names plus their
/// interop IDs. The name/index mapping itself belongs to color management;
/// callers pass the table of known spaces.
#[derive(Clone, Debug, Default)]
pub struct ConvertColorSpaceData {
    pub from_color_space: String,
    pub from_interop_id: String,
    pub to_color_space: String,
    pub to_interop_id: String,
}

/// Index of a color-space name in the known table, or -1 when unknown
/// (matching the color-management lookup the getters forward to).
pub fn color_space_named_index(table: &[&str], name: &str) -> i64 {
    table.iter().position(|n| *n == name).map(|i| i as i64).unwrap_or(-1)
}

/// Setter shared by from/to: an out-of-table or empty name changes nothing.
pub fn color_space_set(table: &[&str], stored_name: &mut String, stored_interop: &mut String, value: i64) {
    if value < 0 {
        return;
    }
    if let Some(name) = table.get(value as usize) {
        if !name.is_empty() {
            *stored_name = name.to_string();
            // Setting by name also refreshes the interop ID upstream; the
            // stand-in clears it so stale IDs cannot survive a rename.
            stored_interop.clear();
        }
    }
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    #[test]
    fn scene_set_adjusts_user_counts() {
        let mut node = NodeData { id: Some("Scene".into()), ..Default::default() };
        node_scene_set(&mut node, Some("Scene.001".into()));
        assert_eq!(node.id.as_deref(), Some("Scene.001"));
        assert_eq!(
            node.id_user_deltas,
            vec![("Scene".to_string(), -1), ("Scene.001".to_string(), 1)]
        );
    }

    #[test]
    fn cryptomatte_image_callbacks_gated_by_source() {
        let rr = RenderResultData { layers: vec!["".into(), "Depth".into()], views: vec!["left".into(), "right".into()] };
        let mut node = NodeData { is_cryptomatte: true, custom1: CRYPTOMATTE_SOURCE_RENDER, ..Default::default() };
        assert!(image_layer_items(&node, Some(&rr)).is_empty());
        assert!(!image_has_views(&node, Some(&rr)));
        node.custom1 = CRYPTOMATTE_SOURCE_IMAGE;
        let items = image_layer_items(&node, Some(&rr));
        assert_eq!(items[0].2, " ");
        assert_eq!(items[1].1, "Depth");
        assert!(image_has_layers(&node, Some(&rr)));
        let views = image_view_items(&node, Some(&rr));
        assert_eq!(views[0].1, "ALL");
        assert_eq!(views[2].0, 2);
    }

    #[test]
    fn cryptomatte_source_switch_drops_id() {
        let mut node = NodeData {
            id: Some("Render".into()),
            is_cryptomatte: true,
            custom1: CRYPTOMATTE_SOURCE_RENDER,
            ..Default::default()
        };
        cryptomatte_source_set(&mut node, CRYPTOMATTE_SOURCE_RENDER);
        assert!(node.id.is_some());
        cryptomatte_source_set(&mut node, CRYPTOMATTE_SOURCE_IMAGE);
        assert!(node.id.is_none());
        assert_eq!(cryptomatte_scene_get(&node), None);
    }

    #[test]
    fn cryptomatte_layer_name_round_trip() {
        let mut data = CryptomatteData {
            layer_name: "CryptoObject".into(),
            layers: vec!["CryptoMaterial".into(), "CryptoObject".into()],
            entries: vec![],
        };
        assert_eq!(cryptomatte_layer_name_get(&data), 1);
        cryptomatte_layer_name_set(&mut data, 0);
        assert_eq!(data.layer_name, "CryptoMaterial");
        cryptomatte_layer_name_set(&mut data, 9);
        assert_eq!(data.layer_name, "CryptoMaterial");
        cryptomatte_matte_set(&mut data, "a,b");
        assert_eq!(cryptomatte_matte_get(&data), "a,b");
        assert_eq!(cryptomatte_matte_length(&data), 3);
    }

    #[test]
    fn color_space_set_ignores_bad_index() {
        let table = ["Linear", "sRGB"];
        let mut name = "Linear".to_string();
        let mut interop = "lin_rec709".to_string();
        color_space_set(&table, &mut name, &mut interop, 5);
        assert_eq!(name, "Linear");
        color_space_set(&table, &mut name, &mut interop, 1);
        assert_eq!(name, "sRGB");
        assert_eq!(color_space_named_index(&table, "sRGB"), 1);
        assert_eq!(color_space_named_index(&table, "Nope"), -1);
    }
}

#[cfg(test)]
mod definition_tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(structs().len(), 91);
        let total: usize = structs().iter().map(|s| s.properties.len()).sum();
        assert_eq!(total, 82);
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
        let mut inst = Instance::new("CompositorNodeCryptomatteV2").unwrap();
        let before = inst.get_bool("use_cyclic");
        inst.set("use_cyclic", Value::Bool(!before)).unwrap();
        assert_eq!(inst.get_bool("use_cyclic"), !before);
        assert_eq!(inst.effects.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut inst = Instance::new("CompositorNodeCombineColor").unwrap();
        inst.set("mode", Value::Enum(0)).unwrap();
        assert_eq!(inst.get_int("mode"), 0);
        let bad = inst.set("mode", Value::Enum(i64::MIN + 12345));
        assert!(matches!(bad, Err(AccessError::InvalidEnumValue { .. })));
    }

    #[test]
    fn range_clamping() {
        let mut inst = Instance::new("CompositorNodeDefocus").unwrap();
        inst.set("angle", Value::Float(1001.570796326795)).unwrap();
        assert_eq!(inst.get_float("angle"), 1.5707963267948966);
        inst.set("angle", Value::Float(-1000.0)).unwrap();
        assert_eq!(inst.get_float("angle"), 0.0);
    }
}
