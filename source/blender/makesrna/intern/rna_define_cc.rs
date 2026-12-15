// The RNA definition system: the registry of structs, properties and
// functions, the builder API used by every `rna_*.cc` definition file,
// identifier validation, DNA member lookup for SDNA mapping, parameter
// sizing and runtime property removal.
//
// This is a self-contained model: definitions are owned values in a
// [`BlenderRna`] registry instead of intrusive lists of heap objects,
// and callback references are stored by name (as they are in the
// non-runtime makesrna pass). The named omissions are the parts that
// need the generated DNA default tables, the Python type objects, or
// the C code generator that consumes these definitions.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_define.cc";
pub const ORIGINAL_LINES: usize = 5362;
pub const STATUS: &str = "written-partial: SDNA default extraction from generated DNA default tables, Python type reference handling, makesrna C code generation consuming the definitions, raw DNA offset accessors generated per property";

pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;
pub const RNA_DEFAULT_QUATERNION: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
pub const RNA_DEFAULT_AXIS_ANGLE: [f32; 4] = [0.0, 0.0, 1.0, 0.0];
pub const RNA_DEFAULT_SCALE_3D: [f32; 3] = [1.0, 1.0, 1.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyType {
    Boolean = 0,
    Int = 1,
    Float = 2,
    String = 3,
    Enum = 4,
    Pointer = 5,
    Collection = 6,
}

pub fn rna_property_typename(prop_type: Option<PropertyType>) -> &'static str {
    match prop_type {
        Some(PropertyType::Boolean) => "PROP_BOOLEAN",
        Some(PropertyType::Int) => "PROP_INT",
        Some(PropertyType::Float) => "PROP_FLOAT",
        Some(PropertyType::String) => "PROP_STRING",
        Some(PropertyType::Enum) => "PROP_ENUM",
        Some(PropertyType::Pointer) => "PROP_POINTER",
        Some(PropertyType::Collection) => "PROP_COLLECTION",
        None => "PROP_UNKNOWN",
    }
}

// Property subtypes (unit bits live above bit 16).
pub const PROP_NONE: i32 = 0;
pub const PROP_FILEPATH: i32 = 1;
pub const PROP_DIRPATH: i32 = 2;
pub const PROP_FILENAME: i32 = 3;
pub const PROP_BYTESTRING: i32 = 4;
pub const PROP_PIXEL: i32 = 12;
pub const PROP_UNSIGNED: i32 = 13;
pub const PROP_PERCENTAGE: i32 = 14;
pub const PROP_FACTOR: i32 = 15;
pub const PROP_UNIT_ROTATION: i32 = 5 << 16;
pub const PROP_UNIT_TIME: i32 = 6 << 16;
pub const PROP_UNIT_LENGTH: i32 = 1 << 16;
pub const PROP_UNIT_CAMERA: i32 = 10 << 16;
pub const PROP_ANGLE: i32 = 16 | PROP_UNIT_ROTATION;
pub const PROP_TIME: i32 = 17 | PROP_UNIT_TIME;
pub const PROP_DISTANCE: i32 = 18 | PROP_UNIT_LENGTH;
pub const PROP_COLOR: i32 = 20;
pub const PROP_TRANSLATION: i32 = 21 | PROP_UNIT_LENGTH;
pub const PROP_DIRECTION: i32 = 22;
pub const PROP_MATRIX: i32 = 25;
pub const PROP_EULER: i32 = 26 | PROP_UNIT_ROTATION;
pub const PROP_QUATERNION: i32 = 27;
pub const PROP_AXISANGLE: i32 = 28;
pub const PROP_XYZ: i32 = 29;
pub const PROP_COLOR_GAMMA: i32 = 30;
pub const PROP_LAYER: i32 = 40;
pub const PROP_LAYER_MEMBER: i32 = 41;

pub const PROP_SCALE_LINEAR: i32 = 0;
pub const PROP_SCALE_LOG: i32 = 1;
pub const PROP_SCALE_CUBIC: i32 = 2;

// Property flags.
pub const PROP_EDITABLE: u32 = 1 << 0;
pub const PROP_ANIMATABLE: u32 = 1 << 1;
pub const PROP_PATH_OUTPUT: u32 = 1 << 2;
pub const PROP_FORCE_GEOMETRY_EVAL: u32 = 1 << 3;
pub const PROP_REGISTER: u32 = 1 << 4;
pub const PROP_REGISTER_OPTIONAL: u32 = PROP_REGISTER | (1 << 5);
pub const PROP_ID_REFCOUNT: u32 = 1 << 6;
pub const PROP_PTR_NO_OWNERSHIP: u32 = 1 << 7;
pub const PROP_ICONS_REVERSE: u32 = 1 << 8;
pub const PROP_DEG_SYNC_ONLY: u32 = 1 << 9;
pub const PROP_IDPROPERTY: u32 = 1 << 10;
pub const PROP_SKIP_PRESET: u32 = 1 << 11;
pub const PROP_ICONS_CONSECUTIVE: u32 = 1 << 12;
pub const PROP_FORCE_UNDO: u32 = 1 << 13;
pub const PROP_PATH_SUPPORTS_TEMPLATES: u32 = 1 << 14;
pub const PROP_PATH_SUPPORTS_BLEND_RELATIVE: u32 = 1 << 15;
pub const PROP_LIB_EXCEPTION: u32 = 1 << 16;
pub const PROP_DYNAMIC: u32 = 1 << 17;
pub const PROP_NEVER_NULL: u32 = 1 << 18;
pub const PROP_HIDDEN: u32 = 1 << 19;
pub const PROP_ID_SELF_CHECK: u32 = 1 << 20;
pub const PROP_ENUM_FLAG: u32 = 1 << 21;
pub const PROP_CONTEXT_UPDATE: u32 = 1 << 22;
pub const PROP_THICK_WRAP: u32 = 1 << 23;
pub const PROP_ENUM_NO_CONTEXT: u32 = 1 << 24;
pub const PROP_NEVER_UNLINK: u32 = 1 << 25;
pub const PROP_PROPORTIONAL: u32 = 1 << 26;
pub const PROP_SKIP_SAVE: u32 = 1 << 28;
pub const PROP_ENUM_NO_TRANSLATE: u32 = 1 << 29;
pub const PROP_NO_DEG_UPDATE: u32 = 1 << 30;
pub const PROP_TEXTEDIT_UPDATE: u32 = 1 << 31;

// Override flags (subset used by the builder).
pub const PROPOVERRIDE_OVERRIDABLE_LIBRARY: u32 = 1 << 0;
pub const PROPOVERRIDE_NO_COMPARISON: u32 = 1 << 1;
pub const PROPOVERRIDE_IGNORE: u32 = 1 << 2;
pub const PROPOVERRIDE_NO_PROP_NAME: u32 = 1 << 11;

// Internal flags.
pub const PROP_INTERN_RUNTIME: u32 = 1 << 0;
pub const PROP_INTERN_BUILTIN: u32 = 1 << 1;
pub const PROP_INTERN_RNA_DEFINITION: u32 = 1 << 2;
pub const PROP_INTERN_PTR_ID_REFCOUNT_FORCED: u32 = 1 << 3;
pub const PROP_INTERN_PTR_OWNERSHIP_FORCED: u32 = 1 << 4;
pub const PROP_INTERN_FREE_DEFAULT_ARRAY: u32 = 1 << 5;

// Parameter flags.
pub const PARM_REQUIRED: i16 = 1 << 0;
pub const PARM_OUTPUT: i16 = 1 << 1;
pub const PARM_RNAPTR: i16 = 1 << 2;
pub const PARM_PYFUNC_REGISTER_OPTIONAL: i16 = 1 << 3;

// Function flags.
pub const FUNC_NO_SELF: i32 = 1 << 0;
pub const FUNC_USE_SELF_TYPE: i32 = 1 << 1;
pub const FUNC_USE_MAIN: i32 = 1 << 2;
pub const FUNC_USE_CONTEXT: i32 = 1 << 3;
pub const FUNC_USE_REPORTS: i32 = 1 << 4;
pub const FUNC_REGISTER: i32 = 1 << 5;
pub const FUNC_REGISTER_OPTIONAL: i32 = FUNC_REGISTER | (1 << 6);
pub const FUNC_BUILTIN: i32 = 1 << 7;
pub const FUNC_EXPORT: i32 = 1 << 8;
pub const FUNC_RUNTIME: i32 = 1 << 9;
pub const FUNC_FREE_POINTERS: i32 = 1 << 10;
pub const FUNC_USE_SELF_ID: i32 = 1 << 11;
pub const FUNC_ALLOW_WRITE: i32 = 1 << 12;
pub const FUNC_SELF_AS_RNA: i32 = 1 << 13;

// Struct flags.
pub const STRUCT_ID: i32 = 1 << 0;
pub const STRUCT_ID_REFCOUNT: i32 = 1 << 1;
pub const STRUCT_UNDO: i32 = 1 << 2;
pub const STRUCT_RUNTIME: i32 = 1 << 3;
pub const STRUCT_FREE_POINTERS: i32 = 1 << 5;
pub const STRUCT_NO_IDPROPERTIES: i32 = 1 << 6;
pub const STRUCT_NO_DATABLOCK_IDPROPERTIES: i32 = 1 << 7;
pub const STRUCT_CONTAINS_DATABLOCK_IDPROPERTIES: i32 = 1 << 8;
pub const STRUCT_PUBLIC_NAMESPACE: i32 = 1 << 9;
pub const STRUCT_PUBLIC_NAMESPACE_INHERIT: i32 = 1 << 10;
pub const STRUCT_NO_CONTEXT_WITHOUT_OWNER_ID: i32 = 1 << 11;
pub const STRUCT_RNA_DEFINITION: i32 = 1 << 12;
pub const STRUCT_NO_DNASTRUCT_IDPROPERTIES: i32 = 1 << 13;
pub const STRUCT_CONTAINS_DNASTRUCT_IDPROPERTIES: i32 = 1 << 14;

/// Python keywords that may not be RNA identifiers (True/False/None are
/// allowed, matching the original list).
pub const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
    "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
/// Reserved accessor names, forbidden for properties only.
pub const PYTHON_KEYWORDS_PROPERTIES: &[&str] = &["keys", "values", "items", "get"];

/// Validate an identifier the way the definition pass does. In the
/// non-runtime pass, property identifiers must be lower-case.
pub fn rna_validate_identifier(identifier: &str, is_property: bool) -> Result<(), &'static str> {
    let bytes = identifier.as_bytes();
    if bytes.is_empty() || !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_') {
        return Err("first character failed isalpha() check");
    }
    for &c in bytes {
        if is_property && c.is_ascii_uppercase() {
            return Err("property names must contain lower case characters only");
        }
        if c == b'_' {
            continue;
        }
        if c == b' ' {
            return Err("spaces are not okay in identifier names");
        }
        if !c.is_ascii_alphanumeric() {
            return Err("one of the characters failed an isalnum() check and is not an underscore");
        }
    }
    if PYTHON_KEYWORDS.contains(&identifier) {
        return Err("this keyword is reserved by Python");
    }
    if is_property && PYTHON_KEYWORDS_PROPERTIES.contains(&identifier) {
        return Err("this keyword is reserved by Python");
    }
    Ok(())
}

/// Rewrite an identifier in place until it validates: bad characters and
/// spaces become underscores, property names are lower-cased, and a
/// reserved word loses its last character to an underscore.
pub fn rna_identifier_sanitize(identifier: &mut String, is_property: bool) {
    if identifier.is_empty() {
        return;
    }
    let mut bytes: Vec<u8> = identifier.bytes().collect();
    if !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_') {
        bytes[0] = b'_';
    }
    for c in &mut bytes {
        if is_property && c.is_ascii_uppercase() {
            *c = c.to_ascii_lowercase();
        }
        if *c == b'_' {
            continue;
        }
        if *c == b' ' || !c.is_ascii_alphanumeric() {
            *c = b'_';
        }
    }
    *identifier = String::from_utf8_lossy(&bytes).into_owned();
    let reserved = PYTHON_KEYWORDS.contains(&identifier.as_str())
        || (is_property && PYTHON_KEYWORDS_PROPERTIES.contains(&identifier.as_str()));
    if reserved {
        identifier.pop();
        identifier.push('_');
    }
}

/// Intrusive-list stand-in: append to the tail.
pub fn rna_addtail<T>(list: &mut Vec<T>, link: T) {
    list.push(link);
}
/// Remove the element at `index`, reporting whether it existed.
pub fn rna_remlink<T>(list: &mut Vec<T>, index: usize) -> bool {
    if index < list.len() {
        list.remove(index);
        true
    } else {
        false
    }
}
pub fn rna_freelink<T>(list: &mut Vec<T>, index: usize) -> Option<T> {
    if index < list.len() {
        Some(list.remove(index))
    } else {
        None
    }
}
pub fn rna_freelist<T>(list: &mut Vec<T>) {
    list.clear();
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: String,
    pub description: String,
}

impl EnumItem {
    pub fn new(value: i32, identifier: &str, icon: i32, name: &str, description: &str) -> Self {
        Self {
            value,
            identifier: identifier.into(),
            icon,
            name: name.into(),
            description: description.into(),
        }
    }
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty()
    }
}

/// The separator item appended by `rna_enum_item_add_separator`.
pub fn enum_separator() -> EnumItem {
    EnumItem::new(0, "", 0, "", "")
}
pub fn rna_enum_item_add_separator(items: &mut Vec<EnumItem>) {
    items.push(enum_separator());
}
/// Append the first source item with `value`, if any.
pub fn rna_enum_items_add_value(items: &mut Vec<EnumItem>, src: &[EnumItem], value: i32) {
    if let Some(item) = src.iter().find(|item| item.value == value) {
        items.push(item.clone());
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Deprecated {
    pub note: String,
    pub version: i16,
    pub removal_version: i16,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum DefaultValue {
    #[default]
    Unset,
    Bool(bool),
    Int(i32),
    Float(f32),
    Text(String),
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
}

/// SDNA mapping recorded for a property during definition.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdnaMapping {
    pub struct_name: String,
    pub member: String,
    /// Flag bit for boolean/enum-bitflag mappings, 0 when unused.
    pub flag_bit: i64,
    pub negative: bool,
    pub bitset: bool,
    pub dna_type: String,
    pub dna_array_length: i32,
    pub dna_pointer_level: i32,
    pub scalar: bool,
}

/// One property definition; also used for function parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub identifier: String,
    pub prop_type: PropertyType,
    pub subtype: i32,
    pub name: String,
    pub description: String,
    pub translation_context: String,
    pub icon: i32,
    pub flag: u32,
    pub flag_internal: u32,
    pub flag_override: u32,
    pub flag_parameter: i16,
    pub tags: i32,
    pub array_length: [i32; RNA_MAX_ARRAY_DIMENSION],
    pub array_dimension: u32,
    pub tot_array_length: i32,
    pub hard_min: f64,
    pub hard_max: f64,
    pub soft_min: f64,
    pub soft_max: f64,
    pub step: f64,
    pub precision: i32,
    pub scale_type: i32,
    pub maxlength: i32,
    pub default_value: DefaultValue,
    pub enum_items: Vec<EnumItem>,
    pub native_enum_type: String,
    /// Pointer/collection target struct identifier.
    pub struct_type: String,
    /// Collection struct (the `srna` of a collection property).
    pub collection_struct: String,
    pub sdna: SdnaMapping,
    /// Named callbacks: get/set/range/itemf/search/poll/editable/etc.
    pub funcs: Vec<String>,
    pub update_noteflag: i32,
    pub update_func: String,
    pub editable_func: String,
    pub default_func: String,
    pub deprecated: Option<Deprecated>,
    pub py_data: Option<String>,
    /// Definition errors recorded instead of aborting, mirroring DefRNA.error.
    pub errors: Vec<String>,
}

impl Property {
    pub fn new(identifier: &str, prop_type: PropertyType, subtype: i32, animate: bool) -> Self {
        let mut prop = Self {
            identifier: identifier.into(),
            prop_type,
            subtype,
            name: identifier.into(),
            description: String::new(),
            translation_context: "bpyrna".into(),
            icon: 0,
            flag: 0,
            flag_internal: 0,
            flag_override: 0,
            flag_parameter: 0,
            tags: 0,
            array_length: [0; RNA_MAX_ARRAY_DIMENSION],
            array_dimension: 0,
            tot_array_length: 0,
            hard_min: 0.0,
            hard_max: 0.0,
            soft_min: 0.0,
            soft_max: 0.0,
            step: 0.0,
            precision: 0,
            scale_type: PROP_SCALE_LINEAR,
            maxlength: 0,
            default_value: DefaultValue::Unset,
            enum_items: Vec::new(),
            native_enum_type: String::new(),
            struct_type: String::new(),
            collection_struct: String::new(),
            sdna: SdnaMapping::default(),
            funcs: Vec::new(),
            update_noteflag: 0,
            update_func: String::new(),
            editable_func: String::new(),
            default_func: String::new(),
            deprecated: None,
            py_data: None,
            errors: Vec::new(),
        };
        match prop_type {
            PropertyType::Boolean => {
                if subtype & !PROP_LAYER_MEMBER != PROP_NONE {
                    prop.errors.push("subtype does not apply to 'PROP_BOOLEAN'".into());
                }
            }
            PropertyType::Int => {
                if subtype == PROP_DISTANCE {
                    prop.errors.push("subtype does not apply to 'PROP_INT'".into());
                }
                prop.hard_min = if subtype == PROP_UNSIGNED { 0.0 } else { i32::MIN as f64 };
                prop.hard_max = i32::MAX as f64;
                prop.soft_min = if subtype == PROP_UNSIGNED { 0.0 } else { -10000.0 };
                prop.soft_max = 10000.0;
                prop.step = 1.0;
            }
            PropertyType::Float => {
                prop.hard_min = if subtype == PROP_UNSIGNED { 0.0 } else { -(f32::MAX as f64) };
                prop.hard_max = f32::MAX as f64;
                if subtype == PROP_COLOR || subtype == PROP_COLOR_GAMMA {
                    prop.soft_min = 0.0;
                    prop.hard_min = 0.0;
                    prop.soft_max = 1.0;
                } else if subtype == PROP_FACTOR {
                    prop.soft_min = 0.0;
                    prop.hard_min = 0.0;
                    prop.soft_max = 1.0;
                    prop.hard_max = 1.0;
                } else {
                    prop.soft_min = if subtype == PROP_UNSIGNED { 0.0 } else { -10000.0 };
                    prop.soft_max = 10000.0;
                }
                prop.step = 10.0;
                prop.precision = 3;
            }
            PropertyType::String => {
                prop.flag |= PROP_NEVER_NULL;
                prop.default_value = DefaultValue::Text(String::new());
            }
            PropertyType::Pointer => {
                prop.flag |= PROP_THICK_WRAP;
            }
            PropertyType::Enum | PropertyType::Collection => {}
        }
        if !matches!(prop_type, PropertyType::Collection | PropertyType::Pointer) {
            prop.flag |= PROP_EDITABLE;
            if prop_type != PropertyType::String && animate {
                prop.flag |= PROP_ANIMATABLE;
            }
        }
        // Definition pass first tries mapping by the property's own name.
        prop.sdna.member = identifier.into();
        prop
    }

    // -- generic builder surface -------------------------------------------
    pub fn label(&mut self, label: &str) -> &mut Self { self.name = label.into(); self }
    pub fn description(&mut self, description: &str) -> &mut Self {
        self.description = description.into(); self
    }
    pub fn translation_context(&mut self, context: &str) -> &mut Self {
        self.translation_context = context.into(); self
    }
    pub fn subtype(&mut self, subtype: i32) -> &mut Self { self.subtype = subtype; self }
    pub fn tags(&mut self, tags: i32) -> &mut Self { self.tags = tags; self }
    pub fn icon(&mut self, icon: i32, consecutive: i32) -> &mut Self {
        self.icon = icon;
        if consecutive != 0 { self.flag(PROP_ICONS_CONSECUTIVE); }
        if consecutive < 0 { self.flag(PROP_ICONS_REVERSE); }
        self
    }
    pub fn deprecated(&mut self, note: &str, version: i16, removal_version: i16) -> &mut Self {
        if version <= 0 || removal_version <= version {
            self.errors.push("invalid deprecation versions".into());
        }
        self.deprecated = Some(Deprecated { note: note.into(), version, removal_version });
        self
    }

    pub fn flag(&mut self, flag: u32) -> &mut Self {
        if flag & PROP_ENUM_FLAG != 0
            && self.flag & PROP_ENUM_FLAG == 0
            && !self.enum_items.is_empty()
        {
            self.errors.push("PROP_ENUM_FLAG must be set before setting items".into());
        }
        self.flag |= flag;
        if flag & PROP_ID_REFCOUNT != 0 {
            self.flag_internal |= PROP_INTERN_PTR_ID_REFCOUNT_FORCED;
        }
        self
    }
    pub fn clear_flag(&mut self, flag: u32) -> &mut Self {
        self.flag &= !flag;
        if flag & PROP_PTR_NO_OWNERSHIP != 0 {
            self.flag_internal |= PROP_INTERN_PTR_OWNERSHIP_FORCED;
        }
        if flag & PROP_ID_REFCOUNT != 0 {
            self.flag_internal |= PROP_INTERN_PTR_ID_REFCOUNT_FORCED;
        }
        self
    }
    fn toggle(&mut self, flag: u32, value: bool) -> &mut Self {
        if value { self.flag(flag) } else { self.clear_flag(flag) }
    }
    pub fn editable(&mut self, v: bool) -> &mut Self { self.toggle(PROP_EDITABLE, v) }
    pub fn animatable(&mut self, v: bool) -> &mut Self { self.toggle(PROP_ANIMATABLE, v) }
    pub fn hidden(&mut self, v: bool) -> &mut Self { self.toggle(PROP_HIDDEN, v) }
    pub fn hide_from_ui_workaround(&mut self) -> &mut Self { self.flag(PROP_HIDDEN) }
    pub fn skip_save(&mut self, v: bool) -> &mut Self { self.toggle(PROP_SKIP_SAVE, v) }
    pub fn no_deg_update(&mut self, v: bool) -> &mut Self { self.toggle(PROP_NO_DEG_UPDATE, v) }
    pub fn context_update(&mut self, v: bool) -> &mut Self { self.toggle(PROP_CONTEXT_UPDATE, v) }
    pub fn deg_sync_only(&mut self, v: bool) -> &mut Self { self.toggle(PROP_DEG_SYNC_ONLY, v) }
    pub fn skip_preset(&mut self, v: bool) -> &mut Self { self.toggle(PROP_SKIP_PRESET, v) }
    pub fn library_editable(&mut self, v: bool) -> &mut Self { self.toggle(PROP_LIB_EXCEPTION, v) }
    pub fn idproperty(&mut self, v: bool) -> &mut Self { self.toggle(PROP_IDPROPERTY, v) }
    pub fn force_geometry_eval(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_FORCE_GEOMETRY_EVAL, v)
    }
    pub fn force_undo(&mut self, v: bool) -> &mut Self { self.toggle(PROP_FORCE_UNDO, v) }
    pub fn proportional(&mut self, v: bool) -> &mut Self { self.toggle(PROP_PROPORTIONAL, v) }
    pub fn textedit_update(&mut self, v: bool) -> &mut Self { self.toggle(PROP_TEXTEDIT_UPDATE, v) }
    pub fn registerable(&mut self) -> &mut Self { self.flag(PROP_REGISTER) }
    pub fn registerable_optional(&mut self) -> &mut Self { self.flag(PROP_REGISTER_OPTIONAL) }

    pub fn override_flag(&mut self, flag: u32) -> &mut Self { self.flag_override |= flag; self }
    pub fn clear_override_flag(&mut self, flag: u32) -> &mut Self {
        self.flag_override &= !flag; self
    }
    pub fn overridable_library(&mut self, v: bool) -> &mut Self {
        if v { self.override_flag(PROPOVERRIDE_OVERRIDABLE_LIBRARY) }
        else { self.clear_override_flag(PROPOVERRIDE_OVERRIDABLE_LIBRARY) }
    }
    pub fn override_no_comparison(&mut self, v: bool) -> &mut Self {
        if v { self.override_flag(PROPOVERRIDE_NO_COMPARISON) }
        else { self.clear_override_flag(PROPOVERRIDE_NO_COMPARISON) }
    }
    pub fn override_ignore(&mut self, v: bool) -> &mut Self {
        if v { self.override_flag(PROPOVERRIDE_IGNORE) }
        else { self.clear_override_flag(PROPOVERRIDE_IGNORE) }
    }
    pub fn override_no_prop_name(&mut self, v: bool) -> &mut Self {
        if v { self.override_flag(PROPOVERRIDE_NO_PROP_NAME) }
        else { self.clear_override_flag(PROPOVERRIDE_NO_PROP_NAME) }
    }

    pub fn parameter_flag(&mut self, flag: i16) -> &mut Self {
        self.flag_parameter |= flag; self
    }
    pub fn required(&mut self) -> &mut Self { self.parameter_flag(PARM_REQUIRED) }
    pub fn output(&mut self) -> &mut Self { self.parameter_flag(PARM_OUTPUT) }
    pub fn pyfunc_register_optional(&mut self) -> &mut Self {
        self.parameter_flag(PARM_PYFUNC_REGISTER_OPTIONAL)
    }
    pub fn function_output(&mut self) -> &mut Self { self.parameter_flag(PARM_OUTPUT) }
    /// Strict return: rejected for dynamic and array properties.
    pub fn function_return(&mut self) -> &mut Self {
        if self.flag & PROP_DYNAMIC != 0 {
            self.errors.push("dynamic values are not allowed as strict returns".into());
            return self;
        }
        if self.array_dimension > 0 {
            self.errors.push("arrays are not allowed as strict returns".into());
            return self;
        }
        self.function_output()
    }

    // -- numeric ranges ------------------------------------------------------
    pub fn range(&mut self, min: f64, max: f64) -> &mut Self {
        if min > max {
            self.errors.push("min > max".into());
        }
        self.hard_min = min;
        self.hard_max = max;
        self.soft_min = min.max(self.hard_min);
        self.soft_max = max.min(self.hard_max);
        self
    }
    pub fn soft_range(&mut self, min: f64, max: f64) -> &mut Self {
        if min < self.hard_min || max > self.hard_max {
            self.errors.push("invalid soft/hard limits".into());
        }
        self.soft_min = min;
        self.soft_max = max;
        self
    }
    pub fn step(&mut self, step: f64) -> &mut Self { self.step = step; self }
    pub fn precision(&mut self, precision: i32) -> &mut Self { self.precision = precision; self }
    pub fn scale_type(&mut self, scale_type: i32) -> &mut Self {
        self.scale_type = scale_type; self
    }
    pub fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.hard_min, self.hard_max)
    }

    // -- arrays --------------------------------------------------------------
    pub fn set_array_length(&mut self, length: i32) -> &mut Self {
        if length < 0 {
            self.errors.push("array length must be zero or greater".into());
            return self;
        }
        if self.array_dimension > 1 {
            self.errors.push("array dimensions would be overwritten as 1".into());
            return self;
        }
        self.array_length[0] = length;
        self.tot_array_length = length;
        self.array_dimension = 1;
        self
    }
    pub fn set_multi_array(&mut self, lengths: &[i32]) -> &mut Self {
        let dimension = lengths.len();
        if dimension < 1 || dimension > RNA_MAX_ARRAY_DIMENSION {
            self.errors.push("array dimension must be between 1 and 3".into());
            return self;
        }
        self.array_dimension = dimension as u32;
        self.array_length = [0; RNA_MAX_ARRAY_DIMENSION];
        self.tot_array_length = 1;
        for (i, &len) in lengths.iter().enumerate() {
            self.array_length[i] = len;
            self.tot_array_length *= len;
        }
        self
    }
    pub fn dynamic(&mut self, get_length: &str) -> &mut Self {
        self.flag(PROP_DYNAMIC);
        self.funcs.push(get_length.into());
        self
    }
    pub fn py_copy(&mut self) -> &mut Self { self }

    // -- defaults --------------------------------------------------------------
    fn note_default_overwrite(&mut self, already: bool) {
        if already {
            self.errors.push("default value already set".into());
        }
    }
    pub fn default_bool(&mut self, value: bool) -> &mut Self {
        self.note_default_overwrite(matches!(self.default_value, DefaultValue::Bool(true)));
        self.default_value = DefaultValue::Bool(value);
        self
    }
    pub fn default_int(&mut self, value: i32) -> &mut Self {
        self.note_default_overwrite(matches!(self.default_value, DefaultValue::Int(v) if v != 0));
        self.default_value = DefaultValue::Int(value);
        self
    }
    pub fn default_float(&mut self, value: f32) -> &mut Self {
        self.note_default_overwrite(matches!(self.default_value, DefaultValue::Float(v) if v != 0.0));
        self.default_value = DefaultValue::Float(value);
        self
    }
    pub fn default_string(&mut self, value: &str) -> &mut Self {
        self.note_default_overwrite(
            matches!(&self.default_value, DefaultValue::Text(s) if !s.is_empty()));
        self.default_value = DefaultValue::Text(value.into());
        self
    }
    pub fn default_bool_array(&mut self, values: &[bool]) -> &mut Self {
        self.check_default_array_len(values.len());
        self.default_value = DefaultValue::BoolArray(values.to_vec());
        self.flag_internal |= PROP_INTERN_FREE_DEFAULT_ARRAY;
        self
    }
    pub fn default_int_array(&mut self, values: &[i32]) -> &mut Self {
        self.check_default_array_len(values.len());
        self.default_value = DefaultValue::IntArray(values.to_vec());
        self.flag_internal |= PROP_INTERN_FREE_DEFAULT_ARRAY;
        self
    }
    pub fn default_float_array(&mut self, values: &[f32]) -> &mut Self {
        self.check_default_array_len(values.len());
        self.default_value = DefaultValue::FloatArray(values.to_vec());
        self.flag_internal |= PROP_INTERN_FREE_DEFAULT_ARRAY;
        self
    }
    fn check_default_array_len(&mut self, len: usize) {
        if len as i32 != self.tot_array_length {
            self.errors.push(format!(
                "default array length {len} does not match property length {}",
                self.tot_array_length));
        }
    }
    pub fn default_func(&mut self, func: &str) -> &mut Self {
        self.default_func = func.into(); self
    }

    // -- enum ------------------------------------------------------------------
    pub fn items(&mut self, items: &[EnumItem]) -> &mut Self {
        self.enum_items = items.to_vec();
        if self.flag & PROP_ENUM_FLAG != 0 {
            // Mask the default to bits present in the items.
            let mask: i32 = items.iter().fold(0, |acc, item| acc | item.value);
            if let DefaultValue::Int(v) = self.default_value {
                self.default_value = DefaultValue::Int(v & mask);
            }
        } else if let DefaultValue::Int(v) = self.default_value {
            if !items.iter().any(|item| item.value == v) {
                if let Some(first) = items.first() {
                    self.default_value = DefaultValue::Int(first.value);
                }
            }
        }
        self
    }
    pub fn items_func(&mut self, func: &str) -> &mut Self {
        self.funcs.push(func.into()); self
    }
    pub fn native_type(&mut self, native: &str) -> &mut Self {
        self.native_enum_type = native.into(); self
    }
    pub fn default_enum(&mut self, value: i32) -> &mut Self {
        self.default_value = DefaultValue::Int(value);
        if self.flag & PROP_ENUM_FLAG != 0 {
            let mask: i32 = self.enum_items.iter().fold(0, |acc, item| acc | item.value);
            if value & !mask != 0 {
                self.errors.push(format!("default includes unused bits ({})", value & !mask));
            }
        } else if !self.enum_items.is_empty()
            && !self.enum_items.iter().any(|item| !item.identifier.is_empty() && item.value == value)
        {
            self.default_value = DefaultValue::Int(self.enum_items[0].value);
            self.errors.push("default is not in items".into());
        }
        self
    }
    pub fn enum_no_translate(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_ENUM_NO_TRANSLATE, v)
    }
    pub fn enum_no_context(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_ENUM_NO_CONTEXT, v)
    }

    // -- string / pointer / collection -----------------------------------------
    pub fn maxlength(&mut self, maxlength: i32) -> &mut Self { self.maxlength = maxlength; self }
    pub fn buffer(&mut self, maxlength: i32) -> &mut Self { self.maxlength(maxlength) }
    pub fn allocated(&mut self) -> &mut Self { self.flag(PROP_DYNAMIC) }
    pub fn never_null(&mut self, v: bool) -> &mut Self { self.toggle(PROP_NEVER_NULL, v) }
    pub fn never_unlink(&mut self, v: bool) -> &mut Self { self.toggle(PROP_NEVER_UNLINK, v) }
    pub fn path_output(&mut self, v: bool) -> &mut Self { self.toggle(PROP_PATH_OUTPUT, v) }
    pub fn path_supports_blend_relative(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_PATH_SUPPORTS_BLEND_RELATIVE, v)
    }
    pub fn path_supports_templates(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_PATH_SUPPORTS_TEMPLATES, v)
    }
    pub fn no_ownership(&mut self, v: bool) -> &mut Self {
        self.toggle(PROP_PTR_NO_OWNERSHIP, v)
    }
    pub fn id_self_check(&mut self, v: bool) -> &mut Self { self.toggle(PROP_ID_SELF_CHECK, v) }
    pub fn id_refcount(&mut self, v: bool) -> &mut Self { self.toggle(PROP_ID_REFCOUNT, v) }
    pub fn rna_pointer(&mut self) -> &mut Self { self.parameter_flag(PARM_RNAPTR) }
    pub fn rna_pointer_ref(&mut self) -> &mut Self {
        self.clear_flag(PROP_THICK_WRAP);
        self.parameter_flag(PARM_RNAPTR)
    }
    pub fn struct_type(&mut self, type_name: &str) -> &mut Self {
        self.struct_type = type_name.into(); self
    }
    pub fn srna(&mut self, type_name: &str) -> &mut Self {
        self.collection_struct = type_name.into(); self
    }
    pub fn override_library_insertion(&mut self, v: bool) -> &mut Self {
        self.overridable_library(v)
    }

    // -- callbacks ---------------------------------------------------------------
    pub fn funcs(&mut self, funcs: &[&str]) -> &mut Self {
        self.funcs = funcs.iter().map(|f| f.to_string()).collect();
        self
    }
    pub fn update(&mut self, noteflag: i32, func: &str) -> &mut Self {
        self.update_noteflag = noteflag;
        self.update_func = func.into();
        self
    }
    pub fn editable_func(&mut self, func: &str) -> &mut Self {
        self.editable_func = func.into(); self
    }
    pub fn editable_item_func(&mut self, func: &str) -> &mut Self { self.editable_func(func) }
    pub fn search_func(&mut self, func: &str) -> &mut Self {
        self.funcs.push(func.into()); self
    }
    pub fn filepath_filter_func(&mut self, func: &str) -> &mut Self {
        self.funcs.push(func.into()); self
    }
    pub fn poll(&mut self, func: &str) -> &mut Self {
        self.funcs.push(func.into()); self
    }
    pub fn py_data(&mut self, data: &str) -> &mut Self {
        self.py_data = Some(data.into()); self
    }

    // -- SDNA mapping --------------------------------------------------------------
    pub fn sdna(&mut self, member: &str) -> &mut Self {
        self.sdna.member = member.into(); self
    }
    pub fn sdna_flag(&mut self, member: &str, flag_bit: i64) -> &mut Self {
        self.sdna.member = member.into();
        self.sdna.flag_bit = flag_bit;
        self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
        self.sdna.struct_name = struct_name.into();
        self.sdna.member = member.into();
        self
    }
    pub fn sdna_negative(&mut self, member: &str, flag_bit: i64) -> &mut Self {
        self.sdna_flag(member, flag_bit);
        self.sdna.negative = true;
        self
    }
    pub fn sdna_bitset(&mut self, member: &str) -> &mut Self {
        self.sdna.member = member.into();
        self.sdna.bitset = true;
        self
    }
    pub fn sdna_bitflag(&mut self, member: &str) -> &mut Self {
        self.flag(PROP_ENUM_FLAG);
        self.sdna.member = member.into();
        self
    }

    /// Release owned pointers (enum items, defaults, py data) in place.
    pub fn free_pointers(&mut self) {
        self.enum_items.clear();
        self.default_value = DefaultValue::Unset;
        self.py_data = None;
        self.deprecated = None;
        self.flag_internal &= !PROP_INTERN_FREE_DEFAULT_ARRAY;
    }
}

/// Size in bytes of a function parameter slot.
pub fn rna_parameter_size(parm: &Property) -> usize {
    if parm.flag & PROP_DYNAMIC != 0 {
        // ParameterDynAlloc: pointer + length + flag, modelled as 24.
        return 24;
    }
    let len = parm.tot_array_length;
    if len > 0 {
        return match parm.prop_type {
            PropertyType::Boolean => len as usize,
            PropertyType::Int | PropertyType::Float => 4 * len as usize,
            _ => 8,
        };
    }
    match parm.prop_type {
        PropertyType::Boolean => 1,
        PropertyType::Int | PropertyType::Enum | PropertyType::Float => 4,
        PropertyType::String => {
            if parm.flag & PROP_THICK_WRAP != 0 {
                parm.maxlength.max(0) as usize
            } else {
                8
            }
        }
        PropertyType::Pointer => {
            if parm.flag_parameter & PARM_RNAPTR != 0 && parm.flag & PROP_THICK_WRAP != 0 {
                24 // PointerRNA: owner, type, data
            } else {
                8
            }
        }
        PropertyType::Collection => 24, // CollectionVector stand-in
    }
}

/// Pad a parameter size up to pointer alignment.
pub fn rna_parameter_size_pad(size: usize) -> usize {
    let alignment = 8;
    (size + alignment - 1) & !(alignment - 1)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub identifier: String,
    pub description: String,
    pub call: String,
    pub flag: i32,
    pub parameters: Vec<Property>,
    /// Index of the strict-return parameter, if any.
    pub return_index: Option<usize>,
    pub errors: Vec<String>,
}

impl Function {
    pub fn new(identifier: &str, call: &str) -> Self {
        Self {
            identifier: identifier.into(),
            description: identifier.into(),
            call: call.into(),
            flag: 0,
            parameters: Vec::new(),
            return_index: None,
            errors: Vec::new(),
        }
    }
    pub fn description(&mut self, description: &str) -> &mut Self {
        self.description = description.into(); self
    }
    pub fn flag(&mut self, flag: i32) -> &mut Self {
        self.flag |= flag;
        if self.flag & FUNC_USE_SELF_TYPE != 0 && self.flag & FUNC_NO_SELF == 0 {
            self.errors.push("FUNC_USE_SELF_TYPE requires FUNC_NO_SELF".into());
        }
        if self.flag & FUNC_SELF_AS_RNA != 0 && self.flag & FUNC_NO_SELF != 0 {
            self.errors.push("FUNC_SELF_AS_RNA and FUNC_NO_SELF are mutually exclusive".into());
        }
        self
    }
    pub fn use_reports(&mut self) -> &mut Self { self.flag(FUNC_USE_REPORTS) }
    pub fn use_self_id(&mut self) -> &mut Self { self.flag(FUNC_USE_SELF_ID) }
    pub fn use_context(&mut self) -> &mut Self { self.flag(FUNC_USE_CONTEXT) }
    pub fn use_main(&mut self) -> &mut Self { self.flag(FUNC_USE_MAIN) }
    pub fn no_self(&mut self) -> &mut Self { self.flag(FUNC_NO_SELF) }
    pub fn use_self_type(&mut self) -> &mut Self { self.flag(FUNC_NO_SELF | FUNC_USE_SELF_TYPE) }
    pub fn self_as_rna(&mut self) -> &mut Self { self.flag(FUNC_SELF_AS_RNA) }
    pub fn registerable(&mut self) -> &mut Self { self.flag(FUNC_REGISTER) }
    pub fn registerable_optional(&mut self) -> &mut Self { self.flag(FUNC_REGISTER_OPTIONAL) }
    pub fn allow_write(&mut self) -> &mut Self { self.flag(FUNC_ALLOW_WRITE) }

    fn add_param(&mut self, identifier: &str, prop_type: PropertyType, subtype: i32) -> &mut Property {
        self.parameters.push(Property::new(identifier, prop_type, subtype, true));
        let index = self.parameters.len() - 1;
        &mut self.parameters[index]
    }
    pub fn add_bool(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Boolean, PROP_NONE)
    }
    pub fn add_int(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Int, PROP_NONE)
    }
    pub fn add_int_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_param(id, PropertyType::Int, subtype)
    }
    pub fn add_float(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Float, PROP_NONE)
    }
    pub fn add_string(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::String, PROP_NONE)
    }
    pub fn add_string_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_param(id, PropertyType::String, subtype)
    }
    pub fn add_enum(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Enum, PROP_NONE)
    }
    pub fn add_enum_flag(&mut self, id: &str) -> &mut Property {
        let prop = self.add_param(id, PropertyType::Enum, PROP_NONE);
        prop.flag(PROP_ENUM_FLAG);
        prop
    }
    pub fn add_pointer(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Pointer, PROP_NONE)
    }
    pub fn add_collection(&mut self, id: &str) -> &mut Property {
        self.add_param(id, PropertyType::Collection, PROP_NONE)
    }
    pub fn add_bool_array(&mut self, id: &str, length: i32) -> &mut Property {
        let prop = self.add_param(id, PropertyType::Boolean, PROP_NONE);
        prop.set_array_length(length);
        prop
    }
    pub fn add_int_array(&mut self, id: &str, lengths: &[i32]) -> &mut Property {
        let prop = self.add_param(id, PropertyType::Int, PROP_NONE);
        if lengths.len() == 1 { prop.set_array_length(lengths[0]); }
        else { prop.set_multi_array(lengths); }
        prop
    }
    pub fn add_float_array(&mut self, id: &str, lengths: &[i32]) -> &mut Property {
        let prop = self.add_param(id, PropertyType::Float, PROP_NONE);
        if lengths.len() == 1 { prop.set_array_length(lengths[0]); }
        else { prop.set_multi_array(lengths); }
        prop
    }
    /// Mark the most recently added parameter as the strict return.
    pub fn mark_return(&mut self) -> &mut Self {
        if let Some(prop) = self.parameters.last_mut() {
            prop.function_return();
            if prop.errors.is_empty() {
                self.return_index = Some(self.parameters.len() - 1);
            }
        }
        self
    }
    pub fn free_pointers(&mut self) {
        for parm in &mut self.parameters {
            parm.free_pointers();
        }
    }
    /// Total padded parameter-stack size.
    pub fn parameter_stack_size(&self) -> usize {
        self.parameters.iter().map(|p| rna_parameter_size_pad(rna_parameter_size(p))).sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructRna {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub translation_context: String,
    pub base: Option<String>,
    pub flag: i32,
    pub icon: i32,
    pub sdna: String,
    pub nested: String,
    pub refine_func: String,
    pub path_func: String,
    pub register_func: String,
    pub unregister_func: String,
    pub instance_func: String,
    pub idproperties_func: String,
    pub system_idproperties_func: String,
    pub name_property: Option<String>,
    pub iterator_property: Option<String>,
    pub prop_tag_defines: Vec<String>,
    pub properties: Vec<Property>,
    pub functions: Vec<Function>,
    /// System ID properties created on demand.
    pub system_properties: Option<BTreeMap<String, String>>,
    pub errors: Vec<String>,
}

impl StructRna {
    pub fn new(identifier: &str) -> Self {
        Self {
            identifier: identifier.into(),
            name: identifier.into(),
            description: String::new(),
            translation_context: "bpyrna".into(),
            base: None,
            flag: STRUCT_UNDO | STRUCT_PUBLIC_NAMESPACE,
            icon: 0,
            sdna: identifier.into(),
            nested: String::new(),
            refine_func: String::new(),
            path_func: String::new(),
            register_func: String::new(),
            unregister_func: String::new(),
            instance_func: String::new(),
            idproperties_func: String::new(),
            system_idproperties_func: String::new(),
            name_property: None,
            iterator_property: None,
            prop_tag_defines: Vec::new(),
            properties: Vec::new(),
            functions: Vec::new(),
            system_properties: None,
            errors: Vec::new(),
        }
    }

    // -- struct builder surface ---------------------------------------------
    pub fn label(&mut self, label: &str) -> &mut Self { self.name = label.into(); self }
    pub fn description(&mut self, description: &str) -> &mut Self {
        self.description = description.into(); self
    }
    pub fn icon(&mut self, icon: i32) -> &mut Self { self.icon = icon; self }
    pub fn translation_context(&mut self, context: &str) -> &mut Self {
        self.translation_context = context.into(); self
    }
    pub fn sdna(&mut self, struct_name: &str) -> &mut Self {
        self.sdna = struct_name.into(); self
    }
    pub fn sdna_from(&mut self, struct_name: &str, _prop_name: &str) -> &mut Self {
        self.sdna = struct_name.into(); self
    }
    pub fn nested(&mut self, struct_name: &str) -> &mut Self {
        self.nested = struct_name.into(); self
    }
    pub fn flag(&mut self, flag: i32) -> &mut Self { self.flag |= flag; self }
    pub fn clear_flag(&mut self, flag: i32) -> &mut Self { self.flag &= !flag; self }
    fn toggle_flag(&mut self, flag: i32, value: bool) -> &mut Self {
        if value { self.flag(flag) } else { self.clear_flag(flag) }
    }
    pub fn id(&mut self, v: bool) -> &mut Self { self.toggle_flag(STRUCT_ID, v) }
    pub fn id_refcount(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_ID_REFCOUNT, v)
    }
    pub fn undo(&mut self, v: bool) -> &mut Self { self.toggle_flag(STRUCT_UNDO, v) }
    pub fn no_idproperties(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_NO_IDPROPERTIES, v)
    }
    pub fn no_datablock_idproperties(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_NO_DATABLOCK_IDPROPERTIES, v)
    }
    pub fn no_dnastruct_idproperties(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_NO_DNASTRUCT_IDPROPERTIES, v)
    }
    pub fn contains_datablock_idproperties(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_CONTAINS_DATABLOCK_IDPROPERTIES, v)
    }
    pub fn contains_dnastruct_idproperties(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_CONTAINS_DNASTRUCT_IDPROPERTIES, v)
    }
    pub fn public_namespace_inherit(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_PUBLIC_NAMESPACE_INHERIT, v)
    }
    pub fn rna_definition(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_RNA_DEFINITION, v)
    }
    pub fn no_context_without_owner_id(&mut self, v: bool) -> &mut Self {
        self.toggle_flag(STRUCT_NO_CONTEXT_WITHOUT_OWNER_ID, v)
    }
    pub fn property_tags(&mut self, tags: &[&str]) -> &mut Self {
        self.prop_tag_defines = tags.iter().map(|t| t.to_string()).collect();
        self
    }
    pub fn refine_func(&mut self, func: &str) -> &mut Self {
        self.refine_func = func.into(); self
    }
    pub fn path_func(&mut self, func: &str) -> &mut Self { self.path_func = func.into(); self }
    pub fn idprops_func(&mut self, func: &str) -> &mut Self {
        self.idproperties_func = func.into(); self
    }
    pub fn system_idprops_func(&mut self, func: &str) -> &mut Self {
        self.system_idproperties_func = func.into(); self
    }
    pub fn register_funcs(&mut self, reg: &str, unreg: &str, instance: &str) -> &mut Self {
        self.register_func = reg.into();
        self.unregister_func = unreg.into();
        self.instance_func = instance.into();
        self
    }
    pub fn set_identifier(&mut self, identifier: &str) -> &mut Self {
        self.identifier = identifier.into(); self
    }

    /// System properties map, created on demand when `do_create`.
    pub fn system_properties_get(&mut self, do_create: bool)
        -> Option<&mut BTreeMap<String, String>>
    {
        if do_create && self.system_properties.is_none() {
            self.system_properties = Some(BTreeMap::new());
        }
        self.system_properties.as_mut()
    }

    // -- property definition ---------------------------------------------------
    fn add_property(&mut self, identifier: &str, prop_type: PropertyType, subtype: i32,
                    animate: bool, make_overridable: bool, scalar: bool) -> &mut Property {
        if let Err(error) = rna_validate_identifier(identifier, true) {
            self.errors.push(format!("property identifier \"{}.{identifier}\" - {error}",
                                     self.identifier));
        }
        if self.properties.iter().any(|p| p.identifier == identifier) {
            self.errors.push(format!("duplicate identifier \"{}.{identifier}\"", self.identifier));
        }
        let mut prop = Property::new(identifier, prop_type, subtype, animate);
        prop.sdna.scalar = scalar;
        if make_overridable {
            prop.flag_override |= PROPOVERRIDE_OVERRIDABLE_LIBRARY;
        }
        if self.flag & STRUCT_RNA_DEFINITION != 0 {
            prop.flag_internal |= PROP_INTERN_RNA_DEFINITION;
        }
        self.properties.push(prop);
        let index = self.properties.len() - 1;
        &mut self.properties[index]
    }
    pub fn add_bool(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Boolean, PROP_NONE, true, false, true)
    }
    pub fn add_bool_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_property(id, PropertyType::Boolean, subtype, true, false, true)
    }
    pub fn add_int(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Int, PROP_NONE, true, false, true)
    }
    pub fn add_int_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_property(id, PropertyType::Int, subtype, true, false, true)
    }
    pub fn add_float(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Float, PROP_NONE, true, false, true)
    }
    pub fn add_float_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_property(id, PropertyType::Float, subtype, true, false, true)
    }
    pub fn add_string(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::String, PROP_NONE, true, false, true)
    }
    pub fn add_string_subtype(&mut self, id: &str, subtype: i32) -> &mut Property {
        self.add_property(id, PropertyType::String, subtype, true, false, true)
    }
    pub fn add_enum(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Enum, PROP_NONE, true, false, true)
    }
    pub fn add_enum_flag(&mut self, id: &str) -> &mut Property {
        let prop = self.add_property(id, PropertyType::Enum, PROP_NONE, true, false, true);
        prop.flag(PROP_ENUM_FLAG);
        prop
    }
    pub fn add_pointer(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Pointer, PROP_NONE, true, false, true)
    }
    pub fn add_collection(&mut self, id: &str) -> &mut Property {
        self.add_property(id, PropertyType::Collection, PROP_NONE, true, false, true)
    }
    pub fn add_bool_array(&mut self, id: &str, length: i32) -> &mut Property {
        let prop = self.add_property(id, PropertyType::Boolean, PROP_NONE, true, false, false);
        prop.set_array_length(length);
        prop
    }
    pub fn add_int_array(&mut self, id: &str, lengths: &[i32]) -> &mut Property {
        let prop = self.add_property(id, PropertyType::Int, PROP_NONE, true, false, false);
        if lengths.len() == 1 { prop.set_array_length(lengths[0]); }
        else { prop.set_multi_array(lengths); }
        prop
    }
    pub fn add_float_array(&mut self, id: &str, lengths: &[i32]) -> &mut Property {
        let prop = self.add_property(id, PropertyType::Float, PROP_NONE, true, false, false);
        if lengths.len() == 1 { prop.set_array_length(lengths[0]); }
        else { prop.set_multi_array(lengths); }
        prop
    }
    pub fn find_property(&self, identifier: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn find_property_mut(&mut self, identifier: &str) -> Option<&mut Property> {
        self.properties.iter_mut().find(|p| p.identifier == identifier)
    }

    /// Add a function; a duplicate identifier is an error and returns None.
    pub fn add_function(&mut self, identifier: &str, call: &str) -> Option<&mut Function> {
        if let Err(error) = rna_validate_identifier(identifier, false) {
            self.errors.push(format!("function identifier \"{identifier}\" - {error}"));
        }
        if self.functions.iter().any(|f| f.identifier == identifier) {
            self.errors.push(format!("{}.{identifier} already defined.", self.identifier));
            return None;
        }
        self.functions.push(Function::new(identifier, call));
        let index = self.functions.len() - 1;
        Some(&mut self.functions[index])
    }

    /// Remove a runtime property by identifier: 1 removed, -1 present but
    /// not runtime, 0 absent.
    pub fn free_property_identifier(&mut self, identifier: &str) -> i32 {
        match self.properties.iter().position(|p| p.identifier == identifier) {
            None => 0,
            Some(index) => {
                if self.properties[index].flag_internal & PROP_INTERN_RUNTIME != 0 {
                    self.properties.remove(index);
                    1
                } else {
                    -1
                }
            }
        }
    }
    pub fn free_property_identifier_deferred_prepare(&self, identifier: &str)
        -> (i32, Option<String>)
    {
        match self.properties.iter().find(|p| p.identifier == identifier) {
            None => (0, None),
            Some(prop) => {
                if prop.flag_internal & PROP_INTERN_RUNTIME != 0 {
                    (1, Some(identifier.into()))
                } else {
                    (-1, None)
                }
            }
        }
    }
    pub fn free_property_identifier_deferred_finish(&mut self, handle: &str) -> i32 {
        self.free_property_identifier(handle)
    }

    pub fn free_pointers(&mut self) {
        for prop in &mut self.properties {
            prop.free_pointers();
        }
        for func in &mut self.functions {
            func.free_pointers();
        }
    }
    /// Deep copy with owned pointers duplicated (a plain clone here).
    pub fn duplicate_pointers(&self) -> StructRna {
        self.clone()
    }
}

/// Definition-pass state (the original's global DefRNA).
#[derive(Clone, Debug, PartialEq)]
pub struct DefState {
    pub verify_sdna: bool,
    pub make_overridable: bool,
    pub animate: bool,
    pub error: bool,
    pub fallback_noteflag: i32,
    pub fallback_update_func: String,
    pub dna_structs: Vec<ParsedStruct>,
}

impl Default for DefState {
    fn default() -> Self {
        Self {
            verify_sdna: true,
            make_overridable: false,
            animate: true,
            error: false,
            fallback_noteflag: 0,
            fallback_update_func: String::new(),
            dna_structs: Vec::new(),
        }
    }
}

/// The whole RNA registry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderRna {
    pub structs: Vec<StructRna>,
    pub runtime: bool,
    pub def: DefState,
    pub last_struct: Option<usize>,
}

impl BlenderRna {
    /// Non-runtime registry used by the definition pass.
    pub fn create() -> Self {
        Self::default()
    }
    pub fn create_runtime() -> Self {
        Self { runtime: true, ..Self::default() }
    }
    pub fn define_free(&mut self) {
        self.def.dna_structs.clear();
        self.def.error = false;
    }
    pub fn free(&mut self) {
        self.define_free();
        self.structs.clear();
        self.last_struct = None;
    }
    pub fn define_verify_sdna(&mut self, verify: bool) { self.def.verify_sdna = verify; }
    pub fn define_lib_overridable(&mut self, make_overridable: bool) {
        self.def.make_overridable = make_overridable;
    }
    pub fn define_animate_sdna(&mut self, animate: bool) { self.def.animate = animate; }
    pub fn define_fallback_property_update(&mut self, noteflag: i32, update_func: &str) {
        self.def.fallback_noteflag = noteflag;
        self.def.fallback_update_func = update_func.into();
    }

    pub fn find_struct(&self, identifier: &str) -> Option<usize> {
        self.structs.iter().position(|s| {
            s.flag & STRUCT_PUBLIC_NAMESPACE != 0 && s.identifier == identifier
        })
    }
    pub fn struct_by_name(&self, identifier: &str) -> Option<&StructRna> {
        self.find_struct(identifier).map(|i| &self.structs[i])
    }
    /// Is `identifier` the named struct or derived from it?
    pub fn struct_is_a(&self, identifier: &str, base: &str) -> bool {
        let mut current = Some(identifier.to_string());
        while let Some(name) = current {
            if name == base {
                return true;
            }
            current = self.struct_by_name(&name).and_then(|s| s.base.clone());
        }
        false
    }

    /// Define a struct, optionally deriving from an existing one. Derived
    /// structs inherit flags/callbacks; fresh structs gain the builtin
    /// `rna_properties` collection and `rna_type` pointer.
    pub fn add_struct(&mut self, identifier: &str, from: Option<&str>) -> usize {
        if let Err(error) = rna_validate_identifier(identifier, false) {
            self.def.error = true;
            let _ = error;
        }
        let base_index = from.and_then(|name| {
            let found = self.find_struct(name);
            if found.is_none() {
                self.def.error = true;
            }
            found
        });
        let mut srna = StructRna::new(identifier);
        if let Some(base) = base_index.map(|i| self.structs[i].clone()) {
            srna.flag = base.flag;
            srna.icon = base.icon;
            srna.nested = base.nested.clone();
            srna.refine_func = base.refine_func.clone();
            srna.path_func = base.path_func.clone();
            srna.register_func = base.register_func.clone();
            srna.unregister_func = base.unregister_func.clone();
            srna.instance_func = base.instance_func.clone();
            srna.idproperties_func = base.idproperties_func.clone();
            srna.system_idproperties_func = base.system_idproperties_func.clone();
            srna.prop_tag_defines = base.prop_tag_defines.clone();
            srna.name_property = base.name_property.clone();
            srna.iterator_property = base.iterator_property.clone();
            srna.base = Some(base.identifier.clone());
            if self.runtime {
                if base.flag & STRUCT_PUBLIC_NAMESPACE_INHERIT != 0 {
                    srna.flag |= STRUCT_PUBLIC_NAMESPACE | STRUCT_PUBLIC_NAMESPACE_INHERIT;
                } else {
                    srna.flag &= !(STRUCT_PUBLIC_NAMESPACE | STRUCT_PUBLIC_NAMESPACE_INHERIT);
                }
            }
        } else {
            // Builtin properties of a root struct.
            let prop = srna.add_collection("rna_properties");
            prop.flag_internal |= PROP_INTERN_BUILTIN;
            prop.label("Properties");
            prop.description("RNA property collection");
            prop.struct_type("Property");
            prop.funcs(&[
                "rna_builtin_properties_begin",
                "rna_builtin_properties_next",
                "rna_iterator_listbase_end",
                "rna_builtin_properties_get",
            ]);
            let prop = srna.add_pointer("rna_type");
            prop.hidden(true);
            prop.never_null(true);
            prop.flag_internal |= PROP_INTERN_RNA_DEFINITION;
            prop.label("RNA");
            prop.description("RNA type definition");
            prop.struct_type("Struct");
            prop.funcs(&["rna_builtin_type_get"]);
        }
        if self.runtime {
            srna.flag |= STRUCT_RUNTIME;
        }
        self.structs.push(srna);
        let index = self.structs.len() - 1;
        self.last_struct = Some(index);
        index
    }

    /// Free one struct: runtime properties are removed, pointers released,
    /// and a runtime struct leaves the registry.
    pub fn struct_free(&mut self, index: usize) {
        if index >= self.structs.len() {
            return;
        }
        let is_runtime = self.structs[index].flag & STRUCT_RUNTIME != 0;
        {
            let srna = &mut self.structs[index];
            srna.properties.retain(|prop| prop.flag_internal & PROP_INTERN_RUNTIME == 0);
            for func in &mut srna.functions {
                func.parameters.retain(|p| p.flag_internal & PROP_INTERN_RUNTIME == 0);
            }
            srna.free_pointers();
        }
        if is_runtime {
            self.structs.remove(index);
            self.last_struct = None;
        }
    }

    /// Add a runtime property to a struct (Python-defined property path).
    pub fn add_runtime_property(&mut self, struct_index: usize, identifier: &str,
                                prop_type: PropertyType) -> Option<&mut Property> {
        let srna = self.structs.get_mut(struct_index)?;
        let prop = srna.add_property(identifier, prop_type, PROP_NONE, true, false, true);
        prop.flag |= PROP_IDPROPERTY;
        prop.flag_internal |= PROP_INTERN_RUNTIME;
        Some(prop)
    }
}

/// Assign identifiers to a static struct in the order makesrna wrote
/// them: struct, its properties, then per function its parameters and
/// the function itself. Returns how many were consumed.
pub fn rna_static_struct_init(srna: &mut StructRna, identifiers: &[&str]) -> usize {
    let mut iter = identifiers.iter();
    let mut consumed = 0;
    if let Some(id) = iter.next() {
        srna.identifier = id.to_string();
        consumed += 1;
    }
    for prop in &mut srna.properties {
        if let Some(id) = iter.next() {
            prop.identifier = id.to_string();
            consumed += 1;
        }
    }
    for func in &mut srna.functions {
        for parm in &mut func.parameters {
            if let Some(id) = iter.next() {
                parm.identifier = id.to_string();
                consumed += 1;
            }
        }
        if let Some(id) = iter.next() {
            func.identifier = id.to_string();
            consumed += 1;
        }
    }
    consumed
}

// -- DNA lookup ---------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedMember {
    pub type_name: String,
    /// Raw member name as in DNA, e.g. `*next`, `name[64]`, `loc[3]`.
    pub member_name: String,
}

impl ParsedMember {
    pub fn new(type_name: &str, member_name: &str) -> Self {
        Self { type_name: type_name.into(), member_name: member_name.into() }
    }
    /// Identifier part of the member name, without pointers/array suffix.
    pub fn identifier(&self) -> &str {
        let name = self.member_name.trim_start_matches('*');
        match name.find('[') {
            Some(end) => &name[..end],
            None => name,
        }
    }
    pub fn pointer_level(&self) -> i32 {
        self.member_name.bytes().take_while(|&c| c == b'*').count() as i32
    }
    /// Total array element count, 0 for a scalar member.
    pub fn array_num(&self) -> i32 {
        let mut total = 0;
        let mut rest = self.member_name.as_str();
        while let Some(open) = rest.find('[') {
            let Some(close) = rest[open..].find(']') else { break };
            let inside = &rest[open + 1..open + close];
            if let Ok(n) = inside.parse::<i32>() {
                total = if total == 0 { n } else { total * n };
            }
            rest = &rest[open + close + 1..];
        }
        total
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedStruct {
    pub type_name: String,
    pub members: Vec<ParsedMember>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DnaMemberInfo {
    pub dna_type: String,
    pub dna_array_length: i32,
    pub dna_pointer_level: i32,
}

pub fn find_parsed_struct_index(dna_structs: &[ParsedStruct], struct_name: &str) -> Option<usize> {
    dna_structs.iter().position(|s| s.type_name == struct_name)
}

/// Find a DNA member by path, recursing through `.` and `->`. A trailing
/// `[` matches the member itself with array length reported as 0, as in
/// the original. Nested misses still report success so runtime structs
/// outside DNA can be referenced.
pub fn find_sdna_member(dna_structs: &[ParsedStruct], struct_name: &str, path: &str)
    -> Option<DnaMemberInfo>
{
    let index = find_parsed_struct_index(dna_structs, struct_name)?;
    let parsed = &dna_structs[index];
    for member in &parsed.members {
        let name = member.identifier();
        let Some(remainder) = path.strip_prefix(name) else { continue };
        if remainder.is_empty() || remainder.starts_with('[') {
            return Some(DnaMemberInfo {
                dna_type: member.type_name.clone(),
                dna_array_length: if remainder.is_empty() { member.array_num() } else { 0 },
                dna_pointer_level: member.pointer_level(),
            });
        }
        let nested = if let Some(rest) = remainder.strip_prefix('.') {
            Some(rest)
        } else if let Some(rest) = remainder.strip_prefix("->") {
            Some(rest)
        } else {
            None
        };
        if let Some(rest) = nested {
            return Some(
                find_sdna_member(dna_structs, &member.type_name, rest)
                    .unwrap_or_default(),
            );
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DnaTypeInfo {
    pub size: usize,
    pub is_integer: bool,
    pub value_min: i64,
    pub value_max: i64,
}

/// Size and integer range of a primitive DNA type; size 0 when unknown.
pub fn dna_type_primitive_info(dna_type: &str) -> DnaTypeInfo {
    let (size, is_integer, value_min, value_max) = match dna_type {
        "char" => (1, true, i8::MIN as i64, i8::MAX as i64),
        "uchar" => (1, true, 0, u8::MAX as i64),
        "int8_t" => (1, true, i8::MIN as i64, i8::MAX as i64),
        "uint8_t" => (1, true, 0, u8::MAX as i64),
        "short" => (2, true, i16::MIN as i64, i16::MAX as i64),
        "ushort" => (2, true, 0, u16::MAX as i64),
        "int" => (4, true, i32::MIN as i64, i32::MAX as i64),
        "float" => (4, false, 0, 0),
        "int64_t" => (8, false, 0, 0),
        "uint64_t" => (8, false, 0, 0),
        "double" => (8, false, 0, 0),
        _ => return DnaTypeInfo::default(),
    };
    DnaTypeInfo { size, is_integer, value_min, value_max }
}

/// Debug helper: one-line description of a property's DNA mapping.
pub fn print_default_info(prop: &Property) -> String {
    format!(
        "dna_type={}, dna_struct={}, dna_name={}, id={}",
        prop.sdna.dna_type, prop.sdna.struct_name, prop.sdna.member, prop.identifier
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_validation_and_sanitize() {
        assert!(rna_validate_identifier("location", true).is_ok());
        assert!(rna_validate_identifier("Location", true).is_err());
        assert!(rna_validate_identifier("Location", false).is_ok());
        assert!(rna_validate_identifier("class", false).is_err());
        assert!(rna_validate_identifier("get", true).is_err());
        assert!(rna_validate_identifier("get", false).is_ok());
        assert!(rna_validate_identifier("9lives", false).is_err());
        assert!(rna_validate_identifier("has space", false).is_err());

        let mut name = "9 Bad-Name".to_string();
        rna_identifier_sanitize(&mut name, true);
        // Upstream RNA_identifier_sanitize rewrites in place, one
        // character at a time ('9' and ' ' each become '_'), so the
        // length is preserved: "__bad_name", not "_bad_name".
        assert_eq!(name, "__bad_name");
        let mut keyword = "class".to_string();
        rna_identifier_sanitize(&mut keyword, false);
        assert_eq!(keyword, "clas_");
    }

    #[test]
    fn struct_and_property_definition() {
        let mut brna = BlenderRna::create();
        let id = brna.add_struct("ID", None);
        brna.structs[id].flag(STRUCT_ID);
        let object = brna.add_struct("Object", Some("ID"));
        assert!(brna.struct_is_a("Object", "ID"));
        // Root struct gained builtin properties; derived did not.
        assert!(brna.structs[id].find_property("rna_type").is_some());
        assert!(brna.structs[object].find_property("rna_type").is_none());

        let srna = &mut brna.structs[object];
        let prop = srna.add_float_array("location", &[3]);
        prop.label("Location").subtype(PROP_TRANSLATION);
        assert_eq!(prop.tot_array_length, 3);
        assert_eq!(prop.flag & PROP_EDITABLE, PROP_EDITABLE);
        let factor = srna.add_float_subtype("influence", PROP_FACTOR);
        assert_eq!((factor.hard_min, factor.hard_max), (0.0, 1.0));
        srna.add_float("influence"); // duplicate
        assert!(srna.errors.iter().any(|e| e.contains("duplicate")));
    }

    #[test]
    fn enum_defaults_and_flags() {
        let mut srna = StructRna::new("Thing");
        let prop = srna.add_enum("mode");
        prop.items(&[
            EnumItem::new(0, "A", 0, "A", ""),
            EnumItem::new(1, "B", 0, "B", ""),
        ]);
        prop.default_enum(7);
        assert_eq!(prop.default_value, DefaultValue::Int(0));
        assert!(prop.errors.iter().any(|e| e.contains("default is not in items")));

        let flags = srna.add_enum_flag("flags");
        flags.items(&[
            EnumItem::new(1, "X", 0, "X", ""),
            EnumItem::new(2, "Y", 0, "Y", ""),
        ]);
        flags.default_enum(1 | 4);
        assert!(flags.errors.iter().any(|e| e.contains("unused bits")));

        let mut items = Vec::new();
        rna_enum_items_add_value(&mut items, &flags.enum_items, 2);
        rna_enum_item_add_separator(&mut items);
        assert_eq!(items.len(), 2);
        assert!(items[1].is_separator());
    }

    #[test]
    fn function_parameters_and_sizes() {
        let mut srna = StructRna::new("Thing");
        let func = srna.add_function("bake", "rna_bake").unwrap();
        func.use_reports();
        func.add_int("start").required();
        func.add_float("step").default_float(1.0);
        func.add_string("name").maxlength(64);
        assert_eq!(rna_parameter_size(&func.parameters[0]), 4);
        assert_eq!(rna_parameter_size_pad(4), 8);
        assert_eq!(func.parameter_stack_size(), 8 + 8 + 8);
        assert!(srna.add_function("bake", "again").is_none());
    }

    #[test]
    fn dna_member_lookup() {
        let dna = vec![
            ParsedStruct {
                type_name: "Object".into(),
                members: vec![
                    ParsedMember::new("float", "loc[3]"),
                    ParsedMember::new("ID", "id"),
                    ParsedMember::new("Object", "*parent"),
                ],
            },
            ParsedStruct {
                type_name: "ID".into(),
                members: vec![ParsedMember::new("char", "name[66]")],
            },
        ];
        let loc = find_sdna_member(&dna, "Object", "loc").unwrap();
        assert_eq!(loc.dna_array_length, 3);
        let name = find_sdna_member(&dna, "Object", "id.name").unwrap();
        assert_eq!(name.dna_type, "char");
        assert_eq!(name.dna_array_length, 66);
        assert!(find_sdna_member(&dna, "Object", "missing").is_none());
        assert_eq!(dna_type_primitive_info("ushort").value_max, 65535);
        assert_eq!(dna_type_primitive_info("Object").size, 0);
    }

    #[test]
    fn runtime_property_removal() {
        let mut brna = BlenderRna::create_runtime();
        let index = brna.add_struct("Runtime", None);
        brna.add_runtime_property(index, "custom", PropertyType::Float);
        let srna = &mut brna.structs[index];
        assert_eq!(srna.free_property_identifier("rna_type"), -1);
        assert_eq!(srna.free_property_identifier("nope"), 0);
        let (code, handle) = srna.free_property_identifier_deferred_prepare("custom");
        assert_eq!(code, 1);
        assert_eq!(srna.free_property_identifier_deferred_finish(&handle.unwrap()), 1);
        assert!(srna.find_property("custom").is_none());
        assert_eq!(rna_property_typename(Some(PropertyType::Enum)), "PROP_ENUM");
        assert_eq!(rna_property_typename(None), "PROP_UNKNOWN");
    }
}
