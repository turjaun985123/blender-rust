// Runtime RNA access surface: struct/property metadata queries, typed
// get/set with clamping and defaults, collections, function parameters,
// string forms, comparison and library-override status. Data lives in a
// local `Data` model standing in for DNA structs behind PointerRNA.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_access.hh";
pub const ORIGINAL_LINES: usize = 1294;
pub const STATUS: &str = "written-partial: depsgraph tagging on update, context-derived editability/animation state, IDProperty storage internals, Python type objects and real library-override operations need the runtime; access logic over the local model is implemented";

use std::collections::{BTreeMap, BTreeSet};

pub mod property_flag {
    pub const EDITABLE: u32 = 1 << 0;
    pub const ANIMATABLE: u32 = 1 << 1;
    pub const REGISTER: u32 = 1 << 4;
    pub const ID_REFCOUNT: u32 = 1 << 6;
    pub const PTR_NO_OWNERSHIP: u32 = 1 << 7;
    pub const IDPROPERTY: u32 = 1 << 10;
    pub const LIB_EXCEPTION: u32 = 1 << 16;
    pub const DYNAMIC: u32 = 1 << 17;
    pub const NEVER_NULL: u32 = 1 << 18;
    pub const HIDDEN: u32 = 1 << 19;
    pub const ENUM_FLAG: u32 = 1 << 21;
    pub const CONTEXT_UPDATE: u32 = 1 << 22;
    pub const NEVER_UNLINK: u32 = 1 << 25;
    pub const NO_DEG_UPDATE: u32 = 1 << 30;
}
pub mod override_flag {
    pub const OVERRIDABLE_LIBRARY: i32 = 1 << 0;
    pub const NO_COMPARISON: i32 = 1 << 1;
    pub const IGNORE: i32 = 1 << 2;
    pub const LIBRARY_INSERTION: i32 = 1 << 10;
    pub const NO_PROP_NAME: i32 = 1 << 11;
}
pub mod struct_flag {
    pub const ID: i32 = 1 << 0;
    pub const ID_REFCOUNT: i32 = 1 << 1;
    pub const UNDO: i32 = 1 << 2;
    pub const RUNTIME: i32 = 1 << 3;
    pub const NO_IDPROPERTIES: i32 = 1 << 6;
    pub const NO_DATABLOCK_IDPROPERTIES: i32 = 1 << 7;
    pub const CONTAINS_DATABLOCK_IDPROPERTIES: i32 = 1 << 8;
    pub const PUBLIC_NAMESPACE: i32 = 1 << 9;
    pub const PUBLIC_NAMESPACE_INHERIT: i32 = 1 << 10;
    pub const RNA_DEFINITION: i32 = 1 << 12;
    pub const NO_DNASTRUCT_IDPROPERTIES: i32 = 1 << 13;
    pub const CONTAINS_DNASTRUCT_IDPROPERTIES: i32 = 1 << 14;
}
pub mod parameter_flag {
    pub const REQUIRED: i16 = 1 << 0;
    pub const OUTPUT: i16 = 1 << 1;
    pub const RNAPTR: i16 = 1 << 2;
    pub const PYFUNC_REGISTER_OPTIONAL: i16 = 1 << 3;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyType { Boolean = 0, Int = 1, Float = 2, String = 3, Enum = 4, Pointer = 5, Collection = 6 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaStatus { Success = 0, IndexOutOfRange = 1, Immutable = 2, Unsupported = 3 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}
impl EnumPropertyItem {
    pub const fn new(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> Self {
        Self { value, identifier, icon: 0, name: Some(name), description: Some(description) }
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
    Text(String),
    Enum(i32),
    Pointer(Option<Box<Data>>),
    Collection(Vec<Data>),
}
impl Value {
    pub fn zero_for(prop: &PropertyDef) -> Value {
        let len = prop.array_length().max(0) as usize;
        match prop.prop_type {
            PropertyType::Boolean if prop.is_array() => Value::BoolArray(vec![false; len]),
            PropertyType::Boolean => Value::Bool(false),
            PropertyType::Int if prop.is_array() => Value::IntArray(vec![0; len]),
            PropertyType::Int => Value::Int(0),
            PropertyType::Float if prop.is_array() => Value::FloatArray(vec![0.0; len]),
            PropertyType::Float => Value::Float(0.0),
            PropertyType::String => Value::Text(String::new()),
            PropertyType::Enum => Value::Enum(0),
            PropertyType::Pointer => Value::Pointer(None),
            PropertyType::Collection => Value::Collection(Vec::new()),
        }
    }
}

/// Local DNA stand-in: named values plus set/override/animation marks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub type_name: String,
    pub owner_id: Option<String>,
    pub name: String,
    pub values: BTreeMap<String, Value>,
    pub is_set: BTreeSet<String>,
    pub overridden: BTreeSet<String>,
    pub animated: BTreeSet<String>,
    pub idprops: BTreeMap<String, Value>,
    pub system_idprops: BTreeMap<String, Value>,
    pub updates: Vec<String>,
    pub library_linked: bool,
    pub id_user_count: i32,
}
impl Data {
    pub fn new(type_name: &str) -> Self {
        Self { type_name: type_name.to_string(), ..Default::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDef {
    pub identifier: String,
    pub label: String,
    pub description: String,
    pub translation_context: String,
    pub icon: i32,
    pub prop_type: PropertyType,
    pub subtype: i32,
    pub flag: u32,
    pub override_flags: i32,
    pub parameter_flags: i16,
    pub tags: i32,
    pub path_template_type: i32,
    pub array_lengths: Vec<i32>,
    pub dynamic: bool,
    pub string_maxlength: i32,
    pub string_is_utf8: bool,
    pub int_range: (i32, i32),
    pub float_range: (f32, f32),
    pub default_value: Option<Value>,
    pub enum_items: Vec<EnumPropertyItem>,
    pub pointer_type: Option<String>,
    pub raw_type: i32,
    pub update_func: Option<String>,
    pub search_flag: i32,
    pub deprecated: Option<(String, i16, i16)>,
    pub builtin: bool,
    pub runtime: bool,
    pub py_data: Option<String>,
}
impl PropertyDef {
    pub fn new(identifier: &str, prop_type: PropertyType) -> Self {
        let mut flag = 0;
        if !matches!(prop_type, PropertyType::Pointer | PropertyType::Collection) {
            flag |= property_flag::EDITABLE | property_flag::ANIMATABLE;
        }
        Self {
            identifier: identifier.to_string(),
            label: identifier.to_string(),
            description: String::new(),
            translation_context: String::new(),
            icon: 0,
            prop_type,
            subtype: 0,
            flag,
            override_flags: 0,
            parameter_flags: 0,
            tags: 0,
            path_template_type: 0,
            array_lengths: Vec::new(),
            dynamic: false,
            string_maxlength: 0,
            string_is_utf8: true,
            int_range: (i32::MIN, i32::MAX),
            float_range: (f32::MIN, f32::MAX),
            default_value: None,
            enum_items: Vec::new(),
            pointer_type: None,
            raw_type: -1,
            update_func: None,
            search_flag: 0,
            deprecated: None,
            builtin: true,
            runtime: false,
            py_data: None,
        }
    }
    pub fn is_array(&self) -> bool { !self.array_lengths.is_empty() || self.dynamic }
    pub fn array_length(&self) -> i32 {
        if self.array_lengths.is_empty() { 0 } else { self.array_lengths.iter().product() }
    }
    pub fn default_or_zero(&self) -> Value {
        self.default_value.clone().unwrap_or_else(|| Value::zero_for(self))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FunctionDef {
    pub identifier: String,
    pub description: String,
    pub flag: i32,
    pub parameters: Vec<PropertyDef>,
    pub defined: bool,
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
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
    pub name_property: Option<String>,
    pub iterator_property: Option<String>,
    pub property_tags: Vec<EnumPropertyItem>,
    pub id_code: i16,
    pub py_type: Option<String>,
    pub blender_type: Option<String>,
    pub register_func: Option<String>,
    pub unregister_func: Option<String>,
    pub instance_func: Option<String>,
}
impl StructDef {
    pub fn new(identifier: &str) -> Self {
        Self { identifier: identifier.to_string(), label: identifier.to_string(),
               flag: struct_flag::UNDO, ..Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderRna { pub structs: Vec<StructDef> }
impl BlenderRna {
    pub fn struct_find(&self, identifier: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.identifier == identifier)
    }
    pub fn struct_find_mut(&mut self, identifier: &str) -> Option<&mut StructDef> {
        self.structs.iter_mut().find(|s| s.identifier == identifier)
    }
    /// Inheritance chain from `srna` up through bases (cycle-safe).
    pub fn chain<'a>(&'a self, srna: &'a StructDef) -> Vec<&'a StructDef> {
        let mut out = vec![srna];
        let mut seen = BTreeSet::new();
        seen.insert(srna.identifier.clone());
        let mut current = srna;
        while let Some(base_name) = &current.base {
            if !seen.insert(base_name.clone()) { break; }
            match self.struct_find(base_name) {
                Some(base) => { out.push(base); current = base; }
                None => break,
            }
        }
        out
    }
    pub fn struct_is_a(&self, srna: &StructDef, parent: &StructDef) -> bool {
        self.chain(srna).iter().any(|s| s.identifier == parent.identifier)
    }
    pub fn struct_base_child_of<'a>(&'a self, srna: &'a StructDef, parent: &StructDef) -> Option<&'a StructDef> {
        // The direct child of `parent` on the path from srna upward.
        let chain = self.chain(srna);
        for window in chain.windows(2) {
            if window[1].identifier == parent.identifier { return Some(window[0]); }
        }
        if srna.identifier == parent.identifier { Some(srna) } else { None }
    }
    pub fn struct_find_property<'a>(&'a self, srna: &'a StructDef, identifier: &str) -> Option<&'a PropertyDef> {
        self.chain(srna).iter()
            .find_map(|s| s.properties.iter().find(|p| p.identifier == identifier))
    }
    pub fn struct_type_find_property_no_base<'a>(&'a self, srna: &'a StructDef, identifier: &str) -> Option<&'a PropertyDef> {
        srna.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn struct_count_properties(&self, srna: &StructDef) -> u32 {
        self.chain(srna).iter().map(|s| s.properties.len() as u32).sum()
    }
    pub fn struct_find_function<'a>(&'a self, srna: &'a StructDef, identifier: &str) -> Option<&'a FunctionDef> {
        self.chain(srna).iter()
            .find_map(|s| s.functions.iter().find(|f| f.identifier == identifier))
    }
    pub fn struct_available_or_report(&self, identifier: &str, reports: &mut Vec<String>) -> bool {
        if self.struct_find(identifier).is_some() { true } else {
            reports.push(format!("RNA type \"{identifier}\" is not available"));
            false
        }
    }
    pub fn id_code_to_rna_type(&self, idcode: i16) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.id_code == idcode && idcode != 0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerRna {
    pub owner_id: Option<String>,
    pub type_name: Option<String>,
    pub data_name: Option<String>,
}
impl PointerRna {
    pub fn has_data(&self) -> bool { self.data_name.is_some() }
}
pub fn rna_main_pointer_create(main_name: &str) -> PointerRna {
    PointerRna { owner_id: None, type_name: Some("BlendData".into()), data_name: Some(main_name.into()) }
}
pub fn rna_id_pointer_create(id_name: &str, type_name: &str) -> PointerRna {
    PointerRna { owner_id: Some(id_name.into()), type_name: Some(type_name.into()), data_name: Some(id_name.into()) }
}
pub fn rna_pointer_create_discrete(owner: Option<&str>, type_name: &str, data_name: &str) -> PointerRna {
    PointerRna { owner_id: owner.map(str::to_string), type_name: Some(type_name.into()), data_name: Some(data_name.into()) }
}
pub fn rna_pointer_create_id_subdata(id_name: &str, type_name: &str, data_name: &str) -> PointerRna {
    rna_pointer_create_discrete(Some(id_name), type_name, data_name)
}
pub fn rna_blender_rna_pointer_create() -> PointerRna {
    PointerRna { owner_id: None, type_name: Some("BlenderRNA".into()), data_name: Some("blender_rna".into()) }
}
/// Recast resolves to the concrete type recorded on the data.
pub fn rna_pointer_recast(ptr: &PointerRna, data: &Data) -> PointerRna {
    PointerRna { owner_id: ptr.owner_id.clone(), type_name: Some(data.type_name.clone()), data_name: ptr.data_name.clone() }
}

// Struct metadata -----------------------------------------------------------
pub fn rna_struct_identifier(srna: &StructDef) -> &str { &srna.identifier }
pub fn rna_struct_ui_name(srna: &StructDef) -> &str { &srna.label }
pub fn rna_struct_ui_description(srna: &StructDef) -> &str { &srna.description }
pub fn rna_struct_translation_context(srna: &StructDef) -> &str { &srna.translation_context }
pub fn rna_struct_ui_icon(srna: &StructDef) -> i32 { srna.icon }
pub fn rna_struct_to_string(srna: &StructDef) -> String {
    format!("<class 'bpy.types.{}'>", srna.identifier)
}
pub fn rna_struct_is_id(srna: &StructDef) -> bool { srna.flag & struct_flag::ID != 0 }
pub fn rna_struct_in_public_namespace(srna: &StructDef) -> bool {
    srna.flag & struct_flag::PUBLIC_NAMESPACE != 0
}
pub fn rna_struct_idprops_check(srna: &StructDef) -> bool {
    srna.flag & struct_flag::NO_IDPROPERTIES == 0
}
pub fn rna_struct_idprops_datablock_allowed(srna: &StructDef) -> bool {
    srna.flag & struct_flag::NO_DATABLOCK_IDPROPERTIES == 0
}
pub fn rna_struct_idprops_contains_datablock(srna: &StructDef) -> bool {
    srna.flag & struct_flag::CONTAINS_DATABLOCK_IDPROPERTIES != 0
}
pub fn rna_struct_idprops_struct_allowed(srna: &StructDef) -> bool {
    srna.flag & struct_flag::NO_DNASTRUCT_IDPROPERTIES == 0
}
pub fn rna_struct_idprops_contains_struct(srna: &StructDef) -> bool {
    srna.flag & struct_flag::CONTAINS_DNASTRUCT_IDPROPERTIES != 0
}
pub fn rna_struct_system_idprops_register_check(srna: &StructDef) -> bool {
    srna.register_func.is_some()
}
pub fn rna_struct_idprops<'a>(data: &'a mut Data, create: bool) -> Option<&'a mut BTreeMap<String, Value>> {
    if create || !data.idprops.is_empty() { Some(&mut data.idprops) } else { None }
}
pub fn rna_struct_system_idprops<'a>(data: &'a mut Data, create: bool) -> Option<&'a mut BTreeMap<String, Value>> {
    if create || !data.system_idprops.is_empty() { Some(&mut data.system_idprops) } else { None }
}
pub fn rna_struct_system_idprops_unset(data: &mut Data, identifier: &str) -> bool {
    data.system_idprops.remove(identifier).is_some()
}
pub fn rna_type_to_id_code(srna: &StructDef) -> i16 { srna.id_code }

// Property metadata ---------------------------------------------------------
pub fn rna_property_identifier(prop: &PropertyDef) -> &str { &prop.identifier }
pub fn rna_property_description(prop: &PropertyDef) -> &str { &prop.description }
pub fn rna_property_type(prop: &PropertyDef) -> PropertyType { prop.prop_type }
pub fn rna_property_subtype(prop: &PropertyDef) -> i32 { prop.subtype }
pub fn rna_property_unit(prop: &PropertyDef) -> i32 { prop.subtype & 0x00ff_0000 }
pub fn rna_property_flag(prop: &PropertyDef) -> u32 { prop.flag }
pub fn rna_property_override_flag(prop: &PropertyDef) -> i32 { prop.override_flags }
pub fn rna_property_tags(prop: &PropertyDef) -> i32 { prop.tags }
pub fn rna_property_path_template_type(prop: &PropertyDef) -> i32 { prop.path_template_type }
pub fn rna_property_builtin(prop: &PropertyDef) -> bool { prop.builtin }
pub fn rna_property_is_runtime(prop: &PropertyDef) -> bool { prop.runtime }
pub fn rna_property_ui_name(prop: &PropertyDef) -> &str { &prop.label }
pub fn rna_property_ui_description(prop: &PropertyDef) -> &str { &prop.description }
pub fn rna_property_translation_context(prop: &PropertyDef) -> &str { &prop.translation_context }
pub fn rna_property_ui_icon(prop: &PropertyDef) -> i32 { prop.icon }
pub fn rna_property_string_maxlength(prop: &PropertyDef) -> i32 { prop.string_maxlength }
pub fn rna_property_string_is_utf8(prop: &PropertyDef) -> bool { prop.string_is_utf8 }
pub fn rna_property_undo_check(prop: &PropertyDef, srna: &StructDef) -> bool {
    srna.flag & struct_flag::UNDO != 0 || prop.flag & (1 << 13) != 0
}
pub fn rna_property_array_check(prop: &PropertyDef) -> bool { prop.is_array() }
pub fn rna_property_array_length(data: &Data, prop: &PropertyDef) -> i32 {
    if prop.dynamic {
        return match data.values.get(&prop.identifier) {
            Some(Value::BoolArray(v)) => v.len() as i32,
            Some(Value::IntArray(v)) => v.len() as i32,
            Some(Value::FloatArray(v)) => v.len() as i32,
            _ => 0,
        };
    }
    prop.array_length()
}
pub fn rna_property_multi_array_length(prop: &PropertyDef, dimension: i32) -> i32 {
    prop.array_lengths.get(dimension as usize).copied().unwrap_or(0)
}
pub fn rna_property_array_dimension(prop: &PropertyDef) -> (i32, Vec<i32>) {
    (prop.array_lengths.len() as i32, prop.array_lengths.clone())
}
/// Axis letter for an array index: x/y/z/w, then a/b/c...
pub fn rna_property_array_item_char(prop: &PropertyDef, index: i32) -> char {
    let _ = prop;
    match index {
        0 => 'x', 1 => 'y', 2 => 'z', 3 => 'w',
        n if n >= 0 => char::from(b'a' + ((n - 4) % 26) as u8),
        _ => '\0',
    }
}
pub fn rna_property_array_item_index(prop: &PropertyDef, name: char) -> i32 {
    let _ = prop;
    match name {
        'x' => 0, 'y' => 1, 'z' => 2, 'w' => 3,
        'a'..='z' => 4 + (name as i32 - 'a' as i32),
        _ => -1,
    }
}
pub fn rna_property_int_range(prop: &PropertyDef) -> (i32, i32) { prop.int_range }
pub fn rna_property_float_range(prop: &PropertyDef) -> (f32, f32) { prop.float_range }
/// Clamp in place; returns whether the value changed.
pub fn rna_property_int_clamp(prop: &PropertyDef, value: &mut i32) -> bool {
    let clamped = (*value).clamp(prop.int_range.0, prop.int_range.1);
    let changed = clamped != *value;
    *value = clamped;
    changed
}
pub fn rna_property_float_clamp(prop: &PropertyDef, value: &mut f32) -> bool {
    let clamped = value.clamp(prop.float_range.0, prop.float_range.1);
    let changed = clamped != *value;
    *value = clamped;
    changed
}

// Enum lookups --------------------------------------------------------------
pub fn rna_enum_identifier(items: &[EnumPropertyItem], value: i32) -> Option<&'static str> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty()).map(|i| i.identifier)
}
pub fn rna_enum_name(items: &[EnumPropertyItem], value: i32) -> Option<&'static str> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty()).and_then(|i| i.name)
}
pub fn rna_enum_description(items: &[EnumPropertyItem], value: i32) -> Option<&'static str> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty()).and_then(|i| i.description)
}
pub fn rna_enum_from_value(items: &[EnumPropertyItem], value: i32) -> i32 {
    items.iter().position(|i| i.value == value && !i.identifier.is_empty())
        .map(|p| p as i32).unwrap_or(-1)
}
pub fn rna_enum_from_identifier(items: &[EnumPropertyItem], identifier: &str) -> i32 {
    items.iter().position(|i| i.identifier == identifier).map(|p| p as i32).unwrap_or(-1)
}
pub fn rna_enum_from_name(items: &[EnumPropertyItem], name: &str) -> i32 {
    items.iter().position(|i| i.name == Some(name)).map(|p| p as i32).unwrap_or(-1)
}
pub fn rna_enum_value_from_id(items: &[EnumPropertyItem], identifier: &str) -> Option<i32> {
    items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}
pub fn rna_enum_icon_from_value(items: &[EnumPropertyItem], value: i32) -> Option<i32> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty()).map(|i| i.icon)
}

// Editability / animation / override state ----------------------------------
pub fn rna_property_editable(data: &Data, prop: &PropertyDef) -> bool {
    if prop.flag & property_flag::EDITABLE == 0 { return false; }
    if data.library_linked && prop.flag & property_flag::LIB_EXCEPTION == 0 { return false; }
    true
}
pub fn rna_property_editable_info(data: &Data, prop: &PropertyDef) -> (bool, Option<&'static str>) {
    if prop.flag & property_flag::EDITABLE == 0 {
        (false, Some("Property is not editable"))
    } else if data.library_linked && prop.flag & property_flag::LIB_EXCEPTION == 0 {
        (false, Some("Property is from a linked library"))
    } else {
        (true, None)
    }
}
pub fn rna_property_animateable(prop: &PropertyDef) -> bool {
    prop.flag & property_flag::ANIMATABLE != 0 && prop.flag & property_flag::ENUM_FLAG == 0
}
pub fn rna_property_anim_editable(data: &Data, prop: &PropertyDef) -> bool {
    rna_property_animateable(prop) && rna_property_editable(data, prop)
}
pub fn rna_property_animated(data: &Data, prop: &PropertyDef) -> bool {
    data.animated.contains(&prop.identifier)
}
pub fn rna_property_overridable_get(prop: &PropertyDef) -> bool {
    prop.override_flags & override_flag::OVERRIDABLE_LIBRARY != 0
}
pub fn rna_property_overridable_library_set(prop: &mut PropertyDef, is_overridable: bool) -> bool {
    if is_overridable { prop.override_flags |= override_flag::OVERRIDABLE_LIBRARY; }
    else { prop.override_flags &= !override_flag::OVERRIDABLE_LIBRARY; }
    true
}
pub fn rna_property_overridden(data: &Data, prop: &PropertyDef) -> bool {
    data.overridden.contains(&prop.identifier)
}
pub fn rna_property_comparable(prop: &PropertyDef) -> bool {
    prop.override_flags & (override_flag::NO_COMPARISON | override_flag::IGNORE) == 0
}
pub fn rna_property_path_from_id_check(data: &Data, prop: &PropertyDef) -> bool {
    data.owner_id.is_some() && !prop.identifier.is_empty()
}
pub fn rna_property_update(data: &mut Data, prop: &PropertyDef) {
    data.updates.push(prop.identifier.clone());
}
pub fn rna_property_update_check(prop: &PropertyDef) -> bool { prop.update_func.is_some() }
pub fn rna_property_is_idprop(prop: &PropertyDef) -> bool {
    prop.flag & property_flag::IDPROPERTY != 0
}
pub fn rna_property_is_unlink(prop: &PropertyDef) -> bool {
    prop.flag & property_flag::NEVER_UNLINK == 0
        && matches!(prop.prop_type, PropertyType::Pointer)
}

// Typed access ---------------------------------------------------------------
fn get_value<'a>(data: &'a Data, prop: &PropertyDef) -> Value {
    data.values.get(&prop.identifier).cloned().unwrap_or_else(|| prop.default_or_zero())
}
fn set_value(data: &mut Data, prop: &PropertyDef, value: Value) {
    data.values.insert(prop.identifier.clone(), value);
    data.is_set.insert(prop.identifier.clone());
}

pub fn rna_property_boolean_get(data: &Data, prop: &PropertyDef) -> bool {
    matches!(get_value(data, prop), Value::Bool(true))
}
pub fn rna_property_boolean_set(data: &mut Data, prop: &PropertyDef, value: bool) {
    set_value(data, prop, Value::Bool(value));
}
pub fn rna_property_boolean_get_array(data: &Data, prop: &PropertyDef) -> Vec<bool> {
    match get_value(data, prop) { Value::BoolArray(v) => v, Value::Bool(b) => vec![b], _ => Vec::new() }
}
pub fn rna_property_boolean_get_index(data: &Data, prop: &PropertyDef, index: i32) -> bool {
    rna_property_boolean_get_array(data, prop).get(index as usize).copied().unwrap_or(false)
}
pub fn rna_property_boolean_set_array(data: &mut Data, prop: &PropertyDef, values: &[bool]) {
    set_value(data, prop, Value::BoolArray(values.to_vec()));
}
pub fn rna_property_boolean_set_index(data: &mut Data, prop: &PropertyDef, index: i32, value: bool) -> RnaStatus {
    let mut values = rna_property_boolean_get_array(data, prop);
    match values.get_mut(index as usize) {
        Some(slot) => { *slot = value; rna_property_boolean_set_array(data, prop, &values); RnaStatus::Success }
        None => RnaStatus::IndexOutOfRange,
    }
}
pub fn rna_property_boolean_get_default(prop: &PropertyDef) -> bool {
    matches!(prop.default_or_zero(), Value::Bool(true))
}

pub fn rna_property_int_get(data: &Data, prop: &PropertyDef) -> i32 {
    match get_value(data, prop) { Value::Int(v) | Value::Enum(v) => v, _ => 0 }
}
pub fn rna_property_int_set(data: &mut Data, prop: &PropertyDef, mut value: i32) {
    rna_property_int_clamp(prop, &mut value);
    set_value(data, prop, Value::Int(value));
}
pub fn rna_property_int_get_array(data: &Data, prop: &PropertyDef) -> Vec<i32> {
    match get_value(data, prop) { Value::IntArray(v) => v, Value::Int(v) => vec![v], _ => Vec::new() }
}
pub fn rna_property_int_get_array_range(data: &Data, prop: &PropertyDef) -> [i32; 2] {
    let values = rna_property_int_get_array(data, prop);
    match (values.iter().min(), values.iter().max()) {
        (Some(&min), Some(&max)) => [min, max],
        _ => [0, 0],
    }
}
pub fn rna_property_int_get_index(data: &Data, prop: &PropertyDef, index: i32) -> i32 {
    rna_property_int_get_array(data, prop).get(index as usize).copied().unwrap_or(0)
}
pub fn rna_property_int_set_array(data: &mut Data, prop: &PropertyDef, values: &[i32]) {
    let clamped: Vec<i32> = values.iter().map(|v| (*v).clamp(prop.int_range.0, prop.int_range.1)).collect();
    set_value(data, prop, Value::IntArray(clamped));
}
pub fn rna_property_int_set_index(data: &mut Data, prop: &PropertyDef, index: i32, value: i32) -> RnaStatus {
    let mut values = rna_property_int_get_array(data, prop);
    match values.get_mut(index as usize) {
        Some(slot) => { *slot = value; rna_property_int_set_array(data, prop, &values); RnaStatus::Success }
        None => RnaStatus::IndexOutOfRange,
    }
}
pub fn rna_property_int_get_default(prop: &PropertyDef) -> i32 {
    match prop.default_or_zero() { Value::Int(v) | Value::Enum(v) => v, _ => 0 }
}
pub fn rna_property_int_set_default(prop: &mut PropertyDef, value: i32) -> bool {
    prop.default_value = Some(Value::Int(value.clamp(prop.int_range.0, prop.int_range.1)));
    true
}
pub fn rna_property_int_get_default_array(prop: &PropertyDef) -> Vec<i32> {
    match prop.default_or_zero() { Value::IntArray(v) => v, Value::Int(v) => vec![v], _ => Vec::new() }
}
pub fn rna_property_int_get_default_index(prop: &PropertyDef, index: i32) -> i32 {
    rna_property_int_get_default_array(prop).get(index as usize).copied().unwrap_or(0)
}

pub fn rna_property_float_get(data: &Data, prop: &PropertyDef) -> f32 {
    match get_value(data, prop) { Value::Float(v) => v, _ => 0.0 }
}
pub fn rna_property_float_set(data: &mut Data, prop: &PropertyDef, mut value: f32) {
    rna_property_float_clamp(prop, &mut value);
    set_value(data, prop, Value::Float(value));
}
pub fn rna_property_float_get_array(data: &Data, prop: &PropertyDef) -> Vec<f32> {
    match get_value(data, prop) { Value::FloatArray(v) => v, Value::Float(v) => vec![v], _ => Vec::new() }
}
pub fn rna_property_float_get_array_range(data: &Data, prop: &PropertyDef) -> [f32; 2] {
    let values = rna_property_float_get_array(data, prop);
    let mut range = [f32::INFINITY, f32::NEG_INFINITY];
    for v in &values { range[0] = range[0].min(*v); range[1] = range[1].max(*v); }
    if values.is_empty() { [0.0, 0.0] } else { range }
}
pub fn rna_property_float_get_index(data: &Data, prop: &PropertyDef, index: i32) -> f32 {
    rna_property_float_get_array(data, prop).get(index as usize).copied().unwrap_or(0.0)
}
pub fn rna_property_float_set_array(data: &mut Data, prop: &PropertyDef, values: &[f32]) {
    let clamped: Vec<f32> = values.iter().map(|v| (*v).clamp(prop.float_range.0, prop.float_range.1)).collect();
    set_value(data, prop, Value::FloatArray(clamped));
}
pub fn rna_property_float_set_index(data: &mut Data, prop: &PropertyDef, index: i32, value: f32) -> RnaStatus {
    let mut values = rna_property_float_get_array(data, prop);
    match values.get_mut(index as usize) {
        Some(slot) => { *slot = value; rna_property_float_set_array(data, prop, &values); RnaStatus::Success }
        None => RnaStatus::IndexOutOfRange,
    }
}
pub fn rna_property_float_get_default(prop: &PropertyDef) -> f32 {
    match prop.default_or_zero() { Value::Float(v) => v, _ => 0.0 }
}
pub fn rna_property_float_set_default(prop: &mut PropertyDef, value: f32) -> bool {
    prop.default_value = Some(Value::Float(value.clamp(prop.float_range.0, prop.float_range.1)));
    true
}
pub fn rna_property_float_get_default_array(prop: &PropertyDef) -> Vec<f32> {
    match prop.default_or_zero() { Value::FloatArray(v) => v, Value::Float(v) => vec![v], _ => Vec::new() }
}
pub fn rna_property_float_get_default_index(prop: &PropertyDef, index: i32) -> f32 {
    rna_property_float_get_default_array(prop).get(index as usize).copied().unwrap_or(0.0)
}

pub fn rna_property_string_get(data: &Data, prop: &PropertyDef) -> String {
    match get_value(data, prop) { Value::Text(s) => s, _ => String::new() }
}
pub fn rna_property_string_set(data: &mut Data, prop: &PropertyDef, value: &str) {
    let truncated: String = if prop.string_maxlength > 0 {
        value.chars().take((prop.string_maxlength - 1).max(0) as usize).collect()
    } else {
        value.to_string()
    };
    set_value(data, prop, Value::Text(truncated));
}
pub fn rna_property_string_set_bytes(data: &mut Data, prop: &PropertyDef, value: &[u8]) {
    let text = String::from_utf8_lossy(value).into_owned();
    rna_property_string_set(data, prop, &text);
}
pub fn rna_property_string_length(data: &Data, prop: &PropertyDef) -> i32 {
    rna_property_string_get(data, prop).len() as i32
}
pub fn rna_property_string_get_default(prop: &PropertyDef) -> String {
    match prop.default_or_zero() { Value::Text(s) => s, _ => String::new() }
}
pub fn rna_property_string_default_length(prop: &PropertyDef) -> i32 {
    rna_property_string_get_default(prop).len() as i32
}
pub fn rna_property_string_search_flag(prop: &PropertyDef) -> i32 { prop.search_flag }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringSearchVisitParams {
    pub text: String,
    pub info: Option<String>,
    pub icon_id: Option<i32>,
}
/// Visit candidates containing the edit text (case-insensitive), sorted
/// when the property's search flag asks for it (bit 1).
pub fn rna_property_string_search(
    prop: &PropertyDef,
    candidates: &[String],
    edit_text: Option<&str>,
    visit: &mut dyn FnMut(StringSearchVisitParams),
) {
    let needle = edit_text.unwrap_or("").to_ascii_lowercase();
    let mut matches: Vec<&String> = candidates
        .iter()
        .filter(|c| needle.is_empty() || c.to_ascii_lowercase().contains(&needle))
        .collect();
    if prop.search_flag & (1 << 1) != 0 { matches.sort(); }
    for text in matches {
        visit(StringSearchVisitParams { text: text.clone(), info: None, icon_id: None });
    }
}

pub fn rna_property_enum_get(data: &Data, prop: &PropertyDef) -> i32 {
    match get_value(data, prop) { Value::Enum(v) | Value::Int(v) => v, _ => 0 }
}
pub fn rna_property_enum_set(data: &mut Data, prop: &PropertyDef, value: i32) {
    // Flag enums accept any bit combination of known items; plain enums
    // only accept listed values.
    let accepted = if prop.flag & property_flag::ENUM_FLAG != 0 {
        let mask: i32 = prop.enum_items.iter()
            .filter(|i| !i.identifier.is_empty()).fold(0, |acc, i| acc | i.value);
        value & !mask == 0
    } else {
        prop.enum_items.is_empty()
            || prop.enum_items.iter().any(|i| i.value == value && !i.identifier.is_empty())
    };
    if accepted { set_value(data, prop, Value::Enum(value)); }
}
pub fn rna_property_enum_get_default(prop: &PropertyDef) -> i32 {
    match prop.default_or_zero() { Value::Enum(v) | Value::Int(v) => v, _ => 0 }
}

pub fn rna_property_pointer_type(prop: &PropertyDef) -> Option<&str> {
    prop.pointer_type.as_deref()
}
pub fn rna_property_pointer_poll(prop: &PropertyDef, value: Option<&Data>) -> bool {
    match (prop.pointer_type.as_deref(), value) {
        (_, None) => prop.flag & property_flag::NEVER_NULL == 0,
        (Some(expected), Some(data)) => data.type_name == expected,
        (None, Some(_)) => true,
    }
}
pub fn rna_property_pointer_get(data: &Data, prop: &PropertyDef) -> Option<Data> {
    match get_value(data, prop) { Value::Pointer(inner) => inner.map(|b| *b), _ => None }
}
pub fn rna_property_pointer_set(
    data: &mut Data, prop: &PropertyDef, value: Option<Data>, reports: &mut Vec<String>,
) -> bool {
    if !rna_property_pointer_poll(prop, value.as_ref()) {
        reports.push(format!("Cannot assign value to \"{}\"", prop.identifier));
        return false;
    }
    if prop.flag & property_flag::ID_REFCOUNT != 0 {
        if let Some(Value::Pointer(Some(old))) = data.values.get(&prop.identifier) {
            let _ = old.id_user_count; // user count lives on the ID upstream
        }
    }
    set_value(data, prop, Value::Pointer(value.map(Box::new)));
    true
}
pub fn rna_property_pointer_add(data: &mut Data, prop: &PropertyDef) {
    if rna_property_pointer_get(data, prop).is_none() {
        let type_name = prop.pointer_type.clone().unwrap_or_default();
        set_value(data, prop, Value::Pointer(Some(Box::new(Data::new(&type_name)))));
    }
}
pub fn rna_property_pointer_remove(data: &mut Data, prop: &PropertyDef) {
    set_value(data, prop, Value::Pointer(None));
}

// Collections -----------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct CollectionIterator {
    pub items: Vec<Data>,
    pub position: usize,
    pub valid: bool,
    pub ptr: Option<Data>,
}
impl CollectionIterator {
    fn refresh(&mut self) {
        self.ptr = self.items.get(self.position).cloned();
        self.valid = self.ptr.is_some();
    }
}
pub fn rna_property_collection_begin(data: &Data, prop: &PropertyDef) -> CollectionIterator {
    let items = match get_value(data, prop) { Value::Collection(v) => v, _ => Vec::new() };
    let mut iter = CollectionIterator { items, position: 0, valid: false, ptr: None };
    iter.refresh();
    iter
}
pub fn rna_property_collection_next(iter: &mut CollectionIterator) {
    if iter.valid { iter.position += 1; iter.refresh(); }
}
pub fn rna_property_collection_skip(iter: &mut CollectionIterator, num: i32) {
    if num > 0 { iter.position = iter.position.saturating_add(num as usize); iter.refresh(); }
}
pub fn rna_property_collection_end(iter: &mut CollectionIterator) {
    iter.valid = false;
    iter.ptr = None;
    iter.items.clear();
}
pub fn rna_property_collection_length(data: &Data, prop: &PropertyDef) -> i32 {
    match get_value(data, prop) { Value::Collection(v) => v.len() as i32, _ => 0 }
}
pub fn rna_property_collection_is_empty(data: &Data, prop: &PropertyDef) -> bool {
    rna_property_collection_length(data, prop) == 0
}
pub fn rna_property_collection_lookup_index(data: &Data, prop: &PropertyDef, item_name: &str) -> i32 {
    match get_value(data, prop) {
        Value::Collection(items) => items.iter().position(|i| i.name == item_name)
            .map(|p| p as i32).unwrap_or(-1),
        _ => -1,
    }
}
pub fn rna_property_collection_lookup_string(data: &Data, prop: &PropertyDef, key: &str) -> Option<Data> {
    match get_value(data, prop) {
        Value::Collection(items) => items.into_iter().find(|i| i.name == key),
        _ => None,
    }
}
pub fn rna_property_collection_type_get(prop: &PropertyDef) -> Option<&str> {
    prop.pointer_type.as_deref()
}
pub fn rna_property_collection_add(data: &mut Data, prop: &PropertyDef) -> Data {
    let mut items = match get_value(data, prop) { Value::Collection(v) => v, _ => Vec::new() };
    let item = Data::new(prop.pointer_type.as_deref().unwrap_or(""));
    items.push(item.clone());
    set_value(data, prop, Value::Collection(items));
    item
}
pub fn rna_property_collection_remove(data: &mut Data, prop: &PropertyDef, key: i32) -> bool {
    let mut items = match get_value(data, prop) { Value::Collection(v) => v, _ => Vec::new() };
    if key < 0 || key as usize >= items.len() { return false; }
    items.remove(key as usize);
    set_value(data, prop, Value::Collection(items));
    true
}
pub fn rna_property_collection_clear(data: &mut Data, prop: &PropertyDef) {
    set_value(data, prop, Value::Collection(Vec::new()));
}

pub fn rna_raw_type_sizeof(raw_type: i32) -> usize {
    match raw_type {
        0 | 5 => 4,       // int, float
        1 | 7 => 2,       // short, uint16
        2 | 3 | 6 | 10 => 1, // char, boolean, uint8, int8
        4 | 8 | 9 => 8,   // double, int64, uint64
        _ => 0,
    }
}
pub fn rna_property_raw_type(prop: &PropertyDef) -> i32 { prop.raw_type }

// Copy / reset / defaults ------------------------------------------------------
pub mod copy_flag {
    pub const IGNORE_NON_EDITABLE: i32 = 1 << 0;
}
pub fn rna_property_copy(
    to_data: &mut Data, to_prop: &PropertyDef,
    from_data: &Data, from_prop: &PropertyDef,
    flags: i32,
) -> bool {
    if flags & copy_flag::IGNORE_NON_EDITABLE == 0 && !rna_property_editable(to_data, to_prop) {
        return false;
    }
    if to_prop.prop_type != from_prop.prop_type { return false; }
    let value = get_value(from_data, from_prop);
    set_value(to_data, to_prop, value);
    true
}
pub fn rna_property_assign_default(data: &mut Data, prop: &PropertyDef) -> bool {
    set_value(data, prop, prop.default_or_zero());
    true
}
pub fn rna_property_reset(data: &mut Data, prop: &PropertyDef, index: i32) -> bool {
    if index < 0 {
        return rna_property_assign_default(data, prop);
    }
    let default = prop.default_or_zero();
    match (get_value(data, prop), default) {
        (Value::IntArray(mut v), Value::IntArray(d)) => {
            if let Some(slot) = v.get_mut(index as usize) {
                *slot = d.get(index as usize).copied().unwrap_or(0);
                set_value(data, prop, Value::IntArray(v));
                true
            } else { false }
        }
        (Value::FloatArray(mut v), Value::FloatArray(d)) => {
            if let Some(slot) = v.get_mut(index as usize) {
                *slot = d.get(index as usize).copied().unwrap_or(0.0);
                set_value(data, prop, Value::FloatArray(v));
                true
            } else { false }
        }
        (Value::BoolArray(mut v), Value::BoolArray(d)) => {
            if let Some(slot) = v.get_mut(index as usize) {
                *slot = d.get(index as usize).copied().unwrap_or(false);
                set_value(data, prop, Value::BoolArray(v));
                true
            } else { false }
        }
        _ => false,
    }
}

// Name-based convenience wrappers ---------------------------------------------
fn find_prop<'a>(registry: &'a BlenderRna, data: &Data, name: &str) -> Option<&'a PropertyDef> {
    let srna = registry.struct_find(&data.type_name)?;
    registry.struct_find_property(srna, name)
}
pub fn rna_boolean_get(registry: &BlenderRna, data: &Data, name: &str) -> bool {
    find_prop(registry, data, name).map(|p| rna_property_boolean_get(data, p)).unwrap_or(false)
}
pub fn rna_boolean_set(registry: &BlenderRna, data: &mut Data, name: &str, value: bool) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_boolean_set(data, &prop, value);
    }
}
pub fn rna_int_get(registry: &BlenderRna, data: &Data, name: &str) -> i32 {
    find_prop(registry, data, name).map(|p| rna_property_int_get(data, p)).unwrap_or(0)
}
pub fn rna_int_set(registry: &BlenderRna, data: &mut Data, name: &str, value: i32) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_int_set(data, &prop, value);
    }
}
pub fn rna_float_get(registry: &BlenderRna, data: &Data, name: &str) -> f32 {
    find_prop(registry, data, name).map(|p| rna_property_float_get(data, p)).unwrap_or(0.0)
}
pub fn rna_float_set(registry: &BlenderRna, data: &mut Data, name: &str, value: f32) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_float_set(data, &prop, value);
    }
}
pub fn rna_float_get_array(registry: &BlenderRna, data: &Data, name: &str) -> Vec<f32> {
    find_prop(registry, data, name).map(|p| rna_property_float_get_array(data, p)).unwrap_or_default()
}
pub fn rna_float_set_array(registry: &BlenderRna, data: &mut Data, name: &str, values: &[f32]) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_float_set_array(data, &prop, values);
    }
}
pub fn rna_enum_get(registry: &BlenderRna, data: &Data, name: &str) -> i32 {
    find_prop(registry, data, name).map(|p| rna_property_enum_get(data, p)).unwrap_or(0)
}
pub fn rna_enum_set(registry: &BlenderRna, data: &mut Data, name: &str, value: i32) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_enum_set(data, &prop, value);
    }
}
pub fn rna_enum_set_identifier(registry: &BlenderRna, data: &mut Data, name: &str, identifier: &str) -> bool {
    let Some(prop) = find_prop(registry, data, name).cloned() else { return false };
    match rna_enum_value_from_id(&prop.enum_items, identifier) {
        Some(value) => { rna_property_enum_set(data, &prop, value); true }
        None => false,
    }
}
pub fn rna_enum_is_equal(registry: &BlenderRna, data: &Data, name: &str, identifier: &str) -> bool {
    let Some(prop) = find_prop(registry, data, name) else { return false };
    rna_enum_identifier(&prop.enum_items, rna_property_enum_get(data, prop)) == Some(identifier)
}
pub fn rna_string_get(registry: &BlenderRna, data: &Data, name: &str) -> String {
    find_prop(registry, data, name).map(|p| rna_property_string_get(data, p)).unwrap_or_default()
}
pub fn rna_string_set(registry: &BlenderRna, data: &mut Data, name: &str, value: &str) {
    if let Some(prop) = find_prop(registry, data, name).cloned() {
        rna_property_string_set(data, &prop, value);
    }
}
pub fn rna_pointer_get(registry: &BlenderRna, data: &Data, name: &str) -> Option<Data> {
    find_prop(registry, data, name).and_then(|p| rna_property_pointer_get(data, p))
}
pub fn rna_collection_length(registry: &BlenderRna, data: &Data, name: &str) -> i32 {
    find_prop(registry, data, name).map(|p| rna_property_collection_length(data, p)).unwrap_or(0)
}

// Is-set / unset ----------------------------------------------------------------
pub fn rna_property_is_set_ex(data: &Data, prop: &PropertyDef, use_ghost: bool) -> bool {
    if data.is_set.contains(&prop.identifier) { return true; }
    // Ghost values: a stored value differing from the default counts.
    use_ghost && data.values.get(&prop.identifier)
        .map(|v| *v != prop.default_or_zero()).unwrap_or(false)
}
pub fn rna_property_is_set(data: &Data, prop: &PropertyDef) -> bool {
    rna_property_is_set_ex(data, prop, false)
}
pub fn rna_property_unset(data: &mut Data, prop: &PropertyDef) {
    data.values.remove(&prop.identifier);
    data.is_set.remove(&prop.identifier);
}

// String forms -------------------------------------------------------------------
pub fn rna_property_as_string(data: &Data, prop: &PropertyDef, index: i32, max_prop_length: i32) -> String {
    let text = match get_value(data, prop) {
        Value::Bool(b) => if b { "True".into() } else { "False".into() },
        Value::Int(v) => v.to_string(),
        Value::Float(v) => format!("{v}"),
        Value::Text(s) => format!("{s:?}"),
        Value::Enum(v) => rna_enum_identifier(&prop.enum_items, v)
            .map(|id| format!("'{id}'")).unwrap_or_else(|| v.to_string()),
        Value::BoolArray(v) => format!("{:?}", if index >= 0 {
            v.get(index as usize).map(|b| vec![*b]).unwrap_or_default()
        } else { v }),
        Value::IntArray(v) => format!("{:?}", v),
        Value::FloatArray(v) => format!("{:?}", v),
        Value::Pointer(None) => "None".into(),
        Value::Pointer(Some(inner)) => format!("<{} \"{}\">", inner.type_name, inner.name),
        Value::Collection(v) => format!("<collection {} items>", v.len()),
    };
    if max_prop_length > 0 && text.len() > max_prop_length as usize {
        format!("{}...", &text[..max_prop_length as usize])
    } else {
        text
    }
}
pub fn rna_pointer_as_string_id(data: &Data) -> String {
    format!("<bpy_struct, {}(\"{}\")>", data.type_name, data.name)
}
pub fn rna_pointer_as_string_keywords(
    registry: &BlenderRna, data: &Data, all_args: bool, max_prop_length: i32,
) -> String {
    let Some(srna) = registry.struct_find(&data.type_name) else { return String::new() };
    let parts: Vec<String> = registry.chain(srna).iter()
        .flat_map(|s| s.properties.iter())
        .filter(|p| all_args || rna_property_is_set(data, p))
        .filter(|p| !matches!(p.prop_type, PropertyType::Pointer | PropertyType::Collection))
        .map(|p| format!("{}={}", p.identifier, rna_property_as_string(data, p, -1, max_prop_length)))
        .collect();
    parts.join(", ")
}

// Functions and parameters --------------------------------------------------------
pub fn rna_function_identifier(func: &FunctionDef) -> &str { &func.identifier }
pub fn rna_function_ui_description(func: &FunctionDef) -> &str { &func.description }
pub fn rna_function_flag(func: &FunctionDef) -> i32 { func.flag }
pub fn rna_function_defined(func: &FunctionDef) -> bool { func.defined }
pub fn rna_function_get_parameter(func: &FunctionDef, index: i32) -> Option<&PropertyDef> {
    func.parameters.get(index as usize)
}
pub fn rna_function_find_parameter<'a>(func: &'a FunctionDef, identifier: &str) -> Option<&'a PropertyDef> {
    func.parameters.iter().find(|p| p.identifier == identifier)
}
pub fn rna_parameter_flag(prop: &PropertyDef) -> i16 { prop.parameter_flags }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParameterList {
    pub func: String,
    pub values: BTreeMap<String, Value>,
    pub arg_count: i32,
    pub ret_count: i32,
}
pub fn rna_parameter_list_create(func: &FunctionDef) -> ParameterList {
    let mut list = ParameterList { func: func.identifier.clone(), ..Default::default() };
    for parm in &func.parameters {
        list.values.insert(parm.identifier.clone(), parm.default_or_zero());
        if parm.parameter_flags & parameter_flag::OUTPUT != 0 { list.ret_count += 1; }
        else { list.arg_count += 1; }
    }
    list
}
pub fn rna_parameter_list_size(list: &ParameterList) -> i32 { list.arg_count + list.ret_count }
pub fn rna_parameter_get<'a>(list: &'a ParameterList, parm: &PropertyDef) -> Option<&'a Value> {
    list.values.get(&parm.identifier)
}
pub fn rna_parameter_set(list: &mut ParameterList, parm: &PropertyDef, value: Value) {
    list.values.insert(parm.identifier.clone(), value);
}
pub fn rna_parameter_dynamic_length_get(list: &ParameterList, parm: &PropertyDef) -> i32 {
    match list.values.get(&parm.identifier) {
        Some(Value::BoolArray(v)) => v.len() as i32,
        Some(Value::IntArray(v)) => v.len() as i32,
        Some(Value::FloatArray(v)) => v.len() as i32,
        Some(Value::Text(s)) => s.len() as i32,
        _ => 0,
    }
}
pub fn rna_parameter_dynamic_length_set(list: &mut ParameterList, parm: &PropertyDef, length: i32) {
    let len = length.max(0) as usize;
    let value = match parm.prop_type {
        PropertyType::Boolean => Value::BoolArray(vec![false; len]),
        PropertyType::Int => Value::IntArray(vec![0; len]),
        PropertyType::Float => Value::FloatArray(vec![0.0; len]),
        PropertyType::String => Value::Text(" ".repeat(len)),
        _ => return,
    };
    list.values.insert(parm.identifier.clone(), value);
}
pub type RnaCallFunc = fn(&mut Data, &mut ParameterList, &mut Vec<String>) -> i32;
pub fn rna_function_call(
    data: &mut Data,
    func: &FunctionDef,
    parms: &mut ParameterList,
    reports: &mut Vec<String>,
    call: Option<RnaCallFunc>,
) -> i32 {
    match call {
        Some(call) => call(data, parms, reports),
        None => {
            reports.push(format!("Function \"{}\" is not defined", func.identifier));
            0
        }
    }
}

/// Translation is identity without the translation runtime.
pub fn rna_translate_ui_text<'a>(text: &'a str, _context: &str, translate: bool) -> Option<&'a str> {
    if translate && !text.is_empty() { Some(text) } else { None }
}

#[derive(Clone, Debug, Default)]
pub struct WarningLog { pub warnings: Vec<String> }
impl WarningLog {
    pub fn warn(&mut self, func: &str, message: &str) {
        self.warnings.push(format!("{func}: {message}\n"));
    }
}

// Comparison ----------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RnaCompareMode {
    Strict = 0,
    UnsetMatchAny = 1,
    UnsetMatchNone = 2,
    Compare = 3,
}
pub fn rna_property_equals(
    data_a: &Data, data_b: &Data, prop: &PropertyDef, mode: RnaCompareMode,
) -> bool {
    let set_a = rna_property_is_set(data_a, prop);
    let set_b = rna_property_is_set(data_b, prop);
    match mode {
        RnaCompareMode::UnsetMatchAny if !set_a || !set_b => return true,
        RnaCompareMode::UnsetMatchNone if set_a != set_b => return false,
        _ => {}
    }
    get_value(data_a, prop) == get_value(data_b, prop)
}
pub fn rna_struct_equals(
    registry: &BlenderRna, data_a: &Data, data_b: &Data, mode: RnaCompareMode,
) -> bool {
    if data_a.type_name != data_b.type_name { return false; }
    let Some(srna) = registry.struct_find(&data_a.type_name) else { return false };
    registry.chain(srna).iter()
        .flat_map(|s| s.properties.iter())
        .filter(|p| rna_property_comparable(p))
        .all(|p| rna_property_equals(data_a, data_b, p, mode))
}

// Override --------------------------------------------------------------------------
pub mod override_match {
    pub const IGNORE_NON_OVERRIDABLE: i32 = 1 << 0;
    pub const IGNORE_OVERRIDDEN: i32 = 1 << 1;
    pub const CREATE: i32 = 1 << 16;
    pub const RESTORE: i32 = 1 << 17;
    pub const TAG_FOR_RESTORE: i32 = 1 << 18;
}
pub mod override_match_result {
    pub const INIT: i32 = 0;
    pub const CREATED: i32 = 1 << 0;
    pub const RESTORE_TAGGED: i32 = 1 << 1;
    pub const RESTORED: i32 = 1 << 2;
}
pub mod override_status_flag {
    pub const LIB_OVERRIDABLE: i32 = 1 << 0;
    pub const LIB_OVERRIDDEN: i32 = 1 << 1;
    pub const LIB_OVERRIDE_MANDATORY: i32 = 1 << 2;
    pub const LIB_OVERRIDE_LOCKED: i32 = 1 << 3;
    pub const DYN_OVERRIDABLE: i32 = 1 << 8;
    pub const DYN_OVERRIDDEN: i32 = 1 << 9;
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RnaOverrideStatus {
    pub status: i32,
    pub rna_path: String,
}

/// Compare local data against a reference; optionally create override marks
/// for differences or restore reference values.
pub fn rna_struct_override_matches(
    registry: &BlenderRna,
    reference: &Data,
    local: &mut Data,
    flags: i32,
) -> i32 {
    let mut result = override_match_result::INIT;
    let Some(srna) = registry.struct_find(&local.type_name).cloned() else { return result };
    let props: Vec<PropertyDef> = registry.chain(&srna).iter()
        .flat_map(|s| s.properties.iter().cloned()).collect();
    for prop in &props {
        if !rna_property_comparable(prop) { continue; }
        if flags & override_match::IGNORE_NON_OVERRIDABLE != 0
            && !rna_property_overridable_get(prop) { continue; }
        if flags & override_match::IGNORE_OVERRIDDEN != 0
            && local.overridden.contains(&prop.identifier) { continue; }
        if get_value(reference, prop) != get_value(local, prop) {
            if flags & override_match::CREATE != 0 {
                local.overridden.insert(prop.identifier.clone());
                result |= override_match_result::CREATED;
            }
            if flags & override_match::TAG_FOR_RESTORE != 0 {
                result |= override_match_result::RESTORE_TAGGED;
            }
            if flags & override_match::RESTORE != 0 {
                set_value(local, prop, get_value(reference, prop));
                local.overridden.remove(&prop.identifier);
                result |= override_match_result::RESTORED;
            }
        }
    }
    result
}
pub fn rna_property_override_status(data: &Data, prop: &PropertyDef, rna_path: &str) -> RnaOverrideStatus {
    let mut status = 0;
    if rna_property_overridable_get(prop) { status |= override_status_flag::LIB_OVERRIDABLE; }
    if data.overridden.contains(&prop.identifier) { status |= override_status_flag::LIB_OVERRIDDEN; }
    RnaOverrideStatus { status, rna_path: rna_path.to_string() }
}
pub mod override_apply_flag {
    pub const NOP: i32 = 0;
    pub const IGNORE_ID_POINTERS: i32 = 1 << 0;
    pub const SKIP_RESYNC_CHECK: i32 = 1 << 1;
    pub const RESTORE_ONLY: i32 = 1 << 2;
}
/// Apply overridden values from `override_data` onto `target`.
pub fn rna_struct_override_apply(
    registry: &BlenderRna, target: &mut Data, override_data: &Data, flags: i32,
) {
    let Some(srna) = registry.struct_find(&target.type_name).cloned() else { return };
    let props: Vec<PropertyDef> = registry.chain(&srna).iter()
        .flat_map(|s| s.properties.iter().cloned()).collect();
    for prop in &props {
        if flags & override_apply_flag::IGNORE_ID_POINTERS != 0
            && prop.prop_type == PropertyType::Pointer { continue; }
        if override_data.overridden.contains(&prop.identifier)
            || flags & override_apply_flag::RESTORE_ONLY != 0
        {
            set_value(target, prop, get_value(override_data, prop));
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StructStateOwner { pub name: Option<String> }
impl StructStateOwner {
    pub fn set(&mut self, name: Option<&str>) { self.name = name.map(str::to_string); }
    pub fn get(&self) -> Option<&str> { self.name.as_deref() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> BlenderRna {
        let mut object = StructDef::new("Object");
        object.flag |= struct_flag::ID;
        object.id_code = 0x424f; // 'OB'
        let mut location = PropertyDef::new("location", PropertyType::Float);
        location.array_lengths = vec![3];
        location.float_range = (-10.0, 10.0);
        location.default_value = Some(Value::FloatArray(vec![0.0, 0.0, 0.0]));
        location.override_flags = override_flag::OVERRIDABLE_LIBRARY;
        let mut mode = PropertyDef::new("mode", PropertyType::Enum);
        mode.enum_items = vec![
            EnumPropertyItem::new(0, "OBJECT", "Object Mode", ""),
            EnumPropertyItem::new(1, "EDIT", "Edit Mode", ""),
        ];
        let mut name = PropertyDef::new("name", PropertyType::String);
        name.string_maxlength = 8;
        object.properties = vec![location, mode, name];
        object.name_property = Some("name".into());
        BlenderRna { structs: vec![object] }
    }
    #[test]
    fn typed_access_clamps_and_defaults() {
        let registry = registry();
        let srna = registry.struct_find("Object").unwrap();
        let location = registry.struct_find_property(srna, "location").unwrap().clone();
        let mut data = Data::new("Object");
        assert_eq!(rna_property_float_get_array(&data, &location), vec![0.0, 0.0, 0.0]);
        rna_property_float_set_array(&mut data, &location, &[1.0, 99.0, -99.0]);
        assert_eq!(rna_property_float_get_array(&data, &location), vec![1.0, 10.0, -10.0]);
        assert!(rna_property_is_set(&data, &location));
        assert!(rna_property_reset(&mut data, &location, 1));
        assert_eq!(rna_property_float_get_index(&data, &location, 1), 0.0);
        rna_property_unset(&mut data, &location);
        assert!(!rna_property_is_set(&data, &location));
    }
    #[test]
    fn enum_and_string_rules() {
        let registry = registry();
        let mut data = Data::new("Object");
        assert!(rna_enum_set_identifier(&registry, &mut data, "mode", "EDIT"));
        assert!(rna_enum_is_equal(&registry, &data, "mode", "EDIT"));
        assert!(!rna_enum_set_identifier(&registry, &mut data, "mode", "NOPE"));
        rna_string_set(&registry, &mut data, "name", "VeryLongName");
        assert_eq!(rna_string_get(&registry, &data, "name"), "VeryLon");
    }
    #[test]
    fn compare_and_override() {
        let registry = registry();
        let reference = Data::new("Object");
        let mut local = Data::new("Object");
        rna_float_set_array(&registry, &mut local, "location", &[1.0, 2.0, 3.0]);
        assert!(!rna_struct_equals(&registry, &reference, &local, RnaCompareMode::Strict));
        let result = rna_struct_override_matches(
            &registry, &reference, &mut local, override_match::CREATE,
        );
        assert!(result & override_match_result::CREATED != 0);
        assert!(local.overridden.contains("location"));
        let prop = registry.struct_find_property(
            registry.struct_find("Object").unwrap(), "location",
        ).unwrap();
        let status = rna_property_override_status(&local, prop, "location");
        assert!(status.status & override_status_flag::LIB_OVERRIDDEN != 0);
    }
    #[test]
    fn collections_and_parameters() {
        let mut prop = PropertyDef::new("items", PropertyType::Collection);
        prop.pointer_type = Some("Item".into());
        let mut data = Data::new("Holder");
        rna_property_collection_add(&mut data, &prop);
        rna_property_collection_add(&mut data, &prop);
        assert_eq!(rna_property_collection_length(&data, &prop), 2);
        let mut iter = rna_property_collection_begin(&data, &prop);
        let mut count = 0;
        while iter.valid { count += 1; rna_property_collection_next(&mut iter); }
        assert_eq!(count, 2);
        assert!(rna_property_collection_remove(&mut data, &prop, 0));
        assert_eq!(rna_property_collection_length(&data, &prop), 1);

        let mut func = FunctionDef { identifier: "f".into(), ..Default::default() };
        let mut parm = PropertyDef::new("count", PropertyType::Int);
        parm.default_value = Some(Value::Int(3));
        func.parameters.push(parm);
        let list = rna_parameter_list_create(&func);
        assert_eq!(list.arg_count, 1);
        assert_eq!(rna_parameter_get(&list, &func.parameters[0]), Some(&Value::Int(3)));
    }
}
