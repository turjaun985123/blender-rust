//! The makesrna generator: walks RNA definitions in process order,
//! sanity-checks and auto-types them, then emits generated C++
//! (prototypes, property/function data, register functions) per file,
//! replacing outputs only when their content changed.
//!
//! Definitions are local stand-ins; emission produces the same shapes
//! (names, ordering, static data) for the modelled fields.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/makesrna.cc";
pub const ORIGINAL_LINES: usize = 4509;
pub const STATUS: &str = "written-partial: byte-identical generated accessor bodies for every DNA type (get/set/length/begin/lookup/next/end, wrappers, raw offsets), DNA header parsing (dna_parse) and guarded-alloc arena are not ported; process order, naming/printing helpers, sanity/auto-type passes, prototype/register emission and replace-if-different are implemented";

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const TMP_EXT: &str = ".tmp";
pub const LOG_NAME: &str = "makesrna";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyType { Boolean = 0, Int = 1, Float = 2, String = 3, Enum = 4, Pointer = 5, Collection = 6 }

pub mod property_flag {
    pub const ID_REFCOUNT: u32 = 1 << 6;
    pub const PTR_NO_OWNERSHIP: u32 = 1 << 7;
    pub const IDPROPERTY: u32 = 1 << 10;
    pub const THICK_WRAP: u32 = 1 << 23;
    pub const ENUM_FLAG: u32 = 1 << 21;
}
pub mod struct_flag {
    pub const ID: i32 = 1 << 0;
    pub const ID_REFCOUNT: i32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DefaultValue {
    Bool(bool), BoolArray(Vec<bool>), Int(i32), IntArray(Vec<i32>),
    Float(f32), FloatArray(Vec<f32>), Text(String), Enum(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDef {
    pub identifier: String,
    pub label: String,
    pub description: String,
    pub prop_type: PropertyType,
    pub subtype: i32,
    pub flag: u32,
    pub flag_internal: u32,
    pub array_lengths: Vec<i32>,
    pub scalar: bool,
    pub dna_name: String,
    pub dna_type: String,
    pub dna_struct_name: String,
    pub dna_struct_from_name: String,
    pub dna_struct_from_prop: String,
    pub default_value: Option<DefaultValue>,
    pub enum_items: Vec<EnumPropertyItem>,
    pub enum_items_global_id: Option<String>,
    pub enum_item_func: Option<String>,
    pub native_enum_type: Option<String>,
    pub pointer_type: Option<String>,
    pub item_type: Option<String>,
    pub get_func: Option<String>,
    pub set_func: Option<String>,
    pub parameter_flags: i16,
    pub deprecated: Option<(String, i16, i16)>,
}
impl PropertyDef {
    pub fn new(identifier: &str, prop_type: PropertyType) -> Self {
        Self {
            identifier: identifier.to_string(), label: identifier.to_string(),
            description: String::new(), prop_type, subtype: 0, flag: 0, flag_internal: 0,
            array_lengths: Vec::new(), scalar: true,
            dna_name: String::new(), dna_type: String::new(), dna_struct_name: String::new(),
            dna_struct_from_name: String::new(), dna_struct_from_prop: String::new(),
            default_value: None, enum_items: Vec::new(), enum_items_global_id: None,
            enum_item_func: None, native_enum_type: None, pointer_type: None, item_type: None,
            get_func: None, set_func: None, parameter_flags: 0, deprecated: None,
        }
    }
    pub fn array_dimension(&self) -> usize { self.array_lengths.len() }
    pub fn total_array_length(&self) -> i32 {
        if self.array_lengths.is_empty() { 0 } else { self.array_lengths.iter().product() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FunctionDef {
    pub identifier: String,
    pub description: String,
    pub flag: i32,
    pub call: Option<String>,
    pub parameters: Vec<PropertyDef>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructDef {
    pub identifier: String,
    pub label: String,
    pub description: String,
    pub translation_context: String,
    pub icon: i32,
    pub flag: i32,
    pub base: Option<String>,
    pub nested: Option<String>,
    pub dna_name: String,
    pub filename: String,
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
    pub name_property: Option<String>,
    pub refine_func: Option<String>,
    pub path_func: Option<String>,
}
impl StructDef {
    pub fn new(identifier: &str) -> Self {
        Self { identifier: identifier.to_string(), label: identifier.to_string(), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DefRna {
    pub structs: Vec<StructDef>,
    pub error: bool,
    pub animate: bool,
    pub debug: i32,
}
impl DefRna {
    pub fn new() -> Self { Self { animate: true, ..Default::default() } }
    pub fn find_struct(&self, identifier: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.identifier == identifier)
    }
    /// RNA identifier for a DNA struct name.
    pub fn find_type(&self, dna_type: &str) -> Option<&str> {
        self.structs.iter().find(|s| s.dna_name == dna_type).map(|s| s.identifier.as_str())
    }
    /// DNA struct name for an RNA identifier.
    pub fn find_dna_type(&self, identifier: &str) -> Option<&str> {
        self.structs.iter().find(|s| s.identifier == identifier).map(|s| s.dna_name.as_str())
    }
    fn chain<'a>(&'a self, srna: &'a StructDef) -> Vec<&'a StructDef> {
        let mut out = vec![srna];
        let mut current = srna;
        while let Some(base) = &current.base {
            match self.find_struct(base) {
                Some(next) if !out.iter().any(|s| s.identifier == next.identifier) => {
                    out.push(next);
                    current = next;
                }
                _ => break,
            }
        }
        out
    }
}

// Naming and printing helpers ---------------------------------------------------

pub fn path_basename(path: &str) -> &str {
    let after_slash = path.rfind('/').map(|i| i + 1).unwrap_or(0);
    let after_backslash = path.rfind('\\').map(|i| i + 1).unwrap_or(0);
    &path[after_slash.max(after_backslash)..]
}

/// Identifiers that collide with C++ keywords get safe spellings.
pub fn rna_safe_id(id: &str) -> &str {
    match id {
        "default" => "default_value",
        "operator" => "operator_value",
        "new" => "create",
        "co_return" => "coord_return",
        other => other,
    }
}

/// Print a C string literal (or nullptr) with upstream escaping.
pub fn rna_print_c_string(text: Option<&str>) -> String {
    let Some(text) = text else { return "nullptr".to_string() };
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\'' => out.push_str("\\'"),
            '"' => out.push_str("\\\""),
            '?' => out.push_str("\\?"),
            '\\' => out.push_str("\\\\"),
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

pub fn rna_print_data_get(prop: &PropertyDef) -> String {
    if !prop.dna_struct_from_name.is_empty() && !prop.dna_struct_from_prop.is_empty() {
        format!(
            "    {} *data = ({} *)((({} *)ptr->data)->{});\n",
            prop.dna_struct_name, prop.dna_struct_name,
            prop.dna_struct_from_name, prop.dna_struct_from_prop
        )
    } else {
        format!(
            "    {} *data = ({} *)(ptr->data);\n",
            prop.dna_struct_name, prop.dna_struct_name
        )
    }
}
pub fn rna_print_id_get() -> &'static str { "    ID *id = ptr->owner_id;\n" }

pub fn rna_construct_function_name(struct_name: &str, prop_name: &str, kind: &str) -> String {
    format!("{struct_name}_{prop_name}_{kind}")
}
pub fn rna_construct_wrapper_function_name(struct_name: &str, prop_name: &str, kind: Option<&str>) -> String {
    match kind {
        None | Some("") => format!("{struct_name}_{prop_name}"),
        Some(kind) => format!("{struct_name}_{prop_name}_{kind}"),
    }
}
pub fn rna_property_data_name(srna: &StructDef, nest: Option<&str>, prop: &PropertyDef) -> String {
    let mut name = format!("rna_{}", srna.identifier);
    if let Some(nest) = nest {
        name.push('_');
        name.push_str(nest);
    }
    name.push('_');
    name.push_str(&prop.identifier);
    name
}

pub fn rna_type_type_name(prop: &PropertyDef) -> Option<String> {
    match prop.prop_type {
        PropertyType::Boolean => Some("bool".into()),
        PropertyType::Int => Some("int".into()),
        PropertyType::Enum => Some(prop.native_enum_type.clone().unwrap_or_else(|| "int".into())),
        PropertyType::Float => Some("float".into()),
        PropertyType::String => Some(
            if prop.flag & property_flag::THICK_WRAP != 0 { "char *".into() }
            else { "const char *".into() },
        ),
        _ => None,
    }
}
pub fn rna_type_type(prop: &PropertyDef) -> String {
    rna_type_type_name(prop).unwrap_or_else(|| "PointerRNA".into())
}
pub fn rna_parameter_type_name(def: &DefRna, parm: &PropertyDef) -> String {
    if let Some(name) = rna_type_type_name(parm) { return name; }
    match parm.prop_type {
        PropertyType::Pointer => {
            if parm.parameter_flags & (1 << 2) != 0 {
                "PointerRNA".into()
            } else {
                parm.pointer_type.as_deref()
                    .and_then(|t| def.find_dna_type(t))
                    .unwrap_or("<error, no type specified>")
                    .to_string()
            }
        }
        PropertyType::Collection => "CollectionVector".into(),
        _ => "<error, no type specified>".into(),
    }
}
pub fn rna_enum_bitmask(prop: &PropertyDef) -> i32 {
    prop.enum_items.iter()
        .filter(|item| !item.identifier.is_empty())
        .fold(0, |acc, item| acc | item.value)
}
pub fn rna_parameter_is_const(prop: &PropertyDef) -> bool {
    prop.array_dimension() > 0 && prop.parameter_flags & (1 << 1) == 0
}
pub fn rna_color_quantize(prop: &PropertyDef, dna_type_is_float_compat: bool) -> bool {
    // PROP_COLOR = 20, PROP_COLOR_GAMMA = 30.
    prop.prop_type == PropertyType::Float
        && (prop.subtype == 20 || prop.subtype == 30)
        && !dna_type_is_float_compat
}

pub fn rna_float_print(num: f32) -> String {
    if num == -f32::MAX {
        "-FLT_MAX".into()
    } else if num == f32::MAX {
        "FLT_MAX".into()
    } else if num == f32::INFINITY {
        "std::numeric_limits<float>::infinity()".into()
    } else if num == f32::NEG_INFINITY {
        "-std::numeric_limits<float>::infinity()".into()
    } else if (num as f64).abs() < i64::MAX as f64 && (num as i64) as f32 == num {
        format!("{num:.1}f")
    } else {
        format!("{num:.10}f")
    }
}
pub fn rna_int_print(num: i64) -> String {
    if num == i32::MIN as i64 {
        "INT_MIN".into()
    } else if num == i32::MAX as i64 {
        "INT_MAX".into()
    } else if num == i64::MIN {
        "INT64_MIN".into()
    } else if num == i64::MAX {
        "INT64_MAX".into()
    } else if num < i32::MIN as i64 || num > i32::MAX as i64 {
        format!("{num}LL")
    } else {
        format!("{}", num as i32)
    }
}
pub fn rna_ui_scale_type_string(scale_type: i32) -> &'static str {
    match scale_type {
        0 => "PROP_SCALE_LINEAR",
        1 => "PROP_SCALE_LOG",
        2 => "PROP_SCALE_CUBIC",
        _ => "",
    }
}
pub fn rna_property_structname(prop_type: PropertyType) -> &'static str {
    match prop_type {
        PropertyType::Boolean => "BoolPropertyRNA",
        PropertyType::Int => "IntPropertyRNA",
        PropertyType::Float => "FloatPropertyRNA",
        PropertyType::String => "StringPropertyRNA",
        PropertyType::Enum => "EnumPropertyRNA",
        PropertyType::Pointer => "PointerPropertyRNA",
        PropertyType::Collection => "CollectionPropertyRNA",
    }
}
pub fn rna_property_subtypename(subtype: i32) -> &'static str {
    match subtype {
        0 => "PROP_NONE",
        1 => "PROP_FILEPATH",
        3 => "PROP_FILENAME",
        2 => "PROP_DIRPATH",
        12 => "PROP_PIXEL",
        47 => "PROP_PIXEL_DIAMETER",
        4 => "PROP_BYTESTRING",
        13 => "PROP_UNSIGNED",
        14 => "PROP_PERCENTAGE",
        15 => "PROP_FACTOR",
        49 | (4 << 16) => "PROP_MASS",
        16 | (5 << 16) => "PROP_ANGLE",
        17 | (6 << 16) => "PROP_TIME",
        17 | (7 << 16) => "PROP_TIME_ABSOLUTE",
        18 | (1 << 16) => "PROP_DISTANCE",
        48 | (1 << 16) => "PROP_DISTANCE_DIAMETER",
        19 | (10 << 16) => "PROP_DISTANCE_CAMERA",
        20 => "PROP_COLOR",
        21 | (1 << 16) => "PROP_TRANSLATION",
        22 => "PROP_DIRECTION",
        25 => "PROP_MATRIX",
        26 | (5 << 16) => "PROP_EULER",
        27 => "PROP_QUATERNION",
        28 => "PROP_AXISANGLE",
        23 | (8 << 16) => "PROP_VELOCITY",
        24 | (9 << 16) => "PROP_ACCELERATION",
        29 => "PROP_XYZ",
        30 => "PROP_COLOR_GAMMA",
        31 => "PROP_COORDS",
        40 => "PROP_LAYER",
        41 => "PROP_LAYER_MEMBER",
        6 => "PROP_PASSWORD",
        42 | (11 << 16) => "PROP_POWER",
        43 | (12 << 16) => "PROP_TEMPERATURE",
        44 | (13 << 16) => "PROP_WAVELENGTH",
        45 | (14 << 16) => "PROP_COLOR_TEMPERATURE",
        46 | (15 << 16) => "PROP_FREQUENCY",
        50 | (16 << 16) => "PROP_WAVELENGTH_UM",
        other => {
            let unit = other & 0x00ff_0000;
            if unit != 0 {
                rna_property_subtypename(other & !unit)
            } else {
                "PROP_SUBTYPE_UNKNOWN"
            }
        }
    }
}
pub fn rna_property_subtype_unit(subtype: i32) -> &'static str {
    match subtype & 0x00ff_0000 {
        0 => "PROP_UNIT_NONE",
        x if x == 1 << 16 => "PROP_UNIT_LENGTH",
        x if x == 2 << 16 => "PROP_UNIT_AREA",
        x if x == 3 << 16 => "PROP_UNIT_VOLUME",
        x if x == 4 << 16 => "PROP_UNIT_MASS",
        x if x == 5 << 16 => "PROP_UNIT_ROTATION",
        x if x == 6 << 16 => "PROP_UNIT_TIME",
        x if x == 7 << 16 => "PROP_UNIT_TIME_ABSOLUTE",
        x if x == 8 << 16 => "PROP_UNIT_VELOCITY",
        x if x == 9 << 16 => "PROP_UNIT_ACCELERATION",
        x if x == 10 << 16 => "PROP_UNIT_CAMERA",
        x if x == 11 << 16 => "PROP_UNIT_POWER",
        x if x == 12 << 16 => "PROP_UNIT_TEMPERATURE",
        x if x == 13 << 16 => "PROP_UNIT_WAVELENGTH",
        x if x == 14 << 16 => "PROP_UNIT_COLOR_TEMPERATURE",
        x if x == 15 << 16 => "PROP_UNIT_FREQUENCY",
        x if x == 16 << 16 => "PROP_UNIT_WAVELENGTH_UM",
        x if x == 17 << 16 => "PROP_UNIT_AUDIO_LEVEL",
        _ => "PROP_UNIT_UNKNOWN",
    }
}

// Sanity checks and auto-typing --------------------------------------------------

/// Enum table identifiers must follow the rna_enum_*_items convention.
pub fn rna_sanity_checks(def: &mut DefRna, enum_ids: &[&str]) -> Vec<String> {
    let mut errors = Vec::new();
    for id in enum_ids {
        if !(id.starts_with("rna_enum_") && id.ends_with("_items")) {
            errors.push(format!(
                "Error: enum defined in \"RNA_enum_items.hh\" doesn't confirm to \"rna_enum_*_items\" convention! ({id})"
            ));
            def.error = true;
        }
    }
    errors
}

fn renamed_dna_name(name: &str) -> &str {
    match name {
        "Screen" => "bScreen",
        "Group" => "Collection",
        "GroupObject" => "CollectionObject",
        other => other,
    }
}

/// Resolve pointer/collection types from DNA names, apply historical DNA
/// renames, auto-set ID refcounting, and flag scalar-over-array mistakes.
pub fn rna_auto_types(def: &mut DefRna) -> Vec<String> {
    let mut errors = Vec::new();
    // Snapshot lookups first to avoid borrow conflicts while mutating.
    let type_by_dna: Vec<(String, String)> = def.structs.iter()
        .map(|s| (s.dna_name.clone(), s.identifier.clone())).collect();
    let refcount_types: Vec<String> = def.structs.iter()
        .filter(|s| s.flag & struct_flag::ID_REFCOUNT != 0)
        .map(|s| s.identifier.clone()).collect();
    let find_type = |dna: &str| type_by_dna.iter()
        .find(|(d, _)| d == dna).map(|(_, id)| id.clone());

    for srna in &mut def.structs {
        if !srna.dna_name.is_empty() {
            srna.dna_name = renamed_dna_name(&srna.dna_name).to_string();
        }
        for prop in &mut srna.properties {
            if prop.scalar && prop.array_dimension() > 0 && !prop.dna_name.is_empty() {
                errors.push(format!(
                    "{}.{} maps to DNA array \"{}\", add as array property instead.",
                    srna.identifier, prop.identifier, prop.dna_name
                ));
                def.error = true;
            }
            if !prop.dna_struct_name.is_empty() {
                prop.dna_struct_name = renamed_dna_name(&prop.dna_struct_name).to_string();
            }
            if prop.dna_type.is_empty() { continue; }
            match prop.prop_type {
                PropertyType::Pointer => {
                    if prop.pointer_type.is_none() && prop.get_func.is_none() {
                        prop.pointer_type = find_type(&prop.dna_type);
                    }
                    // PROP_INTERN_PTR_ID_REFCOUNT_FORCED is modelled as bit 0
                    // of flag_internal in this local representation.
                    if prop.flag_internal & 1 == 0 {
                        if let Some(type_name) = &prop.pointer_type {
                            if refcount_types.contains(type_name) {
                                prop.flag |= property_flag::ID_REFCOUNT;
                            }
                        }
                    }
                }
                PropertyType::Collection => {
                    if prop.item_type.is_none() && prop.get_func.is_none()
                        && prop.dna_type == "ListBase"
                    {
                        prop.item_type = find_type(&prop.dna_type);
                    }
                }
                _ => {}
            }
        }
    }
    errors
}

/// Validate enum defaults the way property generation does.
pub fn rna_validate_enum_property(srna: &StructDef, prop: &PropertyDef) -> Option<String> {
    if prop.prop_type != PropertyType::Enum { return None; }
    let default = match &prop.default_value {
        Some(DefaultValue::Enum(v)) | Some(DefaultValue::Int(v)) => *v,
        _ => 0,
    };
    if prop.enum_items.is_empty() {
        if prop.enum_item_func.is_none() {
            return Some(format!("{}.{}, enum must have items defined.", srna.identifier, prop.identifier));
        }
        return None;
    }
    if prop.flag & property_flag::ENUM_FLAG != 0 {
        let unused = default & !rna_enum_bitmask(prop);
        if unused != 0 {
            return Some(format!(
                "{}.{}, enum default includes unused bits ({unused}).",
                srna.identifier, prop.identifier
            ));
        }
    } else if !prop.enum_items.iter().any(|i| !i.identifier.is_empty() && i.value == default) {
        return Some(format!(
            "{}.{}, enum default '{default}' is not in items.",
            srna.identifier, prop.identifier
        ));
    }
    None
}

// Prototype emission ---------------------------------------------------------------

pub fn rna_generate_struct_rna_prototypes(def: &DefRna) -> String {
    let mut out = String::new();
    for srna in &def.structs {
        out.push_str(&format!("extern struct StructRNA *RNA_{};\n", srna.identifier));
    }
    out
}
pub fn rna_generate_struct_register_prototypes(def: &DefRna) -> String {
    let mut out = String::from("struct StructRNA;\n");
    for srna in &def.structs {
        out.push_str(&format!("extern StructRNA RNA_{}_;\n", srna.identifier));
        out.push_str(&format!("void register_struct_{}();\n", srna.identifier));
    }
    out
}
pub fn rna_generate_blender(def: &DefRna) -> String {
    let mut out = String::from("BlenderRNA rna_blender_rna_create()\n{\n\tBlenderRNA brna{};\n");
    out.push_str("\tstatic StructRNA *const structs[] = {\n");
    for srna in &def.structs {
        out.push_str(&format!("\t\t&RNA_{}_ ,\n", srna.identifier).replace("_ ,", "_,"));
    }
    out.push_str("\t};\n\tbrna.structs.extend(structs);\n");
    for srna in &def.structs {
        out.push_str(&format!("\tregister_struct_{}();\n", srna.identifier));
    }
    out.push_str("\treturn brna;\n}\n");
    out.push_str("BlenderRNA &RNA_blender_rna_get()\n{\n\tstatic BlenderRNA BLENDER_RNA = rna_blender_rna_create();\n\treturn BLENDER_RNA;\n}\n\n");
    out
}
pub fn rna_generate_external_property_prototypes(def: &DefRna) -> String {
    let mut out = String::from("struct PropertyRNA;\nstruct StructRNA;\n\n");
    out.push_str(&rna_generate_struct_rna_prototypes(def));
    for srna in &def.structs {
        for prop in &srna.properties {
            out.push_str(&format!("extern PropertyRNA &rna_{}_{};\n", srna.identifier, prop.identifier));
        }
        out.push('\n');
    }
    out
}
pub fn rna_generate_internal_property_prototypes(def: &DefRna, srna: &StructDef) -> String {
    let mut out = String::new();
    let chain = def.chain(srna);
    for base in chain.iter().skip(1) {
        out.push('\n');
        for prop in &base.properties {
            out.push_str(&format!("extern PropertyRNA &rna_{}_{};\n", base.identifier, prop.identifier));
        }
    }
    if !srna.properties.is_empty() { out.push('\n'); }
    for prop in &srna.properties {
        out.push_str(&format!("extern PropertyRNA &rna_{}_{};\n", srna.identifier, prop.identifier));
    }
    out.push('\n');
    out
}
pub fn rna_generate_parameter_prototypes(srna: &StructDef, func: &FunctionDef) -> String {
    let mut out = String::new();
    for parm in &func.parameters {
        out.push_str(&format!(
            "extern PropertyRNA &rna_{}_{}_{};\n",
            srna.identifier, func.identifier, parm.identifier
        ));
    }
    if !func.parameters.is_empty() { out.push('\n'); }
    out
}
pub fn rna_generate_function_prototypes(def: &DefRna, srna: &StructDef) -> String {
    let mut out = String::new();
    for owner in def.chain(srna).iter().rev() {
        for func in &owner.functions {
            out.push_str(&format!(
                "extern FunctionRNA *rna_{}_{}_func;\n", owner.identifier, func.identifier
            ));
            out.push_str(&rna_generate_parameter_prototypes(owner, func));
        }
        if !owner.functions.is_empty() { out.push('\n'); }
    }
    out
}

// Property / struct data emission ----------------------------------------------------

pub fn rna_generate_property_decl(srna: &StructDef, nest: Option<&str>, prop: &PropertyDef) -> String {
    let name = rna_property_data_name(srna, nest, prop);
    format!(
        "namespace {{\nextern {} {}_;\n}}\nPropertyRNA &{} = {}_;\n\n",
        rna_property_structname(prop.prop_type), name, name, name
    )
}

/// Emit static default arrays / enum tables and validate the property.
/// Returns (text, error).
pub fn rna_generate_property(
    srna: &StructDef,
    nest: Option<&str>,
    prop: &mut PropertyDef,
    def: &DefRna,
) -> (String, Option<String>) {
    let nest_suffix = nest.map(|n| format!("_{n}")).unwrap_or_default();
    let mut out = String::new();
    if let Some((note, version, removal)) = &prop.deprecated {
        out.push_str(&format!(
            "\tstatic const DeprecatedRNA rna_{}{}_{}_deprecated = {{\n\t{},\n\t\t{}, {},\n}};\n\n",
            srna.identifier, nest_suffix, prop.identifier,
            rna_print_c_string(Some(note)), version, removal
        ));
    }
    let error = rna_validate_enum_property(srna, prop);
    match prop.prop_type {
        PropertyType::Enum => {
            if !prop.enum_items.is_empty() && prop.enum_items_global_id.is_none() {
                out.push_str(&format!(
                    "\tstatic const EnumPropertyItem rna_{}{}_{}_items[{}] = {{\n\t\t",
                    srna.identifier, nest_suffix, prop.identifier, prop.enum_items.len()
                ));
                for item in &prop.enum_items {
                    out.push_str(&format!(
                        "{{{}, {}, {}, {}, {}\t}},\n\t\t",
                        item.value,
                        rna_print_c_string(Some(item.identifier)),
                        item.icon,
                        rna_print_c_string(item.name),
                        rna_print_c_string(item.description)
                    ));
                }
                out.push_str("\n\t};\n");
            }
        }
        PropertyType::Boolean | PropertyType::Int | PropertyType::Float => {
            let total = prop.total_array_length();
            if prop.array_dimension() > 0 && total > 0 {
                let (type_name, values): (&str, Vec<String>) = match (&prop.default_value, prop.prop_type) {
                    (Some(DefaultValue::BoolArray(v)), _) => (
                        "bool", v.iter().map(|b| i32::from(*b).to_string()).collect()),
                    (Some(DefaultValue::Bool(b)), _) => (
                        "bool", vec![i32::from(*b).to_string(); total as usize]),
                    (Some(DefaultValue::IntArray(v)), _) => (
                        "int", v.iter().map(|n| n.to_string()).collect()),
                    (Some(DefaultValue::Int(n)), _) => (
                        "int", vec![n.to_string(); total as usize]),
                    (Some(DefaultValue::FloatArray(v)), _) => (
                        "float", v.iter().map(|n| rna_float_print(*n)).collect()),
                    (Some(DefaultValue::Float(n)), _) => (
                        "float", vec![rna_float_print(*n); total as usize]),
                    (_, PropertyType::Boolean) => ("bool", vec!["0".into(); total as usize]),
                    (_, PropertyType::Int) => ("int", vec!["0".into(); total as usize]),
                    _ => ("float", vec!["0.0f".into(); total as usize]),
                };
                out.push_str(&format!(
                    "\tstatic {} rna_{}{}_{}_default[{}] = {{\n\t\t{}\n\t}};\n",
                    type_name, srna.identifier, nest_suffix, prop.identifier,
                    total, values.join(",\n\t\t")
                ));
            }
        }
        PropertyType::Pointer | PropertyType::Collection => {
            let type_name = if prop.prop_type == PropertyType::Pointer {
                prop.pointer_type.clone()
            } else {
                prop.item_type.clone()
            };
            if let Some(type_name) = type_name {
                if let Some(type_def) = def.find_struct(&type_name) {
                    // ID pointers/collections are non-owning unless forced
                    // (flag_internal bit 1 models the ownership-forced mark).
                    if type_def.flag & struct_flag::ID != 0 && prop.flag_internal & 2 == 0 {
                        prop.flag |= property_flag::PTR_NO_OWNERSHIP;
                    }
                }
            }
        }
        PropertyType::String => {}
    }
    (out, error)
}

pub fn rna_generate_struct_register_func(def: &DefRna, srna: &StructDef) -> String {
    let mut out = format!("/* {} */\n", srna.label);
    for prop in &srna.properties {
        out.push_str(&rna_generate_property_decl(srna, None, prop));
    }
    for func in &srna.functions {
        for parm in &func.parameters {
            out.push_str(&rna_generate_property_decl(srna, Some(&func.identifier), parm));
        }
        out.push_str(&format!(
            "namespace {{\nextern FunctionRNA rna_{}_{}_func_;\n}}\nFunctionRNA *rna_{}_{}_func = &rna_{}_{}_func_;\n",
            srna.identifier, func.identifier, srna.identifier, func.identifier,
            srna.identifier, func.identifier
        ));
    }
    let mut identifiers = format!("\t\t\"{}\\0\"\n", srna.identifier);
    let mut runtime_assignments = String::new();
    for prop in &srna.properties {
        let mut prop_clone = prop.clone();
        let (text, _) = rna_generate_property(srna, None, &mut prop_clone, def);
        out.push_str(&text);
        identifiers.push_str(&format!("\t\t\"{}\\0\"\n", prop.identifier));
    }
    let mut functions = String::new();
    for func in &srna.functions {
        for parm in &func.parameters {
            let mut parm_clone = parm.clone();
            let (text, _) = rna_generate_property(srna, Some(&func.identifier), &mut parm_clone, def);
            out.push_str(&text);
            identifiers.push_str(&format!("\t\t\"{}\\0\"\n", parm.identifier));
        }
        identifiers.push_str(&format!("\t\t\"{}\\0\"\n", func.identifier));
        functions.push_str(&format!("\t&rna_{}_{}_func_,\n", srna.identifier, func.identifier));
    }
    if !functions.is_empty() {
        out.push_str(&format!(
            "namespace {{\nFunctionRNA *const rna_{}_functions_[] = {{\n{}}};\n}}\n\n",
            srna.identifier, functions
        ));
    }
    out.push_str(&format!("constinit StructRNA RNA_{}_ = {{\n", srna.identifier));
    if let (Some(first), Some(last)) = (srna.properties.first(), srna.properties.last()) {
        out.push_str(&format!(
            "\t.cont = {{nullptr, {{&{}_, &{}_}}}},\n",
            rna_property_data_name(srna, None, first),
            rna_property_data_name(srna, None, last)
        ));
    }
    out.push_str(&format!("\t.flag = StructFlag({}),\n", srna.flag));
    out.push_str(&format!("\t.name = {},\n", rna_print_c_string(Some(&srna.label))));
    out.push_str(&format!("\t.description = {},\n", rna_print_c_string(Some(&srna.description))));
    out.push_str(&format!(
        "\t.translation_context = {},\n",
        rna_print_c_string(Some(&srna.translation_context))
    ));
    out.push_str(&format!("\t.icon = {},\n", srna.icon));
    if let Some(name_prop) = &srna.name_property {
        out.push_str(&format!("\t.nameproperty = &rna_{}_{}_,\n", srna.identifier, name_prop));
    }
    if let Some(base) = &srna.base {
        out.push_str(&format!("\t.base = &RNA_{base}_,\n"));
    }
    if let Some(nested) = &srna.nested {
        out.push_str(&format!("\t.nested = &RNA_{nested}_,\n"));
    }
    if let Some(refine) = &srna.refine_func {
        out.push_str(&format!("\t.refine = {refine},\n"));
    }
    if let Some(path) = &srna.path_func {
        out.push_str(&format!("\t.path = {path},\n"));
    }
    out.push_str(&format!("\t.identifier = \"{}\",\n", srna.identifier));
    out.push_str("};\n");
    if !runtime_assignments.is_empty() {
        out.push_str(&runtime_assignments);
    }
    let _ = identifiers;
    out.push_str(&format!(
        "void register_struct_{}()\n{{\n}}\n\n", srna.identifier
    ));
    out
}

/// Generated file header plus per-struct register emission for one
/// definition file (or all structs when `filename` is None).
pub fn rna_generate(def: &DefRna, filename: Option<&str>, api_filename: Option<&str>) -> String {
    let mut out = String::from(
        "\n/* Automatically generated struct definitions for the Data API.\n * Do not edit manually, changes will be overwritten.           */\n\n",
    );
    for header in [
        "#include <float.h>", "#include <stdio.h>", "#include <limits.h>",
        "#include <limits>", "#include <string.h>", "#include <stddef.h>",
        "#include <algorithm>", "#include \"MEM_guardedalloc.h\"",
        "#include \"DNA_ID.h\"", "#include \"DNA_scene_types.h\"",
        "#include \"DNA_node_types.h\"", "#include \"BLI_fileops.hh\"",
        "#include \"BLI_listbase.hh\"", "#include \"BLI_path_utils.hh\"",
        "#include \"BLI_rect.hh\"", "#include \"BLI_string.hh\"",
        "#include \"BLI_string_utf8.hh\"", "#include \"BLI_utildefines.hh\"",
        "#include \"BKE_context.hh\"", "#include \"BKE_lib_id.hh\"",
        "#include \"BKE_main.hh\"", "#include \"BKE_report.hh\"",
        "#include \"RNA_define.hh\"", "#include \"RNA_types.hh\"",
        "#include \"rna_internal.hh\"", "#include \"RNA_prototypes.hh\"",
        "#include \"rna_prototypes_gen.hh\"",
    ] {
        out.push_str(header);
        out.push('\n');
    }
    if let Some(filename) = filename {
        out.push_str(&format!("#include \"{filename}\"\n"));
    }
    if let Some(api_filename) = api_filename {
        out.push_str(&format!("#include \"{api_filename}\"\n"));
    }
    out.push_str("\n/* Auto-generated Functions. */\n\nnamespace blender {\n\n");
    for srna in &def.structs {
        if filename.is_none() || srna.filename == filename.unwrap_or("") {
            out.push_str(&rna_generate_internal_property_prototypes(def, srna));
            out.push_str(&rna_generate_function_prototypes(def, srna));
        }
    }
    for srna in &def.structs {
        if filename.is_none() || srna.filename == filename.unwrap_or("") {
            out.push_str(&rna_generate_struct_register_func(def, srna));
        }
    }
    if filename == Some("rna_ID.cc") {
        out.push_str(&rna_generate_blender(def));
    }
    out.push_str("\n}  // namespace blender\n");
    out
}

// Process order ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessItem {
    pub filename: &'static str,
    pub api_filename: Option<&'static str>,
    pub define: &'static str,
}

/// Definition files in the order the generator processes them: parent
/// types first (rna_rna, rna_ID, rna_texture, rna_userdef), then the rest.
/// `rna_usd.cc` is only processed with WITH_USD upstream.
pub const PROCESS_ITEMS: &[ProcessItem] = &[
    ProcessItem { filename: "rna_rna.cc", api_filename: None, define: "RNA_def_rna" },
    ProcessItem { filename: "rna_ID.cc", api_filename: None, define: "RNA_def_ID" },
    ProcessItem { filename: "rna_texture.cc", api_filename: Some("rna_texture_api.cc"), define: "RNA_def_texture" },
    ProcessItem { filename: "rna_userdef.cc", api_filename: None, define: "RNA_def_userdef" },
    ProcessItem { filename: "rna_action.cc", api_filename: Some("rna_action_api.cc"), define: "RNA_def_action" },
    ProcessItem { filename: "rna_animation.cc", api_filename: Some("rna_animation_api.cc"), define: "RNA_def_animation" },
    ProcessItem { filename: "rna_animviz.cc", api_filename: None, define: "RNA_def_animviz" },
    ProcessItem { filename: "rna_armature.cc", api_filename: Some("rna_armature_api.cc"), define: "RNA_def_armature" },
    ProcessItem { filename: "rna_attribute.cc", api_filename: None, define: "RNA_def_attribute" },
    ProcessItem { filename: "rna_asset.cc", api_filename: None, define: "RNA_def_asset" },
    ProcessItem { filename: "rna_blender_project.cc", api_filename: None, define: "RNA_def_blender_project" },
    ProcessItem { filename: "rna_boid.cc", api_filename: None, define: "RNA_def_boid" },
    ProcessItem { filename: "rna_brush.cc", api_filename: None, define: "RNA_def_brush" },
    ProcessItem { filename: "rna_cachefile.cc", api_filename: None, define: "RNA_def_cachefile" },
    ProcessItem { filename: "rna_camera.cc", api_filename: Some("rna_camera_api.cc"), define: "RNA_def_camera" },
    ProcessItem { filename: "rna_cloth.cc", api_filename: None, define: "RNA_def_cloth" },
    ProcessItem { filename: "rna_collection.cc", api_filename: None, define: "RNA_def_collections" },
    ProcessItem { filename: "rna_color.cc", api_filename: None, define: "RNA_def_color" },
    ProcessItem { filename: "rna_constraint.cc", api_filename: None, define: "RNA_def_constraint" },
    ProcessItem { filename: "rna_context.cc", api_filename: None, define: "RNA_def_context" },
    ProcessItem { filename: "rna_curve.cc", api_filename: Some("rna_curve_api.cc"), define: "RNA_def_curve" },
    ProcessItem { filename: "rna_dynamicpaint.cc", api_filename: None, define: "RNA_def_dynamic_paint" },
    ProcessItem { filename: "rna_fcurve.cc", api_filename: Some("rna_fcurve_api.cc"), define: "RNA_def_fcurve" },
    ProcessItem { filename: "rna_annotations.cc", api_filename: None, define: "RNA_def_annotations" },
    ProcessItem { filename: "rna_grease_pencil.cc", api_filename: Some("rna_grease_pencil_api.cc"), define: "RNA_def_grease_pencil" },
    ProcessItem { filename: "rna_curves.cc", api_filename: Some("rna_curves_api.cc"), define: "RNA_def_curves" },
    ProcessItem { filename: "rna_image.cc", api_filename: Some("rna_image_api.cc"), define: "RNA_def_image" },
    ProcessItem { filename: "rna_key.cc", api_filename: None, define: "RNA_def_key" },
    ProcessItem { filename: "rna_light.cc", api_filename: None, define: "RNA_def_light" },
    ProcessItem { filename: "rna_lattice.cc", api_filename: Some("rna_lattice_api.cc"), define: "RNA_def_lattice" },
    ProcessItem { filename: "rna_layer.cc", api_filename: None, define: "RNA_def_view_layer" },
    ProcessItem { filename: "rna_linestyle.cc", api_filename: None, define: "RNA_def_linestyle" },
    ProcessItem { filename: "rna_blendfile_import.cc", api_filename: None, define: "RNA_def_blendfile_import" },
    ProcessItem { filename: "rna_main.cc", api_filename: Some("rna_main_api.cc"), define: "RNA_def_main" },
    ProcessItem { filename: "rna_fluid.cc", api_filename: None, define: "RNA_def_fluid" },
    ProcessItem { filename: "rna_material.cc", api_filename: Some("rna_material_api.cc"), define: "RNA_def_material" },
    ProcessItem { filename: "rna_mesh.cc", api_filename: Some("rna_mesh_api.cc"), define: "RNA_def_mesh" },
    ProcessItem { filename: "rna_meta.cc", api_filename: Some("rna_meta_api.cc"), define: "RNA_def_meta" },
    ProcessItem { filename: "rna_modifier.cc", api_filename: None, define: "RNA_def_modifier" },
    ProcessItem { filename: "rna_shader_fx.cc", api_filename: None, define: "RNA_def_shader_fx" },
    ProcessItem { filename: "rna_nla.cc", api_filename: None, define: "RNA_def_nla" },
    ProcessItem { filename: "rna_nodetree.cc", api_filename: None, define: "RNA_def_nodetree" },
    ProcessItem { filename: "rna_nodes_compositor.cc", api_filename: None, define: "RNA_def_nodes_compositor" },
    ProcessItem { filename: "rna_nodes_function.cc", api_filename: None, define: "RNA_def_nodes_function" },
    ProcessItem { filename: "rna_nodes_geometry.cc", api_filename: None, define: "RNA_def_nodes_geometry" },
    ProcessItem { filename: "rna_nodes_shader.cc", api_filename: None, define: "RNA_def_nodes_shader" },
    ProcessItem { filename: "rna_nodes_texture.cc", api_filename: None, define: "RNA_def_nodes_texture" },
    ProcessItem { filename: "rna_node_socket.cc", api_filename: None, define: "RNA_def_node_socket_subtypes" },
    ProcessItem { filename: "rna_node_tree_interface.cc", api_filename: None, define: "RNA_def_node_tree_interface" },
    ProcessItem { filename: "rna_object.cc", api_filename: Some("rna_object_api.cc"), define: "RNA_def_object" },
    ProcessItem { filename: "rna_object_force.cc", api_filename: None, define: "RNA_def_object_force" },
    ProcessItem { filename: "rna_dynamic_override.cc", api_filename: None, define: "RNA_def_dynamic_override" },
    ProcessItem { filename: "rna_depsgraph.cc", api_filename: None, define: "RNA_def_depsgraph" },
    ProcessItem { filename: "rna_packedfile.cc", api_filename: None, define: "RNA_def_packedfile" },
    ProcessItem { filename: "rna_palette.cc", api_filename: None, define: "RNA_def_palette" },
    ProcessItem { filename: "rna_particle.cc", api_filename: None, define: "RNA_def_particle" },
    ProcessItem { filename: "rna_pointcloud.cc", api_filename: None, define: "RNA_def_pointcloud" },
    ProcessItem { filename: "rna_pose.cc", api_filename: Some("rna_pose_api.cc"), define: "RNA_def_pose" },
    ProcessItem { filename: "rna_curveprofile.cc", api_filename: None, define: "RNA_def_profile" },
    ProcessItem { filename: "rna_lightprobe.cc", api_filename: None, define: "RNA_def_lightprobe" },
    ProcessItem { filename: "rna_render.cc", api_filename: None, define: "RNA_def_render" },
    ProcessItem { filename: "rna_rigidbody.cc", api_filename: None, define: "RNA_def_rigidbody" },
    ProcessItem { filename: "rna_scene.cc", api_filename: Some("rna_scene_api.cc"), define: "RNA_def_scene" },
    ProcessItem { filename: "rna_screen.cc", api_filename: None, define: "RNA_def_screen" },
    ProcessItem { filename: "rna_sculpt_paint.cc", api_filename: None, define: "RNA_def_sculpt_paint" },
    ProcessItem { filename: "rna_sequencer.cc", api_filename: Some("rna_sequencer_api.cc"), define: "RNA_def_sequencer" },
    ProcessItem { filename: "rna_space.cc", api_filename: Some("rna_space_api.cc"), define: "RNA_def_space" },
    ProcessItem { filename: "rna_speaker.cc", api_filename: None, define: "RNA_def_speaker" },
    ProcessItem { filename: "rna_test.cc", api_filename: None, define: "RNA_def_test" },
    ProcessItem { filename: "rna_text.cc", api_filename: Some("rna_text_api.cc"), define: "RNA_def_text" },
    ProcessItem { filename: "rna_timeline.cc", api_filename: None, define: "RNA_def_timeline_marker" },
    ProcessItem { filename: "rna_sound.cc", api_filename: Some("rna_sound_api.cc"), define: "RNA_def_sound" },
    ProcessItem { filename: "rna_ui.cc", api_filename: Some("rna_ui_api.cc"), define: "RNA_def_ui" },
    ProcessItem { filename: "rna_usd.cc", api_filename: None, define: "RNA_def_usd" },
    ProcessItem { filename: "rna_vfont.cc", api_filename: Some("rna_vfont_api.cc"), define: "RNA_def_vfont" },
    ProcessItem { filename: "rna_volume.cc", api_filename: None, define: "RNA_def_volume" },
    ProcessItem { filename: "rna_wm.cc", api_filename: Some("rna_wm_api.cc"), define: "RNA_def_wm" },
    ProcessItem { filename: "rna_wm_gizmo.cc", api_filename: Some("rna_wm_gizmo_api.cc"), define: "RNA_def_wm_gizmo" },
    ProcessItem { filename: "rna_wm_undo.cc", api_filename: None, define: "RNA_def_undo" },
    ProcessItem { filename: "rna_workspace.cc", api_filename: Some("rna_workspace_api.cc"), define: "RNA_def_workspace" },
    ProcessItem { filename: "rna_world.cc", api_filename: None, define: "RNA_def_world" },
    ProcessItem { filename: "rna_movieclip.cc", api_filename: None, define: "RNA_def_movieclip" },
    ProcessItem { filename: "rna_tracking.cc", api_filename: None, define: "RNA_def_tracking" },
    ProcessItem { filename: "rna_mask.cc", api_filename: None, define: "RNA_def_mask" },
    ProcessItem { filename: "rna_xr.cc", api_filename: None, define: "RNA_def_xr" },
];

pub fn process_items(with_usd: bool) -> Vec<&'static ProcessItem> {
    PROCESS_ITEMS
        .iter()
        .filter(|item| with_usd || item.filename != "rna_usd.cc")
        .collect()
}

/// Generated output file name for a definition file.
pub fn generated_filename(out_dir: &str, filename: &str) -> String {
    let stem = filename.strip_suffix(".cc").unwrap_or(filename);
    format!("{out_dir}{stem}_gen.cc")
}

pub fn make_bad_file(file: &Path, line: u32) -> std::io::Result<()> {
    std::fs::write(
        file,
        format!(
            "#error \"Error! cannot make correct RNA file from {}:{}, check DNA properties.\"\n",
            ORIGINAL_PATH, line
        ),
    )
}

pub fn file_older(file1: &Path, file2: &Path) -> bool {
    let mtime = |path: &Path| -> Option<SystemTime> {
        std::fs::metadata(path).ok().and_then(|m| m.modified().ok())
    };
    match (mtime(file1), mtime(file2)) {
        (Some(a), Some(b)) => a < b,
        _ => false,
    }
}

/// Replace the original with the .tmp file only when content differs.
/// Returns 1 when renamed, 0 when unchanged, -1 on error. With the
/// makefile workaround, newer dependencies also force replacement.
pub fn replace_if_different(
    tmpfile: &Path,
    dep_files: &[&Path],
    use_makefile_workaround: bool,
    makesrna_source: Option<&Path>,
    makesrna_executable: Option<&Path>,
) -> i32 {
    let tmp_name = tmpfile.to_string_lossy().into_owned();
    let Some(org_name) = tmp_name.strip_suffix(TMP_EXT) else { return -1 };
    let orgfile = PathBuf::from(org_name);

    let rename_over = |tmpfile: &Path, orgfile: &Path| -> i32 {
        if orgfile.exists() && std::fs::remove_file(orgfile).is_err() {
            return -1;
        }
        match std::fs::rename(tmpfile, orgfile) {
            Ok(()) => 1,
            Err(_) => -1,
        }
    };

    if !orgfile.exists() {
        return rename_over(tmpfile, &orgfile);
    }
    if use_makefile_workaround {
        if let Some(source) = makesrna_source {
            if file_older(&orgfile, source) {
                return rename_over(tmpfile, &orgfile);
            }
        }
        if let Some(executable) = makesrna_executable {
            if file_older(&orgfile, executable) {
                return rename_over(tmpfile, &orgfile);
            }
        }
        for dep in dep_files {
            if file_older(&orgfile, dep) {
                return rename_over(tmpfile, &orgfile);
            }
        }
    }
    let (Ok(new_content), Ok(org_content)) =
        (std::fs::read(tmpfile), std::fs::read(&orgfile))
    else {
        return -1;
    };
    if new_content != org_content {
        rename_over(tmpfile, &orgfile)
    } else {
        let _ = std::fs::remove_file(tmpfile);
        0
    }
}

/// In-memory preprocess result: (file name, content) pairs in write order.
pub fn rna_preprocess(
    def: &mut DefRna,
    enum_ids: &[&str],
    with_usd: bool,
) -> (Vec<(String, String)>, i32) {
    let mut status = 0; // EXIT_SUCCESS
    // Assign filenames to structs defined by each process item that have
    // none yet, and check the animate switch was restored.
    for item in process_items(with_usd) {
        if !def.animate {
            status = 1;
        }
        for srna in &mut def.structs {
            if srna.filename.is_empty() {
                // Only the first item claims unassigned structs in this
                // local model; callers normally pre-assign filenames.
                srna.filename = item.filename.to_string();
                break;
            }
        }
    }
    let _ = rna_sanity_checks(def, enum_ids);
    if def.error { status = 1; }
    let _ = rna_auto_types(def);
    if def.error { status = 1; }

    let mut outputs = Vec::new();
    let mut public_header = String::from(
        "/* Automatically generated RNA property declarations, to statically reference \n * properties as `rna_[struct-name]_[property-name]`.\n *\n * DO NOT EDIT MANUALLY, changes will be overwritten.\n */\n\n#pragma once\n\nnamespace blender {\n\n",
    );
    public_header.push_str(&rna_generate_external_property_prototypes(def));
    public_header.push_str("}  // namespace blender\n");
    outputs.push(("RNA_prototypes.hh".to_string(), public_header));

    let mut internal_header = String::from(
        "/* Automatically generated function declarations for the Data API.\n * Do not edit manually, changes will be overwritten.              */\n\nnamespace blender {\n\n",
    );
    internal_header.push_str(&rna_generate_struct_register_prototypes(def));
    internal_header.push_str("\n}  // namespace blender\n");
    outputs.push(("rna_prototypes_gen.hh".to_string(), internal_header));

    for item in process_items(with_usd) {
        let content = if status != 0 {
            format!(
                "#error \"Error! cannot make correct RNA file from {}:{}, check DNA properties.\"\n",
                ORIGINAL_PATH, 0
            )
        } else {
            rna_generate(def, Some(item.filename), item.api_filename)
        };
        let name = generated_filename("", item.filename);
        outputs.push((name, content));
    }
    (outputs, status)
}

/// Argument handling for the generator executable:
/// `makesrna dna_dir out_dir [header_out_dir]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainArgs {
    pub dna_dir: String,
    pub out_dir: String,
    pub header_out_dir: Option<String>,
}
pub fn parse_main_args(argv: &[String]) -> Result<MainArgs, String> {
    if argv.len() < 3 {
        let program = argv.first().map(String::as_str).unwrap_or("makesrna");
        return Err(format!("Usage: {program} dna_dir out_dir [header_out_dir]/"));
    }
    Ok(MainArgs {
        dna_dir: argv[1].clone(),
        out_dir: argv[2].clone(),
        header_out_dir: argv.get(3).cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_def() -> DefRna {
        let mut def = DefRna::new();
        let mut object = StructDef::new("Object");
        object.dna_name = "Object".into();
        object.filename = "rna_object.cc".into();
        object.flag = struct_flag::ID | struct_flag::ID_REFCOUNT;
        let mut location = PropertyDef::new("location", PropertyType::Float);
        location.array_lengths = vec![3];
        location.scalar = false;
        location.dna_name = "loc".into();
        location.dna_struct_name = "Object".into();
        location.default_value = Some(DefaultValue::FloatArray(vec![0.0, 0.0, 0.0]));
        object.properties.push(location);
        let mut mode = PropertyDef::new("mode", PropertyType::Enum);
        mode.enum_items = vec![EnumPropertyItem {
            value: 0, identifier: "OBJECT", icon: 0,
            name: Some("Object Mode"), description: Some(""),
        }];
        mode.default_value = Some(DefaultValue::Enum(0));
        object.properties.push(mode);
        def.structs.push(object);
        def
    }

    #[test]
    fn naming_and_printing() {
        assert_eq!(rna_safe_id("default"), "default_value");
        assert_eq!(rna_safe_id("new"), "create");
        assert_eq!(rna_safe_id("location"), "location");
        assert_eq!(path_basename("a/b\\c.cc"), "c.cc");
        assert_eq!(rna_print_c_string(Some("a\"b\n")), "\"a\\\"b\\n\"");
        assert_eq!(rna_print_c_string(None), "nullptr");
        assert_eq!(rna_float_print(1.0), "1.0f");
        assert_eq!(rna_float_print(f32::MAX), "FLT_MAX");
        assert_eq!(rna_int_print(i64::MAX), "INT64_MAX");
        assert_eq!(rna_int_print(5_000_000_000), "5000000000LL");
        assert_eq!(rna_property_subtypename(16 | (5 << 16)), "PROP_ANGLE");
        assert_eq!(rna_property_subtype_unit(16 | (5 << 16)), "PROP_UNIT_ROTATION");
    }

    #[test]
    fn process_order_starts_with_parents() {
        let items = process_items(false);
        assert_eq!(items[0].filename, "rna_rna.cc");
        assert_eq!(items[1].filename, "rna_ID.cc");
        assert!(!items.iter().any(|i| i.filename == "rna_usd.cc"));
        assert!(process_items(true).iter().any(|i| i.filename == "rna_usd.cc"));
        assert_eq!(generated_filename("/out/", "rna_object.cc"), "/out/rna_object_gen.cc");
    }

    #[test]
    fn sanity_and_auto_types() {
        let mut def = sample_def();
        let mut scene = StructDef::new("Scene");
        scene.dna_name = "Screen".into();
        def.structs.push(scene);
        let errors = rna_sanity_checks(&mut def, &["rna_enum_object_mode_items", "bad_name"]);
        assert_eq!(errors.len(), 1);
        assert!(def.error);
        let _ = rna_auto_types(&mut def);
        assert_eq!(def.structs[1].dna_name, "bScreen");
    }

    #[test]
    fn generation_shapes() {
        let def = sample_def();
        let external = rna_generate_external_property_prototypes(&def);
        assert!(external.contains("extern PropertyRNA &rna_Object_location;"));
        let generated = rna_generate(&def, Some("rna_object.cc"), Some("rna_object_api.cc"));
        assert!(generated.contains("#include \"rna_object_api.cc\""));
        assert!(generated.contains("constinit StructRNA RNA_Object_ = {"));
        assert!(generated.contains("rna_Object_location_default[3]"));
        assert!(generated.contains("register_struct_Object()"));
        let blender = rna_generate_blender(&def);
        assert!(blender.contains("&RNA_Object_,"));
    }

    #[test]
    fn preprocess_outputs_and_args() {
        let mut def = sample_def();
        let (outputs, status) = rna_preprocess(&mut def, &["rna_enum_object_mode_items"], false);
        assert_eq!(status, 0);
        assert_eq!(outputs[0].0, "RNA_prototypes.hh");
        assert!(outputs.iter().any(|(name, _)| name == "rna_object_gen.cc"));
        assert!(parse_main_args(&["makesrna".into()]).is_err());
        let args = parse_main_args(&[
            "makesrna".into(), "dna/".into(), "out/".into(), "hdr/".into(),
        ]).unwrap();
        assert_eq!(args.header_out_dir.as_deref(), Some("hdr/"));
    }
}
