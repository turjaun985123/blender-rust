// Rust port of Blender's RNA runtime access layer.
//
// Upstream `rna_access.cc` is the generic engine behind every RNA
// property: pointer creation/refinement, struct/property lookup,
// typed get/set with clamping and defaults, enum resolution,
// collections and iterators, ID-property backing, function parameter
// lists, stringification and reset-to-default. This port implements
// that engine over a local registry + value-store model (no SDNA
// offsets): properties carry their metadata and defaults, instances
// hold typed values, and every accessor family from upstream has a
// counterpart with the same observable behaviour on that model.
// Kernel-coupled effects are named in [`STATUS`].

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_access.cc";
pub const ORIGINAL_LINES: u32 = 8175;
pub const STATUS: &str = "written-partial: generic RNA access engine ported over a local registry/value model (pointer creation and ancestors, struct/property/function lookup, typed get/set/array/index with clamping and defaults, enum lookup/bitflags/step, collections and iterators, ID-property get/set/is-set/unset, parameter lists and function dispatch, stringification, reset/assign-default, raw type/size table); omitted live-kernel effects: SDNA offset reads/writes and generated accessors, dynamic IDProperty-to-RNA property synthesis with UI data, depsgraph update tagging and notifiers, context-dependent enum item callbacks, translation/gettext, Python type registration and bpy exit hooks, pointer poll/self-check against real IDs, collection add/remove/move against DNA listbases, raw DNA byte-array access, system-property sync against blendfile data, and RNA path resolution beyond dotted/indexed local paths";

// ---------------------------------------------------------------------------
// Constants (RNA_types.hh).
// ---------------------------------------------------------------------------

pub const PROP_BOOLEAN: i32 = 0;
pub const PROP_INT: i32 = 1;
pub const PROP_FLOAT: i32 = 2;
pub const PROP_STRING: i32 = 3;
pub const PROP_ENUM: i32 = 4;
pub const PROP_POINTER: i32 = 5;
pub const PROP_COLLECTION: i32 = 6;

pub const PROP_UNIT_NONE: i32 = 0;
pub const PROP_UNIT_LENGTH: i32 = 1 << 16;
pub const PROP_UNIT_AREA: i32 = 2 << 16;
pub const PROP_UNIT_VOLUME: i32 = 3 << 16;
pub const PROP_UNIT_MASS: i32 = 4 << 16;
pub const PROP_UNIT_ROTATION: i32 = 5 << 16;
pub const PROP_UNIT_TIME: i32 = 6 << 16;
pub const PROP_UNIT_TIME_ABSOLUTE: i32 = 7 << 16;
pub const PROP_UNIT_VELOCITY: i32 = 8 << 16;
pub const PROP_UNIT_ACCELERATION: i32 = 9 << 16;
pub const PROP_UNIT_CAMERA: i32 = 10 << 16;
pub const PROP_UNIT_POWER: i32 = 11 << 16;
pub const PROP_UNIT_TEMPERATURE: i32 = 12 << 16;
pub const PROP_UNIT_WAVELENGTH: i32 = 13 << 16;
pub const PROP_UNIT_COLOR_TEMPERATURE: i32 = 14 << 16;
pub const PROP_UNIT_FREQUENCY: i32 = 15 << 16;
pub const PROP_UNIT_WAVELENGTH_UM: i32 = 16 << 16;
pub const PROP_UNIT_AUDIO_LEVEL: i32 = 17 << 16;

pub const fn rna_subtype_unit(subtype: i32) -> i32 {
    subtype & 0x00ff_0000
}
pub const fn rna_subtype_value(subtype: i32) -> i32 {
    subtype & !0x00ff_0000
}

pub const PROP_NONE: i32 = 0;
pub const PROP_FILEPATH: i32 = 1;
pub const PROP_DIRPATH: i32 = 2;
pub const PROP_FILENAME: i32 = 3;
pub const PROP_BYTESTRING: i32 = 4;
pub const PROP_PASSWORD: i32 = 6;
pub const PROP_PIXEL: i32 = 12;
pub const PROP_UNSIGNED: i32 = 13;
pub const PROP_PERCENTAGE: i32 = 14;
pub const PROP_FACTOR: i32 = 15;
pub const PROP_ANGLE: i32 = 16 | PROP_UNIT_ROTATION;
pub const PROP_TIME: i32 = 17 | PROP_UNIT_TIME;
pub const PROP_TIME_ABSOLUTE: i32 = 17 | PROP_UNIT_TIME_ABSOLUTE;
pub const PROP_DISTANCE: i32 = 18 | PROP_UNIT_LENGTH;
pub const PROP_DISTANCE_CAMERA: i32 = 19 | PROP_UNIT_CAMERA;
pub const PROP_COLOR: i32 = 20;
pub const PROP_TRANSLATION: i32 = 21 | PROP_UNIT_LENGTH;
pub const PROP_DIRECTION: i32 = 22;
pub const PROP_VELOCITY: i32 = 23 | PROP_UNIT_VELOCITY;
pub const PROP_ACCELERATION: i32 = 24 | PROP_UNIT_ACCELERATION;
pub const PROP_MATRIX: i32 = 25;
pub const PROP_EULER: i32 = 26 | PROP_UNIT_ROTATION;
pub const PROP_QUATERNION: i32 = 27;
pub const PROP_AXISANGLE: i32 = 28;
pub const PROP_XYZ: i32 = 29;
pub const PROP_XYZ_LENGTH: i32 = 29 | PROP_UNIT_LENGTH;
pub const PROP_COLOR_GAMMA: i32 = 30;
pub const PROP_COORDS: i32 = 31;
pub const PROP_LAYER: i32 = 40;
pub const PROP_LAYER_MEMBER: i32 = 41;
pub const PROP_POWER: i32 = 42 | PROP_UNIT_POWER;
pub const PROP_TEMPERATURE: i32 = 43 | PROP_UNIT_TEMPERATURE;
pub const PROP_WAVELENGTH: i32 = 44 | PROP_UNIT_WAVELENGTH;
pub const PROP_COLOR_TEMPERATURE: i32 = 45 | PROP_UNIT_COLOR_TEMPERATURE;
pub const PROP_FREQUENCY: i32 = 46 | PROP_UNIT_FREQUENCY;
pub const PROP_PIXEL_DIAMETER: i32 = 47;
pub const PROP_DISTANCE_DIAMETER: i32 = 48 | PROP_UNIT_LENGTH;
pub const PROP_MASS: i32 = 49 | PROP_UNIT_MASS;
pub const PROP_WAVELENGTH_UM: i32 = 50 | PROP_UNIT_WAVELENGTH_UM;

pub const PROP_SCALE_LINEAR: i32 = 0;
pub const PROP_SCALE_LOG: i32 = 1;
pub const PROP_SCALE_CUBIC: i32 = 2;

// Property flags (subset with exact upstream bit positions).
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
pub const PROP_CONTEXT_PROPERTY_UPDATE: u32 = PROP_CONTEXT_UPDATE | (1 << 27);
pub const PROP_SKIP_SAVE: u32 = 1 << 28;
pub const PROP_ENUM_NO_TRANSLATE: u32 = 1 << 29;
pub const PROP_NO_DEG_UPDATE: u32 = 1 << 30;
pub const PROP_TEXTEDIT_UPDATE: u32 = 1u32 << 31;

// Function / parameter flags.
pub const FUNC_NO_SELF: u32 = 1 << 0;
pub const FUNC_USE_SELF_TYPE: u32 = 1 << 1;
pub const FUNC_USE_MAIN: u32 = 1 << 2;
pub const FUNC_USE_CONTEXT: u32 = 1 << 3;
pub const FUNC_USE_REPORTS: u32 = 1 << 4;
pub const FUNC_REGISTER: u32 = 1 << 5;
pub const FUNC_REGISTER_OPTIONAL: u32 = FUNC_REGISTER | (1 << 6);
pub const FUNC_BUILTIN: u32 = 1 << 7;
pub const FUNC_EXPORT: u32 = 1 << 8;
pub const FUNC_RUNTIME: u32 = 1 << 9;
pub const FUNC_FREE_POINTERS: u32 = 1 << 10;
pub const FUNC_USE_SELF_ID: u32 = 1 << 11;
pub const FUNC_ALLOW_WRITE: u32 = 1 << 12;
pub const FUNC_SELF_AS_RNA: u32 = 1 << 13;

pub const PARM_REQUIRED: u32 = 1 << 0;
pub const PARM_OUTPUT: u32 = 1 << 1;
pub const PARM_RNAPTR: u32 = 1 << 2;
pub const PARM_PYFUNC_REGISTER_OPTIONAL: u32 = 1 << 3;

// Struct flags (RNA_types.hh StructFlag, commonly tested bits).
pub const STRUCT_ID: u32 = 1 << 0;
pub const STRUCT_ID_REFCOUNT: u32 = 1 << 1;
pub const STRUCT_UNDO: u32 = 1 << 2;
pub const STRUCT_RUNTIME: u32 = 1 << 3;
pub const STRUCT_PUBLIC_NAMESPACE: u32 = 1 << 10;

// IDProperty types/flags (DNA_ID_enums.h).
pub const IDP_STRING: i32 = 0;
pub const IDP_INT: i32 = 1;
pub const IDP_FLOAT: i32 = 2;
pub const IDP_ARRAY: i32 = 5;
pub const IDP_GROUP: i32 = 6;
pub const IDP_ID: i32 = 7;
pub const IDP_DOUBLE: i32 = 8;
pub const IDP_IDPARRAY: i32 = 9;
pub const IDP_BOOLEAN: i32 = 10;
pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i32 = 1 << 0;
pub const IDP_FLAG_STATIC_TYPE: i32 = 1 << 4;
pub const IDP_FLAG_GHOST: i32 = 1 << 7;

pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;
pub const RNA_ENUM_BITFLAG_SIZE: usize = 32;

// ---------------------------------------------------------------------------
// Core model types.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: String,
    pub description: String,
}

impl EnumItem {
    pub fn new(value: i32, identifier: &str, name: &str, description: &str) -> Self {
        EnumItem {
            value,
            identifier: identifier.to_string(),
            icon: 0,
            name: name.to_string(),
            description: description.to_string(),
        }
    }
    /// Separator items have an empty identifier.
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    BoolArray(Vec<bool>),
    Int(i32),
    IntArray(Vec<i32>),
    Float(f32),
    FloatArray(Vec<f32>),
    Str(String),
    Enum(i32),
    Pointer(Option<Box<PointerRna>>),
    Collection(Vec<PointerRna>),
}

impl Value {
    pub fn type_code(&self) -> i32 {
        match self {
            Value::Bool(_) | Value::BoolArray(_) => PROP_BOOLEAN,
            Value::Int(_) | Value::IntArray(_) => PROP_INT,
            Value::Float(_) | Value::FloatArray(_) => PROP_FLOAT,
            Value::Str(_) => PROP_STRING,
            Value::Enum(_) => PROP_ENUM,
            Value::Pointer(_) => PROP_POINTER,
            Value::Collection(_) => PROP_COLLECTION,
        }
    }
    pub fn is_array(&self) -> bool {
        matches!(self, Value::BoolArray(_) | Value::IntArray(_) | Value::FloatArray(_))
    }
    pub fn array_len(&self) -> usize {
        match self {
            Value::BoolArray(v) => v.len(),
            Value::IntArray(v) => v.len(),
            Value::FloatArray(v) => v.len(),
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropValue {
    Str(String),
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    Group(Vec<IdProperty>),
    Id(Option<String>),
}

impl IdPropValue {
    pub fn type_code(&self) -> i32 {
        match self {
            IdPropValue::Str(_) => IDP_STRING,
            IdPropValue::Int(_) => IDP_INT,
            IdPropValue::Float(_) => IDP_FLOAT,
            IdPropValue::Double(_) => IDP_DOUBLE,
            IdPropValue::Bool(_) => IDP_BOOLEAN,
            IdPropValue::Group(_) => IDP_GROUP,
            IdPropValue::Id(_) => IDP_ID,
            _ => IDP_ARRAY,
        }
    }
    pub fn to_value(&self) -> Value {
        match self {
            IdPropValue::Str(s) => Value::Str(s.clone()),
            IdPropValue::Int(i) => Value::Int(*i),
            IdPropValue::Float(f) => Value::Float(*f),
            IdPropValue::Double(d) => Value::Float(*d as f32),
            IdPropValue::Bool(b) => Value::Bool(*b),
            IdPropValue::IntArray(v) => Value::IntArray(v.clone()),
            IdPropValue::FloatArray(v) => Value::FloatArray(v.clone()),
            IdPropValue::DoubleArray(v) => Value::FloatArray(v.iter().map(|d| *d as f32).collect()),
            IdPropValue::BoolArray(v) => Value::BoolArray(v.clone()),
            IdPropValue::Group(_) => Value::Pointer(None),
            IdPropValue::Id(_) => Value::Pointer(None),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropValue,
    pub flag: i32,
    pub subtype: i32,
}

impl IdProperty {
    pub fn new(name: &str, value: IdPropValue) -> Self {
        IdProperty { name: name.to_string(), value, flag: 0, subtype: 0 }
    }
    /// `rna_idproperty_touch`: clear the ghost flag so it reads as set.
    pub fn touch(&mut self) {
        self.flag &= !IDP_FLAG_GHOST;
    }
    pub fn is_ghost(&self) -> bool {
        self.flag & IDP_FLAG_GHOST != 0
    }
}

pub type IdPropertyGroup = Vec<IdProperty>;

pub fn idprop_find<'a>(group: &'a [IdProperty], name: &str) -> Option<&'a IdProperty> {
    group.iter().find(|p| p.name == name)
}
pub fn idprop_find_mut<'a>(group: &'a mut [IdProperty], name: &str) -> Option<&'a mut IdProperty> {
    group.iter_mut().find(|p| p.name == name)
}

/// Instance payload behind a [`PointerRna`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Instance {
    pub values: BTreeMap<String, Value>,
    pub idprops: Option<IdPropertyGroup>,
    pub system_idprops: Option<IdPropertyGroup>,
    /// Display name used by struct-name / as-string helpers.
    pub name: String,
    /// Owner editability inputs (linked / in-main / runtime).
    pub is_linked: bool,
    pub in_bmain: bool,
    pub is_runtime: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ancestor {
    pub type_name: String,
    pub owner_id: Option<String>,
}

/// `PointerRNA`: owner ID name, struct type, data, ancestor chain.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerRna {
    pub owner_id: Option<String>,
    pub type_name: String,
    pub instance: Option<Box<Instance>>,
    pub ancestors: Vec<Ancestor>,
}

impl PointerRna {
    pub fn null() -> Self {
        PointerRna { owner_id: None, type_name: String::new(), instance: None, ancestors: Vec::new() }
    }
    pub fn is_null(&self) -> bool {
        self.instance.is_none()
    }
    pub fn has_type(&self) -> bool {
        !self.type_name.is_empty()
    }
    pub fn data(&self) -> Option<&Instance> {
        self.instance.as_deref()
    }
    pub fn data_mut(&mut self) -> Option<&mut Instance> {
        self.instance.as_deref_mut()
    }
}

#[derive(Clone, Debug)]
pub struct PropertyDef {
    pub identifier: String,
    pub type_code: i32,
    pub subtype: i32,
    pub label: String,
    pub description: String,
    pub translation_context: String,
    pub icon: i32,
    pub flag: u32,
    pub tags: i32,
    pub array_len: i32, // 0 scalar, >0 fixed, -1 dynamic
    pub array_dimensions: [i32; RNA_MAX_ARRAY_DIMENSION],
    pub hard_min_int: i32,
    pub hard_max_int: i32,
    pub soft_min_int: i32,
    pub soft_max_int: i32,
    pub hard_min_float: f32,
    pub hard_max_float: f32,
    pub soft_min_float: f32,
    pub soft_max_float: f32,
    pub step_int: i32,
    pub step_float: f32,
    pub precision: i32,
    pub string_maxlength: i32,
    pub pointer_type: String,
    pub enum_items: Vec<EnumItem>,
    pub default_value: Option<Value>,
    pub parm_flag: u32,
    pub deprecated: bool,
    pub builtin: bool,
    pub update_tag: i32,
}

impl PropertyDef {
    pub fn new(identifier: &str, type_code: i32) -> Self {
        // Defaults mirror makesrna: editable+animatable except pointer
        // and collection properties.
        let mut flag = PROP_EDITABLE | PROP_ANIMATABLE;
        if type_code == PROP_POINTER || type_code == PROP_COLLECTION {
            flag = 0;
        }
        PropertyDef {
            identifier: identifier.to_string(),
            type_code,
            subtype: PROP_NONE,
            label: String::new(),
            description: String::new(),
            translation_context: String::new(),
            icon: 0,
            flag,
            tags: 0,
            array_len: 0,
            array_dimensions: [0; RNA_MAX_ARRAY_DIMENSION],
            hard_min_int: i32::MIN,
            hard_max_int: i32::MAX,
            soft_min_int: i32::MIN,
            soft_max_int: i32::MAX,
            hard_min_float: -f32::MAX,
            hard_max_float: f32::MAX,
            soft_min_float: -f32::MAX,
            soft_max_float: f32::MAX,
            step_int: 1,
            step_float: 1.0,
            precision: 3,
            string_maxlength: 0,
            pointer_type: String::new(),
            enum_items: Vec::new(),
            default_value: None,
            parm_flag: 0,
            deprecated: false,
            builtin: false,
            update_tag: 0,
        }
    }
    pub fn is_array(&self) -> bool {
        self.array_len != 0
    }
    pub fn ui_name(&self) -> &str {
        if self.label.is_empty() { &self.identifier } else { &self.label }
    }
}

pub type FunctionHandler = fn(&mut PointerRna, &mut ParameterList) -> i32;

#[derive(Clone)]
pub struct FunctionDef {
    pub identifier: String,
    pub description: String,
    pub flag: u32,
    pub params: Vec<PropertyDef>,
    pub handler: Option<FunctionHandler>,
}

impl FunctionDef {
    pub fn new(identifier: &str) -> Self {
        FunctionDef {
            identifier: identifier.to_string(),
            description: String::new(),
            flag: 0,
            params: Vec::new(),
            handler: None,
        }
    }
    pub fn is_defined(&self) -> bool {
        self.handler.is_some() || self.flag & FUNC_RUNTIME != 0
    }
}

#[derive(Clone)]
pub struct StructDef {
    pub identifier: String,
    pub base: Option<String>,
    pub label: String,
    pub description: String,
    pub translation_context: String,
    pub icon: i32,
    pub flag: u32,
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
    pub name_property: Option<String>,
    pub iterator_property: Option<String>,
    pub has_idprops: bool,
    pub has_system_idprops: bool,
    pub idprops_datablock_allowed: bool,
    pub idprops_struct_allowed: bool,
}

impl StructDef {
    pub fn new(identifier: &str) -> Self {
        StructDef {
            identifier: identifier.to_string(),
            base: None,
            label: String::new(),
            description: String::new(),
            translation_context: String::new(),
            icon: 0,
            flag: STRUCT_PUBLIC_NAMESPACE,
            properties: Vec::new(),
            functions: Vec::new(),
            name_property: None,
            iterator_property: None,
            has_idprops: false,
            has_system_idprops: false,
            idprops_datablock_allowed: false,
            idprops_struct_allowed: false,
        }
    }
    pub fn ui_name(&self) -> &str {
        if self.label.is_empty() { &self.identifier } else { &self.label }
    }
    pub fn find_property_no_base(&self, identifier: &str) -> Option<&PropertyDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn find_function(&self, identifier: &str) -> Option<&FunctionDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

/// Parameter values for a function call (`ParameterList`).
#[derive(Clone, Debug, Default)]
pub struct ParameterList {
    pub values: BTreeMap<String, Value>,
    pub dynamic_lengths: BTreeMap<String, i32>,
}

impl ParameterList {
    pub fn get(&self, identifier: &str) -> Option<&Value> {
        self.values.get(identifier)
    }
    pub fn set(&mut self, identifier: &str, value: Value) {
        self.values.insert(identifier.to_string(), value);
    }
}

// ---------------------------------------------------------------------------
// Enum helpers (free functions over item tables).
// ---------------------------------------------------------------------------

pub fn enum_from_value(items: &[EnumItem], value: i32) -> i32 {
    items.iter().position(|i| i.value == value).map(|p| p as i32).unwrap_or(-1)
}
pub fn enum_identifier<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a str> {
    items.iter().find(|i| i.value == value).map(|i| i.identifier.as_str())
}
pub fn enum_name<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a str> {
    items.iter().find(|i| i.value == value).map(|i| i.name.as_str())
}
pub fn enum_description<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a str> {
    items.iter().find(|i| i.value == value).map(|i| i.description.as_str())
}
pub fn enum_icon(items: &[EnumItem], value: i32) -> Option<i32> {
    items.iter().find(|i| i.value == value).map(|i| i.icon)
}
pub fn enum_value_from_identifier(items: &[EnumItem], identifier: &str) -> Option<i32> {
    items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}
pub fn enum_from_identifier(items: &[EnumItem], identifier: &str) -> i32 {
    items.iter().position(|i| i.identifier == identifier).map(|p| p as i32).unwrap_or(-1)
}
pub fn enum_from_name(items: &[EnumItem], name: &str) -> i32 {
    items.iter().position(|i| i.name == name).map(|p| p as i32).unwrap_or(-1)
}

/// Identifiers of every set bitflag bit, in table order.
pub fn enum_bitflag_identifiers(items: &[EnumItem], value: i32) -> Vec<&str> {
    items
        .iter()
        .filter(|i| i.value != 0 && value & i.value == i.value && !i.identifier.is_empty())
        .map(|i| i.identifier.as_str())
        .collect()
}

/// Step through non-separator items with wrap-around
/// (`RNA_property_enum_step`).
pub fn enum_step(items: &[EnumItem], from_value: i32, step: i32) -> i32 {
    if items.is_empty() || step == 0 {
        return from_value;
    }
    let single: i32 = if step < 0 { -1 } else { 1 };
    let len = items.len() as i32;
    let mut i = enum_from_value(items, from_value);
    if i < 0 {
        i = 0;
    }
    let i_init = i;
    let mut step_tot = 0;
    loop {
        i = (i + single).rem_euclid(len);
        if !items[i as usize].identifier.is_empty() {
            step_tot += single;
        }
        if i == i_init || step_tot == step {
            break;
        }
    }
    if i != i_init {
        items[i as usize].value
    } else {
        from_value
    }
}

pub fn property_type_identifier(type_code: i32) -> &'static str {
    match type_code {
        PROP_BOOLEAN => "boolean",
        PROP_INT => "int",
        PROP_FLOAT => "float",
        PROP_STRING => "string",
        PROP_ENUM => "enum",
        PROP_POINTER => "pointer",
        PROP_COLLECTION => "collection",
        _ => "unknown",
    }
}

/// Raw storage type for a property (`RNA_property_raw_type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawType {
    None,
    Bool,
    Char,
    UChar,
    Short,
    UShort,
    Int,
    UInt,
    Float,
    Double,
    String,
    Pointer,
}

pub fn raw_type_sizeof(raw: RawType) -> usize {
    match raw {
        RawType::None => 0,
        RawType::Bool | RawType::Char | RawType::UChar => 1,
        RawType::Short | RawType::UShort => 2,
        RawType::Int | RawType::UInt | RawType::Float => 4,
        RawType::Double | RawType::Pointer => 8,
        RawType::String => 8,
    }
}

// ---------------------------------------------------------------------------
// Registry: RNA_init / RNA_exit and struct/property lookup.
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct Registry {
    pub structs: BTreeMap<String, StructDef>,
    pub order: Vec<String>,
    pub initialized: bool,
    pub state_owner: String,
}

impl Registry {
    pub fn new() -> Self {
        Registry::default()
    }

    pub fn add_struct(&mut self, def: StructDef) {
        if !self.structs.contains_key(&def.identifier) {
            self.order.push(def.identifier.clone());
        }
        self.structs.insert(def.identifier.clone(), def);
    }

    /// `RNA_init`: build lookup tables; every struct must be in the
    /// public namespace.
    pub fn rna_init(&mut self) -> Result<(), String> {
        for name in &self.order {
            let def = &self.structs[name];
            if def.flag & STRUCT_PUBLIC_NAMESPACE == 0 {
                return Err(format!("struct {name} not in public namespace"));
            }
        }
        self.initialized = true;
        Ok(())
    }

    /// `RNA_exit` / `RNA_bpy_exit`: drop all definitions.
    pub fn rna_exit(&mut self) {
        self.structs.clear();
        self.order.clear();
        self.initialized = false;
    }

    pub fn struct_find(&self, identifier: &str) -> Option<&StructDef> {
        self.structs.get(identifier)
    }
    pub fn struct_identifier<'a>(&self, type_name: &'a str) -> &'a str {
        type_name
    }
    pub fn struct_ui_name(&self, type_name: &str) -> String {
        self.struct_find(type_name).map(|s| s.ui_name().to_string()).unwrap_or_else(|| type_name.to_string())
    }
    pub fn struct_ui_icon(&self, type_name: &str) -> i32 {
        self.struct_find(type_name).map(|s| s.icon).unwrap_or(0)
    }
    pub fn struct_ui_description(&self, type_name: &str) -> String {
        self.struct_find(type_name).map(|s| s.description.clone()).unwrap_or_default()
    }
    pub fn struct_translation_context(&self, type_name: &str) -> String {
        self.struct_find(type_name).map(|s| s.translation_context.clone()).unwrap_or_default()
    }
    pub fn struct_name_property(&self, type_name: &str) -> Option<&PropertyDef> {
        // Upstream copies nameproperty from the base struct at derive
        // time (rna_define.cc add_struct: srna->nameproperty =
        // srnafrom->nameproperty), so a derived struct reports its
        // base's name property unless it replaced it. Walk the chain.
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(prop_name) = self.struct_find(name)
                .and_then(|def| def.name_property.as_deref())
            {
                return self.struct_type_find_property(type_name, prop_name);
            }
            current = self.struct_base(name);
        }
        None
    }
    pub fn struct_iterator_property(&self, type_name: &str) -> Option<&PropertyDef> {
        // Same base inheritance as nameproperty (iteratorproperty).
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(prop_name) = self.struct_find(name)
                .and_then(|def| def.iterator_property.as_deref())
            {
                return self.struct_type_find_property(type_name, prop_name);
            }
            current = self.struct_base(name);
        }
        None
    }
    pub fn struct_to_string(&self, type_name: &str) -> String {
        format!("<RNA struct {type_name}>")
    }
    pub fn struct_base(&self, type_name: &str) -> Option<&str> {
        self.struct_find(type_name).and_then(|s| s.base.as_deref())
    }

    /// Immediate child of `parent_type` on the path from `type_name`
    /// up, or `None` when `type_name` is not derived from it.
    pub fn struct_base_child_of(&self, type_name: &str, parent_type: &str) -> Option<String> {
        let mut current = type_name.to_string();
        loop {
            match self.struct_base(&current) {
                Some(base) if base == parent_type => return Some(current),
                Some(base) => current = base.to_string(),
                None => return None,
            }
        }
    }

    pub fn struct_is_a(&self, type_name: &str, srna: &str) -> bool {
        let mut current = Some(type_name);
        while let Some(name) = current {
            if name == srna {
                return true;
            }
            current = self.struct_base(name);
        }
        false
    }

    pub fn struct_is_id(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.flag & STRUCT_ID != 0).unwrap_or(false)
            || self.struct_is_a(type_name, "ID")
    }
    pub fn struct_in_public_namespace(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.flag & STRUCT_PUBLIC_NAMESPACE != 0).unwrap_or(false)
    }
    pub fn struct_idprops_check(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.has_idprops).unwrap_or(false)
    }
    pub fn struct_system_idprops_check(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.has_system_idprops).unwrap_or(false)
    }
    pub fn struct_idprops_datablock_allowed(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.idprops_datablock_allowed).unwrap_or(false)
    }
    pub fn struct_idprops_struct_allowed(&self, type_name: &str) -> bool {
        self.struct_find(type_name).map(|s| s.idprops_struct_allowed).unwrap_or(false)
    }
    pub fn struct_is_idprops_struct(&self, type_name: &str) -> bool {
        type_name == "PropertyGroup" || self.struct_is_a(type_name, "PropertyGroup")
    }

    /// Property lookup walking the base chain (derived wins).
    pub fn struct_type_find_property(&self, type_name: &str, identifier: &str) -> Option<&PropertyDef> {
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(def) = self.struct_find(name) {
                if let Some(prop) = def.find_property_no_base(identifier) {
                    return Some(prop);
                }
            }
            current = self.struct_base(name);
        }
        None
    }

    pub fn struct_find_property(&self, ptr: &PointerRna, identifier: &str) -> Option<&PropertyDef> {
        self.struct_type_find_property(&ptr.type_name, identifier)
    }

    pub fn struct_contains_property(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.struct_find_property(ptr, identifier).is_some()
    }

    pub fn struct_count_properties(&self, type_name: &str) -> usize {
        let mut count = 0;
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(def) = self.struct_find(name) {
                count += def.properties.len();
            }
            current = self.struct_base(name);
        }
        count
    }

    pub fn struct_type_properties(&self, type_name: &str) -> Vec<&PropertyDef> {
        let mut chain = Vec::new();
        let mut current = Some(type_name);
        while let Some(name) = current {
            chain.push(name);
            current = self.struct_base(name);
        }
        chain.reverse();
        let mut out = Vec::new();
        for name in chain {
            if let Some(def) = self.struct_find(name) {
                out.extend(def.properties.iter());
            }
        }
        out
    }

    pub fn struct_find_function(&self, type_name: &str, identifier: &str) -> Option<&FunctionDef> {
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(def) = self.struct_find(name) {
                if let Some(func) = def.find_function(identifier) {
                    return Some(func);
                }
            }
            current = self.struct_base(name);
        }
        None
    }

    pub fn struct_type_functions(&self, type_name: &str) -> Vec<&FunctionDef> {
        let mut out = Vec::new();
        let mut current = Some(type_name);
        while let Some(name) = current {
            if let Some(def) = self.struct_find(name) {
                out.extend(def.functions.iter());
            }
            current = self.struct_base(name);
        }
        out
    }

    /// Availability report used before registering Python types.
    pub fn struct_available_or_report(&self, identifier: &str) -> Result<(), String> {
        if self.struct_find(identifier).is_some() {
            Ok(())
        } else {
            Err(format!("RNA type '{identifier}' is not available"))
        }
    }

    /// `bl_idname` sanity: non-empty, identifier characters, and for
    /// types with a known prefix the prefix must match.
    pub fn struct_bl_idname_ok_or_report(&self, identifier: &str) -> Result<(), String> {
        if identifier.is_empty() {
            return Err("bl_idname must not be empty".to_string());
        }
        if !identifier.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') {
            return Err(format!("bl_idname '{identifier}' contains invalid characters"));
        }
        if identifier.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(format!("bl_idname '{identifier}' must not start with a digit"));
        }
        Ok(())
    }

    pub fn struct_state_owner_set(&mut self, name: &str) {
        self.state_owner = name.to_string();
    }
    pub fn struct_state_owner_get(&self) -> &str {
        &self.state_owner
    }

    // -- Pointer creation -------------------------------------------------

    pub fn main_pointer_create(&self, main_name: &str) -> PointerRna {
        PointerRna {
            owner_id: None,
            type_name: "BlendData".to_string(),
            instance: Some(Box::new(Instance { name: main_name.to_string(), ..Default::default() })),
            ancestors: Vec::new(),
        }
    }

    pub fn id_pointer_create(&self, owner_id: Option<&str>, type_name: &str, instance: Instance) -> PointerRna {
        match owner_id {
            None => PointerRna::null(),
            Some(owner) => PointerRna {
                owner_id: Some(owner.to_string()),
                type_name: type_name.to_string(),
                instance: Some(Box::new(instance)),
                ancestors: Vec::new(),
            },
        }
    }

    pub fn pointer_create_discrete(&self, owner_id: Option<&str>, type_name: &str, instance: Option<Instance>) -> PointerRna {
        PointerRna {
            owner_id: owner_id.map(str::to_string),
            type_name: type_name.to_string(),
            instance: instance.map(Box::new),
            ancestors: Vec::new(),
        }
    }

    /// Child pointer: ID types never carry ancestors; others inherit
    /// the parent's owner and extend the ancestor chain. Null data
    /// yields a null pointer.
    pub fn pointer_create_with_parent(&self, parent: &PointerRna, type_name: &str, instance: Option<Instance>) -> PointerRna {
        let Some(instance) = instance else {
            return PointerRna::null();
        };
        if self.struct_is_id(type_name) {
            return PointerRna {
                owner_id: Some(instance.name.clone()),
                type_name: type_name.to_string(),
                instance: Some(Box::new(instance)),
                ancestors: Vec::new(),
            };
        }
        let mut ancestors = parent.ancestors.clone();
        ancestors.push(Ancestor { type_name: parent.type_name.clone(), owner_id: parent.owner_id.clone() });
        PointerRna {
            owner_id: parent.owner_id.clone(),
            type_name: type_name.to_string(),
            instance: Some(Box::new(instance)),
            ancestors,
        }
    }

    pub fn pointer_create_id_subdata(&self, owner_id: &str, id_type: &str, type_name: &str, instance: Instance) -> PointerRna {
        let parent = self.id_pointer_create(Some(owner_id), id_type, Instance::default());
        self.pointer_create_with_parent(&parent, type_name, Some(instance))
    }

    pub fn pointer_create_from_ancestor(&self, ptr: &PointerRna, ancestor_idx: usize) -> PointerRna {
        if ancestor_idx >= ptr.ancestors.len() {
            return PointerRna::null();
        }
        PointerRna {
            owner_id: ptr.owner_id.clone(),
            type_name: ptr.ancestors[ancestor_idx].type_name.clone(),
            instance: Some(Box::new(Instance::default())),
            ancestors: ptr.ancestors[..ancestor_idx].to_vec(),
        }
    }

    pub fn blender_rna_pointer_create(&self) -> PointerRna {
        PointerRna {
            owner_id: None,
            type_name: "BlenderRNA".to_string(),
            instance: Some(Box::new(Instance::default())),
            ancestors: Vec::new(),
        }
    }

    /// Closest ancestor (including self) whose type is-a `type_name`.
    pub fn struct_search_closest_ancestor_by_type(&self, ptr: &PointerRna, type_name: &str) -> Option<usize> {
        if self.struct_is_a(&ptr.type_name, type_name) {
            return Some(ptr.ancestors.len());
        }
        for (idx, ancestor) in ptr.ancestors.iter().enumerate().rev() {
            if self.struct_is_a(&ancestor.type_name, type_name) {
                return Some(idx);
            }
        }
        None
    }

    /// Struct name via the name property when present.
    pub fn struct_name_get_alloc(&self, ptr: &PointerRna) -> Option<String> {
        let inst = ptr.data()?;
        if let Some(prop) = self.struct_name_property(&ptr.type_name) {
            if let Some(Value::Str(s)) = inst.values.get(&prop.identifier) {
                return Some(s.clone());
            }
        }
        if inst.name.is_empty() {
            None
        } else {
            Some(inst.name.clone())
        }
    }
}

// ---------------------------------------------------------------------------
// Property metadata queries and typed access.
// ---------------------------------------------------------------------------

impl Registry {
    fn prop<'a>(&'a self, ptr: &PointerRna, identifier: &str) -> Option<&'a PropertyDef> {
        self.struct_find_property(ptr, identifier)
    }

    pub fn property_identifier(&self, ptr: &PointerRna, identifier: &str) -> Option<String> {
        self.prop(ptr, identifier).map(|p| p.identifier.clone())
    }
    pub fn property_type(&self, ptr: &PointerRna, identifier: &str) -> Option<i32> {
        self.prop(ptr, identifier).map(|p| p.type_code)
    }
    pub fn property_subtype(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        self.prop(ptr, identifier).map(|p| p.subtype).unwrap_or(PROP_NONE)
    }
    pub fn property_unit(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        rna_subtype_unit(self.property_subtype(ptr, identifier))
    }
    pub fn property_flag(&self, ptr: &PointerRna, identifier: &str) -> u32 {
        self.prop(ptr, identifier).map(|p| p.flag).unwrap_or(0)
    }
    pub fn property_tags(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        self.prop(ptr, identifier).map(|p| p.tags).unwrap_or(0)
    }
    pub fn property_builtin(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.prop(ptr, identifier).map(|p| p.builtin).unwrap_or(false)
    }
    pub fn property_deprecated(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.prop(ptr, identifier).map(|p| p.deprecated).unwrap_or(false)
    }
    pub fn property_ui_name(&self, ptr: &PointerRna, identifier: &str) -> String {
        self.prop(ptr, identifier).map(|p| p.ui_name().to_string()).unwrap_or_default()
    }
    pub fn property_ui_description(&self, ptr: &PointerRna, identifier: &str) -> String {
        self.prop(ptr, identifier).map(|p| p.description.clone()).unwrap_or_default()
    }
    pub fn property_ui_icon(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        self.prop(ptr, identifier).map(|p| p.icon).unwrap_or(0)
    }
    pub fn property_translation_context(&self, ptr: &PointerRna, identifier: &str) -> String {
        self.prop(ptr, identifier).map(|p| p.translation_context.clone()).unwrap_or_default()
    }
    pub fn property_string_maxlength(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        self.prop(ptr, identifier).map(|p| p.string_maxlength).unwrap_or(0)
    }
    pub fn property_string_is_utf8(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_subtype(ptr, identifier) != PROP_BYTESTRING
    }
    pub fn property_pointer_type(&self, ptr: &PointerRna, identifier: &str) -> String {
        self.prop(ptr, identifier).map(|p| p.pointer_type.clone()).unwrap_or_default()
    }
    pub fn property_enum_items(&self, ptr: &PointerRna, identifier: &str) -> Vec<EnumItem> {
        self.prop(ptr, identifier).map(|p| p.enum_items.clone()).unwrap_or_default()
    }

    pub fn property_array_check(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.prop(ptr, identifier).map(|p| p.is_array()).unwrap_or(false)
    }

    /// Fixed length, dynamic length from the stored value, else 0.
    pub fn property_array_length(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        let Some(prop) = self.prop(ptr, identifier) else { return 0 };
        if prop.array_len > 0 {
            return prop.array_len;
        }
        if prop.array_len < 0 {
            if let Some(inst) = ptr.data() {
                if let Some(v) = inst.values.get(identifier) {
                    return v.array_len() as i32;
                }
            }
            if let Some(def) = &prop.default_value {
                return def.array_len() as i32;
            }
        }
        0
    }

    pub fn property_array_dimension(&self, ptr: &PointerRna, identifier: &str) -> [i32; RNA_MAX_ARRAY_DIMENSION] {
        let Some(prop) = self.prop(ptr, identifier) else { return [0; 3] };
        if prop.array_dimensions.iter().any(|d| *d != 0) {
            return prop.array_dimensions;
        }
        [self.property_array_length(ptr, identifier), 0, 0]
    }

    pub fn property_multi_array_length(&self, ptr: &PointerRna, identifier: &str, dimension: usize) -> i32 {
        if dimension >= RNA_MAX_ARRAY_DIMENSION {
            return 0;
        }
        self.property_array_dimension(ptr, identifier)[dimension]
    }

    /// Axis letter for an array index, by subtype.
    pub fn property_array_item_char(&self, ptr: &PointerRna, identifier: &str, index: usize) -> char {
        let subtype = rna_subtype_value(self.property_subtype(ptr, identifier));
        let table: &[u8] = match subtype {
            PROP_QUATERNION | PROP_AXISANGLE => b"WXYZ",
            PROP_COLOR | PROP_COLOR_GAMMA => b"RGBA",
            _ => b"XYZW",
        };
        table.get(index).map(|b| *b as char).unwrap_or('\0')
    }

    pub fn property_array_item_index(&self, ptr: &PointerRna, identifier: &str, name: char) -> i32 {
        for i in 0..4 {
            if self.property_array_item_char(ptr, identifier, i) == name {
                return i as i32;
            }
        }
        -1
    }

    pub fn property_int_range(&self, ptr: &PointerRna, identifier: &str) -> (i32, i32) {
        self.prop(ptr, identifier).map(|p| (p.hard_min_int, p.hard_max_int)).unwrap_or((i32::MIN, i32::MAX))
    }
    pub fn property_int_ui_range(&self, ptr: &PointerRna, identifier: &str) -> (i32, i32, i32) {
        match self.prop(ptr, identifier) {
            Some(p) => (
                p.soft_min_int.max(p.hard_min_int),
                p.soft_max_int.min(p.hard_max_int),
                p.step_int,
            ),
            None => (i32::MIN, i32::MAX, 1),
        }
    }
    pub fn property_float_range(&self, ptr: &PointerRna, identifier: &str) -> (f32, f32) {
        self.prop(ptr, identifier).map(|p| (p.hard_min_float, p.hard_max_float)).unwrap_or((-f32::MAX, f32::MAX))
    }
    pub fn property_float_ui_range(&self, ptr: &PointerRna, identifier: &str) -> (f32, f32, f32, i32) {
        match self.prop(ptr, identifier) {
            Some(p) => (
                p.soft_min_float.max(p.hard_min_float),
                p.soft_max_float.min(p.hard_max_float),
                p.step_float,
                p.precision,
            ),
            None => (-f32::MAX, f32::MAX, 1.0, 3),
        }
    }

    /// Clamp in place; returns whether the value changed.
    pub fn property_int_clamp(&self, ptr: &PointerRna, identifier: &str, value: &mut i32) -> bool {
        let (min, max) = self.property_int_range(ptr, identifier);
        let clamped = (*value).clamp(min, max);
        let changed = clamped != *value;
        *value = clamped;
        changed
    }
    pub fn property_float_clamp(&self, ptr: &PointerRna, identifier: &str, value: &mut f32) -> bool {
        let (min, max) = self.property_float_range(ptr, identifier);
        let clamped = value.clamp(min, max);
        let changed = clamped != *value;
        *value = clamped;
        changed
    }

    // -- Editability -------------------------------------------------------

    pub fn property_is_runtime(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_flag(ptr, identifier) & PROP_IDPROPERTY == 0
            && ptr.data().map(|i| i.is_runtime).unwrap_or(false)
    }

    /// Flag gate plus linked-data gate (library-exception overrides).
    pub fn property_editable_info(&self, ptr: &PointerRna, identifier: &str) -> Result<(), &'static str> {
        let flag = self.property_flag(ptr, identifier);
        if flag & PROP_EDITABLE == 0 {
            return Err("Property is not editable");
        }
        if let Some(inst) = ptr.data() {
            if !inst.in_bmain {
                return Err("Cannot edit data on non-original data");
            }
            if inst.is_linked && flag & PROP_LIB_EXCEPTION == 0 {
                return Err("Cannot edit linked data");
            }
        }
        Ok(())
    }
    pub fn property_editable(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_editable_info(ptr, identifier).is_ok()
    }
    pub fn property_editable_flag(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_flag(ptr, identifier) & PROP_EDITABLE != 0
    }
    pub fn property_editable_index(&self, ptr: &PointerRna, identifier: &str, index: i32) -> bool {
        index >= 0 && index < self.property_array_length(ptr, identifier).max(1)
            && self.property_editable(ptr, identifier)
    }
    pub fn property_animateable(&self, ptr: &PointerRna, identifier: &str) -> bool {
        let flag = self.property_flag(ptr, identifier);
        flag & PROP_ANIMATABLE != 0 && flag & PROP_ENUM_FLAG == 0
    }
    pub fn property_anim_editable(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_animateable(ptr, identifier) && self.property_editable(ptr, identifier)
    }
    pub fn property_driver_editable(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_animateable(ptr, identifier)
    }
    pub fn property_overridable(&self, ptr: &PointerRna, identifier: &str) -> bool {
        // ID properties opt in via their own flag; DNA properties are
        // overridable unless hidden/dynamic in this model.
        let flag = self.property_flag(ptr, identifier);
        flag & (PROP_HIDDEN | PROP_DYNAMIC) == 0
    }
    pub fn property_undo_check(&self, ptr: &PointerRna, identifier: &str) -> bool {
        let flag = self.property_flag(ptr, identifier);
        if flag & PROP_FORCE_UNDO != 0 {
            return true;
        }
        self.struct_find(&ptr.type_name).map(|s| s.flag & STRUCT_UNDO != 0).unwrap_or(false)
    }
    pub fn property_update_check(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.prop(ptr, identifier).map(|p| p.update_tag != 0).unwrap_or(false)
    }
    /// Returns the update tag that would be flushed to the depsgraph.
    pub fn property_update(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        self.prop(ptr, identifier).map(|p| p.update_tag).unwrap_or(0)
    }
    pub fn property_is_unlink(&self, ptr: &PointerRna, identifier: &str) -> bool {
        let flag = self.property_flag(ptr, identifier);
        match self.property_type(ptr, identifier) {
            Some(PROP_STRING) => flag & PROP_NEVER_UNLINK == 0,
            Some(PROP_POINTER) => flag & (PROP_NEVER_UNLINK | PROP_NEVER_NULL) == 0,
            _ => false,
        }
    }

    // -- Value storage -----------------------------------------------------

    fn stored_or_default(&self, ptr: &PointerRna, identifier: &str) -> Option<Value> {
        if let Some(inst) = ptr.data() {
            if let Some(v) = inst.values.get(identifier) {
                return Some(v.clone());
            }
            // System ID properties back dynamic RNA properties.
            if let Some(group) = &inst.system_idprops {
                if let Some(idp) = idprop_find(group, identifier) {
                    return Some(idp.value.to_value());
                }
            }
        }
        self.prop(ptr, identifier).and_then(|p| p.default_value.clone())
    }

    fn store(&self, ptr: &mut PointerRna, identifier: &str, value: Value) {
        if let Some(inst) = ptr.data_mut() {
            inst.values.insert(identifier.to_string(), value);
            // Writing a system-backed property touches its IDProperty.
            if let Some(group) = &mut inst.system_idprops {
                if let Some(idp) = idprop_find_mut(group, identifier) {
                    idp.touch();
                }
            }
        }
    }

    pub fn property_boolean_get(&self, ptr: &PointerRna, identifier: &str) -> bool {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Bool(b)) => b,
            Some(Value::Int(i)) => i != 0,
            _ => false,
        }
    }
    pub fn property_boolean_set(&self, ptr: &mut PointerRna, identifier: &str, value: bool) {
        self.store(ptr, identifier, Value::Bool(value));
    }
    pub fn property_boolean_get_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<bool> {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::BoolArray(v)) => v,
            Some(Value::Bool(b)) => vec![b],
            _ => vec![false; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_boolean_get_array_at_most(&self, ptr: &PointerRna, identifier: &str, max: usize) -> Vec<bool> {
        let mut v = self.property_boolean_get_array(ptr, identifier);
        v.truncate(max);
        v
    }
    pub fn property_boolean_set_array(&self, ptr: &mut PointerRna, identifier: &str, values: &[bool]) {
        self.store(ptr, identifier, Value::BoolArray(values.to_vec()));
    }
    pub fn property_boolean_set_array_at_most(&self, ptr: &mut PointerRna, identifier: &str, values: &[bool], max: usize) {
        let mut current = self.property_boolean_get_array(ptr, identifier);
        for (i, v) in values.iter().take(max).enumerate() {
            if i < current.len() {
                current[i] = *v;
            } else {
                current.push(*v);
            }
        }
        self.property_boolean_set_array(ptr, identifier, &current);
    }
    pub fn property_boolean_get_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> bool {
        self.property_boolean_get_array(ptr, identifier).get(index).copied().unwrap_or(false)
    }
    pub fn property_boolean_set_index(&self, ptr: &mut PointerRna, identifier: &str, index: usize, value: bool) {
        let mut v = self.property_boolean_get_array(ptr, identifier);
        if index >= v.len() {
            v.resize(index + 1, false);
        }
        v[index] = value;
        self.property_boolean_set_array(ptr, identifier, &v);
    }
    pub fn property_boolean_get_default(&self, ptr: &PointerRna, identifier: &str) -> bool {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::Bool(b)) => b,
            _ => false,
        }
    }
    pub fn property_boolean_get_default_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<bool> {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::BoolArray(v)) => v,
            Some(Value::Bool(b)) => vec![b; self.property_array_length(ptr, identifier).max(1) as usize],
            _ => vec![false; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_boolean_get_default_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> bool {
        self.property_boolean_get_default_array(ptr, identifier).get(index).copied().unwrap_or(false)
    }

    pub fn property_int_get(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Int(i)) => i,
            Some(Value::Enum(i)) => i,
            Some(Value::Bool(b)) => b as i32,
            _ => 0,
        }
    }
    pub fn property_int_set(&self, ptr: &mut PointerRna, identifier: &str, value: i32) {
        let mut v = value;
        self.property_int_clamp(ptr, identifier, &mut v);
        self.store(ptr, identifier, Value::Int(v));
    }
    pub fn property_int_get_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<i32> {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::IntArray(v)) => v,
            Some(Value::Int(i)) => vec![i],
            _ => vec![0; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_int_get_array_at_most(&self, ptr: &PointerRna, identifier: &str, max: usize) -> Vec<i32> {
        let mut v = self.property_int_get_array(ptr, identifier);
        v.truncate(max);
        v
    }
    pub fn property_int_get_array_range(&self, ptr: &PointerRna, identifier: &str) -> [i32; 2] {
        let v = self.property_int_get_array(ptr, identifier);
        match (v.iter().min(), v.iter().max()) {
            (Some(a), Some(b)) => [*a, *b],
            _ => [0, 0],
        }
    }
    pub fn property_int_set_array(&self, ptr: &mut PointerRna, identifier: &str, values: &[i32]) {
        let clamped: Vec<i32> = values.iter().map(|v| {
            let mut x = *v;
            self.property_int_clamp(ptr, identifier, &mut x);
            x
        }).collect();
        self.store(ptr, identifier, Value::IntArray(clamped));
    }
    pub fn property_int_set_array_at_most(&self, ptr: &mut PointerRna, identifier: &str, values: &[i32], max: usize) {
        let mut current = self.property_int_get_array(ptr, identifier);
        for (i, v) in values.iter().take(max).enumerate() {
            if i < current.len() { current[i] = *v; } else { current.push(*v); }
        }
        self.property_int_set_array(ptr, identifier, &current);
    }
    pub fn property_int_get_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> i32 {
        self.property_int_get_array(ptr, identifier).get(index).copied().unwrap_or(0)
    }
    pub fn property_int_set_index(&self, ptr: &mut PointerRna, identifier: &str, index: usize, value: i32) {
        let mut v = self.property_int_get_array(ptr, identifier);
        if index >= v.len() {
            v.resize(index + 1, 0);
        }
        v[index] = value;
        self.property_int_set_array(ptr, identifier, &v);
    }
    pub fn property_int_get_default(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::Int(i)) => i,
            _ => 0,
        }
    }
    pub fn property_int_get_default_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<i32> {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::IntArray(v)) => v,
            Some(Value::Int(i)) => vec![i; self.property_array_length(ptr, identifier).max(1) as usize],
            _ => vec![0; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_int_get_default_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> i32 {
        self.property_int_get_default_array(ptr, identifier).get(index).copied().unwrap_or(0)
    }

    pub fn property_float_get(&self, ptr: &PointerRna, identifier: &str) -> f32 {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Float(f)) => f,
            Some(Value::Int(i)) => i as f32,
            _ => 0.0,
        }
    }
    pub fn property_float_set(&self, ptr: &mut PointerRna, identifier: &str, value: f32) {
        let mut v = value;
        self.property_float_clamp(ptr, identifier, &mut v);
        self.store(ptr, identifier, Value::Float(v));
    }
    pub fn property_float_get_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<f32> {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::FloatArray(v)) => v,
            Some(Value::Float(f)) => vec![f],
            _ => vec![0.0; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_float_get_array_at_most(&self, ptr: &PointerRna, identifier: &str, max: usize) -> Vec<f32> {
        let mut v = self.property_float_get_array(ptr, identifier);
        v.truncate(max);
        v
    }
    pub fn property_float_get_array_range(&self, ptr: &PointerRna, identifier: &str) -> [f32; 2] {
        let v = self.property_float_get_array(ptr, identifier);
        let min = v.iter().copied().fold(f32::INFINITY, f32::min);
        let max = v.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if v.is_empty() { [0.0, 0.0] } else { [min, max] }
    }
    pub fn property_float_set_array(&self, ptr: &mut PointerRna, identifier: &str, values: &[f32]) {
        let clamped: Vec<f32> = values.iter().map(|v| {
            let mut x = *v;
            self.property_float_clamp(ptr, identifier, &mut x);
            x
        }).collect();
        self.store(ptr, identifier, Value::FloatArray(clamped));
    }
    pub fn property_float_set_array_at_most(&self, ptr: &mut PointerRna, identifier: &str, values: &[f32], max: usize) {
        let mut current = self.property_float_get_array(ptr, identifier);
        for (i, v) in values.iter().take(max).enumerate() {
            if i < current.len() { current[i] = *v; } else { current.push(*v); }
        }
        self.property_float_set_array(ptr, identifier, &current);
    }
    pub fn property_float_get_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> f32 {
        self.property_float_get_array(ptr, identifier).get(index).copied().unwrap_or(0.0)
    }
    pub fn property_float_set_index(&self, ptr: &mut PointerRna, identifier: &str, index: usize, value: f32) {
        let mut v = self.property_float_get_array(ptr, identifier);
        if index >= v.len() {
            v.resize(index + 1, 0.0);
        }
        v[index] = value;
        self.property_float_set_array(ptr, identifier, &v);
    }
    pub fn property_float_get_default(&self, ptr: &PointerRna, identifier: &str) -> f32 {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::Float(f)) => f,
            _ => 0.0,
        }
    }
    pub fn property_float_get_default_array(&self, ptr: &PointerRna, identifier: &str) -> Vec<f32> {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::FloatArray(v)) => v,
            Some(Value::Float(f)) => vec![f; self.property_array_length(ptr, identifier).max(1) as usize],
            _ => vec![0.0; self.property_array_length(ptr, identifier).max(0) as usize],
        }
    }
    pub fn property_float_get_default_index(&self, ptr: &PointerRna, identifier: &str, index: usize) -> f32 {
        self.property_float_get_default_array(ptr, identifier).get(index).copied().unwrap_or(0.0)
    }

    pub fn property_string_get(&self, ptr: &PointerRna, identifier: &str) -> String {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Str(s)) => s,
            _ => String::new(),
        }
    }
    pub fn property_string_length(&self, ptr: &PointerRna, identifier: &str) -> usize {
        self.property_string_get(ptr, identifier).len()
    }
    pub fn property_string_set(&self, ptr: &mut PointerRna, identifier: &str, value: &str) {
        let max = self.property_string_maxlength(ptr, identifier);
        let stored = if max > 0 && value.len() > max as usize {
            // Truncate on a char boundary within the byte budget.
            let mut end = max as usize;
            while end > 0 && !value.is_char_boundary(end) {
                end -= 1;
            }
            value[..end].to_string()
        } else {
            value.to_string()
        };
        self.store(ptr, identifier, Value::Str(stored));
    }
    pub fn property_string_set_bytes(&self, ptr: &mut PointerRna, identifier: &str, bytes: &[u8]) {
        self.property_string_set(ptr, identifier, &String::from_utf8_lossy(bytes));
    }
    pub fn property_string_get_default(&self, ptr: &PointerRna, identifier: &str) -> String {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::Str(s)) => s,
            _ => String::new(),
        }
    }
    pub fn property_string_default_length(&self, ptr: &PointerRna, identifier: &str) -> usize {
        self.property_string_get_default(ptr, identifier).len()
    }

    pub fn property_enum_get(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Enum(i)) => i,
            Some(Value::Int(i)) => i,
            _ => 0,
        }
    }
    /// Enum set validates against the item table unless it is a
    /// bitflag property, where only known bits are kept.
    pub fn property_enum_set(&self, ptr: &mut PointerRna, identifier: &str, value: i32) {
        let items = self.property_enum_items(ptr, identifier);
        let flag = self.property_flag(ptr, identifier);
        let stored = if items.is_empty() {
            value
        } else if flag & PROP_ENUM_FLAG != 0 {
            let known: i32 = items.iter().fold(0, |acc, i| acc | i.value);
            value & known
        } else if items.iter().any(|i| i.value == value) {
            value
        } else {
            self.property_enum_get(ptr, identifier)
        };
        self.store(ptr, identifier, Value::Enum(stored));
    }
    pub fn property_enum_get_default(&self, ptr: &PointerRna, identifier: &str) -> i32 {
        match self.prop(ptr, identifier).and_then(|p| p.default_value.clone()) {
            Some(Value::Enum(i)) => i,
            Some(Value::Int(i)) => i,
            _ => self.property_enum_items(ptr, identifier).first().map(|i| i.value).unwrap_or(0),
        }
    }
    pub fn property_enum_step(&self, ptr: &PointerRna, identifier: &str, from_value: i32, step: i32) -> i32 {
        enum_step(&self.property_enum_items(ptr, identifier), from_value, step)
    }
    pub fn property_enum_identifier(&self, ptr: &PointerRna, identifier: &str, value: i32) -> Option<String> {
        enum_identifier(&self.property_enum_items(ptr, identifier), value).map(str::to_string)
    }
    pub fn property_enum_name(&self, ptr: &PointerRna, identifier: &str, value: i32) -> Option<String> {
        enum_name(&self.property_enum_items(ptr, identifier), value).map(str::to_string)
    }

    pub fn property_pointer_get(&self, ptr: &PointerRna, identifier: &str) -> PointerRna {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Pointer(Some(p))) => *p,
            _ => PointerRna::null(),
        }
    }
    /// Never-create variant: same here, since the model has no lazy
    /// DNA allocation; kept for API parity.
    pub fn property_pointer_get_never_create(&self, ptr: &PointerRna, identifier: &str) -> PointerRna {
        self.property_pointer_get(ptr, identifier)
    }
    pub fn property_pointer_set(&self, ptr: &mut PointerRna, identifier: &str, value: PointerRna) -> Result<(), &'static str> {
        let flag = self.property_flag(ptr, identifier);
        if value.is_null() && flag & PROP_NEVER_NULL != 0 {
            return Err("Property does not allow None");
        }
        if flag & PROP_ID_SELF_CHECK != 0 {
            if let (Some(owner), Some(target)) = (&ptr.owner_id, &value.owner_id) {
                if owner == target {
                    return Err("Property does not allow self reference");
                }
            }
        }
        let stored = if value.is_null() { None } else { Some(Box::new(value)) };
        self.store(ptr, identifier, Value::Pointer(stored));
        Ok(())
    }
    pub fn property_pointer_add(&self, ptr: &mut PointerRna, identifier: &str) {
        if self.property_pointer_get(ptr, identifier).is_null() {
            let type_name = self.property_pointer_type(ptr, identifier);
            let child = self.pointer_create_with_parent(ptr, &type_name, Some(Instance::default()));
            let _ = self.property_pointer_set(ptr, identifier, child);
        }
    }
    pub fn property_pointer_remove(&self, ptr: &mut PointerRna, identifier: &str) {
        self.store(ptr, identifier, Value::Pointer(None));
    }
    pub fn property_pointer_poll(&self, ptr: &PointerRna, identifier: &str, value: &PointerRna) -> bool {
        if value.is_null() {
            return self.property_flag(ptr, identifier) & PROP_NEVER_NULL == 0;
        }
        let expected = self.property_pointer_type(ptr, identifier);
        expected.is_empty() || self.struct_is_a(&value.type_name, &expected)
    }
}

// ---------------------------------------------------------------------------
// Collections and iterators.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct CollectionIterator {
    pub items: Vec<PointerRna>,
    pub index: usize,
}

impl CollectionIterator {
    pub fn valid(&self) -> bool {
        self.index < self.items.len()
    }
    pub fn get(&self) -> Option<&PointerRna> {
        self.items.get(self.index)
    }
    pub fn next(&mut self) {
        self.index += 1;
    }
    pub fn skip(&mut self, num: usize) {
        self.index += num;
    }
}

impl Registry {
    fn collection_items(&self, ptr: &PointerRna, identifier: &str) -> Vec<PointerRna> {
        match self.stored_or_default(ptr, identifier) {
            Some(Value::Collection(items)) => items,
            _ => Vec::new(),
        }
    }
    fn store_collection(&self, ptr: &mut PointerRna, identifier: &str, items: Vec<PointerRna>) {
        self.store(ptr, identifier, Value::Collection(items));
    }

    pub fn property_collection_begin(&self, ptr: &PointerRna, identifier: &str) -> CollectionIterator {
        CollectionIterator { items: self.collection_items(ptr, identifier), index: 0 }
    }
    pub fn property_collection_length(&self, ptr: &PointerRna, identifier: &str) -> usize {
        self.collection_items(ptr, identifier).len()
    }
    pub fn property_collection_is_empty(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_collection_length(ptr, identifier) == 0
    }
    pub fn property_collection_add(&self, ptr: &mut PointerRna, identifier: &str) -> PointerRna {
        let type_name = self.property_pointer_type(ptr, identifier);
        let child = self.pointer_create_with_parent(ptr, &type_name, Some(Instance::default()));
        let mut items = self.collection_items(ptr, identifier);
        items.push(child.clone());
        self.store_collection(ptr, identifier, items);
        child
    }
    pub fn property_collection_remove(&self, ptr: &mut PointerRna, identifier: &str, key: i32) -> bool {
        let mut items = self.collection_items(ptr, identifier);
        if key < 0 || key as usize >= items.len() {
            return false;
        }
        items.remove(key as usize);
        self.store_collection(ptr, identifier, items);
        true
    }
    /// Move returns the new index, or -1 on failure (upstream status).
    pub fn property_collection_move(&self, ptr: &mut PointerRna, identifier: &str, from: i32, to: i32) -> i32 {
        let mut items = self.collection_items(ptr, identifier);
        let len = items.len() as i32;
        if from < 0 || from >= len || to < 0 || to >= len {
            return -1;
        }
        let item = items.remove(from as usize);
        items.insert(to as usize, item);
        self.store_collection(ptr, identifier, items);
        to
    }
    pub fn property_collection_clear(&self, ptr: &mut PointerRna, identifier: &str) {
        self.store_collection(ptr, identifier, Vec::new());
    }
    pub fn property_collection_lookup_int(&self, ptr: &PointerRna, identifier: &str, key: i32) -> Option<PointerRna> {
        if key < 0 {
            return None;
        }
        self.collection_items(ptr, identifier).into_iter().nth(key as usize)
    }
    pub fn property_collection_lookup_string_index(&self, ptr: &PointerRna, identifier: &str, key: &str) -> i32 {
        for (idx, item) in self.collection_items(ptr, identifier).iter().enumerate() {
            if self.struct_name_get_alloc(item).as_deref() == Some(key) {
                return idx as i32;
            }
        }
        -1
    }
    pub fn property_collection_lookup_string(&self, ptr: &PointerRna, identifier: &str, key: &str) -> Option<PointerRna> {
        let idx = self.property_collection_lookup_string_index(ptr, identifier, key);
        if idx < 0 {
            None
        } else {
            self.property_collection_lookup_int(ptr, identifier, idx)
        }
    }
    pub fn property_collection_assign_int(&self, ptr: &mut PointerRna, identifier: &str, key: i32, value: PointerRna) -> bool {
        let mut items = self.collection_items(ptr, identifier);
        if key < 0 || key as usize >= items.len() {
            return false;
        }
        items[key as usize] = value;
        self.store_collection(ptr, identifier, items);
        true
    }
    pub fn property_collection_type_get(&self, ptr: &PointerRna, identifier: &str) -> Option<String> {
        let type_name = self.property_pointer_type(ptr, identifier);
        if type_name.is_empty() { None } else { Some(type_name) }
    }
    pub fn property_collection_lookup_string_supported(&self, ptr: &PointerRna, identifier: &str) -> bool {
        let type_name = self.property_pointer_type(ptr, identifier);
        self.struct_name_property(&type_name).is_some()
    }

    // -- ID properties ------------------------------------------------------

    pub fn struct_idprops<'a>(&self, ptr: &'a PointerRna, create: bool) -> Option<&'a IdPropertyGroup> {
        let _ = create;
        ptr.data().and_then(|i| i.idprops.as_ref())
    }
    pub fn struct_idprops_ensure<'a>(&self, ptr: &'a mut PointerRna) -> Option<&'a mut IdPropertyGroup> {
        let inst = ptr.data_mut()?;
        Some(inst.idprops.get_or_insert_with(Vec::new))
    }
    pub fn struct_system_idprops_ensure<'a>(&self, ptr: &'a mut PointerRna) -> Option<&'a mut IdPropertyGroup> {
        let inst = ptr.data_mut()?;
        Some(inst.system_idprops.get_or_insert_with(Vec::new))
    }
    pub fn idproperty_find<'a>(&self, ptr: &'a PointerRna, name: &str) -> Option<&'a IdProperty> {
        ptr.data().and_then(|i| i.idprops.as_ref()).and_then(|g| idprop_find(g, name))
    }
    pub fn system_idproperty_find<'a>(&self, ptr: &'a PointerRna, name: &str) -> Option<&'a IdProperty> {
        ptr.data().and_then(|i| i.system_idprops.as_ref()).and_then(|g| idprop_find(g, name))
    }
    pub fn struct_system_idprops_unset(&self, ptr: &mut PointerRna, identifier: &str) -> bool {
        if let Some(inst) = ptr.data_mut() {
            if let Some(group) = &mut inst.system_idprops {
                let before = group.len();
                group.retain(|p| p.name != identifier);
                return group.len() != before;
            }
        }
        false
    }

    /// `RNA_property_is_set`: DNA properties always count as set;
    /// IDProperty-backed ones need a non-ghost entry.
    pub fn property_is_set_ex(&self, ptr: &PointerRna, identifier: &str, use_ghost: bool) -> bool {
        if self.property_flag(ptr, identifier) & PROP_IDPROPERTY != 0 {
            return match self.system_idproperty_find(ptr, identifier) {
                Some(idp) => !use_ghost || !idp.is_ghost(),
                None => false,
            };
        }
        true
    }
    pub fn property_is_set(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_is_set_ex(ptr, identifier, true)
    }
    pub fn property_unset(&self, ptr: &mut PointerRna, identifier: &str) {
        if self.property_flag(ptr, identifier) & PROP_IDPROPERTY != 0 {
            self.struct_system_idprops_unset(ptr, identifier);
        }
    }
    pub fn struct_property_is_set(&self, ptr: &PointerRna, identifier: &str) -> bool {
        if self.struct_find_property(ptr, identifier).is_none() {
            return false;
        }
        self.property_is_set(ptr, identifier)
    }
    pub fn struct_property_unset(&self, ptr: &mut PointerRna, identifier: &str) {
        if self.struct_find_property(ptr, identifier).is_some() {
            self.property_unset(ptr, identifier);
        }
    }
    pub fn property_is_idprop(&self, ptr: &PointerRna, identifier: &str) -> bool {
        self.property_flag(ptr, identifier) & PROP_IDPROPERTY != 0
    }

    /// Sync system properties: ensure every PROP_IDPROPERTY property
    /// has a (ghost) backing entry carrying its default.
    pub fn sync_system_properties(&self, ptr: &mut PointerRna) {
        let props: Vec<PropertyDef> = self
            .struct_type_properties(&ptr.type_name.clone())
            .into_iter()
            .filter(|p| p.flag & PROP_IDPROPERTY != 0)
            .cloned()
            .collect();
        if props.is_empty() {
            return;
        }
        if let Some(group) = self.struct_system_idprops_ensure(ptr) {
            for prop in props {
                if idprop_find(group, &prop.identifier).is_none() {
                    let value = match &prop.default_value {
                        Some(Value::Int(i)) => IdPropValue::Int(*i),
                        Some(Value::Float(f)) => IdPropValue::Float(*f),
                        Some(Value::Bool(b)) => IdPropValue::Bool(*b),
                        Some(Value::Str(s)) => IdPropValue::Str(s.clone()),
                        _ => IdPropValue::Int(0),
                    };
                    let mut idp = IdProperty::new(&prop.identifier, value);
                    idp.flag |= IDP_FLAG_GHOST;
                    group.push(idp);
                }
            }
        }
    }

    // -- Reset / defaults ----------------------------------------------------

    /// `RNA_property_reset`: write the default back (whole array when
    /// `index == -1`). Collections cannot be reset.
    pub fn property_reset(&self, ptr: &mut PointerRna, identifier: &str, index: i32) -> bool {
        match self.property_type(ptr, identifier) {
            Some(PROP_BOOLEAN) => {
                if self.property_array_check(ptr, identifier) && index >= 0 {
                    let v = self.property_boolean_get_default_index(ptr, identifier, index as usize);
                    self.property_boolean_set_index(ptr, identifier, index as usize, v);
                } else if self.property_array_check(ptr, identifier) {
                    let v = self.property_boolean_get_default_array(ptr, identifier);
                    self.property_boolean_set_array(ptr, identifier, &v);
                } else {
                    let v = self.property_boolean_get_default(ptr, identifier);
                    self.property_boolean_set(ptr, identifier, v);
                }
                true
            }
            Some(PROP_INT) => {
                if self.property_array_check(ptr, identifier) && index >= 0 {
                    let v = self.property_int_get_default_index(ptr, identifier, index as usize);
                    self.property_int_set_index(ptr, identifier, index as usize, v);
                } else if self.property_array_check(ptr, identifier) {
                    let v = self.property_int_get_default_array(ptr, identifier);
                    self.property_int_set_array(ptr, identifier, &v);
                } else {
                    let v = self.property_int_get_default(ptr, identifier);
                    self.property_int_set(ptr, identifier, v);
                }
                true
            }
            Some(PROP_FLOAT) => {
                if self.property_array_check(ptr, identifier) && index >= 0 {
                    let v = self.property_float_get_default_index(ptr, identifier, index as usize);
                    self.property_float_set_index(ptr, identifier, index as usize, v);
                } else if self.property_array_check(ptr, identifier) {
                    let v = self.property_float_get_default_array(ptr, identifier);
                    self.property_float_set_array(ptr, identifier, &v);
                } else {
                    let v = self.property_float_get_default(ptr, identifier);
                    self.property_float_set(ptr, identifier, v);
                }
                true
            }
            Some(PROP_ENUM) => {
                let v = self.property_enum_get_default(ptr, identifier);
                self.property_enum_set(ptr, identifier, v);
                true
            }
            Some(PROP_STRING) => {
                let v = self.property_string_get_default(ptr, identifier);
                self.property_string_set(ptr, identifier, &v);
                true
            }
            Some(PROP_POINTER) => {
                self.store(ptr, identifier, Value::Pointer(None));
                true
            }
            _ => false,
        }
    }

    /// `RNA_property_assign_default`: only scalar int/float IDProps.
    pub fn property_assign_default(&self, ptr: &PointerRna, identifier: &str) -> bool {
        if !self.property_is_idprop(ptr, identifier) || self.property_array_check(ptr, identifier) {
            return false;
        }
        matches!(self.property_type(ptr, identifier), Some(PROP_INT) | Some(PROP_FLOAT))
    }

    pub fn property_raw_type(&self, ptr: &PointerRna, identifier: &str) -> RawType {
        match self.property_type(ptr, identifier) {
            Some(PROP_BOOLEAN) => RawType::Bool,
            Some(PROP_INT) | Some(PROP_ENUM) => {
                if self.property_subtype(ptr, identifier) == PROP_UNSIGNED {
                    RawType::UInt
                } else {
                    RawType::Int
                }
            }
            Some(PROP_FLOAT) => RawType::Float,
            Some(PROP_STRING) => RawType::String,
            Some(PROP_POINTER) | Some(PROP_COLLECTION) => RawType::Pointer,
            _ => RawType::None,
        }
    }

    // -- Stringification -----------------------------------------------------

    pub fn property_as_string(&self, ptr: &PointerRna, identifier: &str) -> String {
        match self.property_type(ptr, identifier) {
            Some(PROP_BOOLEAN) => {
                if self.property_array_check(ptr, identifier) {
                    let items: Vec<String> = self.property_boolean_get_array(ptr, identifier)
                        .iter().map(|b| if *b { "True" } else { "False" }.to_string()).collect();
                    format!("[{}]", items.join(", "))
                } else if self.property_boolean_get(ptr, identifier) {
                    "True".to_string()
                } else {
                    "False".to_string()
                }
            }
            Some(PROP_INT) => {
                if self.property_array_check(ptr, identifier) {
                    let items: Vec<String> = self.property_int_get_array(ptr, identifier)
                        .iter().map(|i| i.to_string()).collect();
                    format!("[{}]", items.join(", "))
                } else {
                    self.property_int_get(ptr, identifier).to_string()
                }
            }
            Some(PROP_FLOAT) => {
                if self.property_array_check(ptr, identifier) {
                    let items: Vec<String> = self.property_float_get_array(ptr, identifier)
                        .iter().map(|f| format!("{f:.6}")).collect();
                    format!("[{}]", items.join(", "))
                } else {
                    format!("{:.6}", self.property_float_get(ptr, identifier))
                }
            }
            Some(PROP_STRING) => format!("'{}'", self.property_string_get(ptr, identifier)),
            Some(PROP_ENUM) => {
                let value = self.property_enum_get(ptr, identifier);
                if self.property_flag(ptr, identifier) & PROP_ENUM_FLAG != 0 {
                    let items = self.property_enum_items(ptr, identifier);
                    let ids: Vec<String> = enum_bitflag_identifiers(&items, value)
                        .iter().map(|s| format!("'{s}'")).collect();
                    format!("{{{}}}", ids.join(", "))
                } else {
                    self.property_enum_identifier(ptr, identifier, value)
                        .map(|s| format!("'{s}'"))
                        .unwrap_or_else(|| value.to_string())
                }
            }
            Some(PROP_POINTER) => {
                let target = self.property_pointer_get(ptr, identifier);
                self.pointer_as_string(&target)
            }
            Some(PROP_COLLECTION) => {
                format!("<collection len={}>", self.property_collection_length(ptr, identifier))
            }
            _ => String::new(),
        }
    }

    pub fn pointer_as_string(&self, ptr: &PointerRna) -> String {
        if ptr.is_null() {
            return "None".to_string();
        }
        match self.struct_name_get_alloc(ptr) {
            Some(name) => format!("<{} '{}'>", ptr.type_name, name),
            None => format!("<{}>", ptr.type_name),
        }
    }

    pub fn pointer_as_string_keywords(&self, ptr: &PointerRna) -> String {
        if ptr.is_null() {
            return "None".to_string();
        }
        let mut parts = Vec::new();
        for prop in self.struct_type_properties(&ptr.type_name.clone()) {
            if prop.flag & PROP_HIDDEN != 0 {
                continue;
            }
            parts.push(format!("{}={}", prop.identifier, self.property_as_string(ptr, &prop.identifier)));
        }
        format!("{}({})", ptr.type_name, parts.join(", "))
    }

    // -- Path resolution (local dotted/indexed subset) ------------------------

    /// Resolve `a.b[2].c` against pointer/collection properties.
    /// Returns the final pointer and optional trailing property name.
    pub fn path_resolve(&self, ptr: &PointerRna, path: &str) -> Option<(PointerRna, Option<String>)> {
        let mut current = ptr.clone();
        let segments: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
        for (idx, segment) in segments.iter().enumerate() {
            let (name, index) = parse_path_segment(segment);
            let is_last = idx + 1 == segments.len();
            match self.property_type(&current, name) {
                Some(PROP_POINTER) => {
                    current = self.property_pointer_get(&current, name);
                    if current.is_null() {
                        return None;
                    }
                }
                Some(PROP_COLLECTION) => {
                    let key = index?;
                    current = self.property_collection_lookup_int(&current, name, key)?;
                }
                Some(_) => {
                    if is_last {
                        return Some((current, Some(name.to_string())));
                    }
                    return None;
                }
                None => return None,
            }
        }
        Some((current, None))
    }

    pub fn path_from_id_check(&self, ptr: &PointerRna, identifier: &str) -> bool {
        ptr.owner_id.is_some() && self.struct_find_property(ptr, identifier).is_some()
    }
}

fn parse_path_segment(segment: &str) -> (&str, Option<i32>) {
    if let Some(open) = segment.find('[') {
        if segment.ends_with(']') {
            let name = &segment[..open];
            let inner = &segment[open + 1..segment.len() - 1];
            if let Ok(idx) = inner.parse::<i32>() {
                return (name, Some(idx));
            }
        }
    }
    (segment, None)
}

// ---------------------------------------------------------------------------
// Function parameters and dispatch.
// ---------------------------------------------------------------------------

impl Registry {
    pub fn function_identifier(&self, type_name: &str, identifier: &str) -> Option<String> {
        self.struct_find_function(type_name, identifier).map(|f| f.identifier.clone())
    }
    pub fn function_flag(&self, type_name: &str, identifier: &str) -> u32 {
        self.struct_find_function(type_name, identifier).map(|f| f.flag).unwrap_or(0)
    }
    pub fn function_defined(&self, type_name: &str, identifier: &str) -> bool {
        self.struct_find_function(type_name, identifier).map(|f| f.is_defined()).unwrap_or(false)
    }
    pub fn function_find_parameter(&self, type_name: &str, func: &str, identifier: &str) -> Option<PropertyDef> {
        self.struct_find_function(type_name, func)
            .and_then(|f| f.params.iter().find(|p| p.identifier == identifier).cloned())
    }
    pub fn parameter_flag(&self, param: &PropertyDef) -> u32 {
        param.parm_flag
    }

    /// Create a parameter list seeded with declared defaults.
    pub fn parameter_list_create(&self, func: &FunctionDef) -> ParameterList {
        let mut list = ParameterList::default();
        for param in &func.params {
            if let Some(default) = &param.default_value {
                list.values.insert(param.identifier.clone(), default.clone());
            }
            if param.array_len < 0 {
                list.dynamic_lengths.insert(param.identifier.clone(), 0);
            }
        }
        list
    }
    pub fn parameter_list_size(&self, func: &FunctionDef) -> usize {
        func.params.len()
    }
    pub fn parameter_list_arg_count(&self, func: &FunctionDef) -> usize {
        func.params.iter().filter(|p| p.parm_flag & PARM_OUTPUT == 0).count()
    }
    pub fn parameter_list_ret_count(&self, func: &FunctionDef) -> usize {
        func.params.iter().filter(|p| p.parm_flag & PARM_OUTPUT != 0).count()
    }
    pub fn parameter_get<'a>(&self, list: &'a ParameterList, identifier: &str) -> Option<&'a Value> {
        list.get(identifier)
    }
    pub fn parameter_set(&self, list: &mut ParameterList, identifier: &str, value: Value) {
        list.set(identifier, value);
    }
    pub fn parameter_dynamic_length_get(&self, list: &ParameterList, identifier: &str) -> i32 {
        list.dynamic_lengths.get(identifier).copied().unwrap_or(0)
    }
    pub fn parameter_dynamic_length_set(&self, list: &mut ParameterList, identifier: &str, length: i32) {
        list.dynamic_lengths.insert(identifier.to_string(), length.max(0));
    }

    /// Dispatch to the registered handler; -1 when undefined.
    pub fn function_call(&self, ptr: &mut PointerRna, func_name: &str, params: &mut ParameterList) -> i32 {
        let handler = self
            .struct_find_function(&ptr.type_name.clone(), func_name)
            .and_then(|f| f.handler);
        match handler {
            Some(handler) => handler(ptr, params),
            None => -1,
        }
    }

    pub fn function_as_string_keywords(&self, type_name: &str, func_name: &str) -> String {
        match self.struct_find_function(type_name, func_name) {
            Some(func) => {
                let args: Vec<String> = func.params.iter()
                    .filter(|p| p.parm_flag & PARM_OUTPUT == 0)
                    .map(|p| p.identifier.clone())
                    .collect();
                format!("{}({})", func.identifier, args.join(", "))
            }
            None => String::new(),
        }
    }
}

// Name-based convenience wrappers (RNA_boolean_get etc. take a name).

impl Registry {
    pub fn boolean_get(&self, ptr: &PointerRna, name: &str) -> bool {
        self.property_boolean_get(ptr, name)
    }
    pub fn boolean_set(&self, ptr: &mut PointerRna, name: &str, value: bool) {
        self.property_boolean_set(ptr, name, value);
    }
    pub fn int_get(&self, ptr: &PointerRna, name: &str) -> i32 {
        self.property_int_get(ptr, name)
    }
    pub fn int_set(&self, ptr: &mut PointerRna, name: &str, value: i32) {
        self.property_int_set(ptr, name, value);
    }
    pub fn float_get(&self, ptr: &PointerRna, name: &str) -> f32 {
        self.property_float_get(ptr, name)
    }
    pub fn float_set(&self, ptr: &mut PointerRna, name: &str, value: f32) {
        self.property_float_set(ptr, name, value);
    }
    pub fn enum_get(&self, ptr: &PointerRna, name: &str) -> i32 {
        self.property_enum_get(ptr, name)
    }
    pub fn enum_set(&self, ptr: &mut PointerRna, name: &str, value: i32) {
        self.property_enum_set(ptr, name, value);
    }
    pub fn enum_set_identifier(&self, ptr: &mut PointerRna, name: &str, identifier: &str) -> bool {
        let items = self.property_enum_items(ptr, name);
        match enum_value_from_identifier(&items, identifier) {
            Some(value) => {
                self.property_enum_set(ptr, name, value);
                true
            }
            None => false,
        }
    }
    pub fn enum_is_equal(&self, ptr: &PointerRna, name: &str, enum_name: &str) -> bool {
        let items = self.property_enum_items(ptr, name);
        enum_value_from_identifier(&items, enum_name)
            .map(|v| v == self.property_enum_get(ptr, name))
            .unwrap_or(false)
    }
    pub fn string_get(&self, ptr: &PointerRna, name: &str) -> String {
        self.property_string_get(ptr, name)
    }
    pub fn string_set(&self, ptr: &mut PointerRna, name: &str, value: &str) {
        self.property_string_set(ptr, name, value);
    }
    pub fn pointer_get(&self, ptr: &PointerRna, name: &str) -> PointerRna {
        self.property_pointer_get(ptr, name)
    }
    pub fn pointer_set(&self, ptr: &mut PointerRna, name: &str, value: PointerRna) -> Result<(), &'static str> {
        self.property_pointer_set(ptr, name, value)
    }
    pub fn collection_length(&self, ptr: &PointerRna, name: &str) -> usize {
        self.property_collection_length(ptr, name)
    }
    pub fn collection_is_empty(&self, ptr: &PointerRna, name: &str) -> bool {
        self.property_collection_is_empty(ptr, name)
    }
    pub fn collection_clear(&self, ptr: &mut PointerRna, name: &str) {
        self.property_collection_clear(ptr, name);
    }
}

/// Warning sink counterpart (`_RNA_warning`): formats, does not print
/// in library use; callers decide where it goes.
pub fn rna_warning(message: &str) -> String {
    format!("RNA warning: {message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_widget() -> Registry {
        let mut reg = Registry::new();
        let mut base = StructDef::new("ID");
        base.flag |= STRUCT_ID;
        let mut name = PropertyDef::new("name", PROP_STRING);
        name.default_value = Some(Value::Str(String::new()));
        base.properties.push(name);
        base.name_property = Some("name".to_string());
        reg.add_struct(base);

        let mut widget = StructDef::new("Widget");
        widget.base = Some("ID".to_string());
        widget.has_system_idprops = true;
        let mut count = PropertyDef::new("count", PROP_INT);
        count.hard_min_int = 0;
        count.hard_max_int = 10;
        count.default_value = Some(Value::Int(3));
        widget.properties.push(count);
        let mut loc = PropertyDef::new("location", PROP_FLOAT);
        loc.array_len = 3;
        loc.subtype = PROP_TRANSLATION;
        loc.default_value = Some(Value::FloatArray(vec![0.0, 0.0, 0.0]));
        widget.properties.push(loc);
        let mut mode = PropertyDef::new("mode", PROP_ENUM);
        mode.enum_items = vec![
            EnumItem::new(0, "OFF", "Off", ""),
            EnumItem::new(1, "", "", ""),
            EnumItem::new(2, "ON", "On", ""),
        ];
        mode.default_value = Some(Value::Enum(0));
        widget.properties.push(mode);
        let mut flags = PropertyDef::new("flags", PROP_ENUM);
        flags.flag |= PROP_ENUM_FLAG;
        flags.enum_items = vec![
            EnumItem::new(1, "A", "A", ""),
            EnumItem::new(2, "B", "B", ""),
        ];
        widget.properties.push(flags);
        let mut child = PropertyDef::new("child", PROP_POINTER);
        child.pointer_type = "Widget".to_string();
        widget.properties.push(child);
        let mut items = PropertyDef::new("items", PROP_COLLECTION);
        items.pointer_type = "Widget".to_string();
        widget.properties.push(items);
        let mut dyn_prop = PropertyDef::new("custom", PROP_INT);
        dyn_prop.flag |= PROP_IDPROPERTY;
        dyn_prop.default_value = Some(Value::Int(7));
        widget.properties.push(dyn_prop);
        reg.add_struct(widget);
        reg.rna_init().unwrap();
        reg
    }

    fn widget_ptr(reg: &Registry) -> PointerRna {
        reg.id_pointer_create(Some("Widget"), "Widget", Instance { name: "Widget".into(), in_bmain: true, ..Default::default() })
    }

    #[test]
    fn typed_access_and_clamping() {
        let reg = registry_with_widget();
        let mut ptr = widget_ptr(&reg);
        assert_eq!(reg.int_get(&ptr, "count"), 3);
        reg.int_set(&mut ptr, "count", 99);
        assert_eq!(reg.int_get(&ptr, "count"), 10);
        reg.property_float_set_array(&mut ptr, "location", &[1.0, 2.0, 3.0]);
        assert_eq!(reg.property_float_get_index(&ptr, "location", 1), 2.0);
        assert_eq!(reg.property_array_item_char(&ptr, "location", 2), 'Z');
        assert_eq!(reg.property_array_item_index(&ptr, "location", 'Y'), 1);
        assert!(reg.property_reset(&mut ptr, "count", -1));
        assert_eq!(reg.int_get(&ptr, "count"), 3);
    }

    #[test]
    fn enum_rules() {
        let reg = registry_with_widget();
        let mut ptr = widget_ptr(&reg);
        reg.enum_set(&mut ptr, "mode", 5); // invalid: unchanged
        assert_eq!(reg.enum_get(&ptr, "mode"), 0);
        assert!(reg.enum_set_identifier(&mut ptr, "mode", "ON"));
        assert!(reg.enum_is_equal(&ptr, "mode", "ON"));
        // Step skips the separator and wraps.
        assert_eq!(reg.property_enum_step(&ptr, "mode", 0, 1), 2);
        assert_eq!(reg.property_enum_step(&ptr, "mode", 2, 1), 0);
        reg.enum_set(&mut ptr, "flags", 1 | 2 | 4);
        assert_eq!(reg.enum_get(&ptr, "flags"), 3);
        assert_eq!(reg.property_as_string(&ptr, "flags"), "{'A', 'B'}");
    }

    #[test]
    fn collections_and_paths() {
        let reg = registry_with_widget();
        let mut ptr = widget_ptr(&reg);
        let a = reg.property_collection_add(&mut ptr, "items");
        let _b = reg.property_collection_add(&mut ptr, "items");
        assert_eq!(reg.collection_length(&ptr, "items"), 2);
        assert!(!a.is_null());
        assert_eq!(reg.property_collection_move(&mut ptr, "items", 0, 1), 1);
        assert!(reg.property_collection_remove(&mut ptr, "items", 0));
        assert!(!reg.property_collection_remove(&mut ptr, "items", 9));
        let (resolved, trailing) = reg.path_resolve(&ptr, "items[0].count").unwrap();
        assert_eq!(trailing.as_deref(), Some("count"));
        assert_eq!(resolved.type_name, "Widget");
    }

    #[test]
    fn idprops_is_set_and_sync() {
        let reg = registry_with_widget();
        let mut ptr = widget_ptr(&reg);
        assert!(!reg.property_is_set(&ptr, "custom"));
        reg.sync_system_properties(&mut ptr);
        // Ghost entry still reads as unset until touched by a write.
        assert!(!reg.property_is_set(&ptr, "custom"));
        reg.int_set(&mut ptr, "custom", 42);
        assert!(reg.property_is_set(&ptr, "custom"));
        reg.property_unset(&mut ptr, "custom");
        assert!(!reg.property_is_set(&ptr, "custom"));
        assert!(reg.property_is_set(&ptr, "count")); // DNA always set
    }

    #[test]
    fn struct_lookup_and_pointers() {
        let reg = registry_with_widget();
        assert!(reg.struct_is_a("Widget", "ID"));
        assert!(reg.struct_is_id("Widget"));
        assert_eq!(reg.struct_base_child_of("Widget", "ID").as_deref(), Some("Widget"));
        assert_eq!(reg.struct_count_properties("Widget"), 8);
        let parent = widget_ptr(&reg);
        let child = reg.pointer_create_with_parent(&parent, "Widget", Some(Instance::default()));
        // ID types carry no ancestors.
        assert!(child.ancestors.is_empty());
        let sub = reg.pointer_create_with_parent(&parent, "UnknownType", Some(Instance::default()));
        assert_eq!(sub.ancestors.len(), 1);
        assert!(reg.pointer_create_with_parent(&parent, "Widget", None).is_null());
    }

    #[test]
    fn editable_and_stringification() {
        let reg = registry_with_widget();
        let mut ptr = widget_ptr(&reg);
        assert!(reg.property_editable(&ptr, "count"));
        assert!(!reg.property_editable(&ptr, "items")); // collection
        reg.string_set(&mut ptr, "name", "Gizmo");
        assert_eq!(reg.pointer_as_string(&ptr), "<Widget 'Gizmo'>");
        assert!(reg.pointer_as_string_keywords(&ptr).contains("count=3"));
        if let Some(inst) = ptr.data_mut() {
            inst.is_linked = true;
        }
        assert!(!reg.property_editable(&ptr, "count"));
    }
}
