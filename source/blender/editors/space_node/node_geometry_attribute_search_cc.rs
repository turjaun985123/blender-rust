//! Rust equivalent of upstream `node_geometry_attribute_search.cc`:
//! attribute-name search for geometry node string sockets, driven by
//! evaluation-log attribute info. UI button creation and the live eval
//! log are modelled with local stand-in types.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_node/node_geometry_attribute_search.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str =
    "written-partial: live eval-log/context access and UI search-button creation modelled as stand-in data";

/// DNA_defs.h.
pub const MAX_NAME: usize = 64;
/// DNA_node_types.h socket types / directions.
pub const SOCK_STRING: i32 = 7;
pub const SOCK_GEOMETRY: i32 = 10;
/// Idname of the named-attribute input node.
pub const GEO_NODE_INPUT_NAMED_ATTRIBUTE_IDNAME: &str = "GeometryNodeInputNamedAttribute";

/// Custom data types (DNA_customdata_types.h eCustomDataType values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CustomDataType {
    PropFloat = 10,
    PropInt32 = 11,
    PropString = 12,
    PropByteColor = 17,
    PropFloat4x4 = 20,
    PropInt16_2d = 22,
    PropFloat4 = 24,
    PropInt8 = 45,
    PropInt32_2d = 46,
    PropColor = 47,
    PropFloat3 = 48,
    PropFloat2 = 49,
    PropBool = 50,
    PropQuaternion = 52,
    Other = -1,
}

/// Map a logged attribute type to the closest type the named-attribute
/// input node can expose; unsupported kinds fall back as upstream does.
pub fn data_type_in_attribute_input_node(ty: CustomDataType) -> CustomDataType {
    use CustomDataType::*;
    match ty {
        PropFloat | PropInt32 | PropFloat3 | PropColor | PropBool | PropQuaternion
        | PropFloat4x4 => ty,
        PropByteColor => PropColor,
        // No string socket on the input node.
        PropString => PropFloat,
        // No 2D-vector sockets; widen to 3D.
        PropFloat2 | PropFloat4 | PropInt16_2d | PropInt32_2d => PropFloat3,
        PropInt8 => PropInt32,
        Other => PropFloat,
    }
}

/// One attribute reported by the evaluation log.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryAttributeInfo {
    pub name: String,
    pub data_type: Option<CustomDataType>,
}

/// Search callback payload: which node/socket the button belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSearchData {
    pub node_id: i32,
    pub socket_identifier: String,
}

impl AttributeSearchData {
    pub fn new(node_id: i32, socket_identifier: &str) -> Self {
        Self {
            node_id,
            socket_identifier: truncate_to_max_name(socket_identifier),
        }
    }
}

/// Truncate like the fixed `MAX_NAME` buffer (keeping room for the NUL).
pub fn truncate_to_max_name(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if out.len() + ch.len_utf8() >= MAX_NAME {
            break;
        }
        out.push(ch);
    }
    out
}

/// Stand-in for a node plus the attribute info reachable from it.
#[derive(Clone, Debug, Default)]
pub struct NodeContext {
    pub node_id: i32,
    pub idname: &'static str,
    pub has_tree_zones: bool,
    pub has_node_log: bool,
    /// Attributes on geometry inputs of this node (per-socket groups).
    pub input_geometry_attributes: Vec<Vec<GeometryAttributeInfo>>,
    /// Attributes existing anywhere in the group (all tree logs).
    pub group_existing_attributes: Vec<GeometryAttributeInfo>,
}

/// Whether procedural access to an attribute name is allowed. Names with
/// a leading dot are internal and hidden from procedural access.
pub fn allow_procedural_attribute_access(name: &str) -> bool {
    !name.starts_with('.')
}

/// Collect attribute infos for the search menu, de-duplicated by name in
/// first-seen order. The named-attribute input node sees the whole
/// group's attributes; other nodes see their geometry inputs only.
pub fn get_attribute_info_from_context(
    ctx: Option<&NodeContext>,
    data: &AttributeSearchData,
) -> Vec<GeometryAttributeInfo> {
    let Some(ctx) = ctx else { return Vec::new() };
    if ctx.node_id != data.node_id || !ctx.has_tree_zones {
        return Vec::new();
    }
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    let mut push = |info: &GeometryAttributeInfo, out: &mut Vec<GeometryAttributeInfo>| {
        if !allow_procedural_attribute_access(&info.name) {
            return;
        }
        if seen.iter().any(|n| n == &info.name) {
            return;
        }
        seen.push(info.name.clone());
        out.push(info.clone());
    };
    if ctx.idname == GEO_NODE_INPUT_NAMED_ATTRIBUTE_IDNAME {
        for info in &ctx.group_existing_attributes {
            push(info, &mut out);
        }
        return out;
    }
    if !ctx.has_node_log {
        return Vec::new();
    }
    for group in &ctx.input_geometry_attributes {
        for info in group {
            push(info, &mut out);
        }
    }
    out
}

/// Search-menu update: no items while animation is playing.
pub fn attribute_search_update_fn(
    animation_playing: bool,
    ctx: Option<&NodeContext>,
    data: &AttributeSearchData,
    query: &str,
    is_first: bool,
) -> Vec<GeometryAttributeInfo> {
    if animation_playing {
        return Vec::new();
    }
    let infos = get_attribute_info_from_context(ctx, data);
    filter_search_items(infos, query, is_first)
}

/// Case-insensitive substring filter; the first opening shows everything.
pub fn filter_search_items(
    infos: Vec<GeometryAttributeInfo>,
    query: &str,
    is_first: bool,
) -> Vec<GeometryAttributeInfo> {
    if is_first || query.is_empty() {
        return infos;
    }
    let q = query.to_lowercase();
    infos
        .into_iter()
        .filter(|i| i.name.to_lowercase().contains(&q))
        .collect()
}

/// Result of picking an attribute in the search menu.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeSearchOutcome {
    /// New socket default value (the attribute name).
    pub socket_value: String,
    /// New storage data type when the input node's type changed.
    pub new_data_type: Option<CustomDataType>,
    pub undo_label: &'static str,
}

/// Apply a chosen attribute: for the named-attribute input node also
/// retarget its storage type (and thus its output socket) when needed.
pub fn attribute_search_exec_fn(
    animation_playing: bool,
    node_idname: &str,
    current_storage_type: CustomDataType,
    item: Option<&GeometryAttributeInfo>,
) -> Option<AttributeSearchOutcome> {
    if animation_playing {
        return None;
    }
    let item = item?;
    let mut new_data_type = None;
    if node_idname == GEO_NODE_INPUT_NAMED_ATTRIBUTE_IDNAME {
        if let Some(ty) = item.data_type {
            let mapped = data_type_in_attribute_input_node(ty);
            if mapped != current_storage_type {
                new_data_type = Some(mapped);
            }
        }
    }
    Some(AttributeSearchOutcome {
        socket_value: truncate_to_max_name(&item.name),
        new_data_type,
        undo_label: "Assign Attribute Name",
    })
}

/// Description of the search button the UI layer should create.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSearchButton {
    pub data: AttributeSearchData,
    pub placeholder: String,
    pub property: &'static str,
    pub results_are_suggestions: bool,
    pub separator: &'static str,
}

pub fn node_geometry_add_attribute_search_button(
    node_id: i32,
    socket_identifier: &str,
    placeholder: &str,
) -> AttributeSearchButton {
    AttributeSearchButton {
        data: AttributeSearchData::new(node_id, socket_identifier),
        placeholder: placeholder.to_string(),
        property: "default_value",
        results_are_suggestions: true,
        separator: " \u{25b6} ", // UI_MENU_ARROW_SEP stand-in
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, ty: Option<CustomDataType>) -> GeometryAttributeInfo {
        GeometryAttributeInfo { name: name.into(), data_type: ty }
    }

    #[test]
    fn type_mapping() {
        use CustomDataType::*;
        assert_eq!(data_type_in_attribute_input_node(PropByteColor), PropColor);
        assert_eq!(data_type_in_attribute_input_node(PropString), PropFloat);
        assert_eq!(data_type_in_attribute_input_node(PropFloat2), PropFloat3);
        assert_eq!(data_type_in_attribute_input_node(PropInt8), PropInt32);
        assert_eq!(data_type_in_attribute_input_node(PropBool), PropBool);
        assert_eq!(data_type_in_attribute_input_node(Other), PropFloat);
    }

    #[test]
    fn collect_dedupes_and_hides_internal() {
        let ctx = NodeContext {
            node_id: 3,
            idname: "GeometryNodeStoreNamedAttribute",
            has_tree_zones: true,
            has_node_log: true,
            input_geometry_attributes: vec![
                vec![info("position", None), info(".internal", None)],
                vec![info("position", None), info("id", None)],
            ],
            group_existing_attributes: vec![info("group_only", None)],
        };
        let data = AttributeSearchData::new(3, "Name");
        let names: Vec<_> = get_attribute_info_from_context(Some(&ctx), &data)
            .iter()
            .map(|i| i.name.clone())
            .collect();
        assert_eq!(names, vec!["position", "id"]);
    }

    #[test]
    fn named_attribute_node_sees_group() {
        let ctx = NodeContext {
            node_id: 1,
            idname: GEO_NODE_INPUT_NAMED_ATTRIBUTE_IDNAME,
            has_tree_zones: true,
            has_node_log: false,
            input_geometry_attributes: vec![],
            group_existing_attributes: vec![info("a", None), info("a", None)],
        };
        let data = AttributeSearchData::new(1, "Name");
        assert_eq!(get_attribute_info_from_context(Some(&ctx), &data).len(), 1);
        assert!(get_attribute_info_from_context(None, &data).is_empty());
    }

    #[test]
    fn exec_retargets_type_and_respects_playback() {
        let item = info("col", Some(CustomDataType::PropByteColor));
        let out = attribute_search_exec_fn(
            false,
            GEO_NODE_INPUT_NAMED_ATTRIBUTE_IDNAME,
            CustomDataType::PropFloat,
            Some(&item),
        )
        .unwrap();
        assert_eq!(out.new_data_type, Some(CustomDataType::PropColor));
        assert_eq!(out.socket_value, "col");
        assert!(attribute_search_exec_fn(true, "", CustomDataType::PropFloat, Some(&item)).is_none());
        assert!(attribute_search_exec_fn(false, "", CustomDataType::PropFloat, None).is_none());
    }

    #[test]
    fn truncation_and_button() {
        assert_eq!(truncate_to_max_name(&"x".repeat(100)).len(), MAX_NAME - 1);
        let b = node_geometry_add_attribute_search_button(7, "Name", "Attribute");
        assert_eq!(b.data.node_id, 7);
        assert!(b.results_are_suggestions);
    }
}
