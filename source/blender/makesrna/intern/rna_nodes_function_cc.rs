//! Function node RNA definitions — Rust port of the upstream makesrna file.
//!
//! Registers every function node struct on the FunctionNode base, with the extra properties of the input, random-value, float-to-int, rotate-euler and format-string nodes, plus the format-string item collection structs.
//!
//! The definition surface below (structs, properties, enum item tables,
//! ranges, defaults, flags and update callbacks) mirrors the upstream
//! builder calls in registration order; helper definitions that upstream
//! expands into many structs are expanded here as well. Enum and flag
//! values were resolved against the DNA/RNA headers in the source tree.
//! Runtime accessor/update logic follows the definitions, implemented
//! over local stand-in DNA records.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodes_function.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 437;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: definition surface complete; runtime callbacks ported over stand-in DNA, but node storage ownership, menu enum definitions from live sockets and the format-string item accessor internals are represented as named effects/inputs rather than executed";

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
        identifier: "FunctionNodeAlignEulerToVector",
        base: "FunctionNode",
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
        identifier: "FunctionNodeAlignRotationToVector",
        base: "FunctionNode",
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
        identifier: "FunctionNodeAxesToRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeAxisAngleToRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeBitMath",
        base: "FunctionNode",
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
        identifier: "FunctionNodeBooleanMath",
        base: "FunctionNode",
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
        identifier: "FunctionNodeCombineColor",
        base: "FunctionNode",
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
        identifier: "FunctionNodeCombineMatrix",
        base: "FunctionNode",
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
        identifier: "FunctionNodeCombineTransform",
        base: "FunctionNode",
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
        identifier: "FunctionNodeCompare",
        base: "FunctionNode",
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
        identifier: "FunctionNodeEulerToRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeFindInString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeFloatToInt",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "rounding_mode",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Rounding Mode",
                description: "Method used to convert the float to an integer",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "ROUND", "0", "Round", "Round the float up or down to the nearest integer"),
                    EnumItem::new(1, "FLOOR", "0", "Floor", "Round the float down to the next smallest integer"),
                    EnumItem::new(2, "CEILING", "0", "Ceiling", "Round the float up to the next largest integer"),
                    EnumItem::new(3, "TRUNCATE", "0", "Truncate", "Round the float to the closest integer in the direction of zero (floor if positive; ceiling if negative)"),
                ],
                items_name: "rna_enum_node_float_to_int_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_ID_NODETREE",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeFormatString",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeFunctionFormatString,storage)"],
        properties: &[
            PropertyDef {
                identifier: "format_items",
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
                options: &["srna(NodeFunctionFormatStringItems)", "sdna_len_field(items_num)"],
                update: "",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "NodeFunctionFormatStringItems",
                translation_context: "",
            },
            PropertyDef {
                identifier: "active_index",
                kind: PropertyKind::Int,
                subtype: "PROP_UNSIGNED",
                array_len: 0,
                label: "Active Item Index",
                description: "Index of the active item",
                sdna: "active_index",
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
                update: "NC_NODE",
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
        identifier: "NodeFunctionFormatStringItem",
        base: "",
        label: "Format String Item",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FormatStringItemsAccessor>\"",
                funcs: &["nullptr", "nullptr", "rna_Node_ItemArray_item_name_set<FormatStringItemsAccessor>"],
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FormatStringItemsAccessor>\"",
                funcs: &["nullptr", "nullptr", "rna_Node_ItemArray_socket_type_itemf<FormatStringItemsAccessor>"],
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
                funcs: &["rna_Node_ItemArray_item_color_get<FormatStringItemsAccessor>"],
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
        identifier: "NodeFunctionFormatStringItems",
        base: "",
        label: "Items",
        description: "Collection of format string items",
        sdna: "bNode",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[
            FunctionDef {
                identifier: "new",
                callback: "rna_Node_ItemArray_new_with_socket_and_name<FormatStringItemsAccessor>",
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
                    struct_type: "NodeFunctionFormatStringItem",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "remove",
                callback: "rna_Node_ItemArray_remove<FormatStringItemsAccessor>",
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
                    struct_type: "NodeFunctionFormatStringItem",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "clear",
                callback: "rna_Node_ItemArray_clear<FormatStringItemsAccessor>",
                description: "Remove all items",
                options: &["use_self_id", "use_main"],
                params: &[

                ],
            },
            FunctionDef {
                identifier: "move",
                callback: "rna_Node_ItemArray_move<FormatStringItemsAccessor>",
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
        identifier: "FunctionNodeGetVectorComponent",
        base: "FunctionNode",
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
        identifier: "FunctionNodeHashValue",
        base: "FunctionNode",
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
        identifier: "FunctionNodeInputBool",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputBool,storage)"],
        properties: &[
            PropertyDef {
                identifier: "boolean",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Boolean",
                description: "Input value used for unconnected socket",
                sdna: "boolean",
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
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeInputColor",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputColor,storage)"],
        properties: &[
            PropertyDef {
                identifier: "value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 4,
                label: "Color",
                description: "",
                sdna: "color",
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
        identifier: "FunctionNodeInputInt",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputInt,storage)"],
        properties: &[
            PropertyDef {
                identifier: "integer",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Integer",
                description: "Input value used for unconnected socket",
                sdna: "integer",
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
        identifier: "FunctionNodeInputIntVector",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputIntVector,storage)"],
        properties: &[
            PropertyDef {
                identifier: "vector",
                kind: PropertyKind::IntArray,
                subtype: "",
                array_len: 3,
                label: "Vector",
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
                options: &["dynamic(\"rna_NodeInputIntVector_vector_get_array_length\")"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeInputIntVector_vector_get", "rna_NodeInputIntVector_vector_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "vector_dimensions",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Dimensions",
                description: "Dimensions of the vector socket",
                sdna: "dimensions",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((2.0, 3.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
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
        identifier: "FunctionNodeInputMenu",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputMenu,storage)"],
        properties: &[
            PropertyDef {
                identifier: "value",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Menu",
                description: "Value of the output socket",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeInputMenu_menu_itemf"],
                items: &[],
                items_name: "rna_enum_dummy_NULL_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeInputRotation",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputRotation,storage)"],
        properties: &[
            PropertyDef {
                identifier: "rotation_euler",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_EULER",
                array_len: 3,
                label: "Rotation",
                description: "Input value used for unconnected socket",
                sdna: "rotation_euler",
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
        identifier: "FunctionNodeInputSpecialCharacters",
        base: "FunctionNode",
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
        identifier: "FunctionNodeInputString",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputString,storage)"],
        properties: &[
            PropertyDef {
                identifier: "string",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "String",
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
                options: &["textedit_update"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "textbox_state",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "textbox_state",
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
                struct_type: "TextboxState",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeInputVector",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeInputVector,storage)"],
        properties: &[
            PropertyDef {
                identifier: "vector",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_XYZ",
                array_len: 4,
                label: "Vector",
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
                options: &["dynamic(\"rna_NodeInputVector_vector_get_array_length\")"],
                update: "NC_NODE | NA_EDITED, \"rna_Node_update\"",
                funcs: &["rna_NodeInputVector_vector_get", "rna_NodeInputVector_vector_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "vector_dimensions",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Dimensions",
                description: "Dimensions of the vector socket",
                sdna: "dimensions",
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
        identifier: "FunctionNodeIntegerMath",
        base: "FunctionNode",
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
        identifier: "FunctionNodeInvertMatrix",
        base: "FunctionNode",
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
        identifier: "FunctionNodeInvertRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeMatchString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeMatrixDeterminant",
        base: "FunctionNode",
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
        identifier: "FunctionNodeMatrixMultiply",
        base: "FunctionNode",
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
        identifier: "FunctionNodeMatrixSVD",
        base: "FunctionNode",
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
        identifier: "FunctionNodeProjectPoint",
        base: "FunctionNode",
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
        identifier: "FunctionNodeQuaternionToRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRandomValue",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &["sdna_from(NodeRandomValue,storage)"],
        properties: &[
            PropertyDef {
                identifier: "data_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Data Type",
                description: "Type of data stored in attribute",
                sdna: "data_type",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "CD_PROP_FLOAT",
                default_number: Some(10.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"",
                funcs: &["nullptr", "nullptr", "rna_FunctionNodeRandomValue_type_itemf"],
                items: &[
                    EnumItem::new(10, "FLOAT", "0", "Float", "Floating-point value"),
                    EnumItem::new(11, "INT", "0", "Integer", "32-bit integer"),
                    EnumItem::new(50, "BOOLEAN", "0", "Boolean", "True or false"),
                    EnumItem::new(48, "FLOAT_VECTOR", "0", "Vector", "3D vector with floating-point values"),
                    EnumItem::new(47, "FLOAT_COLOR", "0", "Color", "RGBA color with 32-bit floating-point values"),
                    EnumItem::new(52, "QUATERNION", "0", "Quaternion", "Floating point quaternion rotation"),
                    EnumItem::new(20, "FLOAT4X4", "0", "4x4 Matrix", "Floating point matrix"),
                    EnumItem::new(12, "STRING", "0", "String", "Text string"),
                    EnumItem::new(45, "INT8", "0", "8-Bit Integer", "Smaller integer with a range from -128 to 127"),
                    EnumItem::new(22, "INT16_2D", "0", "2D 16-Bit Integer Vector", "16-bit signed integer vector"),
                    EnumItem::new(46, "INT32_2D", "0", "2D Integer Vector", "32-bit signed integer vector"),
                    EnumItem::new(49, "FLOAT2", "0", "2D Vector", "2D vector with floating-point values"),
                    EnumItem::new(24, "FLOAT4", "0", "4D Vector", "4D vector with floating-point values"),
                    EnumItem::new(17, "BYTE_COLOR", "0", "Byte Color", "RGBA color with 8-bit positive integer values"),
                ],
                items_name: "rna_enum_attribute_type_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeReplaceString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeReverseString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRotateEuler",
        base: "FunctionNode",
        label: "",
        description: "",
        sdna: "",
        icon: "",
        options: &[],
        properties: &[
            PropertyDef {
                identifier: "rotation_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Type",
                description: "Method used to describe the rotation",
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
                update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(1, "AXIS_ANGLE", "ICON_NONE", "Axis Angle", "Rotate around an axis by an angle"),
                    EnumItem::new(0, "EULER", "ICON_NONE", "Euler", "Rotate around the X, Y, and Z axes"),
                ],
                items_name: "type_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "space",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Space",
                description: "Base orientation for rotation",
                sdna: "custom2",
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
                    EnumItem::new(0, "OBJECT", "ICON_NONE", "Object", "Rotate the input rotation in the local space of the object"),
                    EnumItem::new(1, "LOCAL", "ICON_NONE", "Local", "Rotate the input rotation in its local space"),
                ],
                items_name: "space_items",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "FunctionNodeRotateRotation",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRotateVector",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRotationToAxisAngle",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRotationToEuler",
        base: "FunctionNode",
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
        identifier: "FunctionNodeRotationToQuaternion",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSeparateColor",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSeparateMatrix",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSeparateTransform",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSetStringCase",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSliceString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeSplitString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeStringLength",
        base: "FunctionNode",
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
        identifier: "FunctionNodeStringToValue",
        base: "FunctionNode",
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
        identifier: "FunctionNodeTransformDirection",
        base: "FunctionNode",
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
        identifier: "FunctionNodeTransformPoint",
        base: "FunctionNode",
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
        identifier: "FunctionNodeTransposeMatrix",
        base: "FunctionNode",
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
        identifier: "FunctionNodeTrimString",
        base: "FunctionNode",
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
        identifier: "FunctionNodeValueToString",
        base: "FunctionNode",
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
];

/// Every runtime callback name the definitions reference (accessors,
/// update functions, item generators, polls and function callbacks).
pub static CALLBACKS: &[&str] = &[
    "rna_FunctionNodeRandomValue_type_itemf",
    "rna_NodeInputIntVector_vector_get",
    "rna_NodeInputIntVector_vector_get_array_length",
    "rna_NodeInputIntVector_vector_set",
    "rna_NodeInputMenu_menu_itemf",
    "rna_NodeInputVector_vector_get",
    "rna_NodeInputVector_vector_get_array_length",
    "rna_NodeInputVector_vector_set",
    "rna_Node_ItemArray_clear",
    "rna_Node_ItemArray_item_color_get",
    "rna_Node_ItemArray_item_name_set",
    "rna_Node_ItemArray_item_update",
    "rna_Node_ItemArray_move",
    "rna_Node_ItemArray_new_with_socket_and_name",
    "rna_Node_ItemArray_remove",
    "rna_Node_ItemArray_socket_type_itemf",
    "rna_Node_socket_update",
    "rna_Node_update",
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
// ---------------------------------------------------------------------------

/// Attribute data types the Random Value node accepts, by their DNA
/// `CD_PROP_*` values (verified against `DNA_customdata_types.h`:
/// float 10, int32 11, float3 48, bool 50 in this tree; the filter below
/// works on the enum identifiers resolved from the property definition so
/// it stays correct if the numbering shifts).
pub const RANDOM_VALUE_SUPPORTED_IDENTIFIERS: &[&str] = &["FLOAT", "FLOAT_VECTOR", "BOOLEAN", "INT"];

/// `random_value_type_supported` + `rna_FunctionNodeRandomValue_type_itemf`:
/// filter the attribute-type enum table down to the supported types.
pub fn random_value_type_items() -> Vec<&'static EnumItem> {
    let prop = match find_property("FunctionNodeRandomValue", "data_type") {
        Some(p) => p,
        None => return Vec::new(),
    };
    prop.items
        .iter()
        .filter(|item| RANDOM_VALUE_SUPPORTED_IDENTIFIERS.contains(&item.identifier))
        .collect()
}

/// Stand-in for `NodeInputVector` storage: a fixed buffer plus the active
/// dimension count the accessors copy by.
#[derive(Clone, Debug)]
pub struct InputVectorStorage {
    pub vector: [f32; 4],
    pub dimensions: usize,
}

/// `rna_NodeInputVector_vector_get` / `_set` / `_get_array_length`:
/// only the first `dimensions` components are exposed.
pub fn input_vector_get(storage: &InputVectorStorage) -> Vec<f32> {
    storage.vector[..storage.dimensions.min(4)].to_vec()
}
pub fn input_vector_set(storage: &mut InputVectorStorage, values: &[f32]) {
    let n = storage.dimensions.min(4).min(values.len());
    storage.vector[..n].copy_from_slice(&values[..n]);
}
pub fn input_vector_array_length(storage: &InputVectorStorage) -> usize {
    storage.dimensions
}

/// Stand-in for `NodeInputIntVector` storage.
#[derive(Clone, Debug)]
pub struct InputIntVectorStorage {
    pub vector: [i32; 4],
    pub dimensions: usize,
}

/// `rna_NodeInputIntVector_vector_get` / `_set` / `_get_array_length`.
pub fn input_int_vector_get(storage: &InputIntVectorStorage) -> Vec<i32> {
    storage.vector[..storage.dimensions.min(4)].to_vec()
}
pub fn input_int_vector_set(storage: &mut InputIntVectorStorage, values: &[i32]) {
    let n = storage.dimensions.min(4).min(values.len());
    storage.vector[..n].copy_from_slice(&values[..n]);
}
pub fn input_int_vector_array_length(storage: &InputIntVectorStorage) -> usize {
    storage.dimensions
}

/// One entry of a menu socket's runtime enum definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEnumEntry {
    /// Persistent unique identifier stored as the enum value.
    pub identifier_value: i64,
    pub name: String,
    pub description: String,
    pub icon: String,
}

/// `rna_NodeInputMenu_menu_itemf`: items come from the first output
/// socket's menu definition; no socket or no definition means no items.
/// The item name doubles as the RNA identifier.
pub fn input_menu_items(
    first_output_menu: Option<&[MenuEnumEntry]>,
) -> Vec<(i64, String, String, String)> {
    match first_output_menu {
        None => Vec::new(),
        Some(entries) => entries
            .iter()
            .map(|e| (e.identifier_value, e.name.clone(), e.description.clone(), e.icon.clone()))
            .collect(),
    }
}

/// Float-to-int conversion modes declared by `FunctionNodeFloatToInt`,
/// applied the way the node evaluates them.
pub fn float_to_int(mode_identifier: &str, value: f64) -> Option<i64> {
    match mode_identifier {
        "ROUND" => Some(value.round() as i64),
        "FLOOR" => Some(value.floor() as i64),
        "CEILING" => Some(value.ceil() as i64),
        "TRUNCATE" => Some(value.trunc() as i64),
        _ => None,
    }
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    #[test]
    fn random_value_types_are_filtered() {
        let items = random_value_type_items();
        let ids: Vec<&str> = items.iter().map(|i| i.identifier).collect();
        assert_eq!(ids.len(), 4);
        for id in RANDOM_VALUE_SUPPORTED_IDENTIFIERS {
            assert!(ids.contains(id), "missing {id}");
        }
    }

    #[test]
    fn input_vector_respects_dimensions() {
        let mut s = InputVectorStorage { vector: [0.0; 4], dimensions: 2 };
        input_vector_set(&mut s, &[1.0, 2.0, 3.0]);
        assert_eq!(input_vector_get(&s), vec![1.0, 2.0]);
        assert_eq!(s.vector[2], 0.0);
        assert_eq!(input_vector_array_length(&s), 2);
    }

    #[test]
    fn menu_items_empty_without_definition() {
        assert!(input_menu_items(None).is_empty());
        let entries = vec![MenuEnumEntry {
            identifier_value: 5,
            name: "Fast".into(),
            description: String::new(),
            icon: "0".into(),
        }];
        assert_eq!(input_menu_items(Some(&entries))[0].0, 5);
    }

    #[test]
    fn float_to_int_modes() {
        assert_eq!(float_to_int("ROUND", 1.6), Some(2));
        assert_eq!(float_to_int("FLOOR", -1.2), Some(-2));
        assert_eq!(float_to_int("CEILING", -1.2), Some(-1));
        assert_eq!(float_to_int("TRUNCATE", -1.8), Some(-1));
    }
}

#[cfg(test)]
mod definition_tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(structs().len(), 58);
        let total: usize = structs().iter().map(|s| s.properties.len()).sum();
        assert_eq!(total, 20);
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
        let mut inst = Instance::new("FunctionNodeInputBool").unwrap();
        let before = inst.get_bool("boolean");
        inst.set("boolean", Value::Bool(!before)).unwrap();
        assert_eq!(inst.get_bool("boolean"), !before);
        assert_eq!(inst.effects.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut inst = Instance::new("FunctionNodeFloatToInt").unwrap();
        inst.set("rounding_mode", Value::Enum(0)).unwrap();
        assert_eq!(inst.get_int("rounding_mode"), 0);
        let bad = inst.set("rounding_mode", Value::Enum(i64::MIN + 12345));
        assert!(matches!(bad, Err(AccessError::InvalidEnumValue { .. })));
    }
}
