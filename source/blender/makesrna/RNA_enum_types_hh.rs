//! Dynamic enum item providers: ID-list enums (actions, collections,
//! images, scenes, clips, masks), node tree/socket type mapping,
//! transform orientations, attribute domains and 64-bit ID filters.
//! Library data is supplied as local named-ID lists.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_enum_types.hh";
pub const ORIGINAL_LINES: usize = 135;
pub const STATUS: &str = "written-partial: live Main/context lookups, node type registry and attribute-owner introspection need the runtime; item construction and mapping logic over supplied data are implemented";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}

/// Owned item for dynamically built tables (names come from library data).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedEnumItem {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedId {
    pub name: String,
    pub is_local: bool,
    pub is_linked: bool,
    pub has_sequencer: bool,
}
impl NamedId {
    pub fn local(name: &str) -> Self {
        Self { name: name.to_string(), is_local: true, is_linked: false, has_sequencer: false }
    }
    pub fn linked(name: &str) -> Self {
        Self { name: name.to_string(), is_local: false, is_linked: true, has_sequencer: false }
    }
}

/// Build enum items from an ID list; value is the list position, matching
/// the upstream convention for library-data enums.
pub fn id_list_items(ids: &[NamedId], local_only: bool) -> Vec<OwnedEnumItem> {
    ids.iter()
        .enumerate()
        .filter(|(_, id)| !local_only || id.is_local)
        .map(|(index, id)| OwnedEnumItem {
            value: index as i32,
            identifier: id.name.clone(),
            icon: 0,
            name: id.name.clone(),
            description: String::new(),
        })
        .collect()
}

pub fn rna_action_itemf(actions: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(actions, false) }
pub fn rna_collection_itemf(collections: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(collections, false) }
pub fn rna_collection_local_itemf(collections: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(collections, true) }
pub fn rna_image_itemf(images: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(images, false) }
pub fn rna_image_local_itemf(images: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(images, true) }
pub fn rna_scene_itemf(scenes: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(scenes, false) }
pub fn rna_scene_local_itemf(scenes: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(scenes, true) }
/// Scenes usable as sequencer strips exclude scenes that own a sequencer.
pub fn rna_scene_without_sequencer_scene_itemf(scenes: &[NamedId]) -> Vec<OwnedEnumItem> {
    let filtered: Vec<NamedId> = scenes.iter().filter(|s| !s.has_sequencer).cloned().collect();
    // Values stay positions in the original list upstream; recompute here.
    scenes
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.has_sequencer)
        .map(|(index, s)| OwnedEnumItem {
            value: index as i32,
            identifier: s.name.clone(),
            icon: 0,
            name: s.name.clone(),
            description: String::new(),
        })
        .collect::<Vec<_>>()
        .into_iter()
        .take(filtered.len())
        .collect()
}
pub fn rna_movieclip_itemf(clips: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(clips, false) }
pub fn rna_movieclip_local_itemf(clips: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(clips, true) }
pub fn rna_mask_itemf(masks: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(masks, false) }
pub fn rna_mask_local_itemf(masks: &[NamedId]) -> Vec<OwnedEnumItem> { id_list_items(masks, true) }

/// 64-bit ID filter item; flags exceed what a plain enum value can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdFilterEnumPropertyItem {
    pub flag: u64,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}
/// Filter flags are single bits; combinations select several ID types.
pub fn id_filter_matches(item: &IdFilterEnumPropertyItem, filter: u64) -> bool {
    filter & item.flag != 0
}
pub fn id_filter_selected<'a>(items: &'a [IdFilterEnumPropertyItem], filter: u64) -> Vec<&'a IdFilterEnumPropertyItem> {
    items.iter().filter(|item| id_filter_matches(item, filter)).collect()
}

/// Node type registry entry supplied by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTypeEntry {
    pub idname: String,
    pub ui_name: String,
    pub enum_value: i32,
}
pub fn rna_node_tree_idname_to_enum(types: &[NodeTypeEntry], idname: &str) -> i32 {
    types.iter().find(|t| t.idname == idname).map(|t| t.enum_value).unwrap_or(-1)
}
pub fn rna_node_tree_type_from_enum<'a>(types: &'a [NodeTypeEntry], value: i32) -> Option<&'a NodeTypeEntry> {
    types.iter().find(|t| t.enum_value == value)
}
pub fn rna_node_socket_idname_to_enum(types: &[NodeTypeEntry], idname: &str) -> i32 {
    rna_node_tree_idname_to_enum(types, idname)
}
pub fn rna_node_socket_type_from_enum<'a>(types: &'a [NodeTypeEntry], value: i32) -> Option<&'a NodeTypeEntry> {
    rna_node_tree_type_from_enum(types, value)
}
/// Items for polled node types, preserving registry order.
pub fn node_type_items(types: &[NodeTypeEntry], poll: impl Fn(&NodeTypeEntry) -> bool) -> Vec<OwnedEnumItem> {
    types
        .iter()
        .filter(|t| poll(t))
        .map(|t| OwnedEnumItem {
            value: t.enum_value,
            identifier: t.idname.clone(),
            icon: 0,
            name: t.ui_name.clone(),
            description: String::new(),
        })
        .collect()
}

/// Runtime-defined node enum definition (identifier/name/description rows).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeNodeEnumItems {
    pub items: Vec<(String, String, String)>,
}
pub fn rna_node_enum_definition_itemf(definition: &RuntimeNodeEnumItems) -> Vec<OwnedEnumItem> {
    definition
        .items
        .iter()
        .enumerate()
        .map(|(index, (identifier, name, description))| OwnedEnumItem {
            value: index as i32,
            identifier: identifier.clone(),
            icon: 0,
            name: name.clone(),
            description: description.clone(),
        })
        .collect()
}

/// Transform orientation slots: built-ins plus scene-defined custom ones.
pub fn rna_transform_orientation_itemf(custom: &[String]) -> Vec<OwnedEnumItem> {
    let builtins = ["GLOBAL", "LOCAL", "NORMAL", "GIMBAL", "VIEW", "CURSOR", "PARENT"];
    let mut items: Vec<OwnedEnumItem> = builtins
        .iter()
        .enumerate()
        .map(|(index, name)| OwnedEnumItem {
            value: index as i32,
            identifier: name.to_string(),
            icon: 0,
            name: name.to_string(),
            description: String::new(),
        })
        .collect();
    for (offset, name) in custom.iter().enumerate() {
        items.push(OwnedEnumItem {
            value: (builtins.len() + offset) as i32,
            identifier: name.clone(),
            icon: 0,
            name: name.clone(),
            description: String::new(),
        });
    }
    items
}

/// Attribute domains an owner supports, by domain identifier.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeOwnerInfo {
    pub domains: Vec<String>,
    pub supports_instances: bool,
}
pub fn rna_enum_attribute_domain_itemf(owner: &AttributeOwnerInfo, include_instances: bool) -> Vec<OwnedEnumItem> {
    let mut items: Vec<OwnedEnumItem> = owner
        .domains
        .iter()
        .enumerate()
        .map(|(index, domain)| OwnedEnumItem {
            value: index as i32,
            identifier: domain.clone(),
            icon: 0,
            name: domain.clone(),
            description: String::new(),
        })
        .collect();
    if include_instances && owner.supports_instances
        && !owner.domains.iter().any(|d| d == "INSTANCE")
    {
        items.push(OwnedEnumItem {
            value: items.len() as i32,
            identifier: "INSTANCE".to_string(),
            icon: 0,
            name: "Instance".to_string(),
            description: String::new(),
        });
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_list_values_are_positions() {
        let scenes = vec![NamedId::local("Scene"), NamedId::linked("Linked")];
        let all = rna_scene_itemf(&scenes);
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].value, 1);
        let local = rna_scene_local_itemf(&scenes);
        assert_eq!(local.len(), 1);
        assert_eq!(local[0].identifier, "Scene");
    }
    #[test]
    fn sequencer_scenes_excluded() {
        let mut with_seq = NamedId::local("Edit");
        with_seq.has_sequencer = true;
        let scenes = vec![NamedId::local("Scene"), with_seq];
        let items = rna_scene_without_sequencer_scene_itemf(&scenes);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].identifier, "Scene");
    }
    #[test]
    fn node_type_mapping_and_filters() {
        let types = vec![NodeTypeEntry { idname: "ShaderNodeTexImage".into(), ui_name: "Image Texture".into(), enum_value: 7 }];
        assert_eq!(rna_node_tree_idname_to_enum(&types, "ShaderNodeTexImage"), 7);
        assert_eq!(rna_node_tree_idname_to_enum(&types, "Missing"), -1);
        assert!(rna_node_socket_type_from_enum(&types, 7).is_some());
        let filter = IdFilterEnumPropertyItem { flag: 1 << 40, identifier: "OBJECT", icon: 0, name: "Object", description: "" };
        assert!(id_filter_matches(&filter, 1 << 40));
        assert!(!id_filter_matches(&filter, 1));
    }
}
