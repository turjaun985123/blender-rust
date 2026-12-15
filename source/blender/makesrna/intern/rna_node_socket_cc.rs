//! Node socket RNA definitions — Rust port of the upstream makesrna file.
//!
//! Registers NodeSocket, NodeSocketStandard and every static socket subtype struct generated from the subtype table (float/int/vector/bool/color/string/menu and ID-pointer families, in their dimension and subtype variants).
//!
//! The definition surface below (structs, properties, enum item tables,
//! ranges, defaults, flags and update callbacks) mirrors the upstream
//! builder calls in registration order; helper definitions that upstream
//! expands into many structs are expanded here as well. Enum and flag
//! values were resolved against the DNA/RNA headers in the source tree.
//! Runtime accessor/update logic follows the definitions, implemented
//! over local stand-in DNA records.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_node_socket.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 2751;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: definition surface complete (interface socket subtypes are registered by the node-tree-interface file); runtime callbacks ported over stand-in DNA, but Python socket class registration, UI drawing, topology-cache queries and socket declaration objects are represented as named effects/inputs rather than executed";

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
        identifier: "NodeSocket",
        base: "",
        label: "Node Socket",
        description: "Input or output socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NONE",
        options: &["refine_func(\"rna_NodeSocket_refine\")", "path_func(\"rna_NodeSocket_path\")", "register_funcs(\"rna_NodeSocket_register\", \"rna_NodeSocket_unregister\", nullptr)", "system_idprops_func(\"rna_NodeSocket_idprops\")"],
        properties: &[
            PropertyDef {
                identifier: "name",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Name",
                description: "Socket name",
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
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "label",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Label",
                description: "Custom dynamic defined UI label for the socket. Can be translated if translation is enabled in the preferences",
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
                funcs: &["rna_NodeSocket_label_get", "rna_NodeSocket_label_length"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "identifier",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Identifier",
                description: "Unique identifier for mapping sockets",
                sdna: "identifier",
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
                identifier: "description",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Tooltip",
                description: "Socket tooltip",
                sdna: "description",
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
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_output",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Is Output",
                description: "True if the socket is an output, otherwise input",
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
                funcs: &["rna_NodeSocket_is_output_get"],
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
                description: "True if the socket is selected",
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
                funcs: &["rna_NodeSocket_select_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "hide",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Hide",
                description: "Hide the socket",
                sdna: "flag",
                sdna_flag: "SOCK_HIDDEN",
                sdna_flag_value: 2,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | ND_DISPLAY",
                funcs: &["nullptr", "rna_NodeSocket_hide_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "enabled",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Enabled",
                description: "Enable the socket",
                sdna: "flag",
                sdna_flag: "SOCK_UNAVAIL",
                sdna_flag_value: 8,
                sdna_negative: true,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | ND_DISPLAY, \"rna_NodeSocket_enabled_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "link_limit",
                kind: PropertyKind::Int,
                subtype: "",
                array_len: 0,
                label: "Link Limit",
                description: "Max number of links allowed for this socket",
                sdna: "limit",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: Some((1.0, 4095.0)),
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | NA_EDITED",
                funcs: &["rna_NodeSocket_link_limit_get", "rna_NodeSocket_link_limit_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_linked",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Linked",
                description: "True if the socket is connected",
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
                funcs: &["rna_NodeSocket_is_linked_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_unavailable",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Unavailable",
                description: "True if the socket is unavailable",
                sdna: "flag",
                sdna_flag: "SOCK_UNAVAIL",
                sdna_flag_value: 8,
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
                identifier: "is_multi_input",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Multi Input",
                description: "True if the socket can accept multiple ordered input links",
                sdna: "flag",
                sdna_flag: "SOCK_MULTI_INPUT",
                sdna_flag_value: 2048,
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
                identifier: "show_expanded",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Expanded",
                description: "Socket links are expanded in the user interface",
                sdna: "flag",
                sdna_flag: "SOCK_COLLAPSED",
                sdna_flag_value: 64,
                sdna_negative: true,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["no_deg_update"],
                update: "NC_NODE | NA_EDITED",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_inactive",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Inactive",
                description: "Socket is grayed out because it has been detected to not have any effect on the output",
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
                funcs: &["rna_NodeSocket_is_inactive_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "is_icon_visible",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Icon Visible",
                description: "Socket is drawn as interactive icon in the node editor",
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
                funcs: &["rna_NodeSocket_is_icon_visible_get"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "hide_value",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Hide Value",
                description: "Hide the socket input value",
                sdna: "flag",
                sdna_flag: "SOCK_HIDE_VALUE",
                sdna_flag_value: 128,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &[],
                update: "NC_NODE | ND_DISPLAY",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "pin_gizmo",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "Pin Gizmo",
                description: "Keep gizmo visible even when the node is not selected",
                sdna: "flag",
                sdna_flag: "SOCK_GIZMO_PIN",
                sdna_flag_value: 16,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["animatable(false)"],
                update: "NC_NODE | ND_NODE_GIZMO",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "node",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Node",
                description: "Node owning this socket",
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
                options: &["editable(false)", "no_ownership", "override_no_comparison"],
                update: "",
                funcs: &["rna_NodeSocket_node_get"],
                items: &[],
                items_name: "",
                struct_type: "Node",
                translation_context: "",
            },
            PropertyDef {
                identifier: "type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Type",
                description: "Data type",
                sdna: "type",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "SOCK_FLOAT",
                default_number: Some(0.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &["nullptr", "rna_NodeSocket_type_set"],
                items: &[
                    EnumItem::new(-1, "CUSTOM", "0", "Custom", ""),
                    EnumItem::new(0, "VALUE", "ICON_NODE_SOCKET_FLOAT", "Value", ""),
                    EnumItem::new(6, "INT", "ICON_NODE_SOCKET_INT", "Integer", ""),
                    EnumItem::new(4, "BOOLEAN", "ICON_NODE_SOCKET_BOOLEAN", "Boolean", ""),
                    EnumItem::new(1, "VECTOR", "ICON_NODE_SOCKET_VECTOR", "Vector", ""),
                    EnumItem::new(14, "ROTATION", "ICON_NODE_SOCKET_ROTATION", "Rotation", ""),
                    EnumItem::new(16, "MATRIX", "ICON_NODE_SOCKET_MATRIX", "Matrix", ""),
                    EnumItem::new(7, "STRING", "ICON_NODE_SOCKET_STRING", "String", ""),
                    EnumItem::new(2, "RGBA", "ICON_NODE_SOCKET_RGBA", "RGBA", ""),
                    EnumItem::new(3, "SHADER", "ICON_NODE_SOCKET_SHADER", "Shader", ""),
                    EnumItem::new(8, "OBJECT", "ICON_NODE_SOCKET_OBJECT", "Object", ""),
                    EnumItem::new(9, "IMAGE", "ICON_NODE_SOCKET_IMAGE", "Image", ""),
                    EnumItem::new(10, "GEOMETRY", "ICON_NODE_SOCKET_GEOMETRY", "Geometry", ""),
                    EnumItem::new(11, "COLLECTION", "ICON_NODE_SOCKET_COLLECTION", "Collection", ""),
                    EnumItem::new(12, "TEXTURE", "ICON_NODE_SOCKET_TEXTURE", "Texture", ""),
                    EnumItem::new(13, "MATERIAL", "ICON_NODE_SOCKET_MATERIAL", "Material", ""),
                    EnumItem::new(15, "MENU", "ICON_NODE_SOCKET_MENU", "Menu", ""),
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
                items_name: "rna_enum_node_socket_type_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "display_shape",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Shape",
                description: "Socket shape",
                sdna: "display_shape",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "SOCK_DISPLAY_SHAPE_CIRCLE",
                default_number: Some(0.0),
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "CIRCLE", "0", "Circle", ""),
                    EnumItem::new(1, "SQUARE", "0", "Square", ""),
                    EnumItem::new(2, "DIAMOND", "0", "Diamond", ""),
                    EnumItem::new(3, "CIRCLE_DOT", "0", "Circle with inner dot", ""),
                    EnumItem::new(4, "SQUARE_DOT", "0", "Square with inner dot", ""),
                    EnumItem::new(5, "DIAMOND_DOT", "0", "Diamond with inner dot", ""),
                    EnumItem::new(6, "LINE", "0", "Line", ""),
                    EnumItem::new(7, "VOLUME_GRID", "0", "Volume Grid", ""),
                    EnumItem::new(8, "LIST", "0", "List", ""),
                ],
                items_name: "rna_enum_node_socket_display_shape_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "inferred_structure_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Inferred Structure Type",
                description: "Best known structure type of the socket. This may not match the socket shape, e.g. for unlinked input sockets",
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
                funcs: &["rna_NodeSocket_inferred_structure_type_get"],
                items: &[
                    EnumItem::new(0, "AUTO", "0", "Auto", "Automatically detect a good structure type based on how the socket is used"),
                    EnumItem::new(2, "DYNAMIC", "0", "Dynamic", "Socket can work with different kinds of structures"),
                    EnumItem::new(3, "FIELD", "0", "Field", "Socket expects a field"),
                    EnumItem::new(4, "GRID", "0", "Grid", "Socket expects a grid"),
                    EnumItem::new(5, "LIST", "0", "List", "Socket expects a list"),
                    EnumItem::new(1, "SINGLE", "0", "Single", "Socket expects a single value"),
                ],
                items_name: "rna_enum_node_socket_structure_type_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "bl_idname",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "ID Name",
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
                options: &["registerable"],
                update: "",
                funcs: &["rna_NodeSocket_bl_idname_get", "rna_NodeSocket_bl_idname_length", "rna_NodeSocket_bl_idname_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "bl_label",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Type Label",
                description: "Label to display for the socket type in the UI",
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
                options: &["registerable_optional"],
                update: "",
                funcs: &["rna_NodeSocket_bl_label_get", "rna_NodeSocket_bl_label_length", "rna_NodeSocket_bl_label_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "bl_subtype_label",
                kind: PropertyKind::String,
                subtype: "",
                array_len: 0,
                label: "Subtype Label",
                description: "Label to display for the socket subtype in the UI",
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
                options: &["registerable_optional"],
                update: "",
                funcs: &["rna_NodeSocket_bl_subtype_label_get", "rna_NodeSocket_bl_subtype_label_length", "rna_NodeSocket_bl_subtype_label_set"],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
        ],
        functions: &[
            FunctionDef {
                identifier: "draw",
                callback: "",
                description: "Draw socket",
                options: &["registerable"],
                params: &[
                PropertyDef {
                    identifier: "context",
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
                    options: &["never_null", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Context",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "layout",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Layout",
                    description: "Layout in the UI",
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
                    struct_type: "UILayout",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "node",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Node",
                    description: "Node the socket belongs to",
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
                    options: &["never_null", "required", "rna_pointer"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Node",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "text",
                    kind: PropertyKind::String,
                    subtype: "",
                    array_len: 0,
                    label: "Text",
                    description: "Text label to draw alongside properties",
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
            FunctionDef {
                identifier: "draw_color",
                callback: "",
                description: "Color of the socket icon",
                options: &["registerable_optional"],
                params: &[
                PropertyDef {
                    identifier: "context",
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
                    options: &["never_null", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Context",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "node",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Node",
                    description: "Node the socket belongs to",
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
                    options: &["never_null", "required", "rna_pointer"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Node",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "color",
                    kind: PropertyKind::FloatArray,
                    subtype: "",
                    array_len: 4,
                    label: "Color",
                    description: "",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 1.0)),
                    soft_range: None,
                    step: 1.0,
                    precision: -1,
                    default_value: "{0.0f, 0.0f, 0.0f, 1.0f}",
                    default_number: None,
                    options: &["function_output"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "draw_color_simple",
                callback: "",
                description: "Color of the socket icon. Used to draw sockets in places where the socket does not belong to a node, like the node interface panel. Also used to draw node sockets if draw_color is not defined.",
                options: &["no_self", "registerable_optional"],
                params: &[
                PropertyDef {
                    identifier: "color",
                    kind: PropertyKind::FloatArray,
                    subtype: "",
                    array_len: 4,
                    label: "Color",
                    description: "",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 1.0)),
                    soft_range: None,
                    step: 1.0,
                    precision: -1,
                    default_value: "{0.0f, 0.0f, 0.0f, 1.0f}",
                    default_number: None,
                    options: &["function_output"],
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
        identifier: "NodeSocketStandard",
        base: "NodeSocket",
        label: "",
        description: "",
        sdna: "bNodeSocket",
        icon: "",
        options: &[],
        properties: &[

        ],
        functions: &[
            FunctionDef {
                identifier: "draw",
                callback: "rna_NodeSocketStandard_draw",
                description: "Draw socket",
                options: &["use_self_id"],
                params: &[
                PropertyDef {
                    identifier: "context",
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
                    options: &["never_null", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Context",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "layout",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Layout",
                    description: "Layout in the UI",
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
                    struct_type: "UILayout",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "node",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Node",
                    description: "Node the socket belongs to",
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
                    options: &["never_null", "required", "rna_pointer"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Node",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "text",
                    kind: PropertyKind::String,
                    subtype: "",
                    array_len: 0,
                    label: "Text",
                    description: "Text label to draw alongside properties",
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
            FunctionDef {
                identifier: "draw_color",
                callback: "rna_NodeSocketStandard_draw_color",
                description: "Color of the socket icon",
                options: &["use_self_id"],
                params: &[
                PropertyDef {
                    identifier: "context",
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
                    options: &["never_null", "required"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Context",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "node",
                    kind: PropertyKind::Pointer,
                    subtype: "",
                    array_len: 0,
                    label: "Node",
                    description: "Node the socket belongs to",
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
                    options: &["never_null", "required", "rna_pointer"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "Node",
                    translation_context: "",
                },
                PropertyDef {
                    identifier: "color",
                    kind: PropertyKind::FloatArray,
                    subtype: "",
                    array_len: 4,
                    label: "Color",
                    description: "",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 1.0)),
                    soft_range: None,
                    step: 1.0,
                    precision: -1,
                    default_value: "{0.0f, 0.0f, 0.0f, 1.0f}",
                    default_number: None,
                    options: &["function_output"],
                    update: "",
                    funcs: &[],
                    items: &[],
                    items_name: "",
                    struct_type: "",
                    translation_context: "",
                },
                ],
            },
            FunctionDef {
                identifier: "draw_color_simple",
                callback: "rna_NodeSocketStandard_draw_color_simple",
                description: "Color of the socket icon",
                options: &["use_self_type", "registerable_optional"],
                params: &[
                PropertyDef {
                    identifier: "color",
                    kind: PropertyKind::FloatArray,
                    subtype: "",
                    array_len: 4,
                    label: "Color",
                    description: "",
                    sdna: "",
                    sdna_flag: "",
                    sdna_flag_value: 0,
                    sdna_negative: false,
                    range: Some((0.0, 1.0)),
                    soft_range: None,
                    step: 1.0,
                    precision: -1,
                    default_value: "{0.0f, 0.0f, 0.0f, 1.0f}",
                    default_number: None,
                    options: &["function_output"],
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
        identifier: "NodeSocketFloat",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_NONE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatUnsigned",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_UNSIGNED",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatPercentage",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_PERCENTAGE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatFactor",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_FACTOR",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatMass",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_MASS",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatAngle",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_ANGLE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatTime",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatTimeAbsolute",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_TIME_ABSOLUTE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatDistance",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_DISTANCE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatWavelength",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_WAVELENGTH",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatColorTemperature",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_COLOR_TEMPERATURE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatFrequency",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_FREQUENCY",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatPixel",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_PIXEL",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketFloatWavelengthUm",
        base: "NodeSocketStandard",
        label: "Float Node Socket",
        description: "Floating-point number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FLOAT",
        options: &["sdna_from(bNodeSocketValueFloat,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Float,
                subtype: "PROP_WAVELENGTH_UM",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_float_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_float_range", "rna_NodeSocketStandard_float_precision"],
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
        identifier: "NodeSocketInt",
        base: "NodeSocketStandard",
        label: "Integer Node Socket",
        description: "Integer number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT",
        options: &["sdna_from(bNodeSocketValueInt,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Int,
                subtype: "PROP_NONE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "0",
                default_number: Some(0.0),
                options: &["default_func(\"rna_NodeSocketStandard_int_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_range"],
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
        identifier: "NodeSocketIntUnsigned",
        base: "NodeSocketStandard",
        label: "Integer Node Socket",
        description: "Integer number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT",
        options: &["sdna_from(bNodeSocketValueInt,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Int,
                subtype: "PROP_UNSIGNED",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "0",
                default_number: Some(0.0),
                options: &["default_func(\"rna_NodeSocketStandard_int_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_range"],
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
        identifier: "NodeSocketIntPercentage",
        base: "NodeSocketStandard",
        label: "Integer Node Socket",
        description: "Integer number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT",
        options: &["sdna_from(bNodeSocketValueInt,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Int,
                subtype: "PROP_PERCENTAGE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "100",
                default_number: Some(100.0),
                options: &["default_func(\"rna_NodeSocketStandard_int_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_range"],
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
        identifier: "NodeSocketIntFactor",
        base: "NodeSocketStandard",
        label: "Integer Node Socket",
        description: "Integer number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT",
        options: &["sdna_from(bNodeSocketValueInt,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Int,
                subtype: "PROP_FACTOR",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "1",
                default_number: Some(1.0),
                options: &["default_func(\"rna_NodeSocketStandard_int_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_range"],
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
        identifier: "NodeSocketIntPixel",
        base: "NodeSocketStandard",
        label: "Integer Node Socket",
        description: "Integer number socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT",
        options: &["sdna_from(bNodeSocketValueInt,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Int,
                subtype: "PROP_PIXEL",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "0",
                default_number: Some(0.0),
                options: &["default_func(\"rna_NodeSocketStandard_int_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_range"],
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
        identifier: "NodeSocketBool",
        base: "NodeSocketStandard",
        label: "Boolean Node Socket",
        description: "Boolean value socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_BOOLEAN",
        options: &["sdna_from(bNodeSocketValueBoolean,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Bool,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "1",
                sdna_flag_value: 1,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "default_func(\"rna_NodeSocketStandard_boolean_default\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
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
        identifier: "NodeSocketVector",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_NONE",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorFactor",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_FACTOR",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPercentage",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PERCENTAGE",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorTranslation",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_TRANSLATION",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorDirection",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_DIRECTION",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorVelocity",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_VELOCITY",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorAcceleration",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_ACCELERATION",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorEuler",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_EULER",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorXYZ",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_XYZ",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPixel",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PIXEL",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVector2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_NONE",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorFactor2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_FACTOR",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPercentage2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PERCENTAGE",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorTranslation2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_TRANSLATION",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorDirection2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_DIRECTION",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorVelocity2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_VELOCITY",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorAcceleration2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_ACCELERATION",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorEuler2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_EULER",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorXYZ2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_XYZ",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPixel2D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PIXEL",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVector4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_NONE",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorFactor4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_FACTOR",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPercentage4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PERCENTAGE",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorTranslation4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_TRANSLATION",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorDirection4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_DIRECTION",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorVelocity4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_VELOCITY",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorAcceleration4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_ACCELERATION",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorEuler4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_EULER",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorXYZ4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_XYZ",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketVectorPixel4D",
        base: "NodeSocketStandard",
        label: "Vector Node Socket",
        description: "3D vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_VECTOR",
        options: &["sdna_from(bNodeSocketValueVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_PIXEL",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_vector_range"],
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
        identifier: "NodeSocketIntVector2D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_NONE",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorUnsigned2D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_UNSIGNED",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorPercentage2D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_PERCENTAGE",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorFactor2D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_FACTOR",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorPixel2D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_PIXEL",
                array_len: 2,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVector3D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_NONE",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorUnsigned3D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_UNSIGNED",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorPercentage3D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_PERCENTAGE",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorFactor3D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_FACTOR",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketIntVectorPixel3D",
        base: "NodeSocketStandard",
        label: "Integer Vector Node Socket",
        description: "Integer vector socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_INT_VECTOR",
        options: &["sdna_from(bNodeSocketValueIntVector,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::IntArray,
                subtype: "PROP_PIXEL",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_int_vector_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "rna_NodeSocketStandard_int_vector_range"],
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
        identifier: "NodeSocketRotation",
        base: "NodeSocketStandard",
        label: "Rotation Node Socket",
        description: "Rotation value socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_ROTATION",
        options: &["sdna_from(bNodeSocketValueRotation,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_EULER",
                array_len: 3,
                label: "",
                description: "",
                sdna: "value_euler",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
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
        identifier: "NodeSocketMatrix",
        base: "NodeSocketStandard",
        label: "Matrix Node Socket",
        description: "Matrix value socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_MATRIX",
        options: &["sdna_from(bNodeSocket,)"],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketColor",
        base: "NodeSocketStandard",
        label: "Color Node Socket",
        description: "RGBA color socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_RGBA",
        options: &["sdna_from(bNodeSocketValueRGBA,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::FloatArray,
                subtype: "PROP_COLOR",
                array_len: 4,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "default_func(\"rna_NodeSocketStandard_color_default\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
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
        identifier: "NodeSocketString",
        base: "NodeSocketStandard",
        label: "String Node Socket",
        description: "String socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_STRING",
        options: &["sdna_from(bNodeSocketValueString,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::String,
                subtype: "PROP_NONE",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "default_func(\"rna_NodeSocketStandard_string_default\")", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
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
        identifier: "NodeSocketStringFilePath",
        base: "NodeSocketStandard",
        label: "String Node Socket",
        description: "String socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_STRING",
        options: &["sdna_from(bNodeSocketValueString,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::String,
                subtype: "PROP_FILEPATH",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "default_func(\"rna_NodeSocketStandard_string_default\")", "context_update", "path_supports_blend_relative", "filepath_filter_func(\"rna_NodeSocketString_filepath_filter\")"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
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
        identifier: "NodeSocketShader",
        base: "NodeSocketStandard",
        label: "Shader Node Socket",
        description: "Shader socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_SHADER",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketObject",
        base: "NodeSocketStandard",
        label: "Object Node Socket",
        description: "Object socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_OBJECT",
        options: &["sdna_from(bNodeSocketValueObject,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Object",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketImage",
        base: "NodeSocketStandard",
        label: "Image Node Socket",
        description: "Image socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_IMAGE",
        options: &["sdna_from(bNodeSocketValueImage,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &["nullptr", "nullptr", "nullptr", "rna_Image_no_renderresult_or_viewer_poll"],
                items: &[],
                items_name: "",
                struct_type: "Image",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketGeometry",
        base: "NodeSocketStandard",
        label: "Geometry Node Socket",
        description: "Geometry socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_GEOMETRY",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketCollection",
        base: "NodeSocketStandard",
        label: "Collection Node Socket",
        description: "Collection socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_COLLECTION",
        options: &["sdna_from(bNodeSocketValueCollection,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Collection",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketTexture",
        base: "NodeSocketStandard",
        label: "Texture Node Socket",
        description: "Texture socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_TEXTURE",
        options: &["sdna_from(bNodeSocketValueTexture,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Texture",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketMaterial",
        base: "NodeSocketStandard",
        label: "Material Node Socket",
        description: "Material socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_MATERIAL",
        options: &["sdna_from(bNodeSocketValueMaterial,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Material",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketMenu",
        base: "NodeSocketStandard",
        label: "Menu Node Socket",
        description: "Menu socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_MENU",
        options: &["sdna_from(bNodeSocketValueMenu,default_value)", "sdna_from(bNodeSocket,)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["default_func(\"rna_NodeSocketStandard_menu_default\")", "ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "animatable(false)", "context_update"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_update\"",
                funcs: &["nullptr", "nullptr", "RNA_node_socket_menu_itemf"],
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
        identifier: "NodeSocketBundle",
        base: "NodeSocketStandard",
        label: "Bundle Node Socket",
        description: "Bundle socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_BUNDLE",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketClosure",
        base: "NodeSocketStandard",
        label: "Closure Node Socket",
        description: "Closure socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_CLOSURE",
        options: &["sdna_from(bNodeSocketValueClosure,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "closure_type",
                kind: PropertyKind::Enum,
                subtype: "",
                array_len: 0,
                label: "Type",
                description: "",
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
                options: &["animatable(false)"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &[],
                items: &[
                    EnumItem::new(0, "NONE", "0", "None", ""),
                    EnumItem::new(1, "FLOAT_CURVE", "0", "Float Curve", ""),
                    EnumItem::new(2, "VECTOR_CURVES", "0", "Vector Curves", ""),
                    EnumItem::new(3, "RGB_CURVES", "0", "RGB Curves", ""),
                    EnumItem::new(4, "COLOR_RAMP", "0", "Color Ramp", ""),
                ],
                items_name: "rna_enum_socket_closure_type_items",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "curve_mapping",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Curve Mapping",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "",
                translation_context: "",
            },
            PropertyDef {
                identifier: "color_ramp",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "Color Ramp",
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
                options: &[],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocket_update\"",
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
        identifier: "NodeSocketFont",
        base: "NodeSocketStandard",
        label: "Font Node Socket",
        description: "Font socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_FONT",
        options: &["sdna_from(bNodeSocketValueFont,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "VectorFont",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketScene",
        base: "NodeSocketStandard",
        label: "Scene Node Socket",
        description: "Scene socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_SCENE",
        options: &["sdna_from(bNodeSocketValueScene,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Scene",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketText",
        base: "NodeSocketStandard",
        label: "Text Node Socket",
        description: "Text socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_TEXT",
        options: &["sdna_from(bNodeSocketValueText,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Text",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketMask",
        base: "NodeSocketStandard",
        label: "Mask Node Socket",
        description: "Mask socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_MASK",
        options: &["sdna_from(bNodeSocketValueMask,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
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
        identifier: "NodeSocketSound",
        base: "NodeSocketStandard",
        label: "Sound Node Socket",
        description: "Sound socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_SOUND",
        options: &["sdna_from(bNodeSocketValueSound,default_value)"],
        properties: &[
            PropertyDef {
                identifier: "default_value",
                kind: PropertyKind::Pointer,
                subtype: "",
                array_len: 0,
                label: "",
                description: "",
                sdna: "value",
                sdna_flag: "",
                sdna_flag_value: 0,
                sdna_negative: false,
                range: None,
                soft_range: None,
                step: 0.0,
                precision: -1,
                default_value: "",
                default_number: None,
                options: &["ui_name_func(\"rna_NodeSocketStandard_name_func\")", "ui_description_func(\"rna_NodeSocketStandard_description_func\")", "editable", "id_refcount", "context_update", "overridable_library"],
                update: "NC_NODE | NA_EDITED, \"rna_NodeSocketStandard_value_and_relation_update\"",
                funcs: &[],
                items: &[],
                items_name: "",
                struct_type: "Sound",
                translation_context: "",
            },
        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketDynamic",
        base: "NodeSocketStandard",
        label: "Dynamic Node Socket",
        description: "Dynamic socket of a node",
        sdna: "bNodeSocket",
        icon: "ICON_NODE_SOCKET_DYNAMIC",
        options: &[],
        properties: &[

        ],
        functions: &[

        ],
    },
    StructDef {
        identifier: "NodeSocketVirtual",
        base: "NodeSocketStandard",
        label: "Virtual Node Socket",
        description: "Virtual socket of a node",
        sdna: "bNodeSocket",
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
    "RNA_node_socket_menu_itemf",
    "rna_Image_no_renderresult_or_viewer_poll",
    "rna_NodeSocketStandard_boolean_default",
    "rna_NodeSocketStandard_color_default",
    "rna_NodeSocketStandard_description_func",
    "rna_NodeSocketStandard_draw",
    "rna_NodeSocketStandard_draw_color",
    "rna_NodeSocketStandard_draw_color_simple",
    "rna_NodeSocketStandard_float_default",
    "rna_NodeSocketStandard_float_precision",
    "rna_NodeSocketStandard_float_range",
    "rna_NodeSocketStandard_int_default",
    "rna_NodeSocketStandard_int_range",
    "rna_NodeSocketStandard_int_vector_default",
    "rna_NodeSocketStandard_int_vector_range",
    "rna_NodeSocketStandard_menu_default",
    "rna_NodeSocketStandard_name_func",
    "rna_NodeSocketStandard_string_default",
    "rna_NodeSocketStandard_value_and_relation_update",
    "rna_NodeSocketStandard_value_update",
    "rna_NodeSocketStandard_vector_default",
    "rna_NodeSocketStandard_vector_range",
    "rna_NodeSocketString_filepath_filter",
    "rna_NodeSocket_bl_idname_get",
    "rna_NodeSocket_bl_idname_length",
    "rna_NodeSocket_bl_idname_set",
    "rna_NodeSocket_bl_label_get",
    "rna_NodeSocket_bl_label_length",
    "rna_NodeSocket_bl_label_set",
    "rna_NodeSocket_bl_subtype_label_get",
    "rna_NodeSocket_bl_subtype_label_length",
    "rna_NodeSocket_bl_subtype_label_set",
    "rna_NodeSocket_enabled_update",
    "rna_NodeSocket_hide_set",
    "rna_NodeSocket_idprops",
    "rna_NodeSocket_inferred_structure_type_get",
    "rna_NodeSocket_is_icon_visible_get",
    "rna_NodeSocket_is_inactive_get",
    "rna_NodeSocket_is_linked_get",
    "rna_NodeSocket_is_output_get",
    "rna_NodeSocket_label_get",
    "rna_NodeSocket_label_length",
    "rna_NodeSocket_link_limit_get",
    "rna_NodeSocket_link_limit_set",
    "rna_NodeSocket_node_get",
    "rna_NodeSocket_path",
    "rna_NodeSocket_refine",
    "rna_NodeSocket_register",
    "rna_NodeSocket_select_get",
    "rna_NodeSocket_type_set",
    "rna_NodeSocket_unregister",
    "rna_NodeSocket_update",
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
// ---------------------------------------------------------------------------

/// Socket flag bits (`SOCK_*` in `DNA_node_types.h`, verified in-tree).
pub const SOCK_HIDDEN: i64 = 1 << 1;
pub const SOCK_SELECT: i64 = 1 << 0;
pub const SOCK_UNAVAIL: i64 = 1 << 3;
pub const SOCK_IS_LINKED: i64 = 1 << 2;
/// In/out selectors.
pub const SOCK_IN: i64 = 1;
pub const SOCK_OUT: i64 = 2;
/// Custom (Python-registered) socket type value.
pub const SOCK_CUSTOM: i64 = -1;

/// Stand-in `bNodeSocket` plus the type-info fields callbacks read.
#[derive(Clone, Debug, Default)]
pub struct NodeSocketData {
    pub name: String,
    pub description: String,
    pub identifier: String,
    pub flag: i64,
    pub in_out: i64,
    pub socket_type: i64,
    pub subtype: String,
    /// Registered struct name for this socket type, if any.
    pub ext_srna: Option<String>,
    /// Type-info identity strings.
    pub type_idname: String,
    pub type_label: String,
    pub type_subtype_label: String,
    pub link_limit: i64,
    pub is_linked: bool,
    pub is_inactive: bool,
    pub is_icon_visible: bool,
    pub inferred_structure_type: i64,
    /// Node owning the socket and whether it is a reroute.
    pub owner_node_name: String,
    pub owner_is_reroute: bool,
    pub owner_is_custom: bool,
    /// Index within the owner's input/output list.
    pub index_in_node: i64,
}

/// `rna_NodeSocket_refine`: registered subclass when present, else base.
pub fn node_socket_refine(socket: &NodeSocketData) -> &str {
    socket.ext_srna.as_deref().unwrap_or("NodeSocket")
}

/// `rna_NodeSocket_path`.
pub fn node_socket_path(socket: &NodeSocketData) -> String {
    let escaped = socket
        .owner_node_name
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    if socket.in_out == SOCK_IN {
        format!("nodes[\"{escaped}\"].inputs[{}]", socket.index_in_node)
    } else {
        format!("nodes[\"{escaped}\"].outputs[{}]", socket.index_in_node)
    }
}

/// `rna_NodeSocket_type_set`: built-in nodes refuse type changes; custom
/// nodes adopt the new type. Returns whether the change was applied.
pub fn node_socket_type_set(socket: &mut NodeSocketData, value: i64) -> bool {
    if !socket.owner_is_custom {
        return false;
    }
    socket.socket_type = value;
    true
}

/// `rna_NodeSocket_bl_idname_set`: only custom types may be renamed.
pub fn node_socket_bl_idname_set(socket: &mut NodeSocketData, value: &str) -> Result<(), String> {
    if socket.socket_type != SOCK_CUSTOM {
        return Err(format!(
            "Cannot modify 'bl_idname' of built-in socket type '{}'",
            socket.type_idname
        ));
    }
    socket.type_idname = value.to_string();
    Ok(())
}

/// `rna_NodeSocket_is_output_get` / `_select_get`.
pub fn node_socket_is_output(socket: &NodeSocketData) -> bool {
    socket.in_out == SOCK_OUT
}
pub fn node_socket_select(socket: &NodeSocketData) -> bool {
    socket.flag & SOCK_SELECT != 0
}

/// `rna_NodeSocket_link_limit_set`: 0 means the maximum, 0xFFF. The getter
/// upstream derives the effective limit from the socket; the stored value
/// is returned here.
pub fn node_socket_link_limit_set(socket: &mut NodeSocketData, value: i64) {
    socket.link_limit = if value == 0 { 0xFFF } else { value };
}
pub fn node_socket_link_limit_get(socket: &NodeSocketData) -> i64 {
    socket.link_limit
}

/// `rna_NodeSocket_hide_set`: linked sockets and reroute sockets refuse to
/// hide; hiding also deselects.
pub fn node_socket_hide_set(socket: &mut NodeSocketData, value: bool) {
    if socket.flag & SOCK_IS_LINKED != 0 {
        return;
    }
    if socket.owner_is_reroute {
        return;
    }
    if value {
        socket.flag |= SOCK_HIDDEN;
        socket.flag &= !SOCK_SELECT;
    } else {
        socket.flag &= !SOCK_HIDDEN;
    }
}

/// Update tags for the socket update callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketUpdateEffect {
    TagSocketProperty,
    TagSocketAvailability,
    EnsureInvariants,
    RelationsTag,
}

pub fn node_socket_update() -> [SocketUpdateEffect; 2] {
    [SocketUpdateEffect::TagSocketProperty, SocketUpdateEffect::EnsureInvariants]
}
pub fn node_socket_enabled_update() -> [SocketUpdateEffect; 2] {
    [SocketUpdateEffect::TagSocketAvailability, SocketUpdateEffect::EnsureInvariants]
}
/// `rna_NodeSocketStandard_value_update` forwards to the socket update;
/// the relation variant additionally tags relations.
pub fn node_socket_standard_value_update() -> [SocketUpdateEffect; 2] {
    node_socket_update()
}
pub fn node_socket_standard_value_and_relation_update() -> [SocketUpdateEffect; 3] {
    [
        SocketUpdateEffect::TagSocketProperty,
        SocketUpdateEffect::EnsureInvariants,
        SocketUpdateEffect::RelationsTag,
    ]
}

/// Registration validation shared by `rna_NodeSocket_register`: the
/// identifier must fit the DNA idname field (64 bytes including the NUL in
/// this tree's `bNodeSocket`).
pub const SOCKET_IDNAME_MAX: usize = 64;
pub fn node_socket_register_check(identifier: &str) -> Result<(), String> {
    if identifier.len() >= SOCKET_IDNAME_MAX {
        return Err(format!(
            "Registering node socket class: '{identifier}' is too long, maximum length is {SOCKET_IDNAME_MAX}"
        ));
    }
    Ok(())
}

/// Which draw hooks a registered class provides, wired into the type info
/// by the register callback in declaration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SocketDrawHooks {
    pub draw: bool,
    pub draw_color: bool,
    pub draw_color_simple: bool,
}

pub fn socket_draw_hooks(have_function: [bool; 3]) -> SocketDrawHooks {
    SocketDrawHooks {
        draw: have_function[0],
        draw_color: have_function[1],
        draw_color_simple: have_function[2],
    }
}

/// Range quadruple `(min, max, soft_min, soft_max)` the range callbacks
/// produce. A stored max below the min is first raised to the min.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueRange {
    pub min: f64,
    pub max: f64,
    pub soft_min: f64,
    pub soft_max: f64,
}

fn fixed_soft_max(min: f64, max: f64) -> f64 {
    if max < min { min } else { max }
}

/// `rna_NodeSocketStandard_float_range`.
pub fn standard_float_range(subtype: &str, stored_min: f32, stored_max: f32) -> ValueRange {
    ValueRange {
        min: if subtype == "PROP_UNSIGNED" { 0.0 } else { -(f32::MAX as f64) },
        max: f32::MAX as f64,
        soft_min: stored_min as f64,
        soft_max: fixed_soft_max(stored_min as f64, stored_max as f64),
    }
}

/// `rna_NodeSocketStandard_int_range`.
pub fn standard_int_range(subtype: &str, stored_min: i64, stored_max: i64) -> (i64, i64, i64, i64) {
    (
        if subtype == "PROP_UNSIGNED" { 0 } else { i32::MIN as i64 },
        i32::MAX as i64,
        stored_min,
        if stored_max < stored_min { stored_min } else { stored_max },
    )
}

/// `rna_NodeSocketStandard_vector_range` (no unsigned special case).
pub fn standard_vector_range(stored_min: f32, stored_max: f32) -> ValueRange {
    ValueRange {
        min: -(f32::MAX as f64),
        max: f32::MAX as f64,
        soft_min: stored_min as f64,
        soft_max: fixed_soft_max(stored_min as f64, stored_max as f64),
    }
}

/// `rna_NodeSocketStandard_int_vector_range`.
pub fn standard_int_vector_range(subtype: &str, stored_min: i64, stored_max: i64) -> (i64, i64, i64, i64) {
    standard_int_range(subtype, stored_min, stored_max)
}

/// UI precision scale (`UI_PRECISION_FLOAT_SCALE`).
pub const UI_PRECISION_FLOAT_SCALE: f32 = 0.01;

/// `rna_NodeSocketStandard_float_precision`: `(step, precision)`.
pub fn standard_float_precision(stored_step: f32, stored_precision: i64) -> (f32, i64) {
    (stored_step / UI_PRECISION_FLOAT_SCALE, stored_precision)
}

/// Declaration defaults: without a socket declaration every default
/// callback yields the zero value; with one it forwards the declared
/// default. The generic helpers below encode that branch per kind.
pub fn standard_float_default(declared: Option<f32>) -> f32 {
    declared.unwrap_or(0.0)
}
pub fn standard_int_default(declared: Option<i64>) -> i64 {
    declared.unwrap_or(0)
}
pub fn standard_boolean_default(declared: Option<bool>) -> bool {
    declared.unwrap_or(false)
}
pub fn standard_vector_default(declared: Option<&[f32]>, dimensions: usize) -> Vec<f32> {
    match declared {
        Some(values) => values.iter().take(dimensions).copied().collect(),
        None => vec![0.0; dimensions],
    }
}
pub fn standard_int_vector_default(declared: Option<&[i64]>, dimensions: usize) -> Vec<i64> {
    match declared {
        Some(values) => values.iter().take(dimensions).copied().collect(),
        None => vec![0; dimensions],
    }
}
pub fn standard_color_default(declared: Option<[f32; 4]>) -> [f32; 4] {
    declared.unwrap_or([0.0; 4])
}
pub fn standard_string_default(declared: Option<&str>) -> String {
    declared.unwrap_or("").to_string()
}
pub fn standard_menu_default(declared: Option<i64>) -> i64 {
    declared.unwrap_or(0)
}

/// One runtime menu enum entry (`RuntimeNodeEnumItem`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeMenuItem {
    pub identifier_value: i64,
    pub name: String,
    pub description: String,
    pub icon: String,
}

/// `RNA_node_enum_definition_itemf`: name doubles as RNA identifier.
pub fn node_enum_definition_items(
    items: &[RuntimeMenuItem],
) -> Vec<(i64, String, String, String, String)> {
    items
        .iter()
        .map(|i| {
            (
                i.identifier_value,
                i.name.clone(),
                i.icon.clone(),
                i.name.clone(),
                i.description.clone(),
            )
        })
        .collect()
}

/// `RNA_node_socket_menu_itemf`: no socket or no menu definition, no items.
pub fn node_socket_menu_items(
    menu: Option<&[RuntimeMenuItem]>,
) -> Vec<(i64, String, String, String, String)> {
    match menu {
        None => Vec::new(),
        Some(items) => node_enum_definition_items(items),
    }
}

/// `rna_NodeSocketString_filepath_filter`: the declaration's path filter,
/// when the socket has a string declaration.
pub fn node_socket_string_filepath_filter(declared_filter: Option<&str>) -> Option<String> {
    declared_filter.map(str::to_string)
}

/// Static subtype table entry: socket struct, interface struct, data type
/// and subtype for every built-in socket subtype this file registers.
/// Derived from the registered structs themselves.
pub fn socket_subtype_structs() -> Vec<&'static StructDef> {
    structs()
        .iter()
        .filter(|s| s.base == "NodeSocketStandard" && s.identifier != "NodeSocketVirtual")
        .collect()
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    #[test]
    fn hide_refused_for_linked_and_reroute() {
        let mut s = NodeSocketData { flag: SOCK_IS_LINKED | SOCK_SELECT, ..Default::default() };
        node_socket_hide_set(&mut s, true);
        assert_eq!(s.flag & SOCK_HIDDEN, 0);
        s.flag = SOCK_SELECT;
        node_socket_hide_set(&mut s, true);
        assert_ne!(s.flag & SOCK_HIDDEN, 0);
        assert_eq!(s.flag & SOCK_SELECT, 0);
        node_socket_hide_set(&mut s, false);
        assert_eq!(s.flag & SOCK_HIDDEN, 0);
    }

    #[test]
    fn link_limit_zero_means_max() {
        let mut s = NodeSocketData::default();
        node_socket_link_limit_set(&mut s, 0);
        assert_eq!(node_socket_link_limit_get(&s), 0xFFF);
        node_socket_link_limit_set(&mut s, 3);
        assert_eq!(node_socket_link_limit_get(&s), 3);
    }

    #[test]
    fn type_set_only_on_custom_nodes() {
        let mut s = NodeSocketData { socket_type: 0, owner_is_custom: false, ..Default::default() };
        assert!(!node_socket_type_set(&mut s, 2));
        s.owner_is_custom = true;
        assert!(node_socket_type_set(&mut s, 2));
        assert_eq!(s.socket_type, 2);
    }

    #[test]
    fn ranges_fix_inverted_soft_max() {
        let r = standard_float_range("PROP_UNSIGNED", 5.0, 1.0);
        assert_eq!(r.min, 0.0);
        assert_eq!(r.soft_max, 5.0);
        let r = standard_int_range("PROP_NONE", 5, 1);
        assert_eq!(r, (i32::MIN as i64, i32::MAX as i64, 5, 5));
    }

    #[test]
    fn defaults_without_declaration_are_zero() {
        assert_eq!(standard_float_default(None), 0.0);
        assert_eq!(standard_vector_default(None, 3), vec![0.0, 0.0, 0.0]);
        assert_eq!(standard_color_default(None), [0.0; 4]);
        assert_eq!(standard_menu_default(Some(7)), 7);
    }

    #[test]
    fn path_uses_direction_and_index() {
        let s = NodeSocketData {
            in_out: SOCK_OUT,
            owner_node_name: "Group \"A\"".into(),
            index_in_node: 2,
            ..Default::default()
        };
        assert_eq!(node_socket_path(&s), "nodes[\"Group \\\"A\\\"\"].outputs[2]");
    }
}

#[cfg(test)]
mod definition_tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(structs().len(), 84);
        let total: usize = structs().iter().map(|s| s.properties.len()).sum();
        assert_eq!(total, 102);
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
        let mut inst = Instance::new("NodeSocket").unwrap();
        let before = inst.get_bool("hide");
        inst.set("hide", Value::Bool(!before)).unwrap();
        assert_eq!(inst.get_bool("hide"), !before);
        assert_eq!(inst.effects.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut inst = Instance::new("NodeSocket").unwrap();
        inst.set("type", Value::Enum(-1)).unwrap();
        assert_eq!(inst.get_int("type"), -1);
        let bad = inst.set("type", Value::Enum(i64::MIN + 12345));
        assert!(matches!(bad, Err(AccessError::InvalidEnumValue { .. })));
    }
}
