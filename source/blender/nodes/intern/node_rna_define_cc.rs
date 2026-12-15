//! Rust port of `source/blender/nodes/intern/node_rna_define.cc`: RNA property builders for node enum/bool properties.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_rna_define.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: RNA runtime represented by property-definition records; update callbacks named, not invoked";

/// `EnumPropertyItem` stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: Option<&'static str>,
    pub name: &'static str,
    pub description: &'static str,
}
impl EnumPropertyItem {
    pub const fn new(value: i32, identifier: &'static str, name: &'static str) -> Self {
        Self { value, identifier: Some(identifier), name, description: "" }
    }
    pub const fn separator() -> Self { Self { value: 0, identifier: None, name: "", description: "" } }
    pub fn is_separator(&self) -> bool { self.identifier.is_none() }
}
/// Keep only items passing `filter`, preserving order (`enum_items_filter`).
pub fn enum_items_filter<F: Fn(&EnumPropertyItem) -> bool>(items: &[EnumPropertyItem], filter: F) -> Vec<EnumPropertyItem> {
    items.iter().filter(|i| filter(i)).cloned().collect()
}

/// Update-notification flags (names mirror the RNA update tags).
pub mod update {
    pub const NC_NODE: u32 = 1 << 0;
    pub const NA_EDITED: u32 = 1 << 1;
}
/// A built RNA property definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyDefinition {
    pub struct_name: String,
    pub identifier: String,
    pub label: String,
    pub description: String,
    pub kind: PropertyKind,
    pub animatable: bool,
    pub update_flags: u32,
    pub update_callbacks: Vec<&'static str>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Enum { items: Vec<EnumPropertyItem>, default_value: Option<i32>, has_item_func: bool },
    Bool { default_value: Option<bool> },
}

/// `RNA_def_node_enum`: animatable enums update via `rna_Node_update`, others are
/// non-animatable and update via `rna_Node_socket_update`; both tag NC_NODE|NA_EDITED.
pub fn rna_def_node_enum(struct_name: &str, identifier: &str, ui_name: &str, ui_description: &str,
    static_items: &[EnumPropertyItem], default_value: Option<i32>, has_item_func: bool,
    allow_animation: bool) -> PropertyDefinition {
    let (animatable, callback) = if allow_animation { (true, "rna_Node_update") }
                                 else { (false, "rna_Node_socket_update") };
    PropertyDefinition {
        struct_name: struct_name.into(), identifier: identifier.into(),
        label: ui_name.into(), description: ui_description.into(),
        kind: PropertyKind::Enum { items: static_items.to_vec(), default_value, has_item_func },
        animatable, update_flags: update::NC_NODE | update::NA_EDITED,
        update_callbacks: vec![callback],
    }
}
/// `RNA_def_node_boolean`: always socket-update; animatable only if allowed.
pub fn rna_def_node_boolean(struct_name: &str, identifier: &str, ui_name: &str, ui_description: &str,
    default_value: Option<bool>, allow_animation: bool) -> PropertyDefinition {
    PropertyDefinition {
        struct_name: struct_name.into(), identifier: identifier.into(),
        label: ui_name.into(), description: ui_description.into(),
        kind: PropertyKind::Bool { default_value },
        animatable: allow_animation,
        update_flags: update::NC_NODE | update::NA_EDITED,
        update_callbacks: vec!["rna_Node_socket_update"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filter_and_builders() {
        let items = vec![EnumPropertyItem::new(0,"A","A"), EnumPropertyItem::separator(),
                         EnumPropertyItem::new(1,"B","B")];
        assert_eq!(enum_items_filter(&items, |i| !i.is_separator()).len(), 2);
        let e = rna_def_node_enum("Node", "mode", "Mode", "", &items, Some(1), false, false);
        assert!(!e.animatable); assert_eq!(e.update_callbacks, vec!["rna_Node_socket_update"]);
        let e2 = rna_def_node_enum("Node", "mode", "Mode", "", &items, None, true, true);
        assert!(e2.animatable); assert_eq!(e2.update_callbacks, vec!["rna_Node_update"]);
        let b = rna_def_node_boolean("Node", "flag", "Flag", "", Some(true), true);
        assert!(b.animatable);
        assert_eq!(b.update_flags, update::NC_NODE | update::NA_EDITED);
    }
}
