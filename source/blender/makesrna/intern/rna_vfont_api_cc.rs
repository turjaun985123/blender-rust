//! VectorFont API functions: pack and unpack (with the shared
//! unpack-method enum), including the not-packed / not-editable guards.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_vfont_api.cc";
pub const ORIGINAL_LINES: usize = 72;
pub const STATUS: &str = "written-partial: real packed-file reading/writing of the font file needs BKE_packedFile and the blend-file Main database";
/// Update callback applied to properties without their own (empty = none).
pub const FALLBACK_UPDATE: &str = "";

use std::collections::HashMap;

/// One entry of an RNA enum/flag item table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    /// Numeric value (`value_expr` keeps the upstream constant name).
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA struct (type) definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub refine_func: &'static str,
    pub register_func: &'static str,
    pub unregister_func: &'static str,
    /// Remaining builder options, `;`-joined (translation context, nested, ...).
    pub flags: &'static str,
}

/// RNA property definition: kind/subtype, label/description, SDNA mapping,
/// ranges, default expression, enum table name, callbacks and builder flags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// bool/int/float/string/enum/enum_flag/float_array/int_array/pointer/collection.
    pub kind: &'static str,
    /// PROP_* subtype, empty when none was given.
    pub subtype: &'static str,
    /// Element count for arrays, -1 when not an array or dynamic.
    pub array_len: i64,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    /// Bit-flag constant name for boolean/enum-flag SDNA mappings.
    pub sdna_flag: &'static str,
    pub sdna_flag_value: Option<i64>,
    pub struct_type: &'static str,
    /// Enum item table name, empty for non-enum properties.
    pub items: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_expr: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<f64>,
    pub default_expr: &'static str,
    pub editable: Option<bool>,
    pub animatable: Option<bool>,
    pub never_null: bool,
    pub required: bool,
    /// "", "required" or "optional" (registerable on Python subclasses).
    pub registerable: &'static str,
    /// Update callback name and/or notifier flags, `|`-joined.
    pub update: &'static str,
    /// Getter/setter/itemf callback names, comma-joined.
    pub funcs: &'static str,
    pub maxlength: Option<i64>,
    /// Remaining builder options, `;`-joined.
    pub flags: &'static str,
}

/// RNA function definition; parameters live in `PARAM_DEFS` keyed by
/// `StructName.function_name` in their `struct_name` field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub registerable: &'static str,
    pub flags: &'static str,
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|s| s.name == name)
}
pub fn properties_of(struct_name: &str) -> Vec<&'static PropertyDef> {
    PROPERTY_DEFS.iter().filter(|p| p.struct_name == struct_name).collect()
}
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTY_DEFS
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn functions_of(struct_name: &str) -> Vec<&'static FunctionDef> {
    FUNCTION_DEFS.iter().filter(|f| f.struct_name == struct_name).collect()
}
pub fn params_of(struct_name: &str, function: &str) -> Vec<&'static PropertyDef> {
    let key = format!("{struct_name}.{function}");
    PARAM_DEFS.iter().filter(|p| p.struct_name == key).collect()
}
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}
pub fn enum_value(table: &str, identifier: &str) -> Option<i64> {
    enum_table(table)?.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}
pub fn enum_identifier(table: &str, value: i64) -> Option<&'static str> {
    enum_table(table)?.iter().find(|i| i.value == value).map(|i| i.identifier)
}

/// Runtime value held by a local stand-in instance.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Enum(i64),
    EnumFlag(i64),
    FloatArray(Vec<f64>),
    IntArray(Vec<i64>),
    Pointer(Option<String>),
    Collection(Vec<String>),
}

impl PropertyDef {
    /// Parse the recorded default expression when it is a plain literal or a
    /// known enum constant of this property's table.
    pub fn default_value(&self) -> Option<Value> {
        let e = self.default_expr.trim();
        if e.is_empty() {
            return None;
        }
        match self.kind {
            "bool" => match e {
                "true" | "1" => Some(Value::Bool(true)),
                "false" | "0" => Some(Value::Bool(false)),
                _ => None,
            },
            "int" => e.parse::<i64>().ok().map(Value::Int),
            "float" => e.trim_end_matches('f').parse::<f64>().ok().map(Value::Float),
            "string" => Some(Value::Str(e.trim_matches('"').to_string())),
            "enum" | "enum_flag" => {
                if let Ok(v) = e.parse::<i64>() {
                    return Some(if self.kind == "enum" { Value::Enum(v) } else { Value::EnumFlag(v) });
                }
                let items = enum_table(self.items)?;
                items
                    .iter()
                    .find(|i| i.value_expr == e || i.identifier == e)
                    .map(|i| if self.kind == "enum" { Value::Enum(i.value) } else { Value::EnumFlag(i.value) })
            }
            _ => None,
        }
    }
    fn clamp(&self, v: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => v.clamp(lo, hi),
            None => v,
        }
    }
}

/// Local stand-in for an RNA struct instance: property values keyed by
/// identifier, plus the update callbacks / notifiers a set would trigger.
#[derive(Clone, Debug, Default)]
pub struct Instance {
    pub struct_name: String,
    pub values: HashMap<String, Value>,
    pub update_log: Vec<String>,
}

impl Instance {
    pub fn new(struct_name: &str) -> Self {
        Self { struct_name: struct_name.to_string(), values: HashMap::new(), update_log: Vec::new() }
    }
    pub fn get(&self, identifier: &str) -> Option<&Value> {
        self.values.get(identifier)
    }
    /// Seed every property of this struct that carries a literal default.
    pub fn apply_defaults(&mut self) {
        for def in properties_of(&self.struct_name.clone()) {
            if let Some(v) = def.default_value() {
                self.values.insert(def.identifier.to_string(), v);
            }
        }
    }
    /// Set a property with RNA-like validation: read-only properties are
    /// rejected, numbers are clamped to the hard range, enum values must be
    /// members of the local table when one is known, strings honour
    /// `maxlength`, and the update callback (or the file-wide fallback) is
    /// recorded. Returns the value actually stored.
    pub fn set(&mut self, identifier: &str, value: Value) -> Result<Value, String> {
        let def = find_property(&self.struct_name, identifier)
            .ok_or_else(|| format!("no property {identifier} on {}", self.struct_name))?;
        if def.editable == Some(false) {
            return Err(format!("{}.{} is read-only", self.struct_name, identifier));
        }
        let stored = match (def.kind, value) {
            ("bool", Value::Bool(b)) => Value::Bool(b),
            ("int", Value::Int(v)) => Value::Int(def.clamp(v as f64) as i64),
            ("float", Value::Float(v)) => Value::Float(def.clamp(v)),
            ("float", Value::Int(v)) => Value::Float(def.clamp(v as f64)),
            ("string", Value::Str(mut s)) => {
                if let Some(max) = def.maxlength {
                    if max > 0 {
                        s = s.chars().take(max as usize).collect();
                    }
                }
                Value::Str(s)
            }
            ("enum", Value::Enum(v)) => {
                if let Some(items) = enum_table(def.items) {
                    if !items.is_empty() && !items.iter().any(|i| i.value == v) {
                        return Err(format!("{v} is not a member of {}", def.items));
                    }
                }
                Value::Enum(v)
            }
            ("enum_flag", Value::EnumFlag(v)) => {
                if let Some(items) = enum_table(def.items) {
                    let known: i64 = items.iter().fold(0, |acc, i| acc | i.value);
                    if !items.is_empty() && v & !known != 0 {
                        return Err(format!("{v} has bits outside {}", def.items));
                    }
                }
                Value::EnumFlag(v)
            }
            ("float_array", Value::FloatArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v);
                }
                Value::FloatArray(vs)
            }
            ("int_array", Value::IntArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v as f64) as i64;
                }
                Value::IntArray(vs)
            }
            ("pointer", Value::Pointer(p)) => {
                if def.never_null && p.is_none() {
                    return Err(format!("{}.{} may not be null", self.struct_name, identifier));
                }
                Value::Pointer(p)
            }
            ("collection", Value::Collection(c)) => Value::Collection(c),
            (kind, other) => return Err(format!("value {other:?} does not match kind {kind}")),
        };
        self.values.insert(identifier.to_string(), stored.clone());
        if !def.update.is_empty() {
            self.update_log.push(def.update.to_string());
        } else if !FALLBACK_UPDATE.is_empty() {
            self.update_log.push(FALLBACK_UPDATE.to_string());
        }
        Ok(stored)
    }
    /// Reconstruct an SDNA flag word from the boolean properties mapped onto
    /// `sdna` field bits (honouring negative mappings).
    pub fn flag_word(&self, sdna: &str) -> i64 {
        let mut word = 0i64;
        for def in properties_of(&self.struct_name) {
            if def.kind == "bool" && def.sdna == sdna {
                if let (Some(bit), Some(Value::Bool(b))) =
                    (def.sdna_flag_value, self.values.get(def.identifier))
                {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    if *b != negative {
                        word |= bit;
                    }
                }
            }
        }
        word
    }
    /// Apply an SDNA flag word back onto the boolean properties.
    pub fn set_flag_word(&mut self, sdna: &str, word: i64) {
        for def in properties_of(&self.struct_name.clone()) {
            if def.kind == "bool" && def.sdna == sdna {
                if let Some(bit) = def.sdna_flag_value {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    let on = (word & bit) != 0;
                    self.values.insert(def.identifier.to_string(), Value::Bool(on != negative));
                }
            }
        }
    }
}

// ---- Enum item tables ----
pub const RNA_ENUM_UNPACK_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 8, value_expr: "PF_REMOVE", identifier: "REMOVE", icon: 0, name: "Remove Pack", description: "" },
    EnumItem { value: 5, value_expr: "PF_USE_LOCAL", identifier: "USE_LOCAL", icon: 0, name: "Use Local File", description: "" },
    EnumItem { value: 4, value_expr: "PF_WRITE_LOCAL", identifier: "WRITE_LOCAL", icon: 0, name: "Write Local File (overwrite existing)", description: "" },
    EnumItem { value: 6, value_expr: "PF_USE_ORIGINAL", identifier: "USE_ORIGINAL", icon: 0, name: "Use Original File", description: "" },
    EnumItem { value: 3, value_expr: "PF_WRITE_ORIGINAL", identifier: "WRITE_ORIGINAL", icon: 0, name: "Write Original File (overwrite existing)", description: "" },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("rna_enum_unpack_method_items", RNA_ENUM_UNPACK_METHOD_ITEMS),
];
// ---- Struct definitions ----
pub const STRUCT_DEFS: &[StructDef] = &[
];
// ---- Property definitions ----
pub const PROPERTY_DEFS: &[PropertyDef] = &[
];
// ---- Function definitions ----
pub const FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "VectorFont", identifier: "pack", callback: "rna_VectorFont_pack", description: "Pack the font into the current blend file", registerable: "", flags: "use_main;use_reports" },
    FunctionDef { struct_name: "VectorFont", identifier: "unpack", callback: "rna_VectorFont_unpack", description: "Unpack the font to the samples filename", registerable: "", flags: "use_main;use_reports" },
];
// ---- Function parameters ----
pub const PARAM_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "VectorFont.unpack", identifier: "method", kind: "enum", subtype: "", array_len: -1, label: "method", description: "How to unpack", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_unpack_method_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "PF_USE_LOCAL", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
];

// ---- Runtime behaviour (local stand-in model) ----

// Unpack method values (`ePF_FileStatus`), as used by the `method`
// parameter default and the shared unpack-method enum table.
pub const PF_WRITE_ORIGINAL: i64 = 3;
pub const PF_WRITE_LOCAL: i64 = 4;
pub const PF_USE_LOCAL: i64 = 5;
pub const PF_USE_ORIGINAL: i64 = 6;
pub const PF_KEEP: i64 = 7;
pub const PF_REMOVE: i64 = 8;

/// Stand-in for the `VFont` data-block plus its packed file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VectorFont {
    pub name: String,
    pub filepath: String,
    /// Packed font bytes; `None` when the font is not packed.
    pub packed_data: Option<Vec<u8>>,
    /// Library-linked (non-editable) data-blocks cannot be unpacked.
    pub editable: bool,
    pub reports: Vec<String>,
}

impl VectorFont {
    /// `pack()`: ensure the font file is packed into the blend file.
    /// The local model records the current filepath as packed payload
    /// when nothing is packed yet; real file reading needs BKE_packedFile.
    pub fn pack(&mut self) {
        if self.packed_data.is_none() {
            self.packed_data = Some(self.filepath.clone().into_bytes());
        }
    }

    /// `unpack(method)`: reports an error when the font is not packed or
    /// not editable; otherwise applies the unpack method and returns the
    /// filepath the font now refers to.
    pub fn unpack(&mut self, method: i64) -> Result<String, String> {
        if self.packed_data.is_none() {
            self.reports.push("Font not packed".into());
            return Err("Font not packed".into());
        }
        if !self.editable {
            self.reports.push("Font is not editable".into());
            return Err("Font is not editable".into());
        }
        match method {
            PF_REMOVE => {
                self.packed_data = None;
            }
            PF_USE_LOCAL | PF_WRITE_LOCAL | PF_USE_ORIGINAL | PF_WRITE_ORIGINAL | PF_KEEP => {
                // Writing/using the local or original file keeps the
                // filepath; the packed copy stays unless removed.
            }
            other => {
                let msg = format!("unknown unpack method {other}");
                self.reports.push(msg.clone());
                return Err(msg);
            }
        }
        Ok(self.filepath.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn functions_and_unpack_enum_defined() {
        let funcs = functions_of("VectorFont");
        let names: Vec<_> = funcs.iter().map(|f| f.identifier).collect();
        assert_eq!(names, ["pack", "unpack"]);
        let params = params_of("VectorFont", "unpack");
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].identifier, "method");
        assert_eq!(params[0].items, "rna_enum_unpack_method_items");
        assert_eq!(params[0].default_expr, "PF_USE_LOCAL");
        assert_eq!(enum_value("rna_enum_unpack_method_items", "USE_LOCAL"), Some(PF_USE_LOCAL));
        assert_eq!(enum_value("rna_enum_unpack_method_items", "REMOVE"), Some(PF_REMOVE));
        assert_eq!(enum_value("rna_enum_unpack_method_items", "WRITE_ORIGINAL"), Some(PF_WRITE_ORIGINAL));
    }

    #[test]
    fn pack_then_unpack_remove() {
        let mut vf = VectorFont { filepath: "/fonts/a.ttf".into(), editable: true, ..Default::default() };
        assert!(vf.unpack(PF_USE_LOCAL).is_err());
        assert_eq!(vf.reports, ["Font not packed"]);
        vf.pack();
        assert!(vf.packed_data.is_some());
        assert_eq!(vf.unpack(PF_USE_LOCAL).unwrap(), "/fonts/a.ttf");
        vf.unpack(PF_REMOVE).unwrap();
        assert!(vf.packed_data.is_none());
    }

    #[test]
    fn unpack_requires_editable() {
        let mut vf = VectorFont {
            filepath: "/fonts/a.ttf".into(),
            packed_data: Some(vec![1, 2, 3]),
            editable: false,
            ..Default::default()
        };
        assert_eq!(vf.unpack(PF_USE_LOCAL).unwrap_err(), "Font is not editable");
    }
}

