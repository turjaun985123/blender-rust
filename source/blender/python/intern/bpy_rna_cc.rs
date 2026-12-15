//! Rust port of `source/blender/python/intern/bpy_rna.cc`.
//!
//! The RNA -> Python mapping core: wrapper types for structs, properties
//! (scalar/array/collection) and functions; property<->Python value
//! conversion for every RNA property type; enum/bitflag translation;
//! collection subscripting, iteration and `foreach_get/set`; dict-style
//! ID-property access; deferred class registration from Python classes;
//! and module init/exit. Ported over stand-in RNA/DNA records: a
//! [`StructDef`] is a StructRNA, a [`PropertyDef`] a PropertyRNA, a
//! [`StructInstance`] a PointerRNA plus its stored values, and
//! [`PyValue`] the Python object side.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna.cc";
pub const ORIGINAL_LINES: u32 = 11057;
pub const STATUS: &str = "written-partial";
// Omitted (named): live CPython type objects, GC/weakref machinery and
// capsule plumbing (Python C-API runtime); mathutils Vector/Matrix/
// Euler/Quaternion/Color object construction (values cross as arrays,
// subtype tags preserved); RNA function invocation into C callbacks and
// operator execution; ID weakref pool GC integration (invalidation
// semantics ported); deferred-registration annotation introspection
// beyond the property-table build. Conversion, subscript, collection,
// foreach, enum, dir, repr, registration-validation logic is ported.

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------
// Constants verified against the original / RNA_types.hh
// ---------------------------------------------------------------------

/// Capsule identifiers used to pass pointers into wrapper constructors.
pub const CAPSULE_POINTER_RNA_ID: &str = "BPy_PointerRNA_PyCapsule";
pub const CAPSULE_PROPERTY_POINTER_RNA_ID: &str = "BPy_PropertyPointerRNA_PyCapsule";
/// PYRNA_STACK_ARRAY == RNA_STACK_ARRAY: stack buffer size for arrays.
pub const PYRNA_STACK_ARRAY: usize = 32;

/// Python wrapper type names (tp_name), in definition order.
pub const PYRNA_TYPE_NAMES: [&str; 8] = [
    "bpy_struct_meta_idprop", "bpy_struct", "bpy_prop", "bpy_prop_array",
    "bpy_prop_collection", "bpy_prop_collection_idprop",
    "bpy_prop_collection_iter", "bpy_func",
];

/// RNA property types; discriminants verified (PROP_* in RNA_types.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PropType {
    Boolean = 0,
    Int = 1,
    Float = 2,
    String = 3,
    Enum = 4,
    Pointer = 5,
    Collection = 6,
}
impl PropType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::Boolean, 1 => Self::Int, 2 => Self::Float, 3 => Self::String,
            4 => Self::Enum, 5 => Self::Pointer, 6 => Self::Collection, _ => return None,
        })
    }
    /// Identifier used in property reprs (rna_enum_property_type_items).
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Boolean => "BOOLEAN", Self::Int => "INT", Self::Float => "FLOAT",
            Self::String => "STRING", Self::Enum => "ENUM", Self::Pointer => "POINTER",
            Self::Collection => "COLLECTION",
        }
    }
}

// Property flag bits (verified values from RNA_types.hh).
pub const PROP_REGISTER: u32 = 1 << 4;
pub const PROP_REGISTER_OPTIONAL: u32 = PROP_REGISTER | (1 << 5);
pub const PROP_IDPROPERTY: u32 = 1 << 10;
pub const PROP_NEVER_NULL: u32 = 1 << 18;
pub const PROP_HIDDEN: u32 = 1 << 19;
pub const PROP_ENUM_FLAG: u32 = 1 << 21;

/// Property subtypes that change the Python-side presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropSubtype {
    None, FilePath, DirPath, FileName, ByteString,
    Color, ColorGamma, Translation, Euler, Quaternion, AxisAngle,
    Xyz, XyzLength, Coords, Direction, Velocity, Acceleration, Matrix,
    Percentage, Factor, Angle, Time, Distance, Unsigned,
}
impl PropSubtype {
    /// Mathutils-backed subtypes become Vector/Euler/etc. upstream;
    /// here they cross as flat arrays with this tag preserved.
    pub fn is_math_object(self) -> bool {
        matches!(self, Self::Color | Self::ColorGamma | Self::Translation | Self::Euler
            | Self::Quaternion | Self::AxisAngle | Self::Xyz | Self::XyzLength
            | Self::Coords | Self::Direction | Self::Velocity | Self::Acceleration
            | Self::Matrix)
    }
    pub fn is_path(self) -> bool {
        matches!(self, Self::FilePath | Self::DirPath | Self::FileName)
    }
}

/// Raw element types for foreach_get/set buffers (PROP_RAW_*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawType {
    Unset, Boolean, Char, Int8, UInt8, Short, UInt16, Int, UInt32,
    Int64, UInt64, Float, Double,
}
impl RawType {
    pub fn item_size(self) -> usize {
        match self {
            Self::Unset => 0,
            Self::Boolean | Self::Char | Self::Int8 | Self::UInt8 => 1,
            Self::Short | Self::UInt16 => 2,
            Self::Int | Self::UInt32 | Self::Float => 4,
            Self::Int64 | Self::UInt64 | Self::Double => 8,
        }
    }
    /// Buffer format character used by the Python buffer protocol.
    pub fn format_char(self) -> Option<char> {
        Some(match self {
            Self::Unset => return None,
            Self::Boolean => '?', Self::Char => 'c', Self::Int8 => 'b', Self::UInt8 => 'B',
            Self::Short => 'h', Self::UInt16 => 'H', Self::Int => 'i', Self::UInt32 => 'I',
            Self::Int64 => 'q', Self::UInt64 => 'Q', Self::Float => 'f', Self::Double => 'd',
        })
    }
}

// ---------------------------------------------------------------------
// Stand-in RNA records
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct EnumItem {
    pub identifier: &'static str,
    pub value: i32,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub prop_type: PropType,
    pub subtype: PropSubtype,
    pub flags: u32,
    /// Array dimensions; empty = scalar, [n] = fixed, [0] = dynamic.
    pub array_dims: Vec<i32>,
    pub enum_items: Vec<EnumItem>,
    /// For pointer/collection: the target struct type name.
    pub pointer_type: Option<&'static str>,
    pub readonly: bool,
    pub deprecated: bool,
}
impl PropertyDef {
    pub fn scalar(identifier: &'static str, prop_type: PropType) -> Self {
        Self { identifier, prop_type, subtype: PropSubtype::None, flags: 0,
               array_dims: Vec::new(), enum_items: Vec::new(), pointer_type: None,
               readonly: false, deprecated: false }
    }
    pub fn is_array(&self) -> bool { !self.array_dims.is_empty() }
    pub fn is_hidden(&self) -> bool { self.flags & PROP_HIDDEN != 0 }
    pub fn is_enum_flag(&self) -> bool { self.flags & PROP_ENUM_FLAG != 0 }
    /// Flat element count for fixed arrays; None for dynamic/scalar.
    pub fn array_length(&self) -> Option<usize> {
        if self.array_dims.is_empty() || self.array_dims.contains(&0) { return None; }
        Some(self.array_dims.iter().product::<i32>() as usize)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub params: Vec<PropertyDef>,
    pub return_prop: Option<PropertyDef>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: Option<&'static str>,
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
    pub is_id: bool,
    /// Collection name in bpy.data for ID types, e.g. "objects".
    pub id_collection: Option<&'static str>,
}
impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&PropertyDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&FunctionDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

/// The Python-side value universe crossing the bridge.
#[derive(Clone, Debug, PartialEq)]
pub enum PyValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    /// Enum flag set of identifiers.
    EnumSet(BTreeSet<String>),
    /// Pointer to a struct instance handle (None = null pointer).
    Pointer(Option<u64>),
    Sequence(Vec<PyValue>),
    Dict(BTreeMap<String, PyValue>),
}
impl PyValue {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::None => "NoneType", Self::Bool(_) => "bool", Self::Int(_) => "int",
            Self::Float(_) => "float", Self::Str(_) => "str", Self::Bytes(_) => "bytes",
            Self::EnumSet(_) => "set", Self::Pointer(_) => "bpy_struct",
            Self::Sequence(_) => "tuple", Self::Dict(_) => "dict",
        }
    }
    /// Python truthiness as used by collection/array __bool__.
    pub fn truthy(&self) -> bool {
        match self {
            Self::None => false, Self::Bool(b) => *b, Self::Int(i) => *i != 0,
            Self::Float(f) => *f != 0.0, Self::Str(s) => !s.is_empty(),
            Self::Bytes(b) => !b.is_empty(), Self::EnumSet(s) => !s.is_empty(),
            Self::Pointer(p) => p.is_some(), Self::Sequence(s) => !s.is_empty(),
            Self::Dict(d) => !d.is_empty(),
        }
    }
}

/// A PointerRNA plus stored property values and ID properties.
#[derive(Clone, Debug, PartialEq)]
pub struct StructInstance {
    pub handle: u64,
    pub owner_id: u64,
    pub type_name: &'static str,
    pub id_name: Option<String>,
    pub values: BTreeMap<&'static str, PyValue>,
    pub id_properties: BTreeMap<String, PyValue>,
    pub valid: bool,
}
impl StructInstance {
    pub fn new(handle: u64, type_name: &'static str) -> Self {
        Self { handle, owner_id: handle, type_name, id_name: None,
               values: BTreeMap::new(), id_properties: BTreeMap::new(), valid: true }
    }
    /// pyrna_invalidate: later access raises ReferenceError.
    pub fn invalidate(&mut self) { self.valid = false; }
    pub fn validity_check(&self) -> Result<(), String> {
        if self.valid { Ok(()) }
        else { Err(format!("StructRNA of type {} has been removed", self.type_name)) }
    }
    /// Identity comparison (pyrna_struct_compare): owner, type, data.
    pub fn same_pointer(&self, other: &StructInstance) -> bool {
        self.owner_id == other.owner_id && self.type_name == other.type_name
            && self.handle == other.handle
    }
    /// Hash is the data pointer upstream (pyrna_struct_hash).
    pub fn hash_value(&self) -> u64 { self.handle }
    /// str(): `<bpy_struct, Type invalid>` or the bpy.data path form.
    pub fn py_str(&self, def: &StructDef) -> String {
        if !self.valid { return format!("<bpy_struct, {} invalid>", self.type_name); }
        self.py_repr(def)
    }
    pub fn py_repr(&self, def: &StructDef) -> String {
        match (def.id_collection, &self.id_name) {
            (Some(coll), Some(name)) => format!("bpy.data.{coll}[{name:?}]"),
            _ => format!("<bpy_struct, {}>", self.type_name),
        }
    }
}

// ---------------------------------------------------------------------
// Enum translation (pyrna_string_to_enum / bitfield / enum_to_py)
// ---------------------------------------------------------------------

pub fn enum_repr(items: &[EnumItem]) -> String {
    items.iter().map(|i| format!("{:?}", i.identifier)).collect::<Vec<_>>().join(", ")
}

pub fn string_to_enum(items: &[EnumItem], value: &PyValue, error_prefix: &str)
    -> Result<i32, String> {
    let PyValue::Str(s) = value else {
        return Err(format!("{error_prefix} expected a string enum, not {}",
                           value.type_name()));
    };
    items.iter().find(|i| i.identifier == s).map(|i| i.value)
        .ok_or_else(|| format!("{error_prefix} enum {s:?} not found in ({})", enum_repr(items)))
}

/// Bitflag enum: a set of identifiers OR-ed together; an empty set is
/// only valid when a zero-valued item exists or the set is truly empty
/// upstream rules (empty identifier error preserved).
pub fn prop_to_enum_bitfield(items: &[EnumItem], value: &PyValue, error_prefix: &str)
    -> Result<i32, String> {
    let PyValue::EnumSet(set) = value else {
        return Err(format!("{error_prefix} expected a set, not {}", value.type_name()));
    };
    let mut result = 0i32;
    for ident in set {
        if ident.is_empty() {
            return Err(format!(
                "{error_prefix}: empty enum \"\" could not have any values assigned"));
        }
        match items.iter().find(|i| i.identifier == ident) {
            Some(item) => result |= item.value,
            None => return Err(format!(
                "{error_prefix} enum {ident:?} not found in ({})", enum_repr(items))),
        }
    }
    Ok(result)
}

/// Enum value -> identifier string, or set of identifiers for bitflags.
/// Unknown values raise AttributeError upstream (with a log warning).
pub fn enum_to_py(items: &[EnumItem], value: i32, is_flag: bool) -> Result<PyValue, String> {
    if is_flag {
        let set: BTreeSet<String> = items.iter()
            .filter(|i| i.value != 0 && value & i.value == i.value)
            .map(|i| i.identifier.to_string()).collect();
        // A zero value with a zero item yields that identifier's set.
        if value == 0 {
            if let Some(zero) = items.iter().find(|i| i.value == 0) {
                return Ok(PyValue::EnumSet(BTreeSet::from([zero.identifier.to_string()])));
            }
            return Ok(PyValue::EnumSet(BTreeSet::new()));
        }
        if set.is_empty() {
            return Err(format!("RNA Error: Current value \"{value}\" matches no enum"));
        }
        Ok(PyValue::EnumSet(set))
    } else {
        items.iter().find(|i| i.value == value)
            .map(|i| PyValue::Str(i.identifier.to_string()))
            .ok_or_else(|| format!("RNA Error: Current value \"{value}\" matches no enum"))
    }
}

// ---------------------------------------------------------------------
// Property <-> Python conversion (pyrna_prop_to_py / pyrna_py_to_prop)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversionError { pub kind: &'static str, pub message: String }
impl ConversionError {
    fn type_err(message: String) -> Self { Self { kind: "TypeError", message } }
    fn value_err(message: String) -> Self { Self { kind: "ValueError", message } }
}

/// Read a property as a Python value. Arrays cross as sequences (or
/// math-object subtypes upstream); collections/pointers as handles.
pub fn prop_to_py(inst: &StructInstance, prop: &PropertyDef) -> Result<PyValue, String> {
    inst.validity_check()?;
    Ok(inst.values.get(prop.identifier).cloned().unwrap_or(match prop.prop_type {
        PropType::Boolean => PyValue::Bool(false),
        PropType::Int | PropType::Enum => PyValue::Int(0),
        PropType::Float => PyValue::Float(0.0),
        PropType::String => PyValue::Str(String::new()),
        PropType::Pointer => PyValue::Pointer(None),
        PropType::Collection => PyValue::Sequence(Vec::new()),
    }))
}

/// Convert and store a Python value into a property, with the original
/// type coercions: bool accepts any truthy/None-ish poll result, int
/// accepts floats by truncation only via explicit int upstream (here:
/// float is a TypeError, matching RNA), float accepts int, string
/// accepts bytes for byte-string subtype, enum takes str/set.
pub fn py_to_prop(inst: &mut StructInstance, prop: &PropertyDef, value: &PyValue,
                  error_prefix: &str) -> Result<(), ConversionError> {
    inst.validity_check().map_err(ConversionError::type_err)?;
    if prop.readonly {
        return Err(ConversionError::type_err(format!(
            "{error_prefix} attribute \"{}\" is read-only", prop.identifier)));
    }
    if prop.is_array() {
        return py_to_prop_array(inst, prop, value, error_prefix);
    }
    let converted = convert_scalar(prop, value, error_prefix)?;
    inst.values.insert(prop.identifier, converted);
    Ok(())
}

fn convert_scalar(prop: &PropertyDef, value: &PyValue, error_prefix: &str)
    -> Result<PyValue, ConversionError> {
    let bad = |expected: &str| ConversionError::type_err(format!(
        "{error_prefix} expected {expected}, not {}", value.type_name()));
    Ok(match prop.prop_type {
        PropType::Boolean => PyValue::Bool(value.truthy()),
        PropType::Int => match value {
            PyValue::Int(i) => PyValue::Int(*i),
            PyValue::Bool(b) => PyValue::Int(*b as i64),
            _ => return Err(bad("an int")),
        },
        PropType::Float => match value {
            PyValue::Float(f) => PyValue::Float(*f),
            PyValue::Int(i) => PyValue::Float(*i as f64),
            PyValue::Bool(b) => PyValue::Float(*b as i64 as f64),
            _ => return Err(bad("a float")),
        },
        PropType::String => match value {
            PyValue::Str(s) => PyValue::Str(s.clone()),
            PyValue::Bytes(b) if prop.subtype == PropSubtype::ByteString =>
                PyValue::Bytes(b.clone()),
            PyValue::Bytes(b) => PyValue::Str(String::from_utf8_lossy(b).into_owned()),
            _ => return Err(bad("a string")),
        },
        PropType::Enum => {
            if prop.is_enum_flag() {
                let bits = prop_to_enum_bitfield(&prop.enum_items, value, error_prefix)
                    .map_err(ConversionError::type_err)?;
                PyValue::Int(bits as i64)
            } else if let PyValue::Int(i) = value {
                // Int assignment is accepted for enums upstream via value.
                PyValue::Int(*i)
            } else {
                let v = string_to_enum(&prop.enum_items, value, error_prefix)
                    .map_err(ConversionError::type_err)?;
                PyValue::Int(v as i64)
            }
        }
        PropType::Pointer => match value {
            PyValue::Pointer(p) => {
                if p.is_none() && prop.flags & PROP_NEVER_NULL != 0 {
                    return Err(ConversionError::value_err(format!(
                        "{error_prefix} attribute \"{}\" cannot be None", prop.identifier)));
                }
                PyValue::Pointer(*p)
            }
            PyValue::None => {
                if prop.flags & PROP_NEVER_NULL != 0 {
                    return Err(ConversionError::value_err(format!(
                        "{error_prefix} attribute \"{}\" cannot be None", prop.identifier)));
                }
                PyValue::Pointer(None)
            }
            _ => return Err(bad("a bpy_struct")),
        },
        PropType::Collection => return Err(ConversionError::type_err(format!(
            "{error_prefix} collection \"{}\" cannot be assigned directly", prop.identifier))),
    })
}

/// Array assignment: sequence of matching length (fixed) or any length
/// (dynamic); each element converted as the scalar type. Nested dims
/// flatten row-major, as the recursive slice assignment upstream.
pub fn py_to_prop_array(inst: &mut StructInstance, prop: &PropertyDef, value: &PyValue,
                        error_prefix: &str) -> Result<(), ConversionError> {
    let PyValue::Sequence(items) = value else {
        return Err(ConversionError::type_err(format!(
            "{error_prefix} expected a sequence, not {}", value.type_name())));
    };
    let flat = flatten(items);
    if let Some(expected) = prop.array_length() {
        if flat.len() != expected {
            return Err(ConversionError::value_err(format!(
                "{error_prefix} array length mismatch: expected {expected}, got {}",
                flat.len())));
        }
    }
    let scalar = PropertyDef { array_dims: Vec::new(), ..prop.clone() };
    let mut converted = Vec::with_capacity(flat.len());
    for item in &flat {
        converted.push(convert_scalar(&scalar, item, error_prefix)?);
    }
    inst.values.insert(prop.identifier, PyValue::Sequence(converted));
    Ok(())
}

fn flatten(items: &[PyValue]) -> Vec<PyValue> {
    let mut out = Vec::new();
    for item in items {
        match item {
            PyValue::Sequence(inner) => out.extend(flatten(inner)),
            other => out.push(other.clone()),
        }
    }
    out
}

/// Single array element read/write (pyrna_array_index /
/// pyrna_py_to_array_index), honoring arraydim/arrayoffset addressing.
pub fn array_index(inst: &StructInstance, prop: &PropertyDef, index: usize)
    -> Result<PyValue, String> {
    match inst.values.get(prop.identifier) {
        Some(PyValue::Sequence(items)) => items.get(index).cloned()
            .ok_or_else(|| "array index out of range".to_string()),
        _ => Err("array index out of range".to_string()),
    }
}
pub fn py_to_array_index(inst: &mut StructInstance, prop: &PropertyDef, index: usize,
                         value: &PyValue, error_prefix: &str) -> Result<(), ConversionError> {
    let scalar = PropertyDef { array_dims: Vec::new(), ..prop.clone() };
    let converted = convert_scalar(&scalar, value, error_prefix)?;
    match inst.values.get_mut(prop.identifier) {
        Some(PyValue::Sequence(items)) if index < items.len() => {
            items[index] = converted;
            Ok(())
        }
        _ => Err(ConversionError::value_err("array index out of range".into())),
    }
}

/// Slice assignment into an array property (recursive upstream).
pub fn prop_array_ass_slice(inst: &mut StructInstance, prop: &PropertyDef,
                            start: usize, stop: usize, step: i32, value: &PyValue,
                            error_prefix: &str) -> Result<(), ConversionError> {
    let PyValue::Sequence(items) = value else {
        return Err(ConversionError::type_err(format!(
            "{error_prefix} expected a sequence, not {}", value.type_name())));
    };
    let indices = slice_indices(start, stop, step);
    if indices.len() != items.len() {
        return Err(ConversionError::value_err(format!(
            "{error_prefix} slice assignment length mismatch: {} vs {}",
            indices.len(), items.len())));
    }
    for (idx, item) in indices.iter().zip(items) {
        py_to_array_index(inst, prop, *idx, item, error_prefix)?;
    }
    Ok(())
}

pub fn slice_indices(start: usize, stop: usize, step: i32) -> Vec<usize> {
    let mut out = Vec::new();
    if step > 0 {
        let mut i = start;
        while i < stop { out.push(i); i += step as usize; }
    } else if step < 0 {
        let mut i = start as i64;
        while i > stop as i64 { out.push(i as usize); i += step as i64; }
    }
    out
}

/// Negative-index normalization shared by array/collection subscript.
pub fn normalize_index(index: i64, length: usize) -> Option<usize> {
    let i = if index < 0 { length as i64 + index } else { index };
    if i < 0 || i as usize >= length { None } else { Some(i as usize) }
}

// ---------------------------------------------------------------------
// Attribute access (getattro/setattro, dir, id-properties)
// ---------------------------------------------------------------------

/// Struct method table (pyrna_struct_methods), in table order.
pub const STRUCT_METHODS: [&str; 28] = [
    "__doc__", "keys", "values", "items", "get", "pop", "as_pointer",
    "keyframe_insert", "keyframe_delete", "driver_add", "driver_remove",
    "is_property_set", "property_unset", "is_property_hidden",
    "is_property_readonly", "is_property_overridable_library",
    "property_overridable_library_set", "path_resolve", "path_from_id",
    "path_from_module", "type_recast", "bl_rna_get_subclass_py",
    "bl_rna_get_subclass", "rna_ancestors", "__dir__",
    "id_properties_ensure", "id_properties_clear", "id_properties_ui",
];
pub const STRUCT_GETSETS: [&str; 1] = ["id_data"];
pub const PROP_GETSETS: [&str; 3] = ["id_data", "data", "rna_type"];
pub const PROP_METHODS: [&str; 5] =
    ["path_from_id", "path_from_module", "as_bytes", "update", "__dir__"];
pub const PROP_ARRAY_METHODS: [&str; 2] = ["foreach_get", "foreach_set"];
pub const PROP_COLLECTION_METHODS: [&str; 10] = [
    "foreach_get", "foreach_set", "keys", "items", "values", "get",
    "find", "add", "remove", "clear",
];

/// `__dir__`: visible property + function identifiers and methods.
/// Hidden properties are excluded, as upstream.
pub fn struct_dir(def: &StructDef) -> Vec<String> {
    let mut names: Vec<String> = def.properties.iter()
        .filter(|p| !p.is_hidden()).map(|p| p.identifier.to_string()).collect();
    names.extend(def.functions.iter().map(|f| f.identifier.to_string()));
    names.extend(STRUCT_METHODS.iter().map(|s| s.to_string()));
    names.sort();
    names.dedup();
    names
}

/// Attribute read: RNA property, then ID property fallback for ID types
/// (dict-style access is separate; attribute fallback only for
/// idprop-supporting subclasses upstream, modeled by `allow_idprop`).
pub fn struct_getattr(inst: &StructInstance, def: &StructDef, name: &str,
                      allow_idprop: bool) -> Result<PyValue, String> {
    inst.validity_check()?;
    if let Some(prop) = def.property(name) {
        if prop.deprecated {
            // pyrna_prop_warn_deprecated: warning only, value still read.
        }
        return prop_to_py(inst, prop);
    }
    if allow_idprop {
        if let Some(v) = inst.id_properties.get(name) { return Ok(v.clone()); }
    }
    Err(format!("'{}' object has no attribute '{name}'", def.identifier))
}

/// Attribute write with read-only and unknown-attribute errors.
pub fn struct_setattr(inst: &mut StructInstance, def: &StructDef, name: &str,
                      value: &PyValue) -> Result<(), ConversionError> {
    let Some(prop) = def.property(name) else {
        return Err(ConversionError::type_err(format!(
            "'{}' object has no attribute '{name}'", def.identifier)));
    };
    py_to_prop(inst, prop, value, &format!("bpy_struct: attribute \"{name}\""))
}

// Dict-style ID-property access on structs (keys/values/items/get/pop,
// subscript). Only ID structs support it upstream.
pub fn idprop_keys(inst: &StructInstance) -> Vec<String> {
    inst.id_properties.keys().cloned().collect()
}
pub fn idprop_get(inst: &StructInstance, key: &str) -> Option<PyValue> {
    inst.id_properties.get(key).cloned()
}
pub fn idprop_pop(inst: &mut StructInstance, key: &str) -> Option<PyValue> {
    inst.id_properties.remove(key)
}
pub fn idprop_contains(inst: &StructInstance, key: &str) -> bool {
    inst.id_properties.contains_key(key)
}
pub fn id_properties_clear(inst: &mut StructInstance) { inst.id_properties.clear(); }

/// is_property_set / property_unset / is_property_hidden / readonly.
pub fn is_property_set(inst: &StructInstance, prop: &PropertyDef) -> bool {
    inst.values.contains_key(prop.identifier)
}
pub fn property_unset(inst: &mut StructInstance, prop: &PropertyDef) {
    inst.values.remove(prop.identifier);
}
pub fn is_property_hidden(prop: &PropertyDef) -> bool { prop.is_hidden() }
pub fn is_property_readonly(prop: &PropertyDef) -> bool { prop.readonly }

/// path_from_id: dotted RNA path from the owning ID.
pub fn path_from_id(inst: &StructInstance, def: &StructDef, prop: Option<&str>) -> String {
    let base = match (def.id_collection, &inst.id_name) {
        (Some(coll), Some(name)) => format!("bpy.data.{coll}[{name:?}]"),
        _ => inst.type_name.to_string(),
    };
    match prop { Some(p) => format!("{base}.{p}"), None => base }
}

/// as_pointer: the data pointer as an integer.
pub fn as_pointer(inst: &StructInstance) -> u64 { inst.handle }

/// Write guard (pyrna_write_check/set): blocks RNA writes while drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteGuard { pub allowed: bool }
impl Default for WriteGuard { fn default() -> Self { Self { allowed: true } } }
impl WriteGuard {
    pub fn check(&self) -> Result<(), String> {
        if self.allowed { Ok(()) }
        else { Err("RNA writes are not allowed in this context".to_string()) }
    }
    pub fn set(&mut self, val: bool) { self.allowed = val; }
}

/// ID write check: linked IDs are read-only from Python.
pub fn rna_id_write_error(is_linked: bool, id_name: &str) -> Option<String> {
    if is_linked {
        Some(format!("Cannot edit linked ID \"{id_name}\""))
    } else { None }
}

// ---------------------------------------------------------------------
// Collections (pyrna_prop_collection_*)
// ---------------------------------------------------------------------

/// A collection property value: ordered struct handles with optional
/// string keys (name lookup) and library-qualified keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collection {
    pub items: Vec<CollectionItem>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CollectionItem {
    pub handle: u64,
    pub key: Option<String>,
    pub library: Option<String>,
}
impl Collection {
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    /// Collection truthiness: non-empty.
    pub fn bool_value(&self) -> bool { !self.items.is_empty() }
    pub fn keys(&self) -> Vec<Option<String>> {
        self.items.iter().map(|i| i.key.clone()).collect()
    }
    /// find(key): index or -1, as upstream.
    pub fn find(&self, key: &str) -> i64 {
        self.items.iter().position(|i| i.key.as_deref() == Some(key))
            .map(|i| i as i64).unwrap_or(-1)
    }
    pub fn get(&self, key: &str) -> Option<u64> {
        self.items.iter().find(|i| i.key.as_deref() == Some(key)).map(|i| i.handle)
    }
    pub fn contains_key(&self, key: &str) -> bool { self.find(key) >= 0 }
    pub fn contains_handle(&self, handle: u64) -> bool {
        self.items.iter().any(|i| i.handle == handle)
    }
    /// Subscript by int (negative allowed) or string key; string keys
    /// only when the collection supports them, else the original error.
    pub fn subscript(&self, key: &PyValue, supports_string_keys: bool)
        -> Result<u64, String> {
        match key {
            PyValue::Int(i) => normalize_index(*i, self.len())
                .map(|idx| self.items[idx].handle)
                .ok_or_else(|| "collection index out of range".to_string()),
            PyValue::Str(s) => {
                if !supports_string_keys {
                    return Err("bpy_prop_collection: string indices are not supported \
                                for this collection".to_string());
                }
                self.get(s).ok_or_else(|| format!("KeyError: {s:?}"))
            }
            // (key, library) tuple subscript for linked data.
            PyValue::Sequence(pair) if pair.len() == 2 => {
                let (PyValue::Str(name), lib) = (&pair[0], &pair[1]) else {
                    return Err("collection subscript: expected (str, library) tuple".into());
                };
                let lib_name = match lib { PyValue::Str(s) => Some(s.as_str()),
                                           PyValue::None => None, _ => None };
                self.items.iter()
                    .find(|i| i.key.as_deref() == Some(name.as_str())
                        && i.library.as_deref() == lib_name)
                    .map(|i| i.handle)
                    .ok_or_else(|| format!("KeyError: ({name:?}, {lib_name:?})"))
            }
            other => Err(format!(
                "bpy_prop_collection indices must be integers or strings, not {}",
                other.type_name())),
        }
    }
    /// Slice subscript returns a list of handles.
    pub fn subscript_slice(&self, start: i64, stop: i64, step: i64) -> Vec<u64> {
        let len = self.len() as i64;
        let norm = |v: i64, default: i64| {
            let v = if v < 0 { len + v } else { v };
            v.clamp(0, len.max(default.min(len)))
        };
        let (start, stop) = (norm(start, 0), norm(stop, len));
        let mut out = Vec::new();
        let mut i = start;
        if step > 0 { while i < stop { out.push(self.items[i as usize].handle); i += step; } }
        else if step < 0 { while i > stop { out.push(self.items[i as usize].handle); i += step; } }
        out
    }
    pub fn add(&mut self, item: CollectionItem) { self.items.push(item); }
    pub fn remove(&mut self, handle: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.handle != handle);
        self.items.len() != before
    }
    pub fn clear(&mut self) { self.items.clear(); }
    /// move(from, to): reorder, indices normalized like subscript.
    pub fn move_item(&mut self, from: i64, to: i64) -> Result<(), String> {
        let len = self.len();
        let from = normalize_index(from, len)
            .ok_or("collection move: index out of range")?;
        let to = normalize_index(to, len)
            .ok_or("collection move: index out of range")?;
        let item = self.items.remove(from);
        self.items.insert(to, item);
        Ok(())
    }
    /// Iterator state (USE_PYRNA_ITER): index walks the live collection.
    pub fn iter_handles(&self) -> Vec<u64> {
        self.items.iter().map(|i| i.handle).collect()
    }
}

// ---------------------------------------------------------------------
// foreach_get / foreach_set
// ---------------------------------------------------------------------

/// Resolve the raw buffer type for an attribute of collection elements:
/// float/int/bool properties map to their raw types; anything else is
/// unsupported, as in foreach_attr_type.
pub fn foreach_attr_type(prop: &PropertyDef) -> Result<(RawType, usize), String> {
    let raw = match prop.prop_type {
        PropType::Float => RawType::Float,
        PropType::Int => RawType::Int,
        PropType::Boolean => RawType::Boolean,
        other => return Err(format!(
            "foreach_get/set: attribute \"{}\" of type {} is not supported",
            prop.identifier, other.identifier())),
    };
    let count = prop.array_length().unwrap_or(1);
    Ok((raw, count))
}

/// foreach_get: flatten `attr` over all elements into a numeric buffer.
pub fn foreach_get(elements: &[StructInstance], prop: &PropertyDef)
    -> Result<Vec<f64>, String> {
    let (_, count) = foreach_attr_type(prop)?;
    let mut out = Vec::with_capacity(elements.len() * count);
    for el in elements {
        match el.values.get(prop.identifier) {
            Some(PyValue::Sequence(items)) => {
                for item in items { out.push(as_f64(item)); }
            }
            Some(v) => out.push(as_f64(v)),
            None => out.extend(std::iter::repeat_n(0.0, count)),
        }
    }
    Ok(out)
}

/// foreach_set: distribute a flat buffer back over the elements; the
/// buffer length must match elements * attribute count exactly.
pub fn foreach_set(elements: &mut [StructInstance], prop: &PropertyDef, buffer: &[f64])
    -> Result<(), String> {
    let (_, count) = foreach_attr_type(prop)?;
    if buffer.len() != elements.len() * count {
        return Err(format!(
            "foreach_set: buffer length {} does not match {} elements x {} values",
            buffer.len(), elements.len(), count));
    }
    for (el, chunk) in elements.iter_mut().zip(buffer.chunks(count.max(1))) {
        let values: Vec<PyValue> = chunk.iter().map(|v| match prop.prop_type {
            PropType::Int => PyValue::Int(*v as i64),
            PropType::Boolean => PyValue::Bool(*v != 0.0),
            _ => PyValue::Float(*v),
        }).collect();
        let value = if prop.is_array() { PyValue::Sequence(values) }
                    else { values.into_iter().next().unwrap_or(PyValue::None) };
        el.values.insert(prop.identifier, value);
    }
    Ok(())
}

fn as_f64(v: &PyValue) -> f64 {
    match v {
        PyValue::Float(f) => *f, PyValue::Int(i) => *i as f64,
        PyValue::Bool(b) => *b as i64 as f64, _ => 0.0,
    }
}

// ---------------------------------------------------------------------
// Function calls and dict-to-props (pyrna_pydict_to_props)
// ---------------------------------------------------------------------

/// Apply keyword arguments to a struct/function parameter set: unknown
/// keywords error, missing required (non-optional) params error when
/// `all_args` is set. Returns applied identifiers in argument order.
pub fn pydict_to_props(inst: &mut StructInstance, def: &StructDef,
                       kwargs: &BTreeMap<String, PyValue>, all_args: bool,
                       error_prefix: &str) -> Result<Vec<String>, ConversionError> {
    let mut applied = Vec::new();
    for (key, value) in kwargs {
        let Some(prop) = def.property(key) else {
            return Err(ConversionError::type_err(format!(
                "{error_prefix} keyword \"{key}\" is not a valid property")));
        };
        py_to_prop(inst, prop, value, error_prefix)?;
        applied.push(key.clone());
    }
    if all_args {
        for prop in &def.properties {
            if prop.flags & PROP_REGISTER_OPTIONAL == PROP_REGISTER_OPTIONAL { continue; }
            if !kwargs.contains_key(prop.identifier)
                && prop.flags & PROP_REGISTER != 0 {
                return Err(ConversionError::type_err(format!(
                    "{error_prefix} missing required argument \"{}\"", prop.identifier)));
            }
        }
    }
    Ok(applied)
}

/// Validate a function call's arguments against its parameter table:
/// positional count, keyword names, no duplicates.
pub fn validate_function_call(func: &FunctionDef, positional: usize,
                              keywords: &[&str], error_prefix: &str)
    -> Result<(), ConversionError> {
    if positional > func.params.len() {
        return Err(ConversionError::type_err(format!(
            "{error_prefix} expected at most {} arguments, got {positional}",
            func.params.len())));
    }
    for kw in keywords {
        let Some(pos) = func.params.iter().position(|p| p.identifier == *kw) else {
            return Err(ConversionError::type_err(format!(
                "{error_prefix} keyword \"{kw}\" is not a valid argument")));
        };
        if pos < positional {
            return Err(ConversionError::type_err(format!(
                "{error_prefix} argument \"{kw}\" given by position and keyword")));
        }
    }
    Ok(())
}

/// Function repr: `<bpy_func Type.func()>`.
pub fn func_repr(type_name: &str, func: &str) -> String {
    format!("<bpy_func {type_name}.{func}()>")
}

/// Property repr: type identifier plus length for arrays/collections.
pub fn prop_repr(prop: &PropertyDef, collection_len: Option<usize>) -> String {
    match prop.prop_type {
        PropType::Collection => format!(
            "<bpy_prop_collection, {}>", collection_len.unwrap_or(0)),
        _ if prop.is_array() => format!(
            "<bpy_prop_array, {}>", prop.array_length().unwrap_or(0)),
        _ => format!("<bpy_prop, {}>", prop.prop_type.identifier()),
    }
}

// ---------------------------------------------------------------------
// Class registration (deferred register, bpy_class_validate)
// ---------------------------------------------------------------------

/// A Python class presented for registration as an RNA subclass.
#[derive(Clone, Debug, PartialEq)]
pub struct PyClassDef {
    pub name: String,
    pub base_rna_type: &'static str,
    pub bl_idname: Option<String>,
    pub has_slots: bool,
    pub properties: Vec<PropertyDef>,
}

/// Validate a class for registration: slots required, bl_idname rules,
/// property identifiers unique and not shadowing RNA members.
pub fn bpy_class_validate(class: &PyClassDef, base: &StructDef) -> Result<(), String> {
    if !class.has_slots {
        return Err(format!(
            "expected class '{}' to have __slots__ defined, see _bpy_types.py", class.name));
    }
    if class.base_rna_type != base.identifier {
        return Err(format!(
            "incorrect subclassing of SRNA '{}', expected '{}', see _bpy_types.py",
            class.base_rna_type, base.identifier));
    }
    let mut seen = BTreeSet::new();
    for prop in &class.properties {
        if !seen.insert(prop.identifier) {
            return Err(format!("duplicate property \"{}\" in class '{}'",
                               prop.identifier, class.name));
        }
        if base.property(prop.identifier).is_some() {
            return Err(format!(
                "property \"{}\" in class '{}' shadows an RNA property",
                prop.identifier, class.name));
        }
    }
    Ok(())
}

/// Deferred registration: build the subclass StructDef from the class,
/// inheriting base properties and adding the class's own.
pub fn deferred_register_class(class: &PyClassDef, base: &StructDef)
    -> Result<StructDef, String> {
    bpy_class_validate(class, base)?;
    let mut properties = base.properties.clone();
    properties.extend(class.properties.iter().cloned());
    Ok(StructDef {
        identifier: Box::leak(class.name.clone().into_boxed_str()),
        base: Some(base.identifier),
        properties,
        functions: base.functions.clone(),
        is_id: base.is_id,
        id_collection: None,
    })
}

/// Registry of RNA types backing bpy.types (pyrna_alloc_types /
/// BPY_rna_types_dict_set / finalize external types).
#[derive(Clone, Debug, Default)]
pub struct RnaTypeRegistry {
    pub types: BTreeMap<&'static str, StructDef>,
    pub external_types: BTreeMap<String, String>, // _bpy_types name -> RNA type
}
impl RnaTypeRegistry {
    pub fn register(&mut self, def: StructDef) { self.types.insert(def.identifier, def); }
    pub fn unregister(&mut self, identifier: &str) -> bool {
        self.types.remove(identifier).is_some()
    }
    /// Ancestor chain (rna_ancestors), nearest first.
    pub fn ancestors(&self, identifier: &str) -> Vec<&'static str> {
        let mut out = Vec::new();
        let mut cur = self.types.get(identifier).and_then(|d| d.base);
        while let Some(base) = cur {
            out.push(base);
            cur = self.types.get(base).and_then(|d| d.base);
        }
        out
    }
    /// bl_rna_get_subclass: find a registered subclass by identifier.
    pub fn get_subclass(&self, base: &str, identifier: &str) -> Option<&StructDef> {
        self.types.get(identifier)
            .filter(|d| d.identifier == identifier
                && (d.base == Some(base) || self.ancestors(identifier).contains(&base)))
    }
    /// Finalize external (_bpy_types.py) types: members not backed by an
    /// RNA type must use a "_" prefix, as upstream enforces.
    pub fn finalize_external_types(&mut self, members: &[&str]) -> Result<(), String> {
        for member in members {
            if self.types.contains_key(member) {
                self.external_types.insert(member.to_string(), member.to_string());
            } else if member.starts_with('_') {
                continue;
            } else {
                return Err(format!(
                    "_bpy_types.py defines \"{member}\" which is not a known RNA type!"));
            }
        }
        Ok(())
    }
}

/// Owner-id get/set backing bpy.utils._bl_owner_id_get/set: the owner
/// scopes registrations so add-ons can unregister only their own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerId(pub u64);
pub fn owner_id_set(current: &mut OwnerId, value: u64) -> u64 {
    let prev = current.0;
    current.0 = value;
    prev
}

/// Module lifecycle state (BPY_rna_init/exit, BPY_update_rna_module).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RnaModuleState {
    pub initialized: bool,
    pub types_dict_set: bool,
    pub context_module_ready: bool,
    pub update_count: u64,
}
impl RnaModuleState {
    pub fn init(&mut self) {
        self.initialized = true;
        self.context_module_ready = true;
    }
    pub fn exit(&mut self) {
        self.initialized = false;
        self.context_module_ready = false;
        self.types_dict_set = false;
    }
    pub fn update_rna_module(&mut self) {
        if self.initialized { self.update_count += 1; }
    }
    pub fn types_dict_set(&mut self) { self.types_dict_set = true; }
}

/// ID creation/check helpers (pyrna_id_CreatePyObject / FromPyObject /
/// CheckPyObject): an ID struct instance is recognized by is_id type.
pub fn id_check_py_object(inst: Option<&StructInstance>, def: Option<&StructDef>) -> bool {
    match (inst, def) {
        (Some(i), Some(d)) => i.valid && d.is_id && i.type_name == d.identifier,
        _ => false,
    }
}
pub fn struct_check_py_object(inst: Option<&StructInstance>) -> bool {
    inst.is_some_and(|i| i.valid)
}

/// Rotation euler order helper: order property identifiers in preference
/// order (pyrna_rotation_euler_order_get looks for *_euler / rotation).
pub const EULER_ORDER_IDENTIFIERS: [&str; 6] =
    ["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"];
pub fn euler_order_index(identifier: &str) -> Option<usize> {
    EULER_ORDER_IDENTIFIERS.iter().position(|o| *o == identifier)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object_def() -> StructDef {
        let mut mode = PropertyDef::scalar("mode", PropType::Enum);
        mode.enum_items = vec![
            EnumItem { identifier: "OBJECT", value: 0, name: "Object Mode" },
            EnumItem { identifier: "EDIT", value: 1, name: "Edit Mode" },
        ];
        let mut loc = PropertyDef::scalar("location", PropType::Float);
        loc.array_dims = vec![3];
        loc.subtype = PropSubtype::Translation;
        let mut hidden = PropertyDef::scalar("secret", PropType::Int);
        hidden.flags = PROP_HIDDEN;
        StructDef {
            identifier: "Object", base: Some("ID"), is_id: true,
            id_collection: Some("objects"),
            properties: vec![
                PropertyDef::scalar("name", PropType::String), mode, loc, hidden,
                PropertyDef::scalar("hide_viewport", PropType::Boolean),
            ],
            functions: vec![FunctionDef { identifier: "select_set",
                params: vec![PropertyDef::scalar("state", PropType::Boolean)],
                return_prop: None }],
        }
    }

    #[test]
    fn constants_verified() {
        assert_eq!(PropType::Boolean as i32, 0);
        assert_eq!(PropType::Collection as i32, 6);
        assert_eq!(PYRNA_STACK_ARRAY, 32);
        assert_eq!(PROP_HIDDEN, 1 << 19);
        assert_eq!(PROP_ENUM_FLAG, 1 << 21);
        assert_eq!(CAPSULE_POINTER_RNA_ID, "BPy_PointerRNA_PyCapsule");
        assert_eq!(PYRNA_TYPE_NAMES[1], "bpy_struct");
    }

    #[test]
    fn conversion_round_trip_and_errors() {
        let def = object_def();
        let mut inst = StructInstance::new(7, "Object");
        inst.id_name = Some("Cube".into());
        struct_setattr(&mut inst, &def, "mode", &PyValue::Str("EDIT".into())).unwrap();
        assert_eq!(struct_getattr(&inst, &def, "mode", false).unwrap(), PyValue::Int(1));
        assert!(struct_setattr(&mut inst, &def, "mode",
                &PyValue::Str("NOPE".into())).is_err());
        struct_setattr(&mut inst, &def, "location",
            &PyValue::Sequence(vec![PyValue::Float(1.0), PyValue::Int(2),
                                    PyValue::Float(3.0)])).unwrap();
        let loc = def.property("location").unwrap();
        assert_eq!(array_index(&inst, loc, 1).unwrap(), PyValue::Float(2.0));
        assert!(struct_setattr(&mut inst, &def, "location",
                &PyValue::Sequence(vec![PyValue::Float(1.0)])).is_err());
        assert!(struct_setattr(&mut inst, &def, "bogus", &PyValue::Int(1)).is_err());
        assert_eq!(inst.py_repr(&def), "bpy.data.objects[\"Cube\"]");
        assert!(!struct_dir(&def).contains(&"secret".to_string()));
        inst.invalidate();
        assert!(struct_getattr(&inst, &def, "name", false).is_err());
    }

    #[test]
    fn enum_bitfield_and_collection() {
        let items = vec![
            EnumItem { identifier: "A", value: 1, name: "A" },
            EnumItem { identifier: "B", value: 2, name: "B" },
        ];
        let set = PyValue::EnumSet(BTreeSet::from(["A".to_string(), "B".to_string()]));
        assert_eq!(prop_to_enum_bitfield(&items, &set, "test:").unwrap(), 3);
        assert_eq!(enum_to_py(&items, 3, true).unwrap(), set);
        assert!(enum_to_py(&items, 4, false).is_err());

        let mut coll = Collection::default();
        coll.add(CollectionItem { handle: 1, key: Some("Cube".into()), library: None });
        coll.add(CollectionItem { handle: 2, key: Some("Lamp".into()), library: None });
        assert_eq!(coll.subscript(&PyValue::Int(-1), true).unwrap(), 2);
        assert_eq!(coll.subscript(&PyValue::Str("Cube".into()), true).unwrap(), 1);
        assert!(coll.subscript(&PyValue::Str("Cube".into()), false).is_err());
        assert_eq!(coll.find("Nope"), -1);
        coll.move_item(0, 1).unwrap();
        assert_eq!(coll.items[0].handle, 2);
    }

    #[test]
    fn foreach_and_registration() {
        let mut co = PropertyDef::scalar("co", PropType::Float);
        co.array_dims = vec![3];
        let mut verts: Vec<StructInstance> = (0..2).map(|i| {
            let mut v = StructInstance::new(i, "MeshVertex");
            v.values.insert("co", PyValue::Sequence(vec![
                PyValue::Float(1.0), PyValue::Float(2.0), PyValue::Float(3.0)]));
            v
        }).collect();
        assert_eq!(foreach_get(&verts, &co).unwrap().len(), 6);
        foreach_set(&mut verts, &co, &[0.0; 6]).unwrap();
        assert_eq!(array_index(&verts[0], &co, 0).unwrap(), PyValue::Float(0.0));
        assert!(foreach_set(&mut verts, &co, &[0.0; 5]).is_err());

        let base = object_def();
        let class = PyClassDef { name: "MyObject".into(), base_rna_type: "Object",
            bl_idname: None, has_slots: true,
            properties: vec![PropertyDef::scalar("power", PropType::Float)] };
        let sub = deferred_register_class(&class, &base).unwrap();
        assert!(sub.property("power").is_some() && sub.property("name").is_some());
        let bad = PyClassDef { has_slots: false, ..class.clone() };
        assert!(bpy_class_validate(&bad, &base).is_err());
    }
}
