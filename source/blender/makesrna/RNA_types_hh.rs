//! Core RNA type vocabulary: pointers, property/struct/function flags,
//! subtypes and units, enum items, callback shapes and iterators.
//! Upstream only forward-declares Struct/Property/Function/BlenderRNA
//! (layouts are internal), so those are identifier stand-ins here;
//! everything this header defines carries exact numeric values.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_types.hh";
pub const ORIGINAL_LINES: usize = 1195;
pub const STATUS: &str = "written-partial: StructRNA/PropertyRNA/FunctionRNA/BlenderRNA layouts are only forward-declared upstream and are stand-ins here; Python objects behind ExtensionRNA are opaque handles";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const ANCESTOR_POINTERRNA_DEFAULT_SIZE: i64 = 2;
pub const RNA_ENUM_BITFLAG_SIZE: usize = 32;
pub const RNA_TRANSLATION_PREC_DEFAULT: i32 = 5;
pub const RNA_STACK_ARRAY: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AncestorPointerRna {
    pub type_name: Option<String>,
    pub data_id: Option<String>,
}

/// Typed reference to RNA data plus owner and ancestor chain.
/// `data_id` stands in for the raw pointer; `None` is null (maybe typed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerRna {
    pub owner_id: Option<String>,
    pub type_name: Option<String>,
    pub data_id: Option<String>,
    pub ancestors: Vec<AncestorPointerRna>,
}
impl PointerRna {
    pub fn null() -> Self { Self::default() }
    pub fn new(owner_id: Option<String>, type_name: Option<String>, data_id: Option<String>) -> Self {
        Self { owner_id, type_name, data_id, ancestors: Vec::new() }
    }
    pub fn with_parent(owner_id: Option<String>, type_name: Option<String>, data_id: Option<String>, parent: &PointerRna) -> Self {
        let mut ancestors = parent.ancestors.clone();
        ancestors.push(AncestorPointerRna { type_name: parent.type_name.clone(), data_id: parent.data_id.clone() });
        Self { owner_id, type_name, data_id, ancestors }
    }
    pub fn with_ancestors(owner_id: Option<String>, type_name: Option<String>, data_id: Option<String>, ancestors: Vec<AncestorPointerRna>) -> Self {
        Self { owner_id, type_name, data_id, ancestors }
    }
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn invalidate(&mut self) { self.reset(); }
    pub fn parent(&self) -> PointerRna {
        match self.ancestors.last() {
            None => PointerRna::null(),
            Some(last) => PointerRna::new(self.owner_id.clone(), last.type_name.clone(), last.data_id.clone()),
        }
    }
    pub fn has_data(&self) -> bool {
        debug_assert!(self.data_id.is_none() || self.type_name.is_some());
        self.data_id.is_some()
    }
    pub fn has_type(&self) -> bool { self.type_name.is_some() }
    pub fn has_owner_id(&self) -> bool { self.owner_id.is_some() }
    pub fn is_truthy(&self) -> bool { self.has_data() }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropertyPointerRna { pub ptr: PointerRna, pub prop: Option<String> }

/// Resolved path result; index -1 means non-array access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathResolvedRna { pub ptr: PointerRna, pub prop: Option<String>, pub prop_index: i32 }
impl Default for PathResolvedRna {
    fn default() -> Self { Self { ptr: PointerRna::null(), prop: None, prop_index: -1 } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PropertyType { Boolean = 0, Int = 1, Float = 2, String = 3, Enum = 4, Pointer = 5, Collection = 6 }
impl PropertyType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::Boolean, 1 => Self::Int, 2 => Self::Float, 3 => Self::String,
            4 => Self::Enum, 5 => Self::Pointer, 6 => Self::Collection, _ => return None })
    }
    pub fn is_numeric(self) -> bool { matches!(self, Self::Int | Self::Float) }
    pub fn editable_by_default(self) -> bool { !matches!(self, Self::Pointer | Self::Collection) }
}

pub mod property_unit {
    pub const NONE: i32 = 0 << 16;
    pub const LENGTH: i32 = 1 << 16;
    pub const AREA: i32 = 2 << 16;
    pub const VOLUME: i32 = 3 << 16;
    pub const MASS: i32 = 4 << 16;
    pub const ROTATION: i32 = 5 << 16;
    pub const TIME: i32 = 6 << 16;
    pub const TIME_ABSOLUTE: i32 = 7 << 16;
    pub const VELOCITY: i32 = 8 << 16;
    pub const ACCELERATION: i32 = 9 << 16;
    pub const CAMERA: i32 = 10 << 16;
    pub const POWER: i32 = 11 << 16;
    pub const TEMPERATURE: i32 = 12 << 16;
    pub const WAVELENGTH: i32 = 13 << 16;
    pub const COLOR_TEMPERATURE: i32 = 14 << 16;
    pub const FREQUENCY: i32 = 15 << 16;
    pub const WAVELENGTH_UM: i32 = 16 << 16;
    pub const AUDIO_LEVEL: i32 = 17 << 16;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyScaleType { Linear = 0, Log = 1, Cubic = 2 }

pub mod property_subtype {
    use super::property_unit as u;
    pub const NONE: i32 = 0;
    pub const FILEPATH: i32 = 1;
    pub const DIRPATH: i32 = 2;
    pub const FILENAME: i32 = 3;
    pub const BYTESTRING: i32 = 4;
    pub const PASSWORD: i32 = 6;
    pub const PIXEL: i32 = 12;
    pub const UNSIGNED: i32 = 13;
    pub const PERCENTAGE: i32 = 14;
    pub const FACTOR: i32 = 15;
    pub const ANGLE: i32 = 16 | u::ROTATION;
    pub const TIME: i32 = 17 | u::TIME;
    pub const TIME_ABSOLUTE: i32 = 17 | u::TIME_ABSOLUTE;
    pub const DISTANCE: i32 = 18 | u::LENGTH;
    pub const DISTANCE_CAMERA: i32 = 19 | u::CAMERA;
    pub const COLOR: i32 = 20;
    pub const TRANSLATION: i32 = 21 | u::LENGTH;
    pub const DIRECTION: i32 = 22;
    pub const VELOCITY: i32 = 23 | u::VELOCITY;
    pub const ACCELERATION: i32 = 24 | u::ACCELERATION;
    pub const MATRIX: i32 = 25;
    pub const EULER: i32 = 26 | u::ROTATION;
    pub const QUATERNION: i32 = 27;
    pub const AXISANGLE: i32 = 28;
    pub const XYZ: i32 = 29;
    pub const XYZ_LENGTH: i32 = 29 | u::LENGTH;
    pub const COLOR_GAMMA: i32 = 30;
    pub const COORDS: i32 = 31;
    pub const LAYER: i32 = 40;
    pub const LAYER_MEMBER: i32 = 41;
    pub const POWER: i32 = 42 | u::POWER;
    pub const TEMPERATURE: i32 = 43 | u::TEMPERATURE;
    pub const WAVELENGTH: i32 = 44 | u::WAVELENGTH;
    pub const COLOR_TEMPERATURE: i32 = 45 | u::COLOR_TEMPERATURE;
    pub const FREQUENCY: i32 = 46 | u::FREQUENCY;
    pub const PIXEL_DIAMETER: i32 = 47;
    pub const DISTANCE_DIAMETER: i32 = 48 | u::LENGTH;
    pub const MASS: i32 = 49 | u::MASS;
    pub const WAVELENGTH_UM: i32 = 50 | u::WAVELENGTH_UM;
}
pub fn subtype_unit(subtype: i32) -> i32 { subtype & 0x00ff_0000 }
pub fn subtype_value(subtype: i32) -> i32 { subtype & !0x00ff_0000 }
pub fn subtype_unit_value(subtype: i32) -> i32 { subtype >> 16 }
pub fn subtype_with_unit(subtype: i32, unit: i32) -> i32 { subtype | unit }

pub mod property_flag {
    pub const EDITABLE: u32 = 1 << 0;
    pub const ANIMATABLE: u32 = 1 << 1;
    pub const PATH_OUTPUT: u32 = 1 << 2;
    pub const FORCE_GEOMETRY_EVAL: u32 = 1 << 3;
    pub const REGISTER: u32 = 1 << 4;
    pub const REGISTER_OPTIONAL: u32 = REGISTER | (1 << 5);
    pub const ID_REFCOUNT: u32 = 1 << 6;
    pub const PTR_NO_OWNERSHIP: u32 = 1 << 7;
    pub const ICONS_REVERSE: u32 = 1 << 8;
    pub const DEG_SYNC_ONLY: u32 = 1 << 9;
    pub const IDPROPERTY: u32 = 1 << 10;
    pub const SKIP_PRESET: u32 = 1 << 11;
    pub const ICONS_CONSECUTIVE: u32 = 1 << 12;
    pub const FORCE_UNDO: u32 = 1 << 13;
    pub const PATH_SUPPORTS_TEMPLATES: u32 = 1 << 14;
    pub const PATH_SUPPORTS_BLEND_RELATIVE: u32 = 1 << 15;
    pub const LIB_EXCEPTION: u32 = 1 << 16;
    pub const DYNAMIC: u32 = 1 << 17;
    pub const NEVER_NULL: u32 = 1 << 18;
    pub const HIDDEN: u32 = 1 << 19;
    pub const ID_SELF_CHECK: u32 = 1 << 20;
    pub const ENUM_FLAG: u32 = 1 << 21;
    pub const CONTEXT_UPDATE: u32 = 1 << 22;
    pub const THICK_WRAP: u32 = 1 << 23;
    pub const ENUM_NO_CONTEXT: u32 = 1 << 24;
    pub const NEVER_UNLINK: u32 = 1 << 25;
    pub const PROPORTIONAL: u32 = 1 << 26;
    pub const CONTEXT_PROPERTY_UPDATE: u32 = CONTEXT_UPDATE | (1 << 27);
    pub const SKIP_SAVE: u32 = 1 << 28;
    pub const ENUM_NO_TRANSLATE: u32 = 1 << 29;
    pub const NO_DEG_UPDATE: u32 = 1 << 30;
    pub const TEXTEDIT_UPDATE: u32 = 1u32 << 31;
    pub fn excluded_from_preset(flags: u32) -> bool { flags & (SKIP_PRESET | HIDDEN | SKIP_SAVE) != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyPathTemplateType { VariablesNone = 0, VariablesRenderOutput = 1, VariablesProject = 2 }

pub mod property_override_flag {
    pub const OVERRIDABLE_LIBRARY: i32 = 1 << 0;
    pub const NO_COMPARISON: i32 = 1 << 1;
    pub const IGNORE: i32 = 1 << 2;
    pub const LIBRARY_INSERTION: i32 = 1 << 10;
    pub const NO_PROP_NAME: i32 = 1 << 11;
}
pub mod parameter_flag {
    pub const REQUIRED: i16 = 1 << 0;
    pub const OUTPUT: i16 = 1 << 1;
    pub const RNAPTR: i16 = 1 << 2;
    pub const PYFUNC_REGISTER_OPTIONAL: i16 = 1 << 3;
}
pub mod function_flag {
    pub const NO_SELF: i32 = 1 << 0;
    pub const USE_SELF_TYPE: i32 = 1 << 1;
    pub const USE_MAIN: i32 = 1 << 2;
    pub const USE_CONTEXT: i32 = 1 << 3;
    pub const USE_REPORTS: i32 = 1 << 4;
    pub const REGISTER: i32 = 1 << 5;
    pub const REGISTER_OPTIONAL: i32 = REGISTER | (1 << 6);
    pub const BUILTIN: i32 = 1 << 7;
    pub const EXPORT: i32 = 1 << 8;
    pub const RUNTIME: i32 = 1 << 9;
    pub const FREE_POINTERS: i32 = 1 << 10;
    pub const USE_SELF_ID: i32 = 1 << 11;
    pub const ALLOW_WRITE: i32 = 1 << 12;
    pub const SELF_AS_RNA: i32 = 1 << 13;
    pub fn self_mode_valid(flags: i32) -> bool {
        !(flags & NO_SELF != 0 && flags & SELF_AS_RNA != 0)
            && (flags & USE_SELF_TYPE == 0 || flags & NO_SELF != 0)
    }
}
pub mod struct_flag {
    pub const ID: i32 = 1 << 0;
    pub const ID_REFCOUNT: i32 = 1 << 1;
    pub const UNDO: i32 = 1 << 2;
    pub const RUNTIME: i32 = 1 << 3;
    pub const FREE_POINTERS: i32 = 1 << 5;
    pub const NO_IDPROPERTIES: i32 = 1 << 6;
    pub const NO_DATABLOCK_IDPROPERTIES: i32 = 1 << 7;
    pub const CONTAINS_DATABLOCK_IDPROPERTIES: i32 = 1 << 8;
    pub const PUBLIC_NAMESPACE: i32 = 1 << 9;
    pub const PUBLIC_NAMESPACE_INHERIT: i32 = 1 << 10;
    pub const NO_CONTEXT_WITHOUT_OWNER_ID: i32 = 1 << 11;
    pub const RNA_DEFINITION: i32 = 1 << 12;
    pub const NO_DNASTRUCT_IDPROPERTIES: i32 = 1 << 13;
    pub const CONTAINS_DNASTRUCT_IDPROPERTIES: i32 = 1 << 14;
}
pub mod string_search_flag {
    pub const SUPPORTED: i32 = 1 << 0;
    pub const SORT: i32 = 1 << 1;
    pub const SUGGESTION: i32 = 1 << 2;
}

#[derive(Clone, Debug, Default)]
pub struct ListBaseIterator { pub index: Option<usize>, pub flag: i32, pub skip_ids: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct ArrayIterator { pub offset: usize, pub item_size: i32, pub length: i32, pub owns_buffer: bool }
#[derive(Clone, Debug, Default)]
pub struct CountIterator { pub item: i32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectionInternal {
    Array { offset: usize, item_size: i32, length: i32 },
    ListBase { index: Option<usize>, flag: i32 },
    Count { item: i32 },
    Custom(Option<String>),
}
impl Default for CollectionInternal {
    fn default() -> Self { Self::Array { offset: 0, item_size: 0, length: 0 } }
}

#[derive(Clone, Debug, Default)]
pub struct CollectionPropertyIterator {
    pub parent: PointerRna,
    pub builtin_parent: PointerRna,
    pub prop: Option<String>,
    pub internal: CollectionInternal,
    pub idprop_type: Option<i32>,
    pub level: i32,
    pub ptr: PointerRna,
    pub valid: bool,
    pub items: Vec<PointerRna>,
    pub position: usize,
}
impl CollectionPropertyIterator {
    pub fn begin(parent: PointerRna, prop: Option<String>, items: Vec<PointerRna>) -> Self {
        let mut it = Self { parent, prop, items, position: 0, ..Self::default() };
        it.refresh();
        it
    }
    fn refresh(&mut self) {
        match self.items.get(self.position) {
            Some(item) => { self.ptr = item.clone(); self.valid = true; }
            None => { self.ptr = PointerRna::null(); self.valid = false; }
        }
    }
    pub fn next_item(&mut self) { if self.valid { self.position += 1; self.refresh(); } }
    pub fn skip(&mut self, num: i32) {
        if num > 0 { self.position = self.position.saturating_add(num as usize); self.refresh(); }
    }
    pub fn end(&mut self) { self.valid = false; self.ptr = PointerRna::null(); self.items.clear(); }
    pub fn collect_all(&mut self) -> Vec<PointerRna> {
        let mut out = Vec::new();
        while self.valid { out.push(self.ptr.clone()); self.next_item(); }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectionVector { pub items: Vec<PointerRna> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RawPropertyType {
    Unset = -1, Int = 0, Short = 1, Char = 2, Boolean = 3, Double = 4,
    Float = 5, Uint8 = 6, Uint16 = 7, Int64 = 8, Uint64 = 9, Int8 = 10,
}
impl RawPropertyType {
    pub fn size_of(self) -> usize {
        match self {
            Self::Unset => 0,
            Self::Int | Self::Float => 4,
            Self::Short | Self::Uint16 => 2,
            Self::Char | Self::Boolean | Self::Uint8 | Self::Int8 => 1,
            Self::Double | Self::Int64 | Self::Uint64 => 8,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct RawArray { pub array_id: Option<String>, pub raw_type: Option<RawPropertyType>, pub len: i32, pub stride: i32 }
impl RawArray {
    pub fn byte_len(&self) -> usize {
        let stride = if self.stride > 0 { self.stride as usize }
            else { self.raw_type.map(|t| t.size_of()).unwrap_or(0) };
        stride * self.len.max(0) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}
impl EnumPropertyItem {
    pub const fn new(value: i32, identifier: &'static str, icon: i32, name: &'static str, description: &'static str) -> Self {
        Self { value, identifier, icon, name: Some(name), description: Some(description) }
    }
    pub const fn heading(name: &'static str, description: Option<&'static str>) -> Self {
        Self { value: 0, identifier: "", icon: 0, name: Some(name), description }
    }
    pub const fn separator() -> Self {
        Self { value: 0, identifier: "", icon: 0, name: None, description: None }
    }
    pub const fn separator_column() -> Self { Self::heading("", None) }
    pub fn is_separator(&self) -> bool { self.identifier.is_empty() && self.name.is_none() }
    pub fn is_heading(&self) -> bool { self.identifier.is_empty() && self.name.is_some() }
    pub fn is_value(&self) -> bool { !self.identifier.is_empty() }
}

pub type BooleanPropertyGetFunc = fn(&PointerRna, &str) -> bool;
pub type BooleanPropertySetFunc = fn(&mut PointerRna, &str, bool);
pub type BooleanPropertyGetTransformFunc = fn(&PointerRna, &str, bool, bool) -> bool;
pub type BooleanPropertySetTransformFunc = fn(&PointerRna, &str, bool, bool, bool) -> bool;
pub type BooleanArrayPropertyGetFunc = fn(&PointerRna, &str, &mut [bool]);
pub type BooleanArrayPropertySetFunc = fn(&mut PointerRna, &str, &[bool]);
pub type IntPropertyGetFunc = fn(&PointerRna, &str) -> i32;
pub type IntPropertySetFunc = fn(&mut PointerRna, &str, i32);
pub type IntPropertyGetTransformFunc = fn(&PointerRna, &str, i32, bool) -> i32;
pub type IntPropertySetTransformFunc = fn(&PointerRna, &str, i32, i32, bool) -> i32;
pub type IntArrayPropertyGetFunc = fn(&PointerRna, &str, &mut [i32]);
pub type IntArrayPropertySetFunc = fn(&mut PointerRna, &str, &[i32]);
pub type IntPropertyRangeFunc = fn(&PointerRna, &str) -> (i32, i32, i32, i32);
pub type FloatPropertyGetFunc = fn(&PointerRna, &str) -> f32;
pub type FloatPropertySetFunc = fn(&mut PointerRna, &str, f32);
pub type FloatPropertyGetTransformFunc = fn(&PointerRna, &str, f32, bool) -> f32;
pub type FloatPropertySetTransformFunc = fn(&PointerRna, &str, f32, f32, bool) -> f32;
pub type FloatArrayPropertyGetFunc = fn(&PointerRna, &str, &mut [f32]);
pub type FloatArrayPropertySetFunc = fn(&mut PointerRna, &str, &[f32]);
pub type FloatPropertyRangeFunc = fn(&PointerRna, &str) -> (f32, f32, f32, f32);
pub type StringPropertyGetFunc = fn(&PointerRna, &str) -> String;
pub type StringPropertyLengthFunc = fn(&PointerRna, &str) -> i32;
pub type StringPropertySetFunc = fn(&mut PointerRna, &str, &str);
pub type StringPropertyGetTransformFunc = fn(&PointerRna, &str, &str, bool) -> String;
pub type StringPropertySetTransformFunc = fn(&PointerRna, &str, &str, &str, bool) -> String;
pub type PointerPropertyGetFunc = fn(&PointerRna) -> PointerRna;
pub type PointerPropertySetFunc = fn(&mut PointerRna, PointerRna, &mut Vec<String>);
pub type PointerPropertyTypeFunc = fn(&PointerRna) -> Option<String>;
pub type StructPathFunc = fn(&PointerRna) -> Option<String>;
pub type EnumPropertyGetFunc = fn(&PointerRna, &str) -> i32;
pub type EnumPropertySetFunc = fn(&mut PointerRna, &str, i32);
pub type EnumPropertyGetTransformFunc = fn(&PointerRna, &str, i32, bool) -> i32;
pub type EnumPropertySetTransformFunc = fn(&PointerRna, &str, i32, i32, bool) -> i32;
pub type EnumPropertyItemFunc = fn(Option<&str>, &PointerRna, &str, &mut Vec<EnumPropertyItem>) -> Vec<EnumPropertyItem>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringPropertySearchVisitParams {
    pub text: String,
    pub info: Option<String>,
    pub icon_id: Option<i32>,
}
pub type StringPropertySearchFunc =
    fn(Option<&str>, &PointerRna, &str, Option<&str>, &mut dyn FnMut(StringPropertySearchVisitParams));
pub type StringPropertyPathFilterFunc = fn(Option<&str>, &PointerRna, &str) -> Option<String>;

#[derive(Clone, Debug, Default)]
pub struct ParameterList {
    pub data: Vec<u8>,
    pub func: Option<String>,
    pub alloc_size: i32,
    pub arg_count: i32,
    pub ret_count: i32,
}
impl ParameterList { pub fn total_count(&self) -> i32 { self.arg_count + self.ret_count } }

#[derive(Clone, Debug, Default)]
pub struct ParameterIterator {
    pub parms_func: Option<String>,
    pub data_offset: usize,
    pub size: i32,
    pub offset: i32,
    pub parm: Option<String>,
    pub valid: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ParameterDynAlloc { pub array_tot: isize, pub array_id: Option<String> }

pub type CallFunc = fn(Option<&str>, &mut Vec<String>, &mut PointerRna, &mut ParameterList);
pub type StructValidateFunc = fn(&PointerRna, Option<&str>) -> (i32, bool);
pub type StructCallbackFunc = fn(Option<&str>, &mut PointerRna, &str, &mut ParameterList) -> i32;
pub type StructFreeFunc = fn(Option<String>);
pub type StructRegisterFunc = fn(Option<&str>, &mut Vec<String>, Option<String>, &str,
    Option<StructValidateFunc>, Option<StructCallbackFunc>, Option<StructFreeFunc>) -> Option<String>;
pub type StructUnregisterFunc = fn(Option<&str>, &str) -> bool;
pub type StructInstanceFunc = fn(&mut PointerRna) -> Option<String>;

#[derive(Clone, Debug, Default)]
pub struct ExtensionRna {
    pub data: Option<String>,
    pub srna: Option<String>,
    pub call: Option<StructCallbackFunc>,
    pub free: Option<StructFreeFunc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeprecatedRna { pub note: &'static str, pub version: i16, pub removal_version: i16 }
impl DeprecatedRna {
    pub fn is_removed_by(&self, packed_version: i16) -> bool {
        self.removal_version != 0 && packed_version >= self.removal_version
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveStringRna { pub value: Option<&'static str> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveIntRna { pub value: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimitiveFloatRna { pub value: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveBooleanRna { pub value: bool }

pub fn pointer_hash(ptr: &PointerRna) -> u64 {
    let mut h = DefaultHasher::new();
    ptr.owner_id.hash(&mut h);
    ptr.type_name.hash(&mut h);
    ptr.data_id.hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subtype_unit_packing() {
        assert_eq!(subtype_value(property_subtype::ANGLE), 16);
        assert_eq!(subtype_unit(property_subtype::ANGLE), property_unit::ROTATION);
        assert_eq!(subtype_unit_value(property_subtype::DISTANCE), 1);
        assert_eq!(property_subtype::PASSWORD, 6);
    }
    #[test]
    fn flag_values_are_exact() {
        assert_eq!(property_flag::TEXTEDIT_UPDATE, 1u32 << 31);
        assert_eq!(property_flag::REGISTER_OPTIONAL, (1 << 4) | (1 << 5));
        assert!(property_flag::excluded_from_preset(property_flag::HIDDEN));
        assert!(!function_flag::self_mode_valid(function_flag::NO_SELF | function_flag::SELF_AS_RNA));
        assert_eq!(struct_flag::RNA_DEFINITION, 1 << 12);
    }
    #[test]
    fn pointer_ancestors_and_parent() {
        let root = PointerRna::new(Some("Scene".into()), Some("Scene".into()), Some("s".into()));
        let child = PointerRna::with_parent(Some("Scene".into()), Some("Object".into()), Some("o".into()), &root);
        assert!(child.has_data() && child.has_type() && child.has_owner_id());
        assert_eq!(child.parent().type_name.as_deref(), Some("Scene"));
        let mut typed_null = PointerRna::new(None, Some("Object".into()), None);
        assert!(typed_null.has_type() && !typed_null.is_truthy());
        typed_null.invalidate();
        assert!(!typed_null.has_type());
    }
    #[test]
    fn enum_rows_and_iterator() {
        assert!(EnumPropertyItem::separator().is_separator());
        assert!(EnumPropertyItem::heading("Group", None).is_heading());
        let items = vec![
            PointerRna::new(None, Some("Item".into()), Some("a".into())),
            PointerRna::new(None, Some("Item".into()), Some("b".into())),
        ];
        let mut it = CollectionPropertyIterator::begin(PointerRna::null(), None, items);
        assert_eq!(it.collect_all().len(), 2);
        assert!(!it.valid);
    }
    #[test]
    fn raw_sizes_and_deprecation() {
        assert_eq!(RawPropertyType::Double.size_of(), 8);
        let dep = DeprecatedRna { note: "use x", version: 500, removal_version: 502 };
        assert!(dep.is_removed_by(502) && !dep.is_removed_by(501));
    }
}
