//! IDProperties: the dynamically-typed custom-property tree stored
//! on data-blocks. Scalars, strings (UTF-8 or raw bytes), typed
//! arrays, groups (ordered name-keyed children), arrays of
//! properties, ID references, and registered struct payloads
//! (curve mapping / colour band / curve profile), each optionally
//! carrying RNA UI data (ranges, defaults, enum items).
//!
//! Self-contained owned-tree model: no raw pointers, group lookup
//! is a linear scan over the ordered children (the upstream hash
//! map is a cache over the same list). Constants verified against
//! DNA_ID_enums.h / BKE_idprop.hh.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idprop.cc";
pub const ORIGINAL_LINES: usize = 2657;
pub const STATUS: &str = "written-partial: blend-file write/read (BLO) and RNA UI-data conversion details omitted; ID user refcounting is via callback; struct payloads (CurveMapping/ColorBand/CurveProfile) are opaque byte payloads with registry copy/equals hooks; XXH3 hash replaced by a local streaming hash over the same fields";

pub mod idp_type {
    pub const STRING: i8 = 0;
    pub const INT: i8 = 1;
    pub const FLOAT: i8 = 2;
    pub const ARRAY: i8 = 5;
    pub const GROUP: i8 = 6;
    pub const ID: i8 = 7;
    pub const DOUBLE: i8 = 8;
    pub const IDPARRAY: i8 = 9;
    pub const BOOLEAN: i8 = 10;
    pub const STRUCT_BASE: i8 = 64;
    pub const CURVE_MAPPING: i8 = STRUCT_BASE;
    pub const COLOR_BAND: i8 = STRUCT_BASE + 1;
    pub const CURVE_PROFILE: i8 = STRUCT_BASE + 2;
}
pub const IDP_NUM_BASIC_TYPES: usize = 11;
pub const IDP_NUM_STRUCT_TYPES: usize = 3;
pub const IDP_STRING_SUB_UTF8: i8 = 0;
pub const IDP_STRING_SUB_BYTE: i8 = 1;
pub const MAX_IDPROP_NAME: usize = 64;

pub mod idp_flag {
    pub const OVERRIDABLE_LIBRARY: i16 = 1 << 0;
    pub const OVERRIDELIBRARY_LOCAL: i16 = 1 << 1;
    pub const STATIC_TYPE: i16 = 1 << 4;
    pub const GHOST: i16 = 1 << 7;
}
/// `LIB_ID_CREATE_NO_USER_REFCOUNT`.
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub enum ArrayValue {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Double(Vec<f64>),
    Bool(Vec<bool>),
    /// Array of group properties.
    Group(Vec<IdProperty>),
}
impl ArrayValue {
    pub fn subtype(&self) -> i8 {
        match self {
            ArrayValue::Int(_) => idp_type::INT,
            ArrayValue::Float(_) => idp_type::FLOAT,
            ArrayValue::Double(_) => idp_type::DOUBLE,
            ArrayValue::Bool(_) => idp_type::BOOLEAN,
            ArrayValue::Group(_) => idp_type::GROUP,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            ArrayValue::Int(v) => v.len(),
            ArrayValue::Float(v) => v.len(),
            ArrayValue::Double(v) => v.len(),
            ArrayValue::Bool(v) => v.len(),
            ArrayValue::Group(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn resize(&mut self, new_len: usize) {
        match self {
            ArrayValue::Int(v) => v.resize(new_len, 0),
            ArrayValue::Float(v) => v.resize(new_len, 0.0),
            ArrayValue::Double(v) => v.resize(new_len, 0.0),
            ArrayValue::Bool(v) => v.resize(new_len, false),
            ArrayValue::Group(v) => {
                v.resize_with(new_len, || IdProperty::new_group("", 0))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    /// Raw bytes; subtype distinguishes UTF-8 from byte strings.
    String { bytes: Vec<u8>, subtype: i8 },
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    /// ID handle + session uid (hashing uses the uid).
    Id(Option<(u64, u64)>),
    Array(ArrayValue),
    Group(Vec<IdProperty>),
    IdpArray(Vec<IdProperty>),
    Struct { type_code: i8, payload: Option<Vec<u8>> },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnumItem {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub value: i32,
    pub icon: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiDataKind {
    Int {
        default_array: Vec<i32>,
        min: i32,
        max: i32,
        soft_min: i32,
        soft_max: i32,
        step: i32,
        default_value: i32,
        enum_items: Vec<EnumItem>,
    },
    Bool { default_array: Vec<bool>, default_value: bool },
    Float {
        default_array: Vec<f64>,
        step: f32,
        precision: i32,
        min: f64,
        max: f64,
        soft_min: f64,
        soft_max: f64,
        default_value: f64,
    },
    String { default_value: Option<String> },
    Id { id_type: i16 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiData {
    pub description: Option<String>,
    pub rna_subtype: i32,
    pub kind: UiDataKind,
}

/// `eIDPropertyUIDataType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UiDataType {
    Unsupported = -1,
    Int = 0,
    Float = 1,
    String = 2,
    Id = 3,
    Boolean = 4,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub flag: i16,
    pub value: IdPropertyValue,
    pub ui_data: Option<Box<UiData>>,
}

pub fn truncate_name(name: &str) -> String {
    let mut end = name.len().min(MAX_IDPROP_NAME - 1);
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

/// Growth size for buffered arrays/strings: mild over-allocation so
/// repeated appends do not realloc every time.
pub fn resize_grow_size(new_size: usize) -> usize {
    if new_size < 16 {
        new_size + 4
    } else {
        new_size + new_size / 8
    }
}

impl IdProperty {
    fn new(name: &str, flag: i16, value: IdPropertyValue) -> Self {
        Self { name: truncate_name(name), flag, value, ui_data: None }
    }
    pub fn new_int(name: &str, value: i32, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Int(value))
    }
    pub fn new_bool(name: &str, value: bool, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Bool(value))
    }
    pub fn new_float(name: &str, value: f32, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Float(value))
    }
    pub fn new_double(name: &str, value: f64, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Double(value))
    }
    pub fn new_string(name: &str, value: &str, flag: i16) -> Self {
        Self::new(
            name,
            flag,
            IdPropertyValue::String {
                bytes: value.as_bytes().to_vec(),
                subtype: IDP_STRING_SUB_UTF8,
            },
        )
    }
    pub fn new_string_bytes(name: &str, value: &[u8], flag: i16) -> Self {
        Self::new(
            name,
            flag,
            IdPropertyValue::String { bytes: value.to_vec(), subtype: IDP_STRING_SUB_BYTE },
        )
    }
    /// String truncated to at most `max_len` bytes (upstream's
    /// max-size constructor), on a char boundary for UTF-8.
    pub fn new_string_max_size(name: &str, value: &str, max_len: usize, flag: i16) -> Self {
        let mut end = value.len().min(max_len);
        while end > 0 && !value.is_char_boundary(end) {
            end -= 1;
        }
        Self::new_string(name, &value[..end], flag)
    }
    pub fn new_id(name: &str, value: Option<(u64, u64)>, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Id(value))
    }
    pub fn new_group(name: &str, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Group(Vec::new()))
    }
    pub fn new_array(name: &str, array: ArrayValue, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Array(array))
    }
    pub fn new_idp_array(name: &str) -> Self {
        Self::new(name, 0, IdPropertyValue::IdpArray(Vec::new()))
    }
    pub fn new_struct(name: &str, type_code: i8, payload: Option<Vec<u8>>, flag: i16) -> Self {
        Self::new(name, flag, IdPropertyValue::Struct { type_code, payload })
    }

    pub fn type_code(&self) -> i8 {
        match &self.value {
            IdPropertyValue::String { .. } => idp_type::STRING,
            IdPropertyValue::Int(_) => idp_type::INT,
            IdPropertyValue::Float(_) => idp_type::FLOAT,
            IdPropertyValue::Array(_) => idp_type::ARRAY,
            IdPropertyValue::Group(_) => idp_type::GROUP,
            IdPropertyValue::Id(_) => idp_type::ID,
            IdPropertyValue::Double(_) => idp_type::DOUBLE,
            IdPropertyValue::IdpArray(_) => idp_type::IDPARRAY,
            IdPropertyValue::Bool(_) => idp_type::BOOLEAN,
            IdPropertyValue::Struct { type_code, .. } => *type_code,
        }
    }
    pub fn subtype(&self) -> i8 {
        match &self.value {
            IdPropertyValue::String { subtype, .. } => *subtype,
            IdPropertyValue::Array(array) => array.subtype(),
            _ => self.type_code(),
        }
    }
    /// Array/group length; for strings the byte length (upstream
    /// stores length+1 including the terminator).
    pub fn len(&self) -> usize {
        match &self.value {
            IdPropertyValue::String { bytes, .. } => bytes.len(),
            IdPropertyValue::Array(array) => array.len(),
            IdPropertyValue::Group(children) => children.len(),
            IdPropertyValue::IdpArray(items) => items.len(),
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn as_int(&self) -> Option<i32> {
        match self.value {
            IdPropertyValue::Int(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self.value {
            IdPropertyValue::Float(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_double(&self) -> Option<f64> {
        match self.value {
            IdPropertyValue::Double(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self.value {
            IdPropertyValue::Bool(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match &self.value {
            IdPropertyValue::String { bytes, subtype } if *subtype == IDP_STRING_SUB_UTF8 => {
                std::str::from_utf8(bytes).ok()
            }
            _ => None,
        }
    }
    pub fn as_id(&self) -> Option<Option<(u64, u64)>> {
        match self.value {
            IdPropertyValue::Id(v) => Some(v),
            _ => None,
        }
    }

    pub fn assign_string(&mut self, value: &str) {
        self.value = IdPropertyValue::String {
            bytes: value.as_bytes().to_vec(),
            subtype: IDP_STRING_SUB_UTF8,
        };
    }
    pub fn assign_string_bytes(&mut self, value: &[u8]) {
        self.value = IdPropertyValue::String {
            bytes: value.to_vec(),
            subtype: IDP_STRING_SUB_BYTE,
        };
    }
    pub fn assign_string_max_size(&mut self, value: &str, max_len: usize) {
        let mut end = value.len().min(max_len);
        while end > 0 && !value.is_char_boundary(end) {
            end -= 1;
        }
        self.assign_string(&value[..end]);
    }
    /// Assign an ID, reporting refcount changes through callbacks
    /// unless `flag` suppresses them.
    pub fn assign_id(
        &mut self,
        id: Option<(u64, u64)>,
        flag: i32,
        id_us_plus: &mut dyn FnMut(u64),
        id_us_min: &mut dyn FnMut(u64),
    ) {
        if flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
            if let IdPropertyValue::Id(Some((old, _))) = self.value {
                id_us_min(old);
            }
        }
        self.value = IdPropertyValue::Id(id);
        if flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
            if let Some((new, _)) = id {
                id_us_plus(new);
            }
        }
    }

    /// Resize an array / IDP-array, zero-filling growth.
    pub fn resize_array(&mut self, new_len: usize) {
        match &mut self.value {
            IdPropertyValue::Array(array) => array.resize(new_len),
            IdPropertyValue::IdpArray(items) => {
                items.resize_with(new_len, || IdProperty::new_group("", 0))
            }
            _ => {}
        }
    }
    pub fn set_index_array(&mut self, index: usize, item: IdProperty) {
        if let IdPropertyValue::IdpArray(items) = &mut self.value {
            if index >= items.len() {
                items.resize_with(index + 1, || IdProperty::new_group("", 0));
            }
            items[index] = item;
        }
    }
    pub fn get_index_array(&self, index: usize) -> Option<&IdProperty> {
        match &self.value {
            IdPropertyValue::IdpArray(items) => items.get(index),
            _ => None,
        }
    }
    pub fn append_array(&mut self, item: IdProperty) {
        if let IdPropertyValue::IdpArray(items) = &mut self.value {
            items.push(item);
        }
    }

    // ---- Group operations ----

    pub fn group_children(&self) -> Option<&[IdProperty]> {
        match &self.value {
            IdPropertyValue::Group(children) => Some(children),
            _ => None,
        }
    }
    fn group_children_mut(&mut self) -> Option<&mut Vec<IdProperty>> {
        match &mut self.value {
            IdPropertyValue::Group(children) => Some(children),
            _ => None,
        }
    }
    pub fn get_property_from_group(&self, name: &str) -> Option<&IdProperty> {
        self.group_children()?.iter().find(|p| p.name == name)
    }
    pub fn get_property_from_group_mut(&mut self, name: &str) -> Option<&mut IdProperty> {
        self.group_children_mut()?.iter_mut().find(|p| p.name == name)
    }
    pub fn get_property_type_from_group(
        &self,
        name: &str,
        type_filter: i32,
    ) -> Option<&IdProperty> {
        self.get_property_from_group(name)
            .filter(|p| type_filter & (1i32 << p.type_code()) != 0)
    }
    /// Add a child; fails (returning it back) when the name is taken.
    pub fn add_to_group(&mut self, prop: IdProperty) -> Result<(), IdProperty> {
        if self.get_property_from_group(&prop.name).is_some() {
            return Err(prop);
        }
        match self.group_children_mut() {
            Some(children) => {
                children.push(prop);
                Ok(())
            }
            None => Err(prop),
        }
    }
    /// Insert or replace the child with the same name, keeping the
    /// existing child's position when replacing.
    pub fn replace_in_group(&mut self, prop: IdProperty) {
        if let Some(children) = self.group_children_mut() {
            if let Some(slot) = children.iter_mut().find(|p| p.name == prop.name) {
                *slot = prop;
            } else {
                children.push(prop);
            }
        }
    }
    pub fn remove_from_group(&mut self, name: &str) -> Option<IdProperty> {
        let children = self.group_children_mut()?;
        let index = children.iter().position(|p| p.name == name)?;
        Some(children.remove(index))
    }
    pub fn free_from_group(&mut self, name: &str) -> bool {
        self.remove_from_group(name).is_some()
    }

    /// Copy values from `src` children into same-named, same-typed
    /// children here (recursing into groups); other kinds are
    /// replaced wholesale with a copy.
    pub fn sync_group_values(&mut self, src: &IdProperty) {
        let Some(src_children) = src.group_children() else { return };
        for prop in src_children {
            let replace = match self.get_property_from_group(&prop.name) {
                Some(other) if other.type_code() == prop.type_code() => {
                    !matches!(
                        prop.value,
                        IdPropertyValue::Int(_)
                            | IdPropertyValue::Float(_)
                            | IdPropertyValue::Double(_)
                            | IdPropertyValue::Bool(_)
                            | IdPropertyValue::Group(_)
                    )
                }
                _ => false,
            };
            if replace {
                self.replace_in_group(prop.clone());
            } else if let Some(other) = self.get_property_from_group_mut(&prop.name) {
                if other.type_code() == prop.type_code() {
                    if matches!(prop.value, IdPropertyValue::Group(_)) {
                        other.sync_group_values(prop);
                    } else {
                        other.value = prop.value.clone();
                    }
                }
            }
        }
    }

    /// Make this group's children match `src` types (and optionally
    /// array lengths), dropping children `src` does not have.
    pub fn sync_group_types(&mut self, src: &IdProperty, do_arraylen: bool) {
        let Some(children) = self.group_children().map(|c| {
            c.iter().map(|p| p.name.clone()).collect::<Vec<_>>()
        }) else {
            return;
        };
        for name in children {
            match src.get_property_from_group(&name) {
                None => {
                    self.free_from_group(&name);
                }
                Some(prop_src) => {
                    let (dst_type, dst_subtype, dst_len) = {
                        let dst = self.get_property_from_group(&name).unwrap();
                        (dst.type_code(), dst.subtype(), dst.len())
                    };
                    let needs_replace = dst_type != prop_src.type_code()
                        || dst_subtype != prop_src.subtype()
                        || (do_arraylen
                            && matches!(dst_type, idp_type::ARRAY | idp_type::IDPARRAY)
                            && prop_src.len() != dst_len);
                    if needs_replace {
                        self.replace_in_group(prop_src.clone());
                    } else if dst_type == idp_type::GROUP {
                        let src_clone = prop_src.clone();
                        if let Some(dst) = self.get_property_from_group_mut(&name) {
                            dst.sync_group_types(&src_clone, do_arraylen);
                        }
                    }
                }
            }
        }
    }

    /// Replace/add every child of `src` into this group.
    pub fn replace_group_in_group(&mut self, src: &IdProperty) {
        if let Some(children) = src.group_children() {
            for prop in children {
                self.replace_in_group(prop.clone());
            }
        }
    }

    /// Merge `src` children in; existing names are overwritten only
    /// when `do_overwrite`, groups merge recursively either way.
    pub fn merge_group(&mut self, src: &IdProperty, do_overwrite: bool) {
        let Some(src_children) = src.group_children() else { return };
        for prop in src_children {
            let existing_is_group = matches!(
                self.get_property_from_group(&prop.name).map(|p| &p.value),
                Some(IdPropertyValue::Group(_))
            );
            if existing_is_group && matches!(prop.value, IdPropertyValue::Group(_)) {
                if let Some(dst) = self.get_property_from_group_mut(&prop.name) {
                    dst.merge_group(prop, do_overwrite);
                }
            } else if do_overwrite || self.get_property_from_group(&prop.name).is_none() {
                self.replace_in_group(prop.clone());
            }
        }
    }

    // ---- Typed group lookups ----

    pub fn group_lookup_string(&self, name: &str) -> Option<&str> {
        self.get_property_from_group(name)?.as_str()
    }
    pub fn group_lookup_float(&self, name: &str) -> Option<f32> {
        self.get_property_from_group(name)?.as_float()
    }
    pub fn group_lookup_int(&self, name: &str) -> Option<i32> {
        self.get_property_from_group(name)?.as_int()
    }
    pub fn group_lookup_bool(&self, name: &str) -> Option<bool> {
        self.get_property_from_group(name)?.as_bool()
    }
    pub fn group_lookup_float_array(&self, name: &str) -> Option<&[f32]> {
        match &self.get_property_from_group(name)?.value {
            IdPropertyValue::Array(ArrayValue::Float(v)) => Some(v),
            _ => None,
        }
    }

    // ---- Coercion ----

    pub fn coerce_to_int_or_zero(&self) -> i32 {
        match self.value {
            IdPropertyValue::Int(v) => v,
            IdPropertyValue::Double(v) => v as i32,
            IdPropertyValue::Float(v) => v as i32,
            IdPropertyValue::Bool(v) => v as i32,
            _ => 0,
        }
    }
    pub fn coerce_to_double_or_zero(&self) -> f64 {
        match self.value {
            IdPropertyValue::Double(v) => v,
            IdPropertyValue::Float(v) => v as f64,
            IdPropertyValue::Int(v) => v as f64,
            IdPropertyValue::Bool(v) => v as i32 as f64,
            _ => 0.0,
        }
    }
    pub fn coerce_to_float_or_zero(&self) -> f32 {
        match self.value {
            IdPropertyValue::Float(v) => v,
            IdPropertyValue::Double(v) => v as f32,
            IdPropertyValue::Int(v) => v as f32,
            IdPropertyValue::Bool(v) => v as i32 as f32,
            _ => 0.0,
        }
    }

    /// Reset to the reference's value (keeping this name/flags),
    /// used when reverting an override to its reference state.
    pub fn reset(&mut self, reference: &IdProperty) {
        self.value = reference.value.clone();
        self.ui_data = reference.ui_data.clone();
    }
    /// Clear content back to a default for its type.
    pub fn clear(&mut self) {
        self.value = match &self.value {
            IdPropertyValue::String { subtype, .. } => IdPropertyValue::String {
                bytes: Vec::new(),
                subtype: *subtype,
            },
            IdPropertyValue::Int(_) => IdPropertyValue::Int(0),
            IdPropertyValue::Float(_) => IdPropertyValue::Float(0.0),
            IdPropertyValue::Double(_) => IdPropertyValue::Double(0.0),
            IdPropertyValue::Bool(_) => IdPropertyValue::Bool(false),
            IdPropertyValue::Id(_) => IdPropertyValue::Id(None),
            IdPropertyValue::Array(array) => {
                let mut array = array.clone();
                array.resize(0);
                IdPropertyValue::Array(array)
            }
            IdPropertyValue::Group(_) => IdPropertyValue::Group(Vec::new()),
            IdPropertyValue::IdpArray(_) => IdPropertyValue::IdpArray(Vec::new()),
            IdPropertyValue::Struct { type_code, .. } => {
                IdPropertyValue::Struct { type_code: *type_code, payload: None }
            }
        };
    }

    /// Depth-first visit of this property and all descendants
    /// (group children, group-array items, IDP-array items).
    pub fn foreach_property(&self, visit: &mut dyn FnMut(&IdProperty)) {
        visit(self);
        match &self.value {
            IdPropertyValue::Group(children) | IdPropertyValue::IdpArray(children) => {
                for child in children {
                    child.foreach_property(visit);
                }
            }
            IdPropertyValue::Array(ArrayValue::Group(items)) => {
                for item in items {
                    item.foreach_property(visit);
                }
            }
            _ => {}
        }
    }
    pub fn contains_struct_type(&self) -> bool {
        let mut found = false;
        self.foreach_property(&mut |prop| {
            if is_struct_type(prop.type_code()) {
                found = true;
            }
        });
        found
    }

    // ---- UI data ----

    pub fn ui_data_type(&self) -> UiDataType {
        match &self.value {
            IdPropertyValue::String { .. } => UiDataType::String,
            IdPropertyValue::Id(_) => UiDataType::Id,
            IdPropertyValue::Int(_) => UiDataType::Int,
            IdPropertyValue::Array(ArrayValue::Int(_)) => UiDataType::Int,
            IdPropertyValue::Float(_) | IdPropertyValue::Double(_) => UiDataType::Float,
            IdPropertyValue::Array(ArrayValue::Float(_))
            | IdPropertyValue::Array(ArrayValue::Double(_)) => UiDataType::Float,
            IdPropertyValue::Bool(_) => UiDataType::Boolean,
            IdPropertyValue::Array(ArrayValue::Bool(_)) => UiDataType::Boolean,
            _ => UiDataType::Unsupported,
        }
    }
    pub fn ui_data_supported(&self) -> bool {
        self.ui_data_type() != UiDataType::Unsupported
    }
    /// Get or create UI data with upstream defaults (full-range
    /// min/max, step 1, float precision 3).
    pub fn ui_data_ensure(&mut self) -> Option<&mut UiData> {
        if self.ui_data.is_none() {
            let kind = match self.ui_data_type() {
                UiDataType::Unsupported => return None,
                UiDataType::Int => UiDataKind::Int {
                    default_array: Vec::new(),
                    min: i32::MIN,
                    max: i32::MAX,
                    soft_min: i32::MIN,
                    soft_max: i32::MAX,
                    step: 1,
                    default_value: 0,
                    enum_items: Vec::new(),
                },
                UiDataType::Float => UiDataKind::Float {
                    default_array: Vec::new(),
                    step: 1.0,
                    precision: 3,
                    min: -(f32::MAX as f64),
                    max: f32::MAX as f64,
                    soft_min: -(f32::MAX as f64),
                    soft_max: f32::MAX as f64,
                    default_value: 0.0,
                },
                UiDataType::Boolean => {
                    UiDataKind::Bool { default_array: Vec::new(), default_value: false }
                }
                UiDataType::String => UiDataKind::String { default_value: None },
                UiDataType::Id => UiDataKind::Id { id_type: 0 },
            };
            self.ui_data = Some(Box::new(UiData {
                description: None,
                rna_subtype: 0,
                kind,
            }));
        }
        self.ui_data.as_deref_mut()
    }
    pub fn ui_data_free(&mut self) {
        self.ui_data = None;
    }
    /// Enum item matching this int property's value, if any.
    pub fn enum_item_find(&self) -> Option<&EnumItem> {
        let value = self.as_int()?;
        match &self.ui_data.as_ref()?.kind {
            UiDataKind::Int { enum_items, .. } => {
                enum_items.iter().find(|item| item.value == value)
            }
            _ => None,
        }
    }
}

/// Validate enum items: non-empty, unique identifiers and values.
/// Errors are reported through `error_fn` when given.
pub fn enum_items_validate(items: &[EnumItem], error_fn: Option<&mut dyn FnMut(&str)>) -> bool {
    let mut error_fn = error_fn;
    let mut report = |msg: String| {
        if let Some(f) = error_fn.as_deref_mut() {
            f(&msg);
        }
    };
    let mut used_values: HashSet<i32> = HashSet::new();
    let mut used_identifiers: HashSet<&str> = HashSet::new();
    let mut is_valid = true;
    for item in items {
        if item.identifier.is_empty() {
            report("Item identifier is empty".to_string());
            is_valid = false;
        }
        if !used_identifiers.insert(item.identifier.as_str()) {
            report(format!("Item identifier '{}' is already used", item.identifier));
            is_valid = false;
        }
        if !used_values.insert(item.value) {
            report(format!(
                "Item value {} for item '{}' is already used",
                item.value, item.identifier
            ));
            is_valid = false;
        }
    }
    is_valid
}

/// Structural equality. Non-strict mode treats a missing property
/// as equal (used when comparing against a reference that may lack
/// newer properties) and ignores extra group children on one side.
pub fn equals_properties_ex(
    prop1: Option<&IdProperty>,
    prop2: Option<&IdProperty>,
    is_strict: bool,
) -> bool {
    let (Some(a), Some(b)) = (prop1, prop2) else {
        return match (prop1, prop2) {
            (None, None) => true,
            _ => !is_strict,
        };
    };
    if a.type_code() != b.type_code() {
        return false;
    }
    match (&a.value, &b.value) {
        (IdPropertyValue::Group(children_a), IdPropertyValue::Group(_)) => {
            if is_strict && a.len() != b.len() {
                return false;
            }
            children_a.iter().all(|child| {
                equals_properties_ex(Some(child), b.get_property_from_group(&child.name), is_strict)
            })
        }
        (IdPropertyValue::IdpArray(items_a), IdPropertyValue::IdpArray(items_b)) => {
            items_a.len() == items_b.len()
                && items_a
                    .iter()
                    .zip(items_b)
                    .all(|(x, y)| equals_properties_ex(Some(x), Some(y), is_strict))
        }
        (
            IdPropertyValue::Array(ArrayValue::Group(items_a)),
            IdPropertyValue::Array(ArrayValue::Group(items_b)),
        ) => {
            items_a.len() == items_b.len()
                && items_a
                    .iter()
                    .zip(items_b)
                    .all(|(x, y)| equals_properties_ex(Some(x), Some(y), is_strict))
        }
        (
            IdPropertyValue::Struct { payload: pa, .. },
            IdPropertyValue::Struct { payload: pb, .. },
        ) => match (pa, pb) {
            (None, None) => true,
            (Some(x), Some(y)) => {
                if let Some(info) = struct_type_info(a.type_code()) {
                    if let Some(equals) = info.equals {
                        return equals(x, y);
                    }
                }
                x == y
            }
            _ => false,
        },
        // Scalars, strings (subtype+bytes), typed arrays, IDs:
        // value equality is exactly the upstream comparison.
        _ => a.value == b.value,
    }
}

pub fn equals_properties(prop1: Option<&IdProperty>, prop2: Option<&IdProperty>) -> bool {
    equals_properties_ex(prop1, prop2, true)
}

/// Convert UI data between compatible kinds, carrying the shared
/// base (description/subtype) and numeric ranges/defaults across.
/// Returns None for unsupported conversions.
pub fn try_convert_ui_data(src: &UiData, dst_type: UiDataType) -> Option<UiData> {
    let base = |kind: UiDataKind| UiData {
        description: src.description.clone(),
        rna_subtype: src.rna_subtype,
        kind,
    };
    let kind = match (&src.kind, dst_type) {
        (UiDataKind::Int { .. }, UiDataType::Int)
        | (UiDataKind::Float { .. }, UiDataType::Float)
        | (UiDataKind::Bool { .. }, UiDataType::Boolean)
        | (UiDataKind::String { .. }, UiDataType::String)
        | (UiDataKind::Id { .. }, UiDataType::Id) => src.kind.clone(),
        (
            UiDataKind::Int { default_array, min, max, soft_min, soft_max, default_value, .. },
            UiDataType::Float,
        ) => UiDataKind::Float {
            default_array: default_array.iter().map(|&v| v as f64).collect(),
            step: 1.0,
            precision: 3,
            min: *min as f64,
            max: *max as f64,
            soft_min: *soft_min as f64,
            soft_max: *soft_max as f64,
            default_value: *default_value as f64,
        },
        (
            UiDataKind::Float { default_array, min, max, soft_min, soft_max, default_value, .. },
            UiDataType::Int,
        ) => UiDataKind::Int {
            default_array: default_array.iter().map(|&v| v as i32).collect(),
            min: *min as i32,
            max: *max as i32,
            soft_min: *soft_min as i32,
            soft_max: *soft_max as i32,
            step: 1,
            default_value: *default_value as i32,
            enum_items: Vec::new(),
        },
        (UiDataKind::Bool { default_array, default_value }, UiDataType::Int) => {
            UiDataKind::Int {
                default_array: default_array.iter().map(|&v| v as i32).collect(),
                min: 0,
                max: 1,
                soft_min: 0,
                soft_max: 1,
                step: 1,
                default_value: *default_value as i32,
                enum_items: Vec::new(),
            }
        }
        (UiDataKind::Int { default_value, .. }, UiDataType::Boolean) => UiDataKind::Bool {
            default_array: Vec::new(),
            default_value: *default_value != 0,
        },
        _ => return None,
    };
    Some(base(kind))
}

/// Hash the whole tree over the same fields upstream feeds its
/// hasher: name, type, scalar bits, string/array bytes, ID session
/// uid; groups recurse through the foreach walk.
pub fn hash_property(base: &IdProperty) -> u64 {
    let mut lanes = [0xcbf2_9ce4_8422_2325u64, 0x8422_2325_cbf2_9ce4u64];
    let mut update = |bytes: &[u8]| {
        for &b in bytes {
            lanes[0] = (lanes[0] ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            lanes[1] = (lanes[1] ^ (b as u64).rotate_left(23))
                .wrapping_mul(0x0000_0100_0000_01b3u64.rotate_left(17));
        }
    };
    base.foreach_property(&mut |prop| {
        update(prop.name.as_bytes());
        update(&[prop.type_code() as u8]);
        match &prop.value {
            IdPropertyValue::Int(v) => update(&v.to_le_bytes()),
            IdPropertyValue::Float(v) => update(&v.to_bits().to_le_bytes()),
            IdPropertyValue::Bool(v) => update(&[*v as u8]),
            IdPropertyValue::Double(v) => update(&v.to_bits().to_le_bytes()),
            IdPropertyValue::String { bytes, .. } => update(bytes),
            IdPropertyValue::Array(array) => {
                update(&[array.subtype() as u8]);
                match array {
                    ArrayValue::Int(v) => {
                        for x in v {
                            update(&x.to_le_bytes());
                        }
                    }
                    ArrayValue::Float(v) => {
                        for x in v {
                            update(&x.to_bits().to_le_bytes());
                        }
                    }
                    ArrayValue::Double(v) => {
                        for x in v {
                            update(&x.to_bits().to_le_bytes());
                        }
                    }
                    ArrayValue::Bool(v) => {
                        for x in v {
                            update(&[*x as u8]);
                        }
                    }
                    ArrayValue::Group(_) => {}
                }
            }
            IdPropertyValue::Id(Some((_, session_uid))) => {
                update(&session_uid.to_le_bytes())
            }
            _ => {}
        }
    });
    lanes[0] ^ lanes[1].rotate_left(32)
}

// ---- Registered struct types ----

#[derive(Clone)]
pub struct StructTypeInfo {
    pub type_code: i8,
    pub rna_identifier: &'static str,
    pub copy: Option<fn(&[u8]) -> Vec<u8>>,
    pub equals: Option<fn(&[u8], &[u8]) -> bool>,
}

pub fn is_struct_type(type_code: i8) -> bool {
    matches!(
        type_code,
        idp_type::CURVE_MAPPING | idp_type::COLOR_BAND | idp_type::CURVE_PROFILE
    )
}

static STRUCT_TYPES: Mutex<Option<HashMap<i8, StructTypeInfo>>> = Mutex::new(None);

pub fn struct_type_register(info: StructTypeInfo) {
    let mut guard = STRUCT_TYPES.lock().unwrap_or_else(|e| e.into_inner());
    guard.get_or_insert_with(HashMap::new).insert(info.type_code, info);
}
pub fn struct_type_info(type_code: i8) -> Option<StructTypeInfo> {
    let guard = STRUCT_TYPES.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref()?.get(&type_code).cloned()
}
pub fn struct_type_find_by_rna_identifier(identifier: &str) -> Option<StructTypeInfo> {
    let guard = STRUCT_TYPES.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref()?.values().find(|info| info.rna_identifier == identifier).cloned()
}
/// Register the three built-in struct payload types.
pub fn struct_type_init() {
    for (type_code, rna_identifier) in [
        (idp_type::CURVE_MAPPING, "CurveMapping"),
        (idp_type::COLOR_BAND, "ColorRamp"),
        (idp_type::CURVE_PROFILE, "CurveProfile"),
    ] {
        struct_type_register(StructTypeInfo {
            type_code,
            rna_identifier,
            copy: Some(|bytes| bytes.to_vec()),
            equals: Some(|a, b| a == b),
        });
    }
}
pub fn struct_type_exit() {
    let mut guard = STRUCT_TYPES.lock().unwrap_or_else(|e| e.into_inner());
    *guard = None;
}

/// Properties holder for a data-block: its custom-property group
/// plus the separate system-properties group.
#[derive(Clone, Debug, Default)]
pub struct IdProperties {
    pub properties: Option<IdProperty>,
    pub system_properties: Option<IdProperty>,
}
impl IdProperties {
    pub fn ensure_properties(&mut self) -> &mut IdProperty {
        self.properties.get_or_insert_with(|| IdProperty::new_group("", 0))
    }
    pub fn ensure_system_properties(&mut self) -> &mut IdProperty {
        self.system_properties.get_or_insert_with(|| IdProperty::new_group("", 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group_with(children: Vec<IdProperty>) -> IdProperty {
        let mut group = IdProperty::new_group("root", 0);
        for child in children {
            group.add_to_group(child).unwrap();
        }
        group
    }

    #[test]
    fn group_add_replace_remove_lookup() {
        let mut group = group_with(vec![
            IdProperty::new_int("a", 1, 0),
            IdProperty::new_string("s", "hi", 0),
            IdProperty::new_bool("b", true, 0),
        ]);
        assert_eq!(group.group_lookup_int("a"), Some(1));
        assert_eq!(group.group_lookup_string("s"), Some("hi"));
        assert_eq!(group.group_lookup_bool("b"), Some(true));
        assert!(group.add_to_group(IdProperty::new_int("a", 2, 0)).is_err());
        group.replace_in_group(IdProperty::new_int("a", 5, 0));
        assert_eq!(group.group_lookup_int("a"), Some(5));
        assert_eq!(group.len(), 3);
        assert!(group.free_from_group("s"));
        assert_eq!(group.group_lookup_string("s"), None);
        assert!(
            group
                .get_property_type_from_group("a", 1 << idp_type::INT)
                .is_some()
        );
        assert!(
            group
                .get_property_type_from_group("a", 1 << idp_type::STRING)
                .is_none()
        );
    }

    #[test]
    fn sync_values_types_and_merge() {
        let mut dst = group_with(vec![
            IdProperty::new_int("a", 1, 0),
            IdProperty::new_int("gone", 9, 0),
        ]);
        let src = group_with(vec![
            IdProperty::new_int("a", 42, 0),
            IdProperty::new_string("new", "x", 0),
        ]);
        dst.sync_group_values(&src);
        assert_eq!(dst.group_lookup_int("a"), Some(42));
        dst.sync_group_types(&src, false);
        assert!(dst.get_property_from_group("gone").is_none());

        let mut dst = group_with(vec![IdProperty::new_int("a", 1, 0)]);
        dst.merge_group(&src, false);
        assert_eq!(dst.group_lookup_int("a"), Some(1));
        assert_eq!(dst.group_lookup_string("new"), Some("x"));
        dst.merge_group(&src, true);
        assert_eq!(dst.group_lookup_int("a"), Some(42));
    }

    #[test]
    fn arrays_idp_array_and_resize() {
        let mut array = IdProperty::new_array("v", ArrayValue::Float(vec![1.0, 2.0]), 0);
        assert_eq!(array.subtype(), idp_type::FLOAT);
        array.resize_array(4);
        assert_eq!(array.len(), 4);
        let mut group = group_with(vec![array]);
        assert_eq!(group.group_lookup_float_array("v").unwrap().len(), 4);
        group.replace_in_group(IdProperty::new_int("v", 0, 0));

        let mut items = IdProperty::new_idp_array("items");
        items.append_array(IdProperty::new_int("", 1, 0));
        items.set_index_array(2, IdProperty::new_int("", 3, 0));
        assert_eq!(items.len(), 3);
        assert_eq!(items.get_index_array(2).unwrap().as_int(), Some(3));
        assert!(resize_grow_size(100) > 100);
    }

    #[test]
    fn equality_strict_and_loose() {
        let a = group_with(vec![IdProperty::new_int("a", 1, 0)]);
        let b = group_with(vec![
            IdProperty::new_int("a", 1, 0),
            IdProperty::new_int("extra", 2, 0),
        ]);
        assert!(!equals_properties(Some(&a), Some(&b)));
        assert!(equals_properties_ex(Some(&a), Some(&b), false));
        assert!(equals_properties(None, None));
        assert!(!equals_properties(Some(&a), None));
        assert!(equals_properties_ex(Some(&a), None, false));
        let byte_string = IdProperty::new_string_bytes("s", b"a\0b", 0);
        let utf8_string = IdProperty::new_string("s", "a", 0);
        assert!(!equals_properties(Some(&byte_string), Some(&utf8_string)));
    }

    #[test]
    fn coercion_and_clear_reset() {
        assert_eq!(IdProperty::new_float("f", 2.9, 0).coerce_to_int_or_zero(), 2);
        assert_eq!(IdProperty::new_bool("b", true, 0).coerce_to_double_or_zero(), 1.0);
        assert_eq!(IdProperty::new_string("s", "x", 0).coerce_to_float_or_zero(), 0.0);
        let mut prop = IdProperty::new_int("a", 7, 0);
        prop.clear();
        assert_eq!(prop.as_int(), Some(0));
        prop.reset(&IdProperty::new_int("a", 3, 0));
        assert_eq!(prop.as_int(), Some(3));
    }

    #[test]
    fn ui_data_defaults_enum_and_convert() {
        let mut prop = IdProperty::new_int("mode", 1, 0);
        assert_eq!(prop.ui_data_type(), UiDataType::Int);
        let ui = prop.ui_data_ensure().unwrap();
        match &mut ui.kind {
            UiDataKind::Int { min, max, step, enum_items, .. } => {
                assert_eq!((*min, *max, *step), (i32::MIN, i32::MAX, 1));
                enum_items.push(EnumItem {
                    identifier: "ONE".into(),
                    value: 1,
                    ..Default::default()
                });
            }
            _ => panic!("int ui data expected"),
        }
        assert_eq!(prop.enum_item_find().unwrap().identifier, "ONE");
        assert!(!IdProperty::new_group("g", 0).ui_data_supported());

        let converted = try_convert_ui_data(prop.ui_data.as_ref().unwrap(), UiDataType::Float)
            .unwrap();
        assert!(matches!(converted.kind, UiDataKind::Float { .. }));
        assert!(try_convert_ui_data(&converted, UiDataType::String).is_none());

        let mut errors = Vec::new();
        let items = vec![
            EnumItem { identifier: "A".into(), value: 0, ..Default::default() },
            EnumItem { identifier: "A".into(), value: 0, ..Default::default() },
            EnumItem { identifier: String::new(), value: 2, ..Default::default() },
        ];
        assert!(!enum_items_validate(&items, Some(&mut |e| errors.push(e.to_string()))));
        assert_eq!(errors.len(), 3);
    }

    #[test]
    fn hash_and_struct_registry() {
        struct_type_init();
        assert!(is_struct_type(idp_type::COLOR_BAND));
        assert_eq!(
            struct_type_find_by_rna_identifier("ColorRamp").unwrap().type_code,
            idp_type::COLOR_BAND
        );
        let a = group_with(vec![IdProperty::new_int("a", 1, 0)]);
        let b = group_with(vec![IdProperty::new_int("a", 2, 0)]);
        assert_ne!(hash_property(&a), hash_property(&b));
        assert_eq!(hash_property(&a), hash_property(&a.clone()));
        let with_struct = group_with(vec![IdProperty::new_struct(
            "ramp",
            idp_type::COLOR_BAND,
            Some(vec![1, 2]),
            0,
        )]);
        assert!(with_struct.contains_struct_type());
        struct_type_exit();
    }

    #[test]
    fn assign_id_refcounts() {
        let mut prop = IdProperty::new_id("ref", Some((10, 100)), 0);
        let (mut plus, mut min) = (Vec::new(), Vec::new());
        prop.assign_id(
            Some((11, 101)),
            0,
            &mut |id| plus.push(id),
            &mut |id| min.push(id),
        );
        assert_eq!(min, vec![10]);
        assert_eq!(plus, vec![11]);
        prop.assign_id(
            None,
            LIB_ID_CREATE_NO_USER_REFCOUNT,
            &mut |id| plus.push(id),
            &mut |id| min.push(id),
        );
        assert_eq!(plus.len(), 1);
        assert_eq!(min.len(), 1);
    }
}
