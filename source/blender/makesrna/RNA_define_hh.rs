//! Definition-time RNA surface: creating/freeing the type registry,
//! definition-mode switches, dynamic enum helpers, identifier rules and
//! shared default values. Global upstream state is an explicit
//! `DefineState` value here so behaviour stays testable.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_define.hh";
pub const ORIGINAL_LINES: usize = 118;
pub const STATUS: &str = "written-partial: SDNA verification against parsed DNA headers and Python shutdown (RNA_bpy_exit) need the real DNA/Python runtime; registry and identifier logic are implemented locally";

pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;
pub const RNA_DYN_DESCR_MAX: usize = 1024;

pub const RNA_DEFAULT_AXIS_ANGLE: [f32; 4] = [0.0, 0.0, 1.0, 0.0];
pub const RNA_DEFAULT_QUATERNION: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
pub const RNA_DEFAULT_SCALE_3D: [f32; 3] = [1.0, 1.0, 1.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyType { Boolean = 0, Int = 1, Float = 2, String = 3, Enum = 4, Pointer = 5, Collection = 6 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}
impl EnumPropertyItem {
    pub const fn separator() -> Self {
        Self { value: 0, identifier: "", icon: 0, name: None, description: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropertyDef {
    pub identifier: String,
    pub type_name: String,
    pub owned_strings: Vec<String>,
    pub py_data: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionDef {
    pub identifier: String,
    pub parameters: Vec<PropertyDef>,
    pub owned_strings: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtensionDef { pub data: Option<String>, pub srna: Option<String> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StructDef {
    pub identifier: String,
    pub base: Option<String>,
    pub properties: Vec<PropertyDef>,
    pub functions: Vec<FunctionDef>,
    pub extension: Option<ExtensionDef>,
    pub owned_strings: Vec<String>,
    pub runtime: bool,
}

/// Registry of defined structs (upstream `BlenderRNA`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlenderRna {
    pub structs: Vec<StructDef>,
    pub runtime: bool,
    pub initialized: bool,
}
impl BlenderRna {
    pub fn find_struct(&self, identifier: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.identifier == identifier)
    }
    pub fn find_struct_mut(&mut self, identifier: &str) -> Option<&mut StructDef> {
        self.structs.iter_mut().find(|s| s.identifier == identifier)
    }
    pub fn add_struct(&mut self, srna: StructDef) -> bool {
        if self.find_struct(&srna.identifier).is_some() { return false; }
        self.structs.push(srna);
        true
    }
}

/// Switches that affect definitions made while they are set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefineState {
    pub verify_sdna: bool,
    pub animate_sdna: bool,
    pub lib_overridable: bool,
    pub fallback_update_noteflag: i32,
    pub fallback_update_func: Option<String>,
    pub error: bool,
}
impl Default for DefineState {
    fn default() -> Self {
        Self { verify_sdna: true, animate_sdna: true, lib_overridable: false,
               fallback_update_noteflag: 0, fallback_update_func: None, error: false }
    }
}
impl DefineState {
    pub fn set_verify_sdna(&mut self, verify: bool) { self.verify_sdna = verify; }
    pub fn set_animate_sdna(&mut self, animate: bool) { self.animate_sdna = animate; }
    pub fn set_lib_overridable(&mut self, make_overridable: bool) { self.lib_overridable = make_overridable; }
    pub fn set_fallback_property_update(&mut self, noteflag: i32, updatefunc: Option<&str>) {
        self.fallback_update_noteflag = noteflag;
        self.fallback_update_func = updatefunc.map(str::to_string);
    }
    /// Properties defined now are lib-overridable by default, except pointers.
    pub fn default_overridable(&self, prop_type: PropertyType) -> bool {
        self.lib_overridable && prop_type != PropertyType::Pointer
    }
}

pub fn rna_create() -> BlenderRna { BlenderRna { runtime: false, ..Default::default() } }
pub fn rna_create_runtime() -> BlenderRna { BlenderRna { runtime: true, ..Default::default() } }
/// Frees definition-only data; the registry shell remains usable upstream
/// until `rna_free`, modelled by clearing owned strings/extensions.
pub fn rna_define_free(brna: &mut BlenderRna) {
    for srna in &mut brna.structs {
        rna_def_struct_free_pointers(srna);
        srna.extension = None;
    }
}
pub fn rna_free(brna: &mut BlenderRna) { *brna = BlenderRna::default(); }
pub fn rna_init(brna: &mut BlenderRna) { brna.initialized = true; }
pub fn rna_exit(brna: &mut BlenderRna) { brna.initialized = false; rna_free(brna); }

pub fn rna_struct_free_extension(srna: &mut StructDef) { srna.extension = None; }
pub fn rna_struct_free(brna: &mut BlenderRna, identifier: &str) -> bool {
    let before = brna.structs.len();
    brna.structs.retain(|s| s.identifier != identifier);
    brna.structs.len() != before
}

/// Append a menu separator row.
pub fn rna_enum_item_add_separator(items: &mut Vec<EnumPropertyItem>) {
    items.push(EnumPropertyItem::separator());
}
/// Append the first source item carrying `value`, if any.
pub fn rna_enum_items_add_value(items: &mut Vec<EnumPropertyItem>, src: &[EnumPropertyItem], value: i32) {
    if let Some(item) = src.iter().find(|i| i.value == value && !i.identifier.is_empty()) {
        items.push(*item);
    }
}

pub fn rna_def_struct_duplicate_pointers(srna: &mut StructDef) {
    // Owned copies already are duplicates in this model; record ownership.
    if srna.owned_strings.is_empty() { srna.owned_strings.push(srna.identifier.clone()); }
}
pub fn rna_def_struct_free_pointers(srna: &mut StructDef) {
    srna.owned_strings.clear();
    for prop in &mut srna.properties { rna_def_property_free_pointers(prop); }
    for func in &mut srna.functions { rna_def_func_free_pointers(func); }
}
pub fn rna_def_func_duplicate_pointers(func: &mut FunctionDef) {
    if func.owned_strings.is_empty() { func.owned_strings.push(func.identifier.clone()); }
}
pub fn rna_def_func_free_pointers(func: &mut FunctionDef) {
    func.owned_strings.clear();
    for parm in &mut func.parameters { rna_def_property_free_pointers(parm); }
}
pub fn rna_def_property_duplicate_pointers(prop: &mut PropertyDef) {
    if prop.owned_strings.is_empty() { prop.owned_strings.push(prop.identifier.clone()); }
}
pub fn rna_def_property_free_pointers(prop: &mut PropertyDef) {
    prop.owned_strings.clear();
    prop.py_data = None;
}
/// Remove a property by identifier from a struct or function container.
/// Returns 1 when something was removed, 0 otherwise (upstream int result).
pub fn rna_def_property_free_identifier(properties: &mut Vec<PropertyDef>, identifier: &str) -> i32 {
    let before = properties.len();
    properties.retain(|p| p.identifier != identifier);
    i32::from(properties.len() != before)
}
/// Deferred variant: prepare returns a handle describing the pending removal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeferredFreeHandle { pub identifier: String, pub found: bool }
pub fn rna_def_property_free_identifier_deferred_prepare(
    properties: &[PropertyDef], identifier: &str,
) -> DeferredFreeHandle {
    DeferredFreeHandle {
        identifier: identifier.to_string(),
        found: properties.iter().any(|p| p.identifier == identifier),
    }
}
pub fn rna_def_property_free_identifier_deferred_finish(
    properties: &mut Vec<PropertyDef>, handle: DeferredFreeHandle,
) -> i32 {
    if handle.found { rna_def_property_free_identifier(properties, &handle.identifier) } else { 0 }
}

pub fn rna_property_typename(prop_type: PropertyType) -> &'static str {
    match prop_type {
        PropertyType::Boolean => "Boolean",
        PropertyType::Int => "Int",
        PropertyType::Float => "Float",
        PropertyType::String => "String",
        PropertyType::Enum => "Enum",
        PropertyType::Pointer => "Pointer",
        PropertyType::Collection => "Collection",
    }
}

const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
    "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
const PYTHON_KEYWORDS_PROPERTIES: &[&str] = &["keys", "values", "items", "get"];

/// Identifier rules: letter/underscore first, alphanumerics/underscores,
/// properties lowercase-only (definition build), no Python keywords.
/// `check_property_case` mirrors the non-runtime build check.
pub fn rna_validate_identifier(identifier: &str, is_property: bool, check_property_case: bool) -> Result<(), &'static str> {
    let mut chars = identifier.chars();
    match chars.next() {
        None => return Err("first character failed isalpha() check"),
        Some(c) if !(c.is_ascii_alphabetic() || c == '_') => {
            return Err("first character failed isalpha() check");
        }
        _ => {}
    }
    for c in identifier.chars() {
        if is_property && check_property_case && c.is_ascii_uppercase() {
            return Err("property names must contain lower case characters only");
        }
        if c == '_' { continue; }
        if c == ' ' { return Err("spaces are not okay in identifier names"); }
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

/// Rewrite an identifier in place until it validates (keyword: last char
/// becomes underscore, keeping it readable).
pub fn rna_identifier_sanitize(identifier: &mut String, is_property: bool, check_property_case: bool) {
    if identifier.is_empty() { return; }
    let mut out: Vec<char> = identifier.chars().collect();
    if !(out[0].is_ascii_alphabetic() || out[0] == '_') { out[0] = '_'; }
    for c in out.iter_mut() {
        if is_property && check_property_case && c.is_ascii_uppercase() {
            *c = c.to_ascii_lowercase();
        }
        if *c == '_' { continue; }
        if *c == ' ' || !c.is_ascii_alphanumeric() { *c = '_'; }
    }
    *identifier = out.into_iter().collect();
    let reserved = PYTHON_KEYWORDS.contains(&identifier.as_str())
        || (is_property && PYTHON_KEYWORDS_PROPERTIES.contains(&identifier.as_str()));
    if reserved {
        identifier.pop();
        identifier.push('_');
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrayPropertyShape { pub lengths: Vec<i32> }
impl ArrayPropertyShape {
    pub fn total_length(&self) -> i32 { self.lengths.iter().product() }
}
/// Change the length of a one-dimensional array property.
pub fn rna_def_property_array_length_set(shape: &mut ArrayPropertyShape, length: i32) {
    if shape.lengths.len() == 1 { shape.lengths[0] = length; }
    else if shape.lengths.is_empty() { shape.lengths.push(length); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifier_rules() {
        assert!(rna_validate_identifier("location", true, true).is_ok());
        assert!(rna_validate_identifier("Location", true, true).is_err());
        assert!(rna_validate_identifier("Location", false, true).is_ok());
        assert!(rna_validate_identifier("class", false, true).is_err());
        assert!(rna_validate_identifier("keys", true, true).is_err());
        assert!(rna_validate_identifier("9lives", false, true).is_err());
        let mut s = "My Prop!".to_string();
        rna_identifier_sanitize(&mut s, true, true);
        assert_eq!(s, "my_prop_");
        let mut kw = "class".to_string();
        rna_identifier_sanitize(&mut kw, false, true);
        assert_eq!(kw, "clas_");
    }
    #[test]
    fn registry_and_enum_helpers() {
        let mut brna = rna_create_runtime();
        assert!(brna.runtime);
        assert!(brna.add_struct(StructDef { identifier: "Object".into(), ..Default::default() }));
        assert!(!brna.add_struct(StructDef { identifier: "Object".into(), ..Default::default() }));
        let src = [EnumPropertyItem { value: 2, identifier: "B", icon: 0, name: Some("B"), description: None }];
        let mut items = Vec::new();
        rna_enum_items_add_value(&mut items, &src, 2);
        rna_enum_item_add_separator(&mut items);
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].identifier, "");
        assert!(rna_struct_free(&mut brna, "Object"));
    }
    #[test]
    fn defaults_and_state() {
        assert_eq!(RNA_DEFAULT_QUATERNION, [1.0, 0.0, 0.0, 0.0]);
        let mut state = DefineState::default();
        state.set_lib_overridable(true);
        assert!(state.default_overridable(PropertyType::Float));
        assert!(!state.default_overridable(PropertyType::Pointer));
        assert_eq!(rna_property_typename(PropertyType::Collection), "Collection");
    }
}
