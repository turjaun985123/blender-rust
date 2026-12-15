//! Rust conversion of upstream Blender file `scripts/modules/_rna_info.py`.
//! Classes for extracting info from Blender's internal RNA classes.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/_rna_info.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1081;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.types/bpy.ops/bpy.doc RNA introspection and Python class inspection omitted (stand-in RNA descriptors); info classes, type-description formatting and BuildRNAInfo ordering/reference logic implemented";

pub const ALL: &[&str] = &[
    "BuildRNAInfo", "InfoFunctionRNA", "InfoOperatorRNA",
    "InfoPropertyRNA", "InfoStructRNA", "rna_id_ignore",
];

use std::collections::HashMap;

pub const FAKE_STRUCT_SUBCLASS: bool = true;

/// Map RNA type names to Python type names.
pub const RNA_TYPE_TO_PYTHON: &[(&str, &str)] = &[("string", "str"), ("boolean", "bool")];

fn rna_type_to_python(type_: &str) -> &str {
    RNA_TYPE_TO_PYTHON.iter().find(|(k, _)| *k == type_).map(|(_, v)| *v).unwrap_or(type_)
}

// Stand-in RNA descriptors -------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaPropDesc {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub type_: String, // e.g. "FLOAT" (lowercased in build)
    pub subtype: String,
    pub hard_min: Option<f64>,
    pub hard_max: Option<f64>,
    pub array_length: usize,
    pub array_dimensions: Vec<usize>,
    pub is_array: Option<bool>,
    pub srna: Option<String>,       // struct identifier
    pub fixed_type: Option<String>, // struct identifier
    pub is_required: bool,
    pub is_readonly: bool,
    pub is_never_none: bool,
    pub is_argument_optional: bool,
    pub is_path_supports_blend_relative: bool,
    pub is_path_supports_templates: bool,
    pub is_deprecated: bool,
    pub deprecated_note: String,
    pub deprecated_version: Vec<u32>,
    pub deprecated_removal_version: Vec<u32>,
    pub is_enum_flag: bool,
    pub enum_items: Vec<(String, String, String)>,
    pub enum_items_static: Vec<(String, String, String)>,
    pub enum_pointer: usize,
    pub default: DefaultValue,
    pub is_output: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DefaultValue {
    None,
    Bool(bool), Int(i64), Float(f64), Str(String), Bytes(Vec<u8>),
    FlagSet(Vec<String>),
    ArrayFloat(Vec<f64>), ArrayInt(Vec<i64>), ArrayBool(Vec<bool>),
}

impl Default for DefaultValue { fn default() -> Self { DefaultValue::None } }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaFuncDesc {
    pub identifier: String,
    pub description: String,
    pub use_self: bool,
    pub parameters: Vec<RnaPropDesc>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaStructDesc {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub base: Option<String>,
    pub nested: Option<String>,
    pub properties: Vec<RnaPropDesc>,
    pub functions: Vec<RnaFuncDesc>,
    /// Python class stand-in: module + visible attrs `(name, kind)`.
    pub py_module: Option<String>,
    pub in_bpy_types: bool,
    pub py_attrs: Vec<(String, PyAttrKind)>,
    pub is_operator_properties: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyAttrKind {
    Property, Function, Method, BuiltinFunction, BuiltinMethod,
    MethodDescriptor, GetSetDescriptor, Other,
}

// Helpers ------------------------------------------------------------------

/// Direct (non-inherited) attribute identifiers.
pub fn get_direct_attr<'a>(own: &'a [String], base: Option<&[String]>) -> Vec<&'a String> {
    match base {
        None => own.iter().collect(),
        Some(base) => own.iter().filter(|p| !base.contains(p)).collect(),
    }
}

pub fn rna_id_ignore(rna_id: &str) -> bool {
    rna_id == "rna_type"
        || ["_OT_", "_MT_", "_PT_", "_HT_", "_KSI_"].iter().any(|s| rna_id.contains(s))
}

pub fn range_str(val: f64) -> String {
    if val < -10_000_000.0 { "-inf".into() }
    else if val > 10_000_000.0 { "inf".into() }
    else if val.fract() == 0.0 && val.abs() < 1e15 { format!("{}", val as i64) }
    else { format!("{val}") }
}

pub fn float_as_string(f: f64) -> String {
    let mut s = if f == f.trunc() && f.abs() < 1e16 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    };
    if !s.contains('.') && !s.contains('e') {
        s.push_str(".0");
    }
    s
}

pub fn seq_as_tuple_str(seq: &[String]) -> String {
    if seq.len() == 1 { format!("({},)", seq[0]) }
    else { format!("({})", seq.join(", ")) }
}

/// `get_py_class_from_rna`: identifier lookup in bpy.types, else subclass
/// search. Stand-in: registry of `(identifier, module)` plus subclass map.
pub fn get_py_class_from_rna(
    identifier: &str,
    bpy_types: &HashMap<String, String>,
    subclasses: &HashMap<String, Vec<(String, bool)>>, // base -> [(id, registered)]
    bases: &HashMap<String, Option<String>>,
) -> Result<String, String> {
    if let Some(module) = bpy_types.get(identifier) {
        return Ok(module.clone());
    }
    let mut base = bases.get(identifier).cloned().flatten();
    while let Some(base_id) = base {
        if bpy_types.contains_key(&base_id) {
            // Recursive subclass walk (flattened stand-in list).
            let mut stack = vec![base_id.clone()];
            while let Some(current) = stack.pop() {
                if let Some(children) = subclasses.get(&current) {
                    for (child_id, registered) in children {
                        if *registered && child_id == identifier {
                            return Ok(child_id.clone());
                        }
                        stack.push(child_id.clone());
                    }
                }
            }
        }
        base = bases.get(&base_id).cloned().flatten();
    }
    Err("can't find type".into())
}

// InfoStructRNA ------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct InfoStructRNA {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub base: Option<String>,
    pub nested: Option<String>,
    pub full_path: String,
    pub functions: Vec<InfoFunctionRNA>,
    pub children: Vec<String>,
    pub references: Vec<String>,
    pub properties: Vec<InfoPropertyRNA>,
    pub py_module: Option<String>,
    pub module_name: String,
    pub py_attrs: Vec<(String, PyAttrKind)>,
    pub is_operator_properties: bool,
}

impl InfoStructRNA {
    pub fn new(desc: &RnaStructDesc) -> Self {
        let module_name = match &desc.py_module {
            Some(m) if !desc.in_bpy_types => {
                if m == "_bpy_types" { "bpy.types".to_string() } else { m.clone() }
            }
            _ => "bpy.types".to_string(),
        };
        InfoStructRNA {
            identifier: desc.identifier.clone(),
            name: desc.name.clone(),
            description: desc.description.trim().to_string(),
            module_name,
            py_module: desc.py_module.clone(),
            py_attrs: desc.py_attrs.clone(),
            is_operator_properties: desc.is_operator_properties,
            ..Default::default()
        }
    }

    /// `build`: direct properties (minus rna_type) and functions.
    pub fn build(&mut self, desc: &RnaStructDesc, base_desc: Option<&RnaStructDesc>,
        registry: &RnaRegistry) {
        let base_props: Vec<String> = base_desc
            .map(|b| b.properties.iter().map(|p| p.identifier.clone()).collect())
            .unwrap_or_default();
        self.properties = desc.properties.iter()
            .filter(|p| !base_props.contains(&p.identifier) && p.identifier != "rna_type")
            .map(|p| InfoPropertyRNA::build_from(p, registry))
            .collect();
        let base_funcs: Vec<String> = base_desc
            .map(|b| b.functions.iter().map(|f| f.identifier.clone()).collect())
            .unwrap_or_default();
        self.functions = desc.functions.iter()
            .filter(|f| !base_funcs.contains(&f.identifier))
            .map(|f| InfoFunctionRNA::build_from(f, registry))
            .collect();
    }

    pub fn get_bases<'a>(&self, structs: &'a HashMap<String, InfoStructRNA>)
        -> Vec<&'a InfoStructRNA> {
        let mut bases = Vec::new();
        let mut item = self.base.as_ref().and_then(|b| structs.get(b));
        while let Some(current) = item {
            bases.push(current);
            item = current.base.as_ref().and_then(|b| structs.get(b));
        }
        bases
    }

    pub fn get_nested_properties<'a>(&'a self, structs: &'a HashMap<String, InfoStructRNA>,
        ls: &mut Vec<&'a InfoPropertyRNA>) {
        if ls.is_empty() {
            ls.extend(self.properties.iter());
        }
        if let Some(nested) = self.nested.as_ref().and_then(|n| structs.get(n)) {
            nested.get_nested_properties(structs, ls);
        }
    }

    fn py_visible_attrs(&self) -> Vec<(&String, PyAttrKind)> {
        self.py_attrs.iter()
            .filter(|(name, _)| !name.starts_with('_'))
            .map(|(n, k)| (n, *k)).collect()
    }

    pub fn get_py_properties(&self) -> Vec<String> {
        self.py_visible_attrs().into_iter()
            .filter(|(_, k)| *k == PyAttrKind::Property)
            .map(|(n, _)| n.clone()).collect()
    }

    pub fn get_py_functions(&self) -> Vec<String> {
        self.py_visible_attrs().into_iter()
            .filter(|(_, k)| matches!(k, PyAttrKind::Function | PyAttrKind::Method))
            .map(|(n, _)| n.clone()).collect()
    }

    pub fn get_py_c_functions(&self) -> Vec<String> {
        self.py_visible_attrs().into_iter()
            .filter(|(_, k)| matches!(k, PyAttrKind::BuiltinFunction
                | PyAttrKind::BuiltinMethod | PyAttrKind::MethodDescriptor))
            .map(|(n, _)| n.clone()).collect()
    }

    pub fn get_py_c_properties_getset(&self) -> Vec<String> {
        self.py_attrs.iter()
            .filter(|(_, k)| *k == PyAttrKind::GetSetDescriptor)
            .map(|(n, _)| n.clone()).collect()
    }

    pub fn is_operator_properties(&self) -> bool { self.is_operator_properties }
}

impl std::fmt::Display for InfoStructRNA {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.identifier)?;
        if let Some(base) = &self.base {
            write!(f, "({base})")?;
        }
        writeln!(f, ": {}", self.description)?;
        for prop in &self.properties {
            writeln!(f, "{prop}")?;
        }
        for func in &self.functions {
            writeln!(f, "{func}")?;
        }
        Ok(())
    }
}

// InfoPropertyRNA ----------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct InfoPropertyRNA {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub default_str: String,
    pub default: DefaultValue,
    pub enum_items: Vec<(String, String, String)>,
    pub enum_pointer: usize,
    pub min: f64,
    pub max: f64,
    pub array_length: usize,
    pub array_dimensions: Vec<usize>,
    pub is_array: bool,
    pub collection_type: Option<String>,
    pub type_: String,
    pub fixed_type: Option<String>,
    pub subtype: String,
    pub is_argument_optional: bool,
    pub is_enum_flag: bool,
    pub is_required: bool,
    pub is_readonly: bool,
    pub is_never_none: bool,
    pub is_path_supports_blend_relative: bool,
    pub is_path_supports_templates: bool,
    pub deprecated: Option<(String, Vec<u32>, Vec<u32>)>,
    pub srna: Option<String>,
}

/// Registry of struct descriptors by identifier (global_lookup stand-in).
#[derive(Debug, Default)]
pub struct RnaRegistry {
    pub structs: HashMap<String, RnaStructDesc>,
    pub blender_version: (u32, u32),
}

impl InfoPropertyRNA {
    pub fn new(desc: &RnaPropDesc) -> Self {
        InfoPropertyRNA {
            identifier: desc.identifier.clone(),
            name: desc.name.clone(),
            description: desc.description.trim().to_string(),
            default_str: "<UNKNOWN>".into(),
            ..Default::default()
        }
    }

    pub fn build_from(desc: &RnaPropDesc, _registry: &RnaRegistry) -> Self {
        let mut prop = InfoPropertyRNA::new(desc);
        prop.build(desc);
        prop
    }

    pub fn build(&mut self, rna_prop: &RnaPropDesc) {
        self.min = rna_prop.hard_min.unwrap_or(-1.0);
        self.max = rna_prop.hard_max.unwrap_or(-1.0);
        self.array_length = rna_prop.array_length;
        let mut dims = rna_prop.array_dimensions.clone();
        while dims.last() == Some(&0) { dims.pop(); }
        self.array_dimensions = dims;
        self.is_array = rna_prop.is_array.unwrap_or(self.array_length != 0);
        self.collection_type = rna_prop.srna.clone();
        self.subtype = rna_prop.subtype.clone();
        self.is_required = rna_prop.is_required;
        self.is_readonly = rna_prop.is_readonly;
        self.is_never_none = rna_prop.is_never_none;
        self.is_argument_optional = rna_prop.is_argument_optional;
        self.is_path_supports_blend_relative = rna_prop.is_path_supports_blend_relative;
        self.is_path_supports_templates = rna_prop.is_path_supports_templates;
        self.deprecated = if rna_prop.is_deprecated {
            Some((rna_prop.deprecated_note.clone(),
                  rna_prop.deprecated_version.clone(),
                  rna_prop.deprecated_removal_version.clone()))
        } else { None };
        self.type_ = rna_prop.type_.to_lowercase();
        self.fixed_type = rna_prop.fixed_type.clone().filter(|s| !s.is_empty());

        self.enum_pointer = 0;
        if self.type_ == "enum" {
            self.enum_items = rna_prop.enum_items.clone();
            self.is_enum_flag = rna_prop.is_enum_flag;
            let first = if !rna_prop.enum_items_static.is_empty() {
                Some(&rna_prop.enum_items_static[0])
            } else {
                rna_prop.enum_items.first()
            };
            if first.is_some() {
                self.enum_pointer = rna_prop.enum_pointer;
            }
        } else {
            self.is_enum_flag = false;
        }

        self.default = rna_prop.default.clone();
        self.default_str = String::new();
        if self.type_ == "pointer" {
            self.default = DefaultValue::None;
            self.default_str = "None".into();
        } else if self.type_ == "string" {
            self.default_str = match &self.default {
                DefaultValue::Bytes(b) => format!("b{:?}", String::from_utf8_lossy(b)),
                DefaultValue::Str(s) => format!("\"{s}\""),
                _ => String::new(),
            };
        } else if self.type_ == "enum" {
            if self.is_enum_flag {
                match &self.default {
                    DefaultValue::FlagSet(items) if !items.is_empty() => {
                        let mut sorted = items.clone();
                        sorted.sort();
                        let inner: Vec<String> =
                            sorted.iter().map(|s| format!("'{s}'")).collect();
                        self.default_str = format!("{{{}}}", inner.join(", "));
                    }
                    _ => self.default_str = "set()".into(),
                }
            } else if let DefaultValue::Str(s) = &self.default {
                self.default_str = format!("'{s}'");
            }
        } else if self.array_length > 0 && self.array_dimensions.len() <= 1 {
            self.default_str = match &self.default {
                DefaultValue::ArrayFloat(v) if self.type_ == "float" && !v.is_empty() => {
                    seq_as_tuple_str(&v.iter().map(|f| float_as_string(*f)).collect::<Vec<_>>())
                }
                DefaultValue::ArrayFloat(v) => format!("({})",
                    v.iter().map(|f| float_as_string(*f)).collect::<Vec<_>>().join(", ")),
                DefaultValue::ArrayInt(v) => format!("({})",
                    v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")),
                DefaultValue::ArrayBool(v) => format!("({})",
                    v.iter().map(|b| if *b { "True" } else { "False" })
                        .collect::<Vec<_>>().join(", ")),
                _ => String::new(),
            };
        } else {
            self.default_str = match &self.default {
                DefaultValue::Float(f) => float_as_string(*f),
                DefaultValue::Int(i) => i.to_string(),
                DefaultValue::Bool(b) => if *b { "True".into() } else { "False".into() },
                DefaultValue::Str(s) => s.clone(),
                DefaultValue::None => "None".into(),
                _ => String::new(),
            };
        }
        self.srna = rna_prop.srna.clone();
    }

    pub fn get_arg_default(&self, force: bool) -> String {
        if !self.default_str.is_empty() && (force || !self.is_required) {
            format!("{}={}", self.identifier, self.default_str)
        } else {
            self.identifier.clone()
        }
    }

    /// `get_type_description`: `(type_hint, type_info)`.
    pub fn get_type_description(&self, opts: &TypeDescriptionOptions) -> (String, Vec<String>) {
        let mut type_str = String::new();
        let mut type_info: Vec<String> = Vec::new();

        if self.fixed_type.is_none() {
            type_str.push_str(rna_type_to_python(&self.type_));
            if self.type_ == "string" && self.subtype == "BYTE_STRING" {
                type_str = "bytes".into();
            }
            if self.is_array {
                if self.array_length > 0 {
                    if self.array_dimensions.len() > 1 {
                        type_info.push(format!("multi-dimensional array of {} items",
                            self.array_dimensions.iter().map(|d| d.to_string())
                                .collect::<Vec<_>>().join(" * ")));
                    } else {
                        type_info.push(format!("array of {} items", self.array_length));
                    }
                } else {
                    type_info.push("dynamic array".into());
                }
                let base_type_str = type_str.clone();
                let mathutils_type = if self.type_ == "float" {
                    match self.subtype.as_str() {
                        "MATRIX" if matches!(self.array_length, 9 | 16) => "Matrix",
                        "COLOR" | "COLOR_GAMMA" if self.array_length == 3 => "Color",
                        "EULER" | "QUATERNION" if self.array_length == 3 => "Euler",
                        "EULER" | "QUATERNION" if self.array_length == 4 => "Quaternion",
                        "COORDINATES" | "TRANSLATION" | "DIRECTION" | "VELOCITY"
                        | "ACCELERATION" | "XYZ" | "XYZ_LENGTH"
                            if (2..=4).contains(&self.array_length) => "Vector",
                        _ => "",
                    }
                } else { "" };
                if !mathutils_type.is_empty() {
                    if opts.as_arg {
                        let seq_type = if mathutils_type == "Matrix" {
                            format!("Sequence[Sequence[{base_type_str}]]")
                        } else {
                            format!("Sequence[{base_type_str}]")
                        };
                        type_str = format!("{} | {seq_type}",
                            opts.mathutils_fmt.replace("{:s}", mathutils_type));
                    } else {
                        type_str = opts.mathutils_fmt.replace("{:s}", mathutils_type);
                    }
                }
                if type_str == base_type_str {
                    let wrap = if opts.as_arg {
                        "Sequence[{:s}]".to_string()
                    } else {
                        format!("{}\\ [{{:s}}]", opts.class_fmt.replace("{:s}", "bpy_prop_array"))
                    };
                    for _ in 0..self.array_dimensions.len().max(1) {
                        type_str = wrap.replace("{:s}", &type_str);
                    }
                }
            }
            if self.type_ == "float" || self.type_ == "int" {
                type_info.push(format!("in [{}, {}]", range_str(self.min), range_str(self.max)));
            } else if self.type_ == "enum" {
                let mut enum_items_str = match &opts.enum_descr_override {
                    Some(s) => s.clone(),
                    None => self.enum_items.iter().map(|(id, _, _)| format!("'{id}'"))
                        .collect::<Vec<_>>().join(", "),
                };
                if opts.as_arg
                    && self.default == DefaultValue::Str(String::new())
                    && !enum_items_str.is_empty() {
                    enum_items_str = format!("'', {enum_items_str}");
                }
                if enum_items_str.is_empty() {
                    type_str = if self.is_enum_flag { "set[str]".into() } else { "str".into() };
                } else if self.is_enum_flag {
                    type_str = format!("set[Literal[{enum_items_str}]]");
                } else {
                    type_str = format!("Literal[{enum_items_str}]");
                }
            }
        } else {
            let fixed = self.fixed_type.clone().unwrap();
            if self.type_ == "collection" {
                let bracket = if opts.class_fmt.contains('`') { "\\ [" } else { "[" };
                match &self.collection_type {
                    Some(collection) => {
                        type_str.push_str(&format!("{}{}{}]",
                            opts.class_fmt.replace("{:s}", collection), bracket,
                            opts.class_fmt.replace("{:s}", &fixed)));
                    }
                    None => {
                        let bracket_id = if opts.collection_id.contains('`') { "\\ [" } else { bracket };
                        type_str.push_str(&format!("{}{}{}]", opts.collection_id, bracket_id,
                            opts.class_fmt.replace("{:s}", &fixed)));
                    }
                }
            } else {
                type_str.push_str(&opts.class_fmt.replace("{:s}", &fixed));
            }
        }

        if opts.as_arg && self.default_str == "None" && !self.is_never_none {
            type_str.push_str(" | None");
        } else if !opts.as_arg && self.type_ == "pointer" && !self.is_never_none {
            type_str.push_str(" | None");
        }

        if !opts.as_arg && !opts.as_ret {
            match self.type_.as_str() {
                "pointer" => {}
                "enum" => {
                    if self.is_enum_flag {
                        let default_str = match &self.default {
                            DefaultValue::FlagSet(items) if !items.is_empty() => {
                                let mut sorted = items.clone();
                                sorted.sort();
                                format!("{{{}}}", sorted.iter()
                                    .map(|s| opts.literal_fmt.replace("{:s}", s))
                                    .collect::<Vec<_>>().join(", "))
                            }
                            _ => "set()".into(),
                        };
                        type_info.push(format!("default {default_str}"));
                    } else if let DefaultValue::Str(s) = &self.default {
                        if !s.is_empty() {
                            type_info.push(format!("default {}",
                                opts.literal_fmt.replace("{:s}", s)));
                        }
                    }
                }
                _ => type_info.push(format!("default {}", self.default_str)),
            }
        }

        let mut qualifiers: Vec<String> = Vec::new();
        if opts.as_ret {
        } else if opts.as_arg {
            if !self.is_required { qualifiers.push("optional".into()); }
            if self.is_argument_optional { qualifiers.push("optional for registration".into()); }
        } else if self.is_readonly {
            qualifiers.push("readonly".into());
        }
        if self.is_never_none { qualifiers.push("never None".into()); }
        if self.is_path_supports_blend_relative {
            qualifiers.push("blend relative ``//`` prefix supported".into());
        }
        if self.is_path_supports_templates {
            qualifiers.push(format!(
                "Supports `template expressions <https://docs.blender.org/manual/en/{}.{}/files/file_paths.html#path-templates>`_",
                opts.blender_version.0, opts.blender_version.1));
        }
        type_info.extend(qualifiers);
        (type_str, type_info)
    }
}

#[derive(Debug, Clone)]
pub struct TypeDescriptionOptions {
    pub as_ret: bool,
    pub as_arg: bool,
    pub class_fmt: String,
    pub mathutils_fmt: String,
    pub literal_fmt: String,
    pub collection_id: String,
    pub enum_descr_override: Option<String>,
    pub blender_version: (u32, u32),
}

impl Default for TypeDescriptionOptions {
    fn default() -> Self {
        TypeDescriptionOptions {
            as_ret: false, as_arg: false,
            class_fmt: "{:s}".into(), mathutils_fmt: "{:s}".into(),
            literal_fmt: "'{:s}'".into(), collection_id: "Collection".into(),
            enum_descr_override: None, blender_version: (0, 0),
        }
    }
}

impl std::fmt::Display for InfoPropertyRNA {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, " * {}: {}", self.identifier, self.description)
    }
}

// InfoFunctionRNA / InfoOperatorRNA ----------------------------------------

#[derive(Debug, Clone, Default)]
pub struct InfoFunctionRNA {
    pub identifier: String,
    pub description: String,
    pub args: Vec<InfoPropertyRNA>,
    pub return_values: Vec<InfoPropertyRNA>,
    pub is_classmethod: bool,
}

impl InfoFunctionRNA {
    pub fn build_from(desc: &RnaFuncDesc, registry: &RnaRegistry) -> Self {
        let mut func = InfoFunctionRNA {
            identifier: desc.identifier.clone(),
            description: desc.description.trim().to_string(),
            is_classmethod: !desc.use_self,
            ..Default::default()
        };
        for param in &desc.parameters {
            let prop = InfoPropertyRNA::build_from(param, registry);
            if param.is_output {
                func.return_values.push(prop);
            } else {
                func.args.push(prop);
            }
        }
        func
    }
}

impl std::fmt::Display for InfoFunctionRNA {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, " * {}(", self.identifier)?;
        for arg in &self.args {
            write!(f, "{}, ", arg.identifier)?;
        }
        write!(f, "): {}", self.description)
    }
}

#[derive(Debug, Clone, Default)]
pub struct InfoOperatorRNA {
    pub identifier: String,
    pub name: String,
    pub module_name: String,
    pub func_name: String,
    pub description: String,
    pub args: Vec<InfoPropertyRNA>,
}

impl InfoOperatorRNA {
    pub fn new(identifier: &str, description: &str) -> Self {
        let (module, name) = identifier.split_once("_OT_").unwrap_or(("", identifier));
        InfoOperatorRNA {
            identifier: identifier.into(),
            module_name: module.to_lowercase(),
            func_name: name.into(),
            description: description.trim().to_string(),
            ..Default::default()
        }
    }

    pub fn build(&mut self, properties: &[RnaPropDesc], registry: &RnaRegistry) {
        self.args = properties.iter()
            .filter(|p| p.identifier != "rna_type")
            .map(|p| InfoPropertyRNA::build_from(p, registry))
            .collect();
    }

    /// `get_location`: strip script path prefixes from the source path.
    pub fn get_location(
        source_path: Option<&str>,
        first_line: Option<u32>,
        script_paths: &[String],
    ) -> (Option<String>, Option<u32>) {
        let (Some(path), Some(line)) = (source_path, first_line) else {
            return (None, None);
        };
        let mut source = path.to_string();
        for p in script_paths {
            if let Some(idx) = source.rfind(p.as_str()) {
                source = source[idx + p.len()..].to_string();
            }
        }
        if source.starts_with('/') || source.starts_with('\\') {
            source.remove(0);
        }
        (Some(source), Some(line))
    }
}

// BuildRNAInfo -------------------------------------------------------------

pub const SUPPRESS_WARNING_TYPES: &[&str] = &[
    "BlendDataPathMeta", "ContextTempOverride", "GeometrySet", "InlineShaderNodes",
    "bpy_func", "bpy_prop", "bpy_prop_array", "bpy_prop_collection",
    "bpy_prop_collection_idprop", "bpy_struct", "bpy_struct_meta_idprop",
];

pub struct BuildResult {
    pub structs: HashMap<String, InfoStructRNA>,
    pub struct_order: Vec<String>,
    pub operators: HashMap<String, InfoOperatorRNA>,
    pub warnings: Vec<String>,
}

fn full_rna_struct_path(identifier: &str, registry: &RnaRegistry) -> String {
    match registry.structs.get(identifier).and_then(|s| s.nested.clone()) {
        Some(nested) => format!("{}.{}", full_rna_struct_path(&nested, registry), identifier),
        None => identifier.to_string(),
    }
}

/// `BuildRNAInfo` over stand-in descriptors. `type_names` stands in for
/// `dir(bpy.types)` (names without bl_rna warn unless suppressed);
/// `operators` for `bpy.ops` RNA types.
pub fn build_rna_info(
    registry: &RnaRegistry,
    type_names: &[String],
    operators: &[(String, String, Vec<RnaPropDesc>)],
) -> BuildResult {
    let mut warnings = Vec::new();
    let mut structs: Vec<(String, String)> = Vec::new(); // (base_id, identifier)
    let mut children_dict: HashMap<String, Vec<String>> = HashMap::new();
    let mut references_dict: HashMap<String, Vec<String>> = HashMap::new();

    for name in type_names {
        if registry.structs.contains_key(name) {
            // yielded below via registry order-independent pass
        } else if name.starts_with('_') || SUPPRESS_WARNING_TYPES.contains(&name.as_str()) {
        } else {
            warnings.push(format!("_rna_info.BuildRNAInfo(..): ignoring type {name:?}"));
        }
    }

    for desc in registry.structs.values() {
        let identifier = &desc.identifier;
        if rna_id_ignore(identifier) { continue; }
        structs.push((desc.base.clone().unwrap_or_default(), identifier.clone()));
        children_dict.insert(identifier.clone(), Vec::new());
        references_dict.insert(identifier.clone(), Vec::new());
    }
    structs.sort();

    // Order so bases come before subclasses (upstream dependency shuffle).
    let mut deps_ok = false;
    while !deps_ok {
        deps_ok = true;
        let mut done: Vec<String> = Vec::new();
        for i in 0..structs.len() {
            let (base, identifier) = structs[i].clone();
            done.push(identifier.clone());
            if !base.is_empty() && !done.contains(&base) {
                deps_ok = false;
                let data = structs.remove(i);
                let mut inserted = false;
                for j in i..structs.len() {
                    if structs[j].1 == base {
                        structs.insert(j + 1, data.clone());
                        inserted = true;
                        break;
                    }
                }
                if !inserted {
                    warnings.push(format!(
                        "Dependency {identifier:?} could not be found for {base:?}"));
                    structs.push(data);
                    deps_ok = true; // avoid infinite loop on missing base
                }
                break;
            }
        }
    }

    // References and nested children.
    for (_, identifier) in &structs {
        let desc = &registry.structs[identifier];
        let path = full_rna_struct_path(identifier, registry);
        let base_desc = desc.base.as_ref().and_then(|b| registry.structs.get(b));
        let base_prop_ids: Vec<String> = base_desc
            .map(|b| b.properties.iter().map(|p| p.identifier.clone()).collect())
            .unwrap_or_default();
        for prop in desc.properties.iter().filter(|p| !base_prop_ids.contains(&p.identifier)) {
            if prop.identifier == "RNA" || rna_id_ignore(&prop.identifier) { continue; }
            for ptr in [&prop.fixed_type, &prop.srna].into_iter().flatten() {
                if let Some(refs) = references_dict.get_mut(ptr) {
                    refs.push(format!("{path}.{}", prop.identifier));
                }
            }
        }
        let base_func_ids: Vec<String> = base_desc
            .map(|b| b.functions.iter().map(|f| f.identifier.clone()).collect())
            .unwrap_or_default();
        for func in desc.functions.iter().filter(|f| !base_func_ids.contains(&f.identifier)) {
            for param in &func.parameters {
                if param.identifier == "RNA" || rna_id_ignore(&param.identifier) { continue; }
                if let Some(ptr) = &param.fixed_type {
                    if let Some(refs) = references_dict.get_mut(ptr) {
                        refs.push(format!("{path}.{}", func.identifier));
                    }
                }
            }
        }
        if let Some(nested) = &desc.nested {
            if let Some(children) = children_dict.get_mut(nested) {
                children.push(identifier.clone());
            }
        }
    }
    for refs in references_dict.values_mut() { refs.sort(); }

    let mut info_structs: HashMap<String, InfoStructRNA> = HashMap::new();
    let mut order = Vec::new();
    for (base, identifier) in &structs {
        let desc = &registry.structs[identifier];
        let mut info = InfoStructRNA::new(desc);
        if !base.is_empty() { info.base = Some(base.clone()); }
        info.nested = desc.nested.clone();
        info.children = children_dict.get(identifier).cloned().unwrap_or_default();
        info.references = references_dict.get(identifier).cloned().unwrap_or_default();
        info.full_path = full_rna_struct_path(identifier, registry);
        let base_desc = desc.base.as_ref().and_then(|b| registry.structs.get(b));
        info.build(desc, base_desc, registry);
        order.push(identifier.clone());
        info_structs.insert(identifier.clone(), info);
    }

    let mut info_operators: HashMap<String, InfoOperatorRNA> = HashMap::new();
    for (identifier, description, properties) in operators {
        let mut op = InfoOperatorRNA::new(identifier, description);
        op.build(properties, registry);
        info_operators.insert(identifier.clone(), op);
    }

    BuildResult { structs: info_structs, struct_order: order,
        operators: info_operators, warnings }
}

/// `main`: sorted `Base|Struct.prop -> prop: type, (read-only) desc` lines.
pub fn main_lines(result: &BuildResult) -> Vec<String> {
    let mut data = Vec::new();
    let mut ids: Vec<&String> = result.structs.keys().collect();
    ids.sort();
    for id in ids {
        let v = &result.structs[id];
        let mut struct_id_str = v.identifier.clone();
        for base in v.get_bases(&result.structs) {
            struct_id_str = format!("{}|{}", base.identifier, struct_id_str);
        }
        let mut props: Vec<&InfoPropertyRNA> = v.properties.iter().collect();
        props.sort_by(|a, b| a.identifier.cmp(&b.identifier));
        for prop in props {
            let mut prop_type = prop.type_.clone();
            if prop.array_length > 0 {
                prop_type.push_str(&format!("[{}]", prop.array_length));
            }
            data.push(format!("{}.{} -> {}:    {}{}    {}",
                struct_id_str, prop.identifier, prop.identifier, prop_type,
                if prop.is_readonly { ", (read-only)" } else { "" }, prop.description));
        }
    }
    data.sort();
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prop(id: &str, type_: &str) -> RnaPropDesc {
        RnaPropDesc { identifier: id.into(), type_: type_.into(), ..Default::default() }
    }
    #[test]
    fn helpers() {
        assert!(rna_id_ignore("rna_type"));
        assert!(rna_id_ignore("MESH_OT_add"));
        assert!(!rna_id_ignore("Mesh"));
        assert_eq!(range_str(-2e7), "-inf");
        assert_eq!(float_as_string(1.0), "1.0");
        assert_eq!(seq_as_tuple_str(&["a".into()]), "(a,)");
        assert_eq!(seq_as_tuple_str(&["a".into(), "b".into()]), "(a, b)");
    }
    #[test]
    fn type_description() {
        let registry = RnaRegistry::default();
        let mut desc = prop("location", "FLOAT");
        desc.subtype = "TRANSLATION".into();
        desc.array_length = 3;
        desc.array_dimensions = vec![3, 0];
        desc.hard_min = Some(-10.0);
        desc.hard_max = Some(10.0);
        desc.default = DefaultValue::ArrayFloat(vec![0.0, 0.0, 0.0]);
        let info = InfoPropertyRNA::build_from(&desc, &registry);
        assert_eq!(info.default_str, "(0.0, 0.0, 0.0)");
        let (hint, info_lines) = info.get_type_description(&TypeDescriptionOptions::default());
        assert_eq!(hint, "Vector");
        assert!(info_lines.iter().any(|l| l == "array of 3 items"));
        assert!(info_lines.iter().any(|l| l == "in [-10, 10]"));

        let mut enum_desc = prop("mode", "ENUM");
        enum_desc.enum_items = vec![("A".into(), "A".into(), "".into())];
        enum_desc.default = DefaultValue::Str("A".into());
        let info = InfoPropertyRNA::build_from(&enum_desc, &registry);
        let (hint, _) = info.get_type_description(&TypeDescriptionOptions::default());
        assert_eq!(hint, "Literal['A']");
        assert_eq!(info.get_arg_default(true), "mode='A'");
    }
    #[test]
    fn build_info_order_and_refs() {
        let mut registry = RnaRegistry::default();
        let mut object = RnaStructDesc { identifier: "Object".into(), base: Some("ID".into()),
            ..Default::default() };
        let mut data = prop("data", "POINTER");
        data.fixed_type = Some("Mesh".into());
        object.properties.push(data);
        registry.structs.insert("Object".into(), object);
        registry.structs.insert("ID".into(), RnaStructDesc {
            identifier: "ID".into(), ..Default::default() });
        registry.structs.insert("Mesh".into(), RnaStructDesc {
            identifier: "Mesh".into(), base: Some("ID".into()), ..Default::default() });
        let result = build_rna_info(&registry,
            &["Object".into(), "ID".into(), "Mesh".into(), "bpy_struct".into()],
            &[("MESH_OT_add".into(), "Add".into(), vec![prop("size", "FLOAT")])]);
        let pos = |id: &str| result.struct_order.iter().position(|s| s == id).unwrap();
        assert!(pos("ID") < pos("Object"));
        assert_eq!(result.structs["Mesh"].references, ["Object.data"]);
        assert_eq!(result.operators["MESH_OT_add"].module_name, "mesh");
        assert!(main_lines(&result).iter().any(|l| l.contains("Object.data")));
    }
}
