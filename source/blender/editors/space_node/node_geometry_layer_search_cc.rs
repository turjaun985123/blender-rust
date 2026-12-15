//! Rust equivalent of upstream `node_geometry_layer_search.cc`:
//! grease-pencil layer-name search for geometry node string sockets,
//! driven by evaluation-log layer info. Live context/UI are stand-ins.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_node/node_geometry_layer_search.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str =
    "written-partial: live eval-log/context access and UI search-button creation modelled as stand-in data";

pub const MAX_NAME: usize = 64; // DNA_defs.h
pub const SOCK_STRING: i32 = 7; // DNA_node_types.h
pub const SOCK_GEOMETRY: i32 = 10;
/// Idname of the named layer selection input node.
pub const GEO_NODE_INPUT_NAMED_LAYER_SELECTION_IDNAME: &str =
    "GeometryNodeInputNamedLayerSelection";
/// Icon shown on the search button.
pub const ICON_OUTLINER_DATA_GP_LAYER: &str = "OUTLINER_DATA_GP_LAYER";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerSearchData {
    pub node_id: i32,
    pub socket_identifier: String,
}

impl LayerSearchData {
    pub fn new(node_id: i32, socket_identifier: &str) -> Self {
        Self { node_id, socket_identifier: truncate_to_max_name(socket_identifier) }
    }
}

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

/// Stand-in node context with logged grease-pencil layer names.
#[derive(Clone, Debug, Default)]
pub struct NodeContext {
    pub node_id: i32,
    pub idname: &'static str,
    pub has_tree_zones: bool,
    pub has_node_log: bool,
    /// Layer names per geometry input socket (None: no GP info logged).
    pub input_layer_names: Vec<Option<Vec<String>>>,
    /// All layer names in the group (all tree logs).
    pub group_layer_names: Vec<String>,
}

/// Collect layer names, de-duplicated in first-seen order. The named
/// layer selection node sees the whole group; others their inputs.
pub fn get_layer_names_from_context(
    ctx: Option<&NodeContext>,
    data: &LayerSearchData,
) -> Vec<String> {
    let Some(ctx) = ctx else { return Vec::new() };
    if ctx.node_id != data.node_id || !ctx.has_tree_zones {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    let mut push = |name: &String, out: &mut Vec<String>| {
        if !out.contains(name) {
            out.push(name.clone());
        }
    };
    if ctx.idname == GEO_NODE_INPUT_NAMED_LAYER_SELECTION_IDNAME {
        for name in &ctx.group_layer_names {
            push(name, &mut out);
        }
        return out;
    }
    if !ctx.has_node_log {
        return Vec::new();
    }
    for group in &ctx.input_layer_names {
        if let Some(names) = group {
            for name in names {
                push(name, &mut out);
            }
        }
    }
    out
}

pub fn layer_search_update_fn(
    animation_playing: bool,
    ctx: Option<&NodeContext>,
    data: &LayerSearchData,
    query: &str,
    is_first: bool,
) -> Vec<String> {
    if animation_playing {
        return Vec::new();
    }
    let names = get_layer_names_from_context(ctx, data);
    if is_first || query.is_empty() {
        return names;
    }
    let q = query.to_lowercase();
    names.into_iter().filter(|n| n.to_lowercase().contains(&q)).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerSearchOutcome {
    pub socket_value: String,
    pub undo_label: &'static str,
}

pub fn layer_search_exec_fn(
    animation_playing: bool,
    item: Option<&str>,
) -> Option<LayerSearchOutcome> {
    if animation_playing {
        return None;
    }
    let item = item?;
    Some(LayerSearchOutcome {
        socket_value: truncate_to_max_name(item),
        undo_label: "Assign Layer Name",
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerSearchButton {
    pub data: LayerSearchData,
    pub placeholder: String,
    pub icon: &'static str,
    pub property: &'static str,
    pub results_are_suggestions: bool,
    pub separator: &'static str,
}

pub fn node_geometry_add_layer_search_button(
    node_id: i32,
    socket_identifier: &str,
    placeholder: &str,
) -> LayerSearchButton {
    LayerSearchButton {
        data: LayerSearchData::new(node_id, socket_identifier),
        placeholder: placeholder.to_string(),
        icon: ICON_OUTLINER_DATA_GP_LAYER,
        property: "default_value",
        results_are_suggestions: true,
        separator: " \u{25b6} ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(idname: &'static str) -> NodeContext {
        NodeContext {
            node_id: 5,
            idname,
            has_tree_zones: true,
            has_node_log: true,
            input_layer_names: vec![
                Some(vec!["Lines".into(), "Fill".into()]),
                None,
                Some(vec!["Fill".into(), "Sketch".into()]),
            ],
            group_layer_names: vec!["GroupLayer".into(), "GroupLayer".into()],
        }
    }

    #[test]
    fn collect_from_inputs_dedupes() {
        let data = LayerSearchData::new(5, "Layer");
        let names = get_layer_names_from_context(Some(&ctx("GeometryNodeStoreNamedAttribute")), &data);
        assert_eq!(names, vec!["Lines", "Fill", "Sketch"]);
    }

    #[test]
    fn named_selection_sees_group() {
        let data = LayerSearchData::new(5, "Layer");
        let c = ctx(GEO_NODE_INPUT_NAMED_LAYER_SELECTION_IDNAME);
        assert_eq!(get_layer_names_from_context(Some(&c), &data), vec!["GroupLayer"]);
        assert!(get_layer_names_from_context(None, &data).is_empty());
        let wrong = LayerSearchData::new(99, "Layer");
        assert!(get_layer_names_from_context(Some(&c), &wrong).is_empty());
    }

    #[test]
    fn update_filter_and_playback() {
        let data = LayerSearchData::new(5, "Layer");
        let c = ctx("X");
        assert_eq!(layer_search_update_fn(false, Some(&c), &data, "li", false), vec!["Lines"]);
        assert_eq!(layer_search_update_fn(false, Some(&c), &data, "li", true).len(), 3);
        assert!(layer_search_update_fn(true, Some(&c), &data, "", true).is_empty());
    }

    #[test]
    fn exec_and_button() {
        let out = layer_search_exec_fn(false, Some("Lines")).unwrap();
        assert_eq!(out.socket_value, "Lines");
        assert_eq!(out.undo_label, "Assign Layer Name");
        assert!(layer_search_exec_fn(true, Some("Lines")).is_none());
        assert!(layer_search_exec_fn(false, None).is_none());
        let b = node_geometry_add_layer_search_button(5, "Layer", "Layer");
        assert_eq!(b.icon, ICON_OUTLINER_DATA_GP_LAYER);
    }
}
