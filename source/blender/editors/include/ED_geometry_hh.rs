//! Geometry nodes editor helpers: attribute RNA properties and node-group operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_geometry.hh";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: attribute-type mapping over stand-ins; RNA registration and node evaluation recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ReportList"),
    ("struct", "PointerRNA"),
    ("struct", "PropertyRNA"),
    ("class", "AttributeOwner"),
    ("class", "AttrDomain"),
    ("class", "AttrType"),
    ("class", "MutableAttributeAccessor"),
    ("class", "NodesEvalLog"),
    ("class", "StructBuilder"),
    ("struct", "GeoOperatorLog"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "rna_property_name_for_type", signature: "StringRefNull rna_property_name_for_type(bke::AttrType type)", category: "editor" },
    FunctionSpec { name: "rna_property_for_type", signature: "PropertyRNA * rna_property_for_type(PointerRNA &ptr, const bke::AttrType type)", category: "editor" },
    FunctionSpec { name: "register_rna_properties_for_attribute_types", signature: "void register_rna_properties_for_attribute_types(rna::StructBuilder srna)", category: "editor" },
    FunctionSpec { name: "rna_property_for_attribute_type_retrieve_value", signature: "GPointer rna_property_for_attribute_type_retrieve_value(PointerRNA &ptr, const bke::AttrType type, void *buffer)", category: "editor" },
    FunctionSpec { name: "rna_property_for_attribute_type_set_value", signature: "void rna_property_for_attribute_type_set_value(PointerRNA &ptr, PropertyRNA &prop, GPointer value)", category: "editor" },
    FunctionSpec { name: "attribute_set_poll", signature: "bool attribute_set_poll(bContext &C, const ID &object_data)", category: "poll" },
    FunctionSpec { name: "operatortypes_geometry", signature: "void operatortypes_geometry()", category: "operator-registration" },
    FunctionSpec { name: "register_node_group_operators", signature: "void register_node_group_operators(const bContext &C)", category: "editor" },
    FunctionSpec { name: "ui_template_node_operator_registration_errors", signature: "void ui_template_node_operator_registration_errors(ui::Layout &layout, StringRefNull idname_py)", category: "editor" },
    FunctionSpec { name: "convert_attribute", signature: "bool convert_attribute(AttributeOwner &owner, bke::MutableAttributeAccessor attributes, StringRef name, bke::AttrDomain dst_domain, bke::AttrType dst_type, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "node_group_operator_static_eval_log", signature: "const GeoOperatorLog & node_group_operator_static_eval_log()", category: "editor" },
    FunctionSpec { name: "node_group_operator_static_eval_log_free", signature: "void node_group_operator_static_eval_log_free()", category: "editor" },
    FunctionSpec { name: "node_group_operator_assets_menu", signature: "MenuType node_group_operator_assets_menu()", category: "menu" },
    FunctionSpec { name: "node_group_operator_assets_menu_unassigned", signature: "MenuType node_group_operator_assets_menu_unassigned()", category: "menu" },
    FunctionSpec { name: "ui_template_node_operator_asset_menu_items", signature: "void ui_template_node_operator_asset_menu_items(ui::Layout &layout, const bContext &C, StringRef path)", category: "menu" },
    FunctionSpec { name: "ui_template_node_operator_asset_root_items", signature: "void ui_template_node_operator_asset_root_items(ui::Layout &layout, const bContext &C)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Bool, Int8, Int32, Float, Float2, Float3, FloatColor, ByteColor, String }
impl AttrType {
    pub fn rna_property_name(self) -> &'static str {
        match self { AttrType::Bool => "bool_value", AttrType::Int8 | AttrType::Int32 => "int_value",
            AttrType::Float => "float_value", AttrType::Float2 => "float2_value",
            AttrType::Float3 => "vector_value", AttrType::FloatColor => "color_value",
            AttrType::ByteColor => "byte_color_value", AttrType::String => "string_value" }
    }
    pub fn component_count(self) -> usize {
        match self { AttrType::Float2 => 2, AttrType::Float3 => 3,
            AttrType::FloatColor | AttrType::ByteColor => 4, _ => 1 }
    }
    pub fn is_numeric(self) -> bool { !matches!(self, AttrType::String | AttrType::Bool) }
}
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue { Bool(bool), Int(i32), Float(f32), Vec(Vec<f32>), Text(String) }
pub fn convert_attribute(value: &AttrValue, to: AttrType) -> Option<AttrValue> {
    Some(match (value, to) {
        (AttrValue::Bool(b), AttrType::Float) => AttrValue::Float(if *b { 1.0 } else { 0.0 }),
        (AttrValue::Int(i), AttrType::Float) => AttrValue::Float(*i as f32),
        (AttrValue::Float(f), AttrType::Int32) => AttrValue::Int(*f as i32),
        (AttrValue::Float(f), AttrType::Bool) => AttrValue::Bool(*f != 0.0),
        (AttrValue::Float(f), AttrType::Float3) => AttrValue::Vec(vec![*f, *f, *f]),
        (AttrValue::Vec(v), AttrType::Float) => AttrValue::Float(v.first().copied().unwrap_or(0.0)),
        (AttrValue::Vec(v), _) if to.component_count() > 1 => {
            let mut out = v.clone(); out.resize(to.component_count(), 0.0);
            AttrValue::Vec(out)
        }
        (AttrValue::Text(s), AttrType::String) => AttrValue::Text(s.clone()),
        _ => return None,
    })
}
#[derive(Clone, Debug, Default)]
pub struct NodeGroupOperatorLog { pub errors: Vec<String>, pub warnings: Vec<String> }
impl NodeGroupOperatorLog {
    pub fn registration_errors(&self) -> &[String] { &self.errors }
    pub fn can_register(&self) -> bool { self.errors.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("rna_property_name_for_type").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
