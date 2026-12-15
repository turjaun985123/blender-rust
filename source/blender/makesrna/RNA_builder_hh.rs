//! Fluent builders used to define RNA structs, functions and properties.
//! Each builder owns the definition it is shaping; `StructBuilder` and
//! `FunctionBuilder` accept finished property builders, and also offer
//! closure forms that configure-and-attach in one call. Callback names
//! (the string form upstream passes to the generator) and callback
//! identifiers are both recorded.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_builder.hh";
pub const ORIGINAL_LINES: usize = 1073;
pub const STATUS: &str = "written-partial: builders record definitions locally; SDNA member verification and generated accessor emission happen in makesrna/rna_define, not in this header";

pub mod property_flag {
    pub const EDITABLE: u32 = 1 << 0;
    pub const ANIMATABLE: u32 = 1 << 1;
    pub const PATH_OUTPUT: u32 = 1 << 2;
    pub const FORCE_GEOMETRY_EVAL: u32 = 1 << 3;
    pub const REGISTER: u32 = 1 << 4;
    pub const REGISTER_OPTIONAL: u32 = REGISTER | (1 << 5);
    pub const ID_REFCOUNT: u32 = 1 << 6;
    pub const PTR_NO_OWNERSHIP: u32 = 1 << 7;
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
}
pub mod override_flag {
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
    pub const ALLOW_WRITE: i32 = 1 << 12;
    pub const USE_SELF_ID: i32 = 1 << 11;
    pub const SELF_AS_RNA: i32 = 1 << 13;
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
    pub const NO_CONTEXT_WITHOUT_OWNER_ID: i32 = 1 << 11;
    pub const RNA_DEFINITION: i32 = 1 << 12;
    pub const NO_DNASTRUCT_IDPROPERTIES: i32 = 1 << 13;
    pub const CONTAINS_DNASTRUCT_IDPROPERTIES: i32 = 1 << 14;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyType { Boolean = 0, Int = 1, Float = 2, String = 3, Enum = 4, Pointer = 5, Collection = 6 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyScaleType { Linear = 0, Log = 1, Cubic = 2 }

#[derive(Clone, Debug, PartialEq)]
pub enum DefaultValue {
    Bool(bool), BoolArray(Vec<bool>), Int(i32), IntArray(Vec<i32>),
    Float(f32), FloatArray(Vec<f32>), Text(String), Enum(i32),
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
pub struct PropertyDef {
    pub identifier: String,
    pub prop_type: PropertyType,
    pub subtype: i32,
    pub label: Option<String>,
    pub description: Option<String>,
    pub translation_context: Option<String>,
    pub icon: i32,
    pub flag: u32,
    pub override_flags: i32,
    pub parameter_flags: i16,
    pub tags: i32,
    pub path_template_type: i32,
    pub deprecated: Option<(String, i16, i16)>,
    pub array_lengths: Vec<i32>,
    pub dynamic: bool,
    pub dynamic_getlength: Option<String>,
    pub sdna_struct: Option<String>,
    pub sdna_member: Option<String>,
    pub sdna_length_member: Option<String>,
    pub boolean_bit: i64,
    pub sdna_negative: bool,
    pub sdna_bitset: bool,
    pub sdna_bitflag: bool,
    pub default_value: Option<DefaultValue>,
    pub default_func: Option<String>,
    pub int_range: Option<(i32, i32)>,
    pub int_soft_range: Option<(i32, i32)>,
    pub int_step: Option<i32>,
    pub float_range: Option<(f32, f32)>,
    pub float_soft_range: Option<(f32, f32)>,
    pub float_step: Option<f32>,
    pub precision: Option<i32>,
    pub scale_type: PropertyScaleType,
    pub funcs: Vec<Option<String>>,
    pub update_noteflag: i32,
    pub update_func: Option<String>,
    pub editable_func: Option<String>,
    pub editable_item_func: Option<String>,
    pub ui_name_func: Option<String>,
    pub ui_description_func: Option<String>,
    pub override_funcs: Option<(Option<String>, Option<String>, Option<String>)>,
    pub py_data: Option<String>,
    pub py_copy: bool,
    pub maxlength: Option<i32>,
    pub buffer_maxlength: Option<i32>,
    pub allocated: bool,
    pub name_property: bool,
    pub name_property_allow_replace: bool,
    pub search_func: Option<String>,
    pub search_flag: i32,
    pub filepath_filter_func: Option<String>,
    pub enum_items: Vec<EnumPropertyItem>,
    pub enum_items_func: Option<String>,
    pub native_enum_type: Option<String>,
    pub pointer_type: Option<String>,
    pub poll_func: Option<String>,
    pub default_session_uid: Option<u32>,
    pub default_struct_func: Option<String>,
    pub rna_pointer: bool,
    pub rna_pointer_ref: bool,
}
impl PropertyDef {
    pub fn new(identifier: &str, prop_type: PropertyType, subtype: i32) -> Self {
        // Editable/animatable default on except pointer/collection.
        let mut flag = 0;
        if !matches!(prop_type, PropertyType::Pointer | PropertyType::Collection) {
            flag |= property_flag::EDITABLE | property_flag::ANIMATABLE;
        }
        Self {
            identifier: identifier.to_string(), prop_type, subtype,
            label: None, description: None, translation_context: None, icon: 0,
            flag, override_flags: 0, parameter_flags: 0, tags: 0, path_template_type: 0,
            deprecated: None, array_lengths: Vec::new(), dynamic: false, dynamic_getlength: None,
            sdna_struct: None, sdna_member: None, sdna_length_member: None, boolean_bit: 0,
            sdna_negative: false, sdna_bitset: false, sdna_bitflag: false,
            default_value: None, default_func: None,
            int_range: None, int_soft_range: None, int_step: None,
            float_range: None, float_soft_range: None, float_step: None,
            precision: None, scale_type: PropertyScaleType::Linear,
            funcs: Vec::new(), update_noteflag: 0, update_func: None,
            editable_func: None, editable_item_func: None, ui_name_func: None,
            ui_description_func: None, override_funcs: None, py_data: None, py_copy: false,
            maxlength: None, buffer_maxlength: None, allocated: false,
            name_property: false, name_property_allow_replace: false,
            search_func: None, search_flag: 0, filepath_filter_func: None,
            enum_items: Vec::new(), enum_items_func: None, native_enum_type: None,
            pointer_type: None, poll_func: None, default_session_uid: None,
            default_struct_func: None, rna_pointer: false, rna_pointer_ref: false,
        }
    }
    pub fn array_length(&self) -> i32 {
        if self.array_lengths.is_empty() { 0 } else { self.array_lengths.iter().product() }
    }
    pub fn is_array(&self) -> bool { !self.array_lengths.is_empty() || self.dynamic }
    fn set_flag(&mut self, flag: u32, value: bool) {
        if value { self.flag |= flag; } else { self.flag &= !flag; }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FunctionDef {
    pub identifier: String,
    pub call: Option<String>,
    pub description: Option<String>,
    pub flag: i32,
    pub parameters: Vec<PropertyDef>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructDef {
    pub identifier: String,
    pub base: Option<String>,
    pub sdna: Option<String>,
    pub sdna_from: Option<(String, String)>,
    pub nested: Option<String>,
    pub label: Option<String>,
    pub description: Option<String>,
    pub icon: i32,
    pub translation_context: Option<String>,
    pub flag: i32,
    pub property_tags: Vec<EnumPropertyItem>,
    pub refine_func: Option<String>,
    pub path_func: Option<String>,
    pub idprops_func: Option<String>,
    pub system_idprops_func: Option<String>,
    pub register_funcs: Option<(Option<String>, Option<String>, Option<String>)>,
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
}

macro_rules! common_builder_methods {
    () => {
        pub fn prop(&self) -> &PropertyDef { &self.core }
        pub fn into_prop(self) -> PropertyDef { self.core }
        fn flag(&mut self, flag: u32) -> &mut Self { self.core.flag |= flag; self }
        fn clear_flag(&mut self, flag: u32) -> &mut Self { self.core.flag &= !flag; self }
        pub fn override_flag(&mut self, flag: i32) -> &mut Self { self.core.override_flags |= flag; self }
        pub fn clear_override_flag(&mut self, flag: i32) -> &mut Self { self.core.override_flags &= !flag; self }
        pub fn parameter_flag(&mut self, flag: i16) -> &mut Self { self.core.parameter_flags |= flag; self }
        pub fn subtype(&mut self, subtype: i32) -> &mut Self { self.core.subtype = subtype; self }
        pub fn label(&mut self, label: &str) -> &mut Self { self.core.label = Some(label.to_string()); self }
        pub fn description(&mut self, description: &str) -> &mut Self {
            self.core.description = Some(description.to_string()); self
        }
        pub fn translation_context(&mut self, context: &str) -> &mut Self {
            self.core.translation_context = Some(context.to_string()); self
        }
        pub fn icon(&mut self, icon: i32, consecutive: i32) -> &mut Self {
            self.core.icon = icon;
            if consecutive != 0 { self.core.flag |= property_flag::ICONS_CONSECUTIVE; }
            self
        }
        pub fn editable(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::EDITABLE, value); self }
        pub fn animatable(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::ANIMATABLE, value); self }
        pub fn hidden(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::HIDDEN, value); self }
        pub fn skip_save(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::SKIP_SAVE, value); self }
        pub fn no_deg_update(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NO_DEG_UPDATE, value); self }
        pub fn context_update(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::CONTEXT_UPDATE, value); self }
        pub fn deg_sync_only(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::DEG_SYNC_ONLY, value); self }
        pub fn skip_preset(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::SKIP_PRESET, value); self }
        pub fn library_editable(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::LIB_EXCEPTION, value); self }
        pub fn idproperty(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::IDPROPERTY, value); self }
        pub fn force_geometry_eval(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::FORCE_GEOMETRY_EVAL, value); self }
        pub fn force_undo(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::FORCE_UNDO, value); self }
        pub fn registerable(&mut self) -> &mut Self { self.flag(property_flag::REGISTER) }
        pub fn registerable_optional(&mut self) -> &mut Self { self.flag(property_flag::REGISTER_OPTIONAL) }
        pub fn overridable_library(&mut self, value: bool) -> &mut Self {
            if value { self.core.override_flags |= override_flag::OVERRIDABLE_LIBRARY; }
            else { self.core.override_flags &= !override_flag::OVERRIDABLE_LIBRARY; }
            self
        }
        pub fn override_no_comparison(&mut self, value: bool) -> &mut Self {
            if value { self.core.override_flags |= override_flag::NO_COMPARISON; }
            else { self.core.override_flags &= !override_flag::NO_COMPARISON; }
            self
        }
        pub fn override_ignore(&mut self, value: bool) -> &mut Self {
            if value { self.core.override_flags |= override_flag::IGNORE; }
            else { self.core.override_flags &= !override_flag::IGNORE; }
            self
        }
        pub fn required(&mut self) -> &mut Self { self.parameter_flag(parameter_flag::REQUIRED) }
        pub fn output(&mut self) -> &mut Self { self.parameter_flag(parameter_flag::OUTPUT) }
        pub fn pyfunc_register_optional(&mut self) -> &mut Self {
            self.parameter_flag(parameter_flag::PYFUNC_REGISTER_OPTIONAL)
        }
        pub fn tags(&mut self, tags: i32) -> &mut Self { self.core.tags = tags; self }
        pub fn path_template_type(&mut self, t: i32) -> &mut Self { self.core.path_template_type = t; self }
        pub fn deprecated(&mut self, note: &str, version: i16, removal_version: i16) -> &mut Self {
            self.core.deprecated = Some((note.to_string(), version, removal_version)); self
        }
        pub fn hide_from_ui_workaround(&mut self) -> &mut Self { self.hidden(true) }
        pub fn update(&mut self, noteflag: i32, func: Option<&str>) -> &mut Self {
            self.core.update_noteflag = noteflag;
            self.core.update_func = func.map(str::to_string);
            self
        }
        pub fn update_func_only(&mut self, func: &str) -> &mut Self { self.update(0, Some(func)) }
        pub fn update_noteflag_only(&mut self, noteflag: i32) -> &mut Self { self.update(noteflag, None) }
        pub fn editable_func(&mut self, func: &str) -> &mut Self {
            self.core.editable_func = Some(func.to_string()); self
        }
        pub fn ui_name_func(&mut self, func: &str) -> &mut Self {
            self.core.ui_name_func = Some(func.to_string()); self
        }
        pub fn ui_description_func(&mut self, func: &str) -> &mut Self {
            self.core.ui_description_func = Some(func.to_string()); self
        }
        pub fn override_funcs(&mut self, diff: Option<&str>, store: Option<&str>, apply: Option<&str>) -> &mut Self {
            self.core.override_funcs = Some((
                diff.map(str::to_string), store.map(str::to_string), apply.map(str::to_string),
            ));
            self
        }
        pub fn function_return(&mut self) -> &mut Self { self.output() }
        pub fn function_output(&mut self) -> &mut Self { self.output() }
        pub fn py_data(&mut self, data: &str) -> &mut Self {
            self.core.py_data = Some(data.to_string()); self
        }
        pub fn default_func(&mut self, func: &str) -> &mut Self {
            self.core.default_func = Some(func.to_string()); self
        }
    };
}

macro_rules! define_builder {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { pub core: PropertyDef }
        impl $name {
            pub fn from_prop(core: PropertyDef) -> Self { Self { core } }
            common_builder_methods!();
        }
    };
}
define_builder!(PropertyBuilder);
define_builder!(BoolPropertyBuilder);
define_builder!(BoolArrayPropertyBuilder);
define_builder!(IntPropertyBuilder);
define_builder!(IntArrayPropertyBuilder);
define_builder!(FloatPropertyBuilder);
define_builder!(FloatArrayPropertyBuilder);
define_builder!(StringPropertyBuilder);
define_builder!(EnumPropertyBuilder);
define_builder!(PointerPropertyBuilder);
define_builder!(CollectionPropertyBuilder);

impl BoolPropertyBuilder {
    pub fn sdna(&mut self, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_member = Some(member.to_string()); self.core.boolean_bit = boolean_bit; self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member, boolean_bit)
    }
    pub fn sdna_negative(&mut self, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_negative = true; self.sdna(member, boolean_bit)
    }
    pub fn sdna_negative_struct(&mut self, struct_name: &str, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna_negative(member, boolean_bit)
    }
    pub fn default_value(&mut self, value: bool) -> &mut Self {
        self.core.default_value = Some(DefaultValue::Bool(value)); self
    }
    pub fn funcs(&mut self, get: &str, set: Option<&str>) -> &mut Self {
        self.core.funcs = vec![Some(get.to_string()), set.map(str::to_string)]; self
    }
}
impl BoolArrayPropertyBuilder {
    pub fn sdna(&mut self, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_member = Some(member.to_string()); self.core.boolean_bit = boolean_bit; self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member, boolean_bit)
    }
    pub fn sdna_bitset(&mut self, member: &str, boolean_bit: i64) -> &mut Self {
        self.core.sdna_bitset = true; self.sdna(member, boolean_bit)
    }
    pub fn dynamic(&mut self, getlength: Option<&str>) -> &mut Self {
        self.core.dynamic = true;
        self.core.flag |= property_flag::DYNAMIC;
        self.core.dynamic_getlength = getlength.map(str::to_string);
        self
    }
    pub fn default_value(&mut self, value: bool) -> &mut Self {
        let len = self.core.array_length().max(1) as usize;
        self.core.default_value = Some(DefaultValue::BoolArray(vec![value; len])); self
    }
    pub fn default_values(&mut self, values: &[bool]) -> &mut Self {
        self.core.default_value = Some(DefaultValue::BoolArray(values.to_vec())); self
    }
    pub fn funcs(&mut self, get: &str, set: Option<&str>) -> &mut Self {
        self.core.funcs = vec![Some(get.to_string()), set.map(str::to_string)]; self
    }
    pub fn editable_item_func(&mut self, func: &str) -> &mut Self {
        self.core.editable_item_func = Some(func.to_string()); self
    }
}

macro_rules! int_builder_methods {
    () => {
        pub fn range(&mut self, min: i32, max: i32) -> &mut Self { self.core.int_range = Some((min, max)); self }
        pub fn soft_range(&mut self, min: i32, max: i32) -> &mut Self { self.core.int_soft_range = Some((min, max)); self }
        pub fn step(&mut self, step: i32) -> &mut Self { self.core.int_step = Some(step); self }
        pub fn scale_type(&mut self, scale: PropertyScaleType) -> &mut Self { self.core.scale_type = scale; self }
        pub fn funcs(&mut self, get: &str, set: Option<&str>, range: Option<&str>) -> &mut Self {
            self.core.funcs = vec![Some(get.to_string()), set.map(str::to_string), range.map(str::to_string)];
            self
        }
        pub fn proportional(&mut self, value: bool) -> &mut Self {
            self.core.set_flag(property_flag::PROPORTIONAL, value); self
        }
        pub fn textedit_update(&mut self, value: bool) -> &mut Self {
            self.core.set_flag(property_flag::TEXTEDIT_UPDATE, value); self
        }
        pub fn sdna(&mut self, member: &str) -> &mut Self {
            self.core.sdna_member = Some(member.to_string()); self
        }
        pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
            self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member)
        }
    };
}
impl IntPropertyBuilder {
    int_builder_methods!();
    pub fn default_value(&mut self, value: i32) -> &mut Self {
        self.core.default_value = Some(DefaultValue::Int(value)); self
    }
}
impl IntArrayPropertyBuilder {
    int_builder_methods!();
    pub fn dynamic(&mut self, getlength: Option<&str>) -> &mut Self {
        self.core.dynamic = true; self.core.flag |= property_flag::DYNAMIC;
        self.core.dynamic_getlength = getlength.map(str::to_string); self
    }
    pub fn py_copy(&mut self) -> &mut Self { self.core.py_copy = true; self }
    pub fn default_value(&mut self, value: i32) -> &mut Self {
        let len = self.core.array_length().max(1) as usize;
        self.core.default_value = Some(DefaultValue::IntArray(vec![value; len])); self
    }
    pub fn default_values(&mut self, values: &[i32]) -> &mut Self {
        self.core.default_value = Some(DefaultValue::IntArray(values.to_vec())); self
    }
    pub fn editable_item_func(&mut self, func: &str) -> &mut Self {
        self.core.editable_item_func = Some(func.to_string()); self
    }
}

macro_rules! float_builder_methods {
    () => {
        pub fn range(&mut self, min: f32, max: f32) -> &mut Self { self.core.float_range = Some((min, max)); self }
        pub fn soft_range(&mut self, min: f32, max: f32) -> &mut Self { self.core.float_soft_range = Some((min, max)); self }
        pub fn step(&mut self, step: f32) -> &mut Self { self.core.float_step = Some(step); self }
        pub fn precision(&mut self, precision: i32) -> &mut Self { self.core.precision = Some(precision); self }
        pub fn scale_type(&mut self, scale: PropertyScaleType) -> &mut Self { self.core.scale_type = scale; self }
        pub fn funcs(&mut self, get: &str, set: Option<&str>, range: Option<&str>, precision: Option<&str>) -> &mut Self {
            self.core.funcs = vec![
                Some(get.to_string()), set.map(str::to_string),
                range.map(str::to_string), precision.map(str::to_string),
            ];
            self
        }
        pub fn proportional(&mut self, value: bool) -> &mut Self {
            self.core.set_flag(property_flag::PROPORTIONAL, value); self
        }
        pub fn textedit_update(&mut self, value: bool) -> &mut Self {
            self.core.set_flag(property_flag::TEXTEDIT_UPDATE, value); self
        }
        pub fn sdna(&mut self, member: &str) -> &mut Self {
            self.core.sdna_member = Some(member.to_string()); self
        }
        pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
            self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member)
        }
    };
}
impl FloatPropertyBuilder {
    float_builder_methods!();
    pub fn default_value(&mut self, value: f32) -> &mut Self {
        self.core.default_value = Some(DefaultValue::Float(value)); self
    }
}
impl FloatArrayPropertyBuilder {
    float_builder_methods!();
    pub fn dynamic(&mut self, getlength: Option<&str>) -> &mut Self {
        self.core.dynamic = true; self.core.flag |= property_flag::DYNAMIC;
        self.core.dynamic_getlength = getlength.map(str::to_string); self
    }
    pub fn py_copy(&mut self) -> &mut Self { self.core.py_copy = true; self }
    pub fn default_value(&mut self, value: f32) -> &mut Self {
        let len = self.core.array_length().max(1) as usize;
        self.core.default_value = Some(DefaultValue::FloatArray(vec![value; len])); self
    }
    pub fn default_values(&mut self, values: &[f32]) -> &mut Self {
        self.core.default_value = Some(DefaultValue::FloatArray(values.to_vec())); self
    }
    pub fn editable_item_func(&mut self, func: &str) -> &mut Self {
        self.core.editable_item_func = Some(func.to_string()); self
    }
}

impl StringPropertyBuilder {
    pub fn sdna(&mut self, member: &str) -> &mut Self {
        self.core.sdna_member = Some(member.to_string()); self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member)
    }
    pub fn maxlength(&mut self, maxlength: i32) -> &mut Self { self.core.maxlength = Some(maxlength); self }
    pub fn buffer(&mut self, maxlength: i32) -> &mut Self { self.core.buffer_maxlength = Some(maxlength); self }
    pub fn allocated(&mut self) -> &mut Self { self.core.allocated = true; self }
    pub fn default_value(&mut self, value: &str) -> &mut Self {
        self.core.default_value = Some(DefaultValue::Text(value.to_string())); self
    }
    pub fn name_property(&mut self, allow_replace: bool) -> &mut Self {
        self.core.name_property = true; self.core.name_property_allow_replace = allow_replace; self
    }
    pub fn funcs(&mut self, get: &str, length: Option<&str>, set: Option<&str>) -> &mut Self {
        self.core.funcs = vec![Some(get.to_string()), length.map(str::to_string), set.map(str::to_string)];
        self
    }
    pub fn search_func(&mut self, search: &str, search_flag: i32) -> &mut Self {
        self.core.search_func = Some(search.to_string()); self.core.search_flag = search_flag; self
    }
    pub fn filepath_filter_func(&mut self, func: &str) -> &mut Self {
        self.core.filepath_filter_func = Some(func.to_string()); self
    }
    pub fn never_null(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NEVER_NULL, value); self }
    pub fn never_unlink(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NEVER_UNLINK, value); self }
    pub fn path_output(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::PATH_OUTPUT, value); self }
    pub fn path_supports_blend_relative(&mut self, value: bool) -> &mut Self {
        self.core.set_flag(property_flag::PATH_SUPPORTS_BLEND_RELATIVE, value); self
    }
    pub fn path_supports_templates(&mut self, value: bool) -> &mut Self {
        self.core.set_flag(property_flag::PATH_SUPPORTS_TEMPLATES, value); self
    }
    pub fn textedit_update(&mut self, value: bool) -> &mut Self {
        self.core.set_flag(property_flag::TEXTEDIT_UPDATE, value); self
    }
}

impl EnumPropertyBuilder {
    pub fn sdna(&mut self, member: &str) -> &mut Self {
        self.core.sdna_member = Some(member.to_string()); self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member)
    }
    pub fn sdna_bitflag(&mut self, member: &str) -> &mut Self {
        self.core.sdna_bitflag = true; self.sdna(member)
    }
    pub fn items(&mut self, items: &[EnumPropertyItem]) -> &mut Self {
        self.core.enum_items = items.to_vec(); self
    }
    pub fn native_type(&mut self, native_enum_type: &str) -> &mut Self {
        self.core.native_enum_type = Some(native_enum_type.to_string()); self
    }
    pub fn default_value(&mut self, value: i32) -> &mut Self {
        self.core.default_value = Some(DefaultValue::Enum(value)); self
    }
    pub fn funcs(&mut self, get: &str, set: Option<&str>, item: Option<&str>) -> &mut Self {
        self.core.funcs = vec![Some(get.to_string()), set.map(str::to_string), item.map(str::to_string)];
        self
    }
    pub fn items_func(&mut self, func: &str) -> &mut Self {
        self.core.enum_items_func = Some(func.to_string()); self
    }
    pub fn enum_no_translate(&mut self, value: bool) -> &mut Self {
        self.core.set_flag(property_flag::ENUM_NO_TRANSLATE, value); self
    }
    pub fn enum_no_context(&mut self, value: bool) -> &mut Self {
        self.core.set_flag(property_flag::ENUM_NO_CONTEXT, value); self
    }
}

impl PointerPropertyBuilder {
    pub fn sdna(&mut self, member: &str) -> &mut Self {
        self.core.sdna_member = Some(member.to_string()); self
    }
    pub fn sdna_struct(&mut self, struct_name: &str, member: &str) -> &mut Self {
        self.core.sdna_struct = Some(struct_name.to_string()); self.sdna(member)
    }
    pub fn struct_type(&mut self, type_name: &str) -> &mut Self {
        self.core.pointer_type = Some(type_name.to_string()); self
    }
    pub fn srna(&mut self, type_name: &str) -> &mut Self { self.struct_type(type_name) }
    pub fn funcs(&mut self, get: &str, set: Option<&str>, type_fn: Option<&str>, poll: Option<&str>) -> &mut Self {
        self.core.funcs = vec![
            Some(get.to_string()), set.map(str::to_string),
            type_fn.map(str::to_string), poll.map(str::to_string),
        ];
        self
    }
    pub fn default_session_uid(&mut self, uid: u32) -> &mut Self {
        self.core.default_session_uid = Some(uid); self
    }
    pub fn default_struct_func(&mut self, func: &str) -> &mut Self {
        self.core.default_struct_func = Some(func.to_string()); self
    }
    pub fn poll(&mut self, func: &str) -> &mut Self {
        self.core.poll_func = Some(func.to_string()); self
    }
    pub fn never_null(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NEVER_NULL, value); self }
    pub fn never_unlink(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NEVER_UNLINK, value); self }
    pub fn no_ownership(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::PTR_NO_OWNERSHIP, value); self }
    pub fn id_self_check(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::ID_SELF_CHECK, value); self }
    pub fn id_refcount(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::ID_REFCOUNT, value); self }
    pub fn rna_pointer(&mut self) -> &mut Self { self.core.rna_pointer = true; self }
    pub fn rna_pointer_ref(&mut self) -> &mut Self { self.core.rna_pointer_ref = true; self }
}

impl CollectionPropertyBuilder {
    pub fn sdna(&mut self, member: &str, length_member: Option<&str>) -> &mut Self {
        self.core.sdna_member = Some(member.to_string());
        self.core.sdna_length_member = length_member.map(str::to_string);
        self
    }
    pub fn struct_type(&mut self, type_name: &str) -> &mut Self {
        self.core.pointer_type = Some(type_name.to_string()); self
    }
    pub fn srna(&mut self, type_name: &str) -> &mut Self { self.struct_type(type_name) }
    #[allow(clippy::too_many_arguments)]
    pub fn funcs(&mut self, begin: &str, next: &str, end: &str, get: &str,
                 length: Option<&str>, lookup_int: Option<&str>,
                 lookup_string: Option<&str>, assign_int: Option<&str>) -> &mut Self {
        self.core.funcs = vec![
            Some(begin.to_string()), Some(next.to_string()), Some(end.to_string()),
            Some(get.to_string()), length.map(str::to_string), lookup_int.map(str::to_string),
            lookup_string.map(str::to_string), assign_int.map(str::to_string),
        ];
        self
    }
    pub fn never_null(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::NEVER_NULL, value); self }
    pub fn no_ownership(&mut self, value: bool) -> &mut Self { self.core.set_flag(property_flag::PTR_NO_OWNERSHIP, value); self }
    pub fn override_library_insertion(&mut self, value: bool) -> &mut Self {
        if value { self.core.override_flags |= override_flag::LIBRARY_INSERTION; }
        else { self.core.override_flags &= !override_flag::LIBRARY_INSERTION; }
        self
    }
    pub fn override_no_prop_name(&mut self, value: bool) -> &mut Self {
        if value { self.core.override_flags |= override_flag::NO_PROP_NAME; }
        else { self.core.override_flags &= !override_flag::NO_PROP_NAME; }
        self
    }
}

/// Factories shared by struct and function builders.
macro_rules! add_property_factories {
    () => {
        pub fn add_bool(&self, identifier: &str, subtype: i32) -> BoolPropertyBuilder {
            BoolPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Boolean, subtype))
        }
        pub fn add_int(&self, identifier: &str, subtype: i32) -> IntPropertyBuilder {
            IntPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Int, subtype))
        }
        pub fn add_float(&self, identifier: &str, subtype: i32) -> FloatPropertyBuilder {
            FloatPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Float, subtype))
        }
        pub fn add_bool_array(&self, identifier: &str, lengths: &[i32], subtype: i32) -> BoolArrayPropertyBuilder {
            let mut prop = PropertyDef::new(identifier, PropertyType::Boolean, subtype);
            prop.array_lengths = lengths.to_vec();
            BoolArrayPropertyBuilder::from_prop(prop)
        }
        pub fn add_int_array(&self, identifier: &str, lengths: &[i32], subtype: i32) -> IntArrayPropertyBuilder {
            let mut prop = PropertyDef::new(identifier, PropertyType::Int, subtype);
            prop.array_lengths = lengths.to_vec();
            IntArrayPropertyBuilder::from_prop(prop)
        }
        pub fn add_float_array(&self, identifier: &str, lengths: &[i32], subtype: i32) -> FloatArrayPropertyBuilder {
            let mut prop = PropertyDef::new(identifier, PropertyType::Float, subtype);
            prop.array_lengths = lengths.to_vec();
            FloatArrayPropertyBuilder::from_prop(prop)
        }
        pub fn add_string(&self, identifier: &str, subtype: i32) -> StringPropertyBuilder {
            StringPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::String, subtype))
        }
        pub fn add_enum(&self, identifier: &str, subtype: i32) -> EnumPropertyBuilder {
            EnumPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Enum, subtype))
        }
        pub fn add_enum_flag(&self, identifier: &str, subtype: i32) -> EnumPropertyBuilder {
            let mut builder = self.add_enum(identifier, subtype);
            builder.core.flag |= property_flag::ENUM_FLAG;
            builder
        }
        pub fn add_pointer(&self, identifier: &str, subtype: i32) -> PointerPropertyBuilder {
            PointerPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Pointer, subtype))
        }
        pub fn add_collection(&self, identifier: &str, subtype: i32) -> CollectionPropertyBuilder {
            CollectionPropertyBuilder::from_prop(PropertyDef::new(identifier, PropertyType::Collection, subtype))
        }
        pub fn add_property(&self, identifier: &str, prop_type: PropertyType, subtype: i32) -> PropertyBuilder {
            PropertyBuilder::from_prop(PropertyDef::new(identifier, prop_type, subtype))
        }
    };
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructBuilder { pub srna: StructDef }
impl StructBuilder {
    pub fn new(identifier: &str) -> Self {
        Self { srna: StructDef { identifier: identifier.to_string(), ..Default::default() } }
    }
    pub fn from_def(srna: StructDef) -> Self { Self { srna } }
    fn flag(&mut self, flag: i32) -> &mut Self { self.srna.flag |= flag; self }
    fn clear_flag(&mut self, flag: i32) -> &mut Self { self.srna.flag &= !flag; self }
    fn set_flag(&mut self, flag: i32, value: bool) -> &mut Self {
        if value { self.flag(flag) } else { self.clear_flag(flag) }
    }
    pub fn sdna(&mut self, struct_name: &str) -> &mut Self {
        self.srna.sdna = Some(struct_name.to_string()); self
    }
    pub fn sdna_from(&mut self, struct_name: &str, prop_name: &str) -> &mut Self {
        self.srna.sdna_from = Some((struct_name.to_string(), prop_name.to_string())); self
    }
    pub fn nested(&mut self, struct_name: &str) -> &mut Self {
        self.srna.nested = Some(struct_name.to_string()); self
    }
    pub fn label(&mut self, label: &str) -> &mut Self { self.srna.label = Some(label.to_string()); self }
    pub fn description(&mut self, description: &str) -> &mut Self {
        self.srna.description = Some(description.to_string()); self
    }
    pub fn icon(&mut self, icon: i32) -> &mut Self { self.srna.icon = icon; self }
    pub fn translation_context(&mut self, context: &str) -> &mut Self {
        self.srna.translation_context = Some(context.to_string()); self
    }
    pub fn id(&mut self, value: bool) -> &mut Self { self.set_flag(struct_flag::ID, value) }
    pub fn id_refcount(&mut self, value: bool) -> &mut Self { self.set_flag(struct_flag::ID_REFCOUNT, value) }
    pub fn undo(&mut self, value: bool) -> &mut Self { self.set_flag(struct_flag::UNDO, value) }
    pub fn no_idproperties(&mut self, value: bool) -> &mut Self { self.set_flag(struct_flag::NO_IDPROPERTIES, value) }
    pub fn no_datablock_idproperties(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::NO_DATABLOCK_IDPROPERTIES, value)
    }
    pub fn no_dnastruct_idproperties(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::NO_DNASTRUCT_IDPROPERTIES, value)
    }
    pub fn contains_datablock_idproperties(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::CONTAINS_DATABLOCK_IDPROPERTIES, value)
    }
    pub fn contains_dnastruct_idproperties(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::CONTAINS_DNASTRUCT_IDPROPERTIES, value)
    }
    pub fn public_namespace_inherit(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::PUBLIC_NAMESPACE_INHERIT, value)
    }
    pub fn rna_definition(&mut self, value: bool) -> &mut Self { self.set_flag(struct_flag::RNA_DEFINITION, value) }
    pub fn no_context_without_owner_id(&mut self, value: bool) -> &mut Self {
        self.set_flag(struct_flag::NO_CONTEXT_WITHOUT_OWNER_ID, value)
    }
    pub fn property_tags(&mut self, tags: &[EnumPropertyItem]) -> &mut Self {
        self.srna.property_tags = tags.to_vec(); self
    }
    pub fn refine_func(&mut self, func: &str) -> &mut Self {
        self.srna.refine_func = Some(func.to_string()); self
    }
    pub fn path_func(&mut self, func: &str) -> &mut Self {
        self.srna.path_func = Some(func.to_string()); self
    }
    pub fn idprops_func(&mut self, func: &str) -> &mut Self {
        self.srna.idprops_func = Some(func.to_string()); self
    }
    pub fn system_idprops_func(&mut self, func: &str) -> &mut Self {
        self.srna.system_idprops_func = Some(func.to_string()); self
    }
    pub fn register_funcs(&mut self, reg: Option<&str>, unreg: Option<&str>, instance: Option<&str>) -> &mut Self {
        self.srna.register_funcs = Some((
            reg.map(str::to_string), unreg.map(str::to_string), instance.map(str::to_string),
        ));
        self
    }
    pub fn identifier(&mut self, identifier: &str) -> &mut Self {
        self.srna.identifier = identifier.to_string(); self
    }
    pub fn add_function(&self, identifier: &str, call: Option<&str>) -> FunctionBuilder {
        FunctionBuilder { func: FunctionDef {
            identifier: identifier.to_string(),
            call: call.map(str::to_string),
            ..Default::default()
        } }
    }
    pub fn push_property(&mut self, prop: PropertyDef) -> &mut Self {
        self.srna.properties.push(prop); self
    }
    pub fn push_function(&mut self, func: FunctionDef) -> &mut Self {
        self.srna.functions.push(func); self
    }
    add_property_factories!();
}

/// Create a struct definition, optionally inheriting from `from`.
pub fn add_struct(identifier: &str, from: Option<&StructDef>) -> StructBuilder {
    let mut builder = StructBuilder::new(identifier);
    if let Some(base) = from {
        builder.srna.base = Some(base.identifier.clone());
        builder.srna.flag = base.flag;
        builder.srna.icon = base.icon;
        builder.srna.property_tags = base.property_tags.clone();
    } else {
        builder.srna.flag |= struct_flag::UNDO | struct_flag::PUBLIC_NAMESPACE;
    }
    builder
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FunctionBuilder { pub func: FunctionDef }
impl FunctionBuilder {
    pub fn new(identifier: &str) -> Self {
        Self { func: FunctionDef { identifier: identifier.to_string(), ..Default::default() } }
    }
    fn flag(&mut self, flag: i32) -> &mut Self { self.func.flag |= flag; self }
    pub fn description(&mut self, description: &str) -> &mut Self {
        self.func.description = Some(description.to_string()); self
    }
    pub fn use_reports(&mut self) -> &mut Self { self.flag(function_flag::USE_REPORTS) }
    pub fn use_self_id(&mut self) -> &mut Self { self.flag(function_flag::USE_SELF_ID) }
    pub fn use_context(&mut self) -> &mut Self { self.flag(function_flag::USE_CONTEXT) }
    pub fn use_main(&mut self) -> &mut Self { self.flag(function_flag::USE_MAIN) }
    pub fn no_self(&mut self) -> &mut Self { self.flag(function_flag::NO_SELF) }
    pub fn use_self_type(&mut self) -> &mut Self { self.flag(function_flag::USE_SELF_TYPE) }
    pub fn self_as_rna(&mut self) -> &mut Self { self.flag(function_flag::SELF_AS_RNA) }
    pub fn registerable(&mut self) -> &mut Self { self.flag(function_flag::REGISTER) }
    pub fn registerable_optional(&mut self) -> &mut Self { self.flag(function_flag::REGISTER_OPTIONAL) }
    pub fn allow_write(&mut self) -> &mut Self { self.flag(function_flag::ALLOW_WRITE) }
    pub fn push_parameter(&mut self, prop: PropertyDef) -> &mut Self {
        self.func.parameters.push(prop); self
    }
    add_property_factories!();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn struct_and_property_builders() {
        let mut srna = add_struct("Object", None);
        srna.sdna("Object").label("Object").id(true).id_refcount(true);
        let mut location = srna.add_float_array("location", &[3], 21 | (1 << 16));
        location.label("Location").description("Location of the object")
            .sdna("loc").range(-1000.0, 1000.0).soft_range(-10.0, 10.0)
            .default_values(&[0.0, 0.0, 0.0]).update(1, Some("rna_Object_update"));
        srna.push_property(location.into_prop());
        let mut mode = srna.add_enum("mode", 0);
        mode.items(&[EnumPropertyItem { value: 0, identifier: "OBJECT", icon: 0,
                                        name: Some("Object Mode"), description: Some("") }])
            .default_value(0).sdna("mode");
        srna.push_property(mode.into_prop());
        assert_eq!(srna.srna.properties.len(), 2);
        assert_eq!(srna.srna.properties[0].array_length(), 3);
        assert!(srna.srna.flag & struct_flag::ID != 0);
        assert!(srna.srna.properties[0].flag & property_flag::EDITABLE != 0);
    }
    #[test]
    fn function_builder_parameters() {
        let srna = add_struct("Mesh", None);
        let mut func = srna.add_function("update", Some("rna_Mesh_update"));
        func.use_context().use_reports();
        let mut parm = func.add_bool("calc_edges", 0);
        parm.required().default_value(true);
        func.push_parameter(parm.into_prop());
        let mut ret = func.add_int("result", 0);
        ret.function_return();
        func.push_parameter(ret.into_prop());
        assert!(func.func.flag & function_flag::USE_CONTEXT != 0);
        assert_eq!(func.func.parameters.len(), 2);
        assert!(func.func.parameters[1].parameter_flags & parameter_flag::OUTPUT != 0);
    }
    #[test]
    fn enum_flag_and_pointer_defaults() {
        let srna = add_struct("Scene", None);
        let flag_prop = srna.add_enum_flag("layers", 0);
        assert!(flag_prop.prop().flag & property_flag::ENUM_FLAG != 0);
        let mut pointer = srna.add_pointer("camera", 0);
        pointer.struct_type("Object").id_refcount(true).no_ownership(true);
        assert_eq!(pointer.prop().flag & property_flag::EDITABLE, 0);
        assert!(pointer.prop().flag & property_flag::ID_REFCOUNT != 0);
    }
}
