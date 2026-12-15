//! RNA surface for the VectorFont data-block: filepath (not editable
//! for the built-in font) and packed_file, with the reload update.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_vfont.cc";
pub const ORIGINAL_LINES: usize = 80;
pub const STATUS: &str = "written-partial: freeing loaded font data needs BKE_vfont; WM notifier and depsgraph tagging need WM/DEG; pack/unpack functions are defined in rna_vfont_api.cc";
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
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
];
// ---- Struct definitions ----
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef { name: "VectorFont", base: "ID", label: "Vector Font", description: "Vector font for Text objects", sdna: "VFont", refine_func: "", register_func: "", unregister_func: "", flags: "icon=ICON_FILE_FONT" },
];
// ---- Property definitions ----
pub const PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "VectorFont", identifier: "filepath", kind: "string", subtype: "PROP_FILEPATH", array_len: -1, label: "File Path", description: "", sdna: "filepath", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_GEOM | ND_DATA|rna_VectorFont_reload_update", funcs: "", maxlength: None, flags: "path_supports_blend_relative;editable_func=rna_VectorFont_filepath_editable" },
    PropertyDef { struct_name: "VectorFont", identifier: "packed_file", kind: "pointer", subtype: "", array_len: -1, label: "Packed File", description: "", sdna: "packedfile", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
];
// ---- Function definitions ----
pub const FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "VectorFont", identifier: "(helper RNA_api_vfont)", callback: "RNA_api_vfont", description: "External helper call", registerable: "", flags: "external" },
];
// ---- Function parameters ----
pub const PARAM_DEFS: &[PropertyDef] = &[
];

// ---- Runtime behaviour (local stand-in model) ----

/// Filepath marker of the built-in font (`FO_BUILTIN_NAME`).
pub const FO_BUILTIN_NAME: &str = "<builtin>";
/// `PROP_EDITABLE` flag value returned by the editable callback.
pub const PROP_EDITABLE: i32 = 1 << 0;

/// Stand-in for the `VFont` data-block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VectorFont {
    pub name: String,
    pub filepath: String,
    pub has_packed_file: bool,
    /// Loaded glyph data present; cleared by the reload update.
    pub data_loaded: bool,
    pub notifiers: Vec<&'static str>,
    pub depsgraph_tags: Vec<&'static str>,
}

impl VectorFont {
    pub fn is_builtin(&self) -> bool {
        self.filepath == FO_BUILTIN_NAME
    }

    /// Editable callback for `filepath`: built-in fonts are not editable.
    pub fn filepath_editable(&self) -> i32 {
        if self.is_builtin() {
            0
        } else {
            PROP_EDITABLE
        }
    }

    /// Set `filepath` through the property definition, honouring the
    /// editable callback, then run the reload update.
    pub fn set_filepath(&mut self, path: &str) -> Result<(), String> {
        if self.filepath_editable() == 0 {
            return Err("filepath of the built-in font is not editable".into());
        }
        self.filepath = path.to_string();
        self.reload_update();
        Ok(())
    }

    /// Reload update: drop cached font data, post a geometry notifier and
    /// tag the data-block for transform/geometry recalculation.
    pub fn reload_update(&mut self) {
        self.data_loaded = false;
        self.notifiers.push("NC_GEOM|ND_DATA");
        self.depsgraph_tags.push("ID_RECALC_TRANSFORM|ID_RECALC_GEOMETRY");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_and_properties_defined() {
        let s = find_struct("VectorFont").expect("VectorFont struct");
        assert_eq!(s.base, "ID");
        assert_eq!(s.sdna, "VFont");
        let fp = find_property("VectorFont", "filepath").unwrap();
        assert_eq!(fp.subtype, "PROP_FILEPATH");
        assert_eq!(fp.update, "NC_GEOM | ND_DATA|rna_VectorFont_reload_update");
        assert!(find_property("VectorFont", "packed_file").is_some());
    }

    #[test]
    fn builtin_filepath_not_editable() {
        let mut vf = VectorFont { filepath: FO_BUILTIN_NAME.into(), data_loaded: true, ..Default::default() };
        assert_eq!(vf.filepath_editable(), 0);
        assert!(vf.set_filepath("/tmp/font.ttf").is_err());
        assert_eq!(vf.filepath, FO_BUILTIN_NAME);
    }

    #[test]
    fn set_filepath_reloads() {
        let mut vf = VectorFont { filepath: "/a.ttf".into(), data_loaded: true, ..Default::default() };
        vf.set_filepath("/b.ttf").unwrap();
        assert_eq!(vf.filepath, "/b.ttf");
        assert!(!vf.data_loaded);
        assert_eq!(vf.notifiers, ["NC_GEOM|ND_DATA"]);
        assert_eq!(vf.depsgraph_tags.len(), 1);
    }
}

