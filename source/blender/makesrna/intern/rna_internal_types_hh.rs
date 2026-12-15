//! RNA definitions for the internal RNA runtime types.
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_internal_types.hh";
pub const ORIGINAL_LINES: usize = 836;
pub const STATUS: &str = "written-partial: callback types use local stand-in pointer/ID types instead of the real DNA/RNA runtime types; Python type slots (py_type/py_data) are omitted";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    pub value: Option<i32>,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

// ---- Internal RNA types ----

/// Maximum array dimensions of an RNA property.
pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;

/// Internal property flags (16 bits only upstream).
pub mod property_flag_intern {
    pub const PROP_INTERN_BUILTIN: i16 = 1 << 0;
    pub const PROP_INTERN_RUNTIME: i16 = 1 << 1;
    pub const PROP_INTERN_RAW_ACCESS: i16 = 1 << 2;
    pub const PROP_INTERN_RAW_ARRAY: i16 = 1 << 3;
    pub const PROP_INTERN_FREE_POINTERS: i16 = 1 << 4;
    /// Negative mirror of the no-ownership pointer flag.
    pub const PROP_INTERN_PTR_OWNERSHIP_FORCED: i16 = 1 << 5;
    /// ID-refcount behaviour was set explicitly by the definition.
    pub const PROP_INTERN_PTR_ID_REFCOUNT_FORCED: i16 = 1 << 6;
    /// Set on properties of the RNA definition meta-types themselves.
    pub const PROP_INTERN_RNA_DEFINITION: i16 = 1 << 7;
    /// Default array is owned by the property.
    pub const PROP_INTERN_FREE_DEFAULT_ARRAY: i16 = 1 << 8;
}

/// Minimal stand-ins for the data the callbacks receive. Identity is by
/// the `uid` fields; real DNA layout lives in the DNA conversion.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Id {
    pub uid: u64,
    pub name: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub uid: u64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub uid: u64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Context {
    pub uid: u64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportList {
    pub reports: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdProperty {
    pub name: String,
}

/// An RNA pointer: owner ID, struct type name and an opaque data handle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerRna {
    pub owner_id: Option<u64>,
    pub type_name: &'static str,
    pub data: usize,
}

impl PointerRna {
    pub fn is_null(&self) -> bool {
        self.data == 0 && self.type_name.is_empty()
    }
}

/// Collection iterator state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionPropertyIterator {
    pub parent: PointerRna,
    pub index: usize,
    pub length: usize,
    pub free_ptr: bool,
}

impl CollectionPropertyIterator {
    pub fn valid(&self) -> bool {
        self.index < self.length
    }
    pub fn next(&mut self) {
        self.index += 1;
    }
}

// ---- Callback signatures ----

pub type UpdateFunc = fn(&mut Main, Option<&Scene>, &PointerRna);
pub type ContextPropUpdateFunc = fn(&mut Context, &PointerRna, &PropertyRna);
pub type ContextUpdateFunc = fn(&mut Context, &PointerRna);
/// Returns editable flag bits; the string is the reason when not editable.
pub type EditableFunc = fn(&PointerRna) -> (i32, Option<&'static str>);
pub type ItemEditableFunc = fn(&PointerRna, i32) -> i32;
pub type StructRefineFunc = fn(&PointerRna) -> &'static str;
pub type PropUiNameFunc = fn(&PointerRna, &PropertyRna, bool) -> Option<&'static str>;

pub type PropArrayLengthGetFunc = fn(&PointerRna) -> [i32; RNA_MAX_ARRAY_DIMENSION];
pub type PropBooleanGetFunc = fn(&PointerRna) -> bool;
pub type PropBooleanSetFunc = fn(&PointerRna, bool);
pub type PropBooleanArrayGetFunc = fn(&PointerRna, &mut [bool]);
pub type PropBooleanArraySetFunc = fn(&PointerRna, &[bool]);
pub type PropIntGetFunc = fn(&PointerRna) -> i32;
pub type PropIntSetFunc = fn(&PointerRna, i32);
pub type PropIntArrayGetFunc = fn(&PointerRna, &mut [i32]);
pub type PropIntArraySetFunc = fn(&PointerRna, &[i32]);
/// (min, max, softmin, softmax)
pub type PropIntRangeFunc = fn(&PointerRna) -> (i32, i32, i32, i32);
pub type PropFloatGetFunc = fn(&PointerRna) -> f32;
pub type PropFloatSetFunc = fn(&PointerRna, f32);
pub type PropFloatArrayGetFunc = fn(&PointerRna, &mut [f32]);
pub type PropFloatArraySetFunc = fn(&PointerRna, &[f32]);
pub type PropFloatRangeFunc = fn(&PointerRna) -> (f32, f32, f32, f32);
/// (step, precision)
pub type PropFloatPrecisionFunc = fn(&PointerRna) -> (f32, f32);
pub type PropStringGetFunc = fn(&PointerRna) -> String;
pub type PropStringLengthFunc = fn(&PointerRna) -> i32;
pub type PropStringSetFunc = fn(&PointerRna, &str);
pub type PropEnumGetFunc = fn(&PointerRna) -> i32;
pub type PropEnumSetFunc = fn(&PointerRna, i32);
pub type PropPointerGetFunc = fn(&PointerRna) -> PointerRna;
pub type PropPointerTypeFunc = fn(&PointerRna) -> &'static str;
pub type PropPointerSetFunc = fn(&PointerRna, &PointerRna, &mut ReportList);
pub type PropPointerPollFunc = fn(&PointerRna, &PointerRna) -> bool;
pub type PropCollectionBeginFunc = fn(&mut CollectionPropertyIterator, &PointerRna);
pub type PropCollectionNextFunc = fn(&mut CollectionPropertyIterator);
pub type PropCollectionEndFunc = fn(&mut CollectionPropertyIterator);
pub type PropCollectionGetFunc = fn(&CollectionPropertyIterator) -> PointerRna;
pub type PropCollectionLengthFunc = fn(&PointerRna) -> i32;
pub type PropCollectionLookupIntFunc = fn(&PointerRna, i32) -> Option<PointerRna>;
pub type PropCollectionLookupStringFunc = fn(&PointerRna, &str) -> Option<PointerRna>;
pub type PropCollectionAssignIntFunc = fn(&PointerRna, i32, &PointerRna) -> bool;

/// Extended callbacks also receive the property itself. Upstream these
/// always get a real RNA property, never an ID-property stand-in.
pub type PropBooleanGetFuncEx = fn(&PointerRna, &PropertyRna) -> bool;
pub type PropBooleanSetFuncEx = fn(&PointerRna, &PropertyRna, bool);
pub type PropIntGetFuncEx = fn(&PointerRna, &PropertyRna) -> i32;
pub type PropIntSetFuncEx = fn(&PointerRna, &PropertyRna, i32);
pub type PropFloatGetFuncEx = fn(&PointerRna, &PropertyRna) -> f32;
pub type PropFloatSetFuncEx = fn(&PointerRna, &PropertyRna, f32);
pub type PropStringGetFuncEx = fn(&PointerRna, &PropertyRna) -> String;
pub type PropStringSetFuncEx = fn(&PointerRna, &PropertyRna, &str);
pub type PropEnumGetFuncEx = fn(&PointerRna, &PropertyRna) -> i32;
pub type PropEnumSetFuncEx = fn(&PointerRna, &PropertyRna, i32);

// ---- Property-or-ID-property resolution ----

/// Everything needed to process an RNA property or a custom ID property
/// through one path.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PropertyRnaOrId {
    pub ptr: PointerRna,
    pub has_raw_prop: bool,
    pub has_rna_prop: bool,
    pub has_id_prop: bool,
    pub identifier: String,
    pub is_idprop: bool,
    pub is_rna_storage_idprop: bool,
    pub is_set: bool,
    pub is_array: bool,
    pub array_len: u32,
}

/// Context for diffing a property against its library-override reference.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaPropertyOverrideDiffContext {
    pub has_prop_a: bool,
    pub has_prop_b: bool,
    /// Comparison mode (`eRNACompareMode`); 0 is equality comparison.
    pub mode: i32,
    pub rna_path: String,
    pub liboverride_flags: i32,
    pub comparison: i32,
    pub report_flag: i32,
}

/// Context for applying a library override to a property.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaPropertyOverrideApplyContext {
    pub flag: i32,
    pub do_insert: bool,
    pub ptr_dst: PointerRna,
    pub ptr_src: PointerRna,
    pub ptr_storage: PointerRna,
    pub len_dst: i32,
    pub len_src: i32,
    pub len_storage: i32,
    pub ptr_item_dst: PointerRna,
    pub ptr_item_src: PointerRna,
    pub ptr_item_storage: PointerRna,
}

// ---- Containers, functions, properties, structs ----

/// Property container shared by structs and functions, with lookup by
/// identifier.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContainerRna {
    pub properties: Vec<PropertyRna>,
}

impl ContainerRna {
    pub fn lookup(&self, identifier: &str) -> Option<&PropertyRna> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn add(&mut self, prop: PropertyRna) {
        if self.lookup(&prop.identifier).is_none() {
            self.properties.push(prop);
        }
    }
}

/// An RNA function definition at runtime.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FunctionRna {
    pub cont: ContainerRna,
    pub identifier: String,
    pub flag: i32,
    pub description: Option<&'static str>,
    /// Identifier of the return parameter, if any.
    pub return_param: Option<String>,
}

/// Property kinds (`PropertyType`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PropertyType {
    #[default]
    Boolean,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
}

/// Update callback flavour stored on a property.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum UpdateCallback {
    #[default]
    None,
    Update(UpdateFunc),
    Context(ContextUpdateFunc),
    ContextProperty(ContextPropUpdateFunc),
}

/// Base RNA property definition.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PropertyRna {
    pub magic: i32,
    pub identifier: String,
    pub flag: i32,
    pub flag_override: i32,
    pub flag_parameter: i32,
    pub flag_internal: i16,
    pub tags: i16,
    pub path_template_type: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
    pub icon: i32,
    pub translation_context: Option<&'static str>,
    pub prop_type: PropertyType,
    pub subtype: i32,
    pub array_dimension: u32,
    pub array_length: [u32; RNA_MAX_ARRAY_DIMENSION],
    pub tot_array_length: u32,
    pub update: UpdateCallback,
    pub noteflag: i32,
    pub raw_offset: i32,
    pub raw_type: i32,
    /// Owning struct identifier.
    pub owner_struct: String,
}

impl PropertyRna {
    pub fn new(identifier: &str, prop_type: PropertyType) -> Self {
        Self {
            identifier: identifier.to_string(),
            prop_type,
            ..Self::default()
        }
    }
    pub fn is_array(&self) -> bool {
        self.tot_array_length > 0
    }
    pub fn has_internal_flag(&self, flag: i16) -> bool {
        self.flag_internal & flag != 0
    }
}

macro_rules! typed_property {
    ($name:ident, $extra:ty, $field:ident) => {
        #[derive(Debug, Clone, Default, PartialEq)]
        pub struct $name {
            pub base: PropertyRna,
            pub $field: $extra,
        }
    };
}

/// Boolean property accessors and default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoolAccessors {
    pub get: Option<PropBooleanGetFunc>,
    pub set: Option<PropBooleanSetFunc>,
    pub get_array: Option<PropBooleanArrayGetFunc>,
    pub set_array: Option<PropBooleanArraySetFunc>,
    pub default_value: bool,
    pub default_array: Option<Vec<bool>>,
}
typed_property!(BoolPropertyRna, BoolAccessors, accessors);

/// Integer property accessors, range and default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntAccessors {
    pub get: Option<PropIntGetFunc>,
    pub set: Option<PropIntSetFunc>,
    pub get_array: Option<PropIntArrayGetFunc>,
    pub set_array: Option<PropIntArraySetFunc>,
    pub range: Option<PropIntRangeFunc>,
    pub ui_scale_type: i32,
    pub softmin: i32,
    pub softmax: i32,
    pub hardmin: i32,
    pub hardmax: i32,
    pub step: i32,
    pub default_value: i32,
    pub default_array: Option<Vec<i32>>,
}

impl IntAccessors {
    pub fn clamp(&self, value: i32) -> i32 {
        value.clamp(self.hardmin, self.hardmax)
    }
}
typed_property!(IntPropertyRna, IntAccessors, accessors);

/// Float property accessors, range and default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FloatAccessors {
    pub get: Option<PropFloatGetFunc>,
    pub set: Option<PropFloatSetFunc>,
    pub get_array: Option<PropFloatArrayGetFunc>,
    pub set_array: Option<PropFloatArraySetFunc>,
    pub range: Option<PropFloatRangeFunc>,
    pub precision_fn: Option<PropFloatPrecisionFunc>,
    pub ui_scale_type: i32,
    pub softmin: f32,
    pub softmax: f32,
    pub hardmin: f32,
    pub hardmax: f32,
    pub step: f32,
    pub precision: i32,
    pub default_value: f32,
    pub default_array: Option<Vec<f32>>,
}

impl FloatAccessors {
    pub fn clamp(&self, value: f32) -> f32 {
        value.clamp(self.hardmin, self.hardmax)
    }
}
typed_property!(FloatPropertyRna, FloatAccessors, accessors);

/// String property accessors and default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StringAccessors {
    pub get: Option<PropStringGetFunc>,
    pub length: Option<PropStringLengthFunc>,
    pub set: Option<PropStringSetFunc>,
    pub search_flag: i32,
    pub maxlength: i32,
    pub default_value: Option<&'static str>,
}
typed_property!(StringPropertyRna, StringAccessors, accessors);

/// Enum property accessors, items and default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnumAccessors {
    pub get: Option<PropEnumGetFunc>,
    pub set: Option<PropEnumSetFunc>,
    pub items: Vec<EnumItem>,
    pub default_value: i32,
    pub native_enum_type: Option<&'static str>,
}

impl EnumAccessors {
    pub fn item_by_identifier(&self, identifier: &str) -> Option<&EnumItem> {
        self.items.iter().find(|i| i.identifier == identifier)
    }
    pub fn item_by_value(&self, value: i32) -> Option<&EnumItem> {
        self.items.iter().find(|i| i.value == Some(value))
    }
}
typed_property!(EnumPropertyRna, EnumAccessors, accessors);

/// Pointer property accessors and target type.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerAccessors {
    pub get: Option<PropPointerGetFunc>,
    pub set: Option<PropPointerSetFunc>,
    pub type_fn: Option<PropPointerTypeFunc>,
    pub poll: Option<PropPointerPollFunc>,
    pub id_default_session_uid: u32,
    pub pointer_type: String,
}
typed_property!(PointerPropertyRna, PointerAccessors, accessors);

/// Collection property iterator callbacks and item type.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionAccessors {
    pub begin: Option<PropCollectionBeginFunc>,
    pub next: Option<PropCollectionNextFunc>,
    pub end: Option<PropCollectionEndFunc>,
    pub get: Option<PropCollectionGetFunc>,
    pub length: Option<PropCollectionLengthFunc>,
    pub lookup_int: Option<PropCollectionLookupIntFunc>,
    pub lookup_string: Option<PropCollectionLookupStringFunc>,
    pub assign_int: Option<PropCollectionAssignIntFunc>,
    pub item_type: String,
}
typed_property!(CollectionPropertyRna, CollectionAccessors, accessors);

/// An RNA struct definition at runtime.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StructRna {
    pub cont: ContainerRna,
    pub identifier: String,
    pub flag: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
    pub translation_context: Option<&'static str>,
    pub icon: i32,
    /// Identifier of the name property, if the struct has one.
    pub name_property: Option<String>,
    /// Identifier of the iterator property, if any.
    pub iterator_property: Option<String>,
    /// Base struct identifier.
    pub base: Option<String>,
    /// Nested struct identifier.
    pub nested: Option<String>,
    pub refine: Option<StructRefineFunc>,
    pub functions: Vec<FunctionRna>,
}

impl StructRna {
    pub fn property(&self, identifier: &str) -> Option<&PropertyRna> {
        self.cont.lookup(identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&FunctionRna> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

/// The whole RNA registry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlenderRna {
    pub structs: Vec<StructRna>,
    pub runtime: bool,
}

impl BlenderRna {
    pub fn register(&mut self, srna: StructRna) {
        if self.lookup(&srna.identifier).is_none() {
            self.structs.push(srna);
        }
    }
    pub fn lookup(&self, identifier: &str) -> Option<&StructRna> {
        self.structs.iter().find(|s| s.identifier == identifier)
    }
    /// Whether `derived` is `base` or inherits from it, following the
    /// registered base chain.
    pub fn is_subtype(&self, derived: &str, base: &str) -> bool {
        let mut current = Some(derived);
        while let Some(name) = current {
            if name == base {
                return true;
            }
            current = self.lookup(name).and_then(|s| s.base.as_deref());
        }
        false
    }
}

// ---- DNA type compatibility helpers ----

pub fn is_dnatype_float_compat(dnatype: &str) -> bool {
    matches!(dnatype, "float" | "double")
}

pub fn is_dnatype_int_compat(dnatype: &str) -> bool {
    matches!(dnatype, "int" | "short" | "char" | "uchar" | "ushort" | "int8_t")
}

pub fn is_dnatype_boolean_compat(dnatype: &str) -> bool {
    is_dnatype_int_compat(dnatype) || matches!(dnatype, "int64_t" | "uint64_t")
}

pub fn is_dnatype_boolean_bitshift_fullrange_compat(dnatype: &str) -> bool {
    matches!(
        dnatype,
        "char" | "uchar" | "ushort" | "uint" | "uint8_t" | "uint16_t" | "uint32_t"
    )
}

#[cfg(test)]
mod tests {
    use super::property_flag_intern::*;
    use super::*;

    #[test]
    fn internal_flags_are_distinct_bits() {
        let flags = [
            PROP_INTERN_BUILTIN,
            PROP_INTERN_RUNTIME,
            PROP_INTERN_RAW_ACCESS,
            PROP_INTERN_RAW_ARRAY,
            PROP_INTERN_FREE_POINTERS,
            PROP_INTERN_PTR_OWNERSHIP_FORCED,
            PROP_INTERN_PTR_ID_REFCOUNT_FORCED,
            PROP_INTERN_RNA_DEFINITION,
            PROP_INTERN_FREE_DEFAULT_ARRAY,
        ];
        let combined: i16 = flags.iter().fold(0, |acc, f| acc | f);
        assert_eq!(combined.count_ones(), flags.len() as u32);
        let mut prop = PropertyRna::new("name", PropertyType::String);
        prop.flag_internal = PROP_INTERN_BUILTIN;
        assert!(prop.has_internal_flag(PROP_INTERN_BUILTIN));
        assert!(!prop.has_internal_flag(PROP_INTERN_RUNTIME));
    }

    #[test]
    fn registry_lookup_and_subtype() {
        let mut brna = BlenderRna { structs: Vec::new(), runtime: true };
        let mut light = StructRna { identifier: "Light".into(), ..Default::default() };
        light.cont.add(PropertyRna::new("energy", PropertyType::Float));
        brna.register(light);
        brna.register(StructRna {
            identifier: "PointLight".into(),
            base: Some("Light".into()),
            ..Default::default()
        });
        assert!(brna.lookup("Light").unwrap().property("energy").is_some());
        assert!(brna.is_subtype("PointLight", "Light"));
        assert!(!brna.is_subtype("Light", "PointLight"));
        assert!(!brna.is_subtype("Missing", "Light"));
    }

    #[test]
    fn dna_type_compatibility() {
        assert!(is_dnatype_float_compat("double"));
        assert!(!is_dnatype_float_compat("int"));
        assert!(is_dnatype_int_compat("ushort"));
        assert!(is_dnatype_boolean_compat("uint64_t"));
        assert!(is_dnatype_boolean_bitshift_fullrange_compat("uint32_t"));
        assert!(!is_dnatype_boolean_bitshift_fullrange_compat("int"));
    }

    #[test]
    fn typed_accessors_clamp_and_resolve() {
        let ints = IntAccessors { hardmin: 0, hardmax: 10, ..Default::default() };
        assert_eq!(ints.clamp(42), 10);
        let floats = FloatAccessors { hardmin: -1.0, hardmax: 1.0, ..Default::default() };
        assert_eq!(floats.clamp(-2.0), -1.0);
        let mut iter = CollectionPropertyIterator { length: 2, ..Default::default() };
        assert!(iter.valid());
        iter.next();
        iter.next();
        assert!(!iter.valid());
        assert!(PointerRna::default().is_null());
    }
}
