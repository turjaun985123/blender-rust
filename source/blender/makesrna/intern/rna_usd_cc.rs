//! RNA surface for USD hooks: the registerable USDHook struct with
//! bl_idname/bl_label/bl_description, plus register/unregister/refine
//! behaviour over a local registry model.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_usd.cc";
pub const ORIGINAL_LINES: usize = 171;
pub const STATUS: &str = "written-partial: Python class validation and callback/free storage need the RNA/Python runtime; the global USD hook list lives in io/usd; WM notifier dispatch needs WM";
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
    StructDef { name: "USDHook", base: "", label: "USD Hook", description: "Defines callback functions to extend USD IO", sdna: "USDHook", refine_func: "rna_USDHook_refine", register_func: "rna_USDHook_register", unregister_func: "rna_USDHook_unregister", flags: "" },
];
// ---- Property definitions ----
pub const PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "USDHook", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "", sdna: "idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "USDHook", identifier: "bl_label", kind: "string", subtype: "", array_len: -1, label: "UI Name", description: "", sdna: "name", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "name_property" },
    PropertyDef { struct_name: "USDHook", identifier: "bl_description", kind: "string", subtype: "", array_len: -1, label: "Description", description: "A short description of the USD hook", sdna: "description", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: Some(1024), flags: "maxlength=RNA_DYN_DESCR_MAX" },
];
// ---- Function definitions ----
pub const FUNCTION_DEFS: &[FunctionDef] = &[
];
// ---- Function parameters ----
pub const PARAM_DEFS: &[PropertyDef] = &[
];

// ---- Runtime behaviour (local stand-in model) ----

/// `USDHook.idname` / `name` are `char[64]` in the C++ struct, so an
/// identifier whose length reaches 64 is rejected at registration.
pub const USD_HOOK_IDNAME_MAX: usize = 64;
/// `USDHook.description` is sized by the dynamic-description limit.
pub const USD_HOOK_DESCRIPTION_MAX: usize = 1024;

/// Stand-in for a registered USD hook type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsdHook {
    pub bl_idname: String,
    pub bl_label: String,
    pub bl_description: String,
    /// Name of the refined RNA struct created for this hook, if registered.
    pub srna_name: Option<String>,
}

impl UsdHook {
    /// Refine step: a hook with its own RNA struct reports that struct,
    /// otherwise the base `USDHook` struct.
    pub fn refine(&self) -> &str {
        self.srna_name.as_deref().unwrap_or("USDHook")
    }
}

/// Registry mirroring the register/unregister flow: validation runs first,
/// over-long identifiers are reported, re-registering an existing
/// `bl_idname` unregisters the previous hook, and every successful
/// (un)registration posts a window notifier (recorded in `notifiers`).
#[derive(Clone, Debug, Default)]
pub struct UsdHookRegistry {
    pub hooks: Vec<UsdHook>,
    pub reports: Vec<String>,
    pub notifiers: Vec<&'static str>,
}

impl UsdHookRegistry {
    pub fn find(&self, bl_idname: &str) -> Option<&UsdHook> {
        self.hooks.iter().find(|h| h.bl_idname == bl_idname)
    }

    /// `identifier` is the Python class name; `dummy` carries the static
    /// `bl_idname`/`bl_label`/`bl_description` read from the class.
    /// Returns the refined struct name on success.
    pub fn register(
        &mut self,
        identifier: &str,
        dummy: UsdHook,
        validate_ok: bool,
    ) -> Result<String, String> {
        if !validate_ok {
            return Err(format!("Registering USD hook class: '{identifier}' failed validation"));
        }
        if identifier.len() >= USD_HOOK_IDNAME_MAX {
            let msg = format!(
                "Registering USD hook class: '{identifier}' is too long, maximum length is {USD_HOOK_IDNAME_MAX}"
            );
            self.reports.push(msg.clone());
            return Err(msg);
        }
        if self.find(&dummy.bl_idname).is_some() {
            self.reports.push(format!(
                "Registering USD hook class: '{identifier}', bl_idname '{}' has been registered before, unregistering previous",
                dummy.bl_idname
            ));
            if !self.unregister(&dummy.bl_idname) {
                let msg = format!(
                    "Registering USD hook class: '{identifier}', bl_idname '{}' could not be unregistered",
                    dummy.bl_idname
                );
                self.reports.push(msg.clone());
                return Err(msg);
            }
        }
        let mut hook = dummy;
        hook.bl_description = hook.bl_description.chars().take(USD_HOOK_DESCRIPTION_MAX).collect();
        hook.srna_name = Some(hook.bl_idname.clone());
        let srna = hook.refine().to_string();
        self.hooks.push(hook);
        self.notifiers.push("NC_WINDOW");
        Ok(srna)
    }

    /// False when no such hook (or it has no RNA struct) is registered.
    pub fn unregister(&mut self, bl_idname: &str) -> bool {
        let Some(pos) = self.hooks.iter().position(|h| h.bl_idname == bl_idname) else {
            return false;
        };
        if self.hooks[pos].srna_name.is_none() {
            return false;
        }
        self.hooks.remove(pos);
        self.notifiers.push("NC_WINDOW");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(id: &str) -> UsdHook {
        UsdHook { bl_idname: id.into(), bl_label: "Hook".into(), ..Default::default() }
    }

    #[test]
    fn struct_and_properties_defined() {
        let s = find_struct("USDHook").expect("USDHook struct");
        assert_eq!(s.label, "USD Hook");
        assert_eq!(s.sdna, "USDHook");
        assert_eq!(s.register_func, "rna_USDHook_register");
        let ids: Vec<_> = properties_of("USDHook").iter().map(|p| p.identifier).collect();
        assert_eq!(ids, ["bl_idname", "bl_label", "bl_description"]);
        assert_eq!(find_property("USDHook", "bl_label").unwrap().flags, "name_property");
    }

    #[test]
    fn register_reregister_unregister() {
        let mut reg = UsdHookRegistry::default();
        assert_eq!(reg.register("MyHook", hook("USD_HK_my"), true).unwrap(), "USD_HK_my");
        assert_eq!(reg.find("USD_HK_my").unwrap().refine(), "USD_HK_my");
        // Re-registering replaces the previous hook.
        reg.register("MyHook", hook("USD_HK_my"), true).unwrap();
        assert_eq!(reg.hooks.len(), 1);
        assert!(reg.reports.iter().any(|r| r.contains("unregistering previous")));
        assert!(reg.unregister("USD_HK_my"));
        assert!(!reg.unregister("USD_HK_my"));
        assert_eq!(reg.notifiers.len(), 4);
    }

    #[test]
    fn register_rejects_invalid_and_long() {
        let mut reg = UsdHookRegistry::default();
        assert!(reg.register("MyHook", hook("USD_HK_my"), false).is_err());
        let long = "x".repeat(USD_HOOK_IDNAME_MAX);
        assert!(reg.register(&long, hook("USD_HK_my"), true).is_err());
        assert!(reg.hooks.is_empty());
    }
}

