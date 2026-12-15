//! Bundle-type string search for the Combine Bundle node: suggestion list
//! construction and the guarded exec that syncs the node after a pick.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_bundle_type_search.cc";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str =
    "written-partial: UI button creation and node sync/undo are modelled as data/effects, not executed against a live layout";

/// DNA `eNodeSocketDatatype::SOCK_STRING`.
pub const SOCK_STRING: i16 = 7;
pub const COMBINE_BUNDLE_IDNAME: &str = "NodeCombineBundle";
pub const UNDO_LABEL: &str = "Assign Bundle Type";
/// Separator used between menu path segments in search buttons.
pub const MENU_ARROW_SEP: &str = " \u{25b8} ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleItem {
    pub name: String,
    pub socket_type: i16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub combine_items: Vec<BundleItem>,
}

#[derive(Debug, Clone, Default)]
pub struct NodeTree {
    pub nodes: Vec<Node>,
}

impl NodeTree {
    pub fn node_by_id(&self, id: i32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.identifier == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleTypeSocketSearchData {
    pub node_id: i32,
}

impl BundleTypeSocketSearchData {
    pub fn find_node<'a>(&self, tree: Option<&'a NodeTree>) -> Option<&'a Node> {
        tree?.node_by_id(self.node_id)
    }
}

/// Registry stand-in: flat bundle type names known to the editor.
#[derive(Debug, Clone, Default)]
pub struct BundleTypeRegistry {
    pub flat_type_names: Vec<String>,
}

pub fn get_type_names_from_context(
    tree: Option<&NodeTree>,
    data: &BundleTypeSocketSearchData,
    registry: &BundleTypeRegistry,
) -> Vec<String> {
    if data.find_node(tree).is_none() {
        return Vec::new();
    }
    registry.flat_type_names.clone()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchItem {
    /// Free-form text the user typed; any string is a valid bundle type.
    Typed(String),
    /// Empty entry that clears the field (shown with a clear icon).
    Clear,
    Suggestion(String),
}

/// Word-prefix matching in the spirit of the main-words search heuristic:
/// every query word must prefix-match a word of the candidate.
pub fn matches_search(candidate: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let cand_words: Vec<String> = candidate
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect();
    query
        .split_whitespace()
        .all(|q| {
            let q = q.to_lowercase();
            cand_words.iter().any(|w| w.starts_with(&q))
                || candidate.to_lowercase().contains(&q)
        })
}

pub fn bundle_type_string_search(
    animation_playing: bool,
    tree: Option<&NodeTree>,
    data: &BundleTypeSocketSearchData,
    registry: &BundleTypeRegistry,
    text: &str,
    is_first: bool,
) -> Vec<SearchItem> {
    if animation_playing {
        return Vec::new();
    }
    let names = get_type_names_from_context(tree, data, registry);
    let mut items = Vec::new();
    if !text.is_empty() && !names.iter().any(|n| n == text) {
        items.push(SearchItem::Typed(text.to_string()));
    }
    if text.is_empty() && !is_first {
        items.push(SearchItem::Clear);
    }
    let query = if is_first { "" } else { text };
    for name in &names {
        if matches_search(name, query) {
            items.push(SearchItem::Suggestion(name.clone()));
        }
    }
    items
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchExecEffect {
    None,
    SyncNodeAndPushUndo,
}

/// Guards, in order: playback, node exists, node is Combine Bundle, exactly
/// one storage item, that item is a string socket named as the type item.
pub fn bundle_type_string_search_exec(
    animation_playing: bool,
    tree: Option<&NodeTree>,
    data: &BundleTypeSocketSearchData,
    type_item_name: &str,
) -> SearchExecEffect {
    if animation_playing {
        return SearchExecEffect::None;
    }
    let Some(node) = data.find_node(tree) else {
        return SearchExecEffect::None;
    };
    if node.idname != COMBINE_BUNDLE_IDNAME {
        return SearchExecEffect::None;
    }
    if node.combine_items.len() != 1 {
        return SearchExecEffect::None;
    }
    let item = &node.combine_items[0];
    if item.socket_type != SOCK_STRING {
        return SearchExecEffect::None;
    }
    if item.name != type_item_name {
        return SearchExecEffect::None;
    }
    SearchExecEffect::SyncNodeAndPushUndo
}

/// Description of the search button the layout code would create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchButtonSpec {
    pub property: &'static str,
    pub placeholder: String,
    pub results_are_suggestions: bool,
    pub separator: &'static str,
    pub data: BundleTypeSocketSearchData,
}

pub fn node_bundle_type_add_string_search_button(
    node: &Node,
    placeholder: &str,
) -> SearchButtonSpec {
    SearchButtonSpec {
        property: "default_value",
        placeholder: placeholder.to_string(),
        results_are_suggestions: true,
        separator: MENU_ARROW_SEP,
        data: BundleTypeSocketSearchData { node_id: node.identifier },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (NodeTree, BundleTypeRegistry) {
        let tree = NodeTree {
            nodes: vec![Node {
                identifier: 3,
                idname: COMBINE_BUNDLE_IDNAME.to_string(),
                combine_items: vec![BundleItem {
                    name: "Type".to_string(),
                    socket_type: SOCK_STRING,
                }],
            }],
        };
        let registry = BundleTypeRegistry {
            flat_type_names: vec!["Geometry".into(), "Mesh Data".into()],
        };
        (tree, registry)
    }

    #[test]
    fn search_items() {
        let (tree, reg) = fixture();
        let data = BundleTypeSocketSearchData { node_id: 3 };
        let items = bundle_type_string_search(false, Some(&tree), &data, &reg, "Geo", false);
        assert_eq!(items[0], SearchItem::Typed("Geo".into()));
        assert!(items.contains(&SearchItem::Suggestion("Geometry".into())));
        let first = bundle_type_string_search(false, Some(&tree), &data, &reg, "", true);
        assert_eq!(first.len(), 2);
        let clear = bundle_type_string_search(false, Some(&tree), &data, &reg, "", false);
        assert_eq!(clear[0], SearchItem::Clear);
        assert!(bundle_type_string_search(true, Some(&tree), &data, &reg, "", true).is_empty());
    }

    #[test]
    fn exec_guards() {
        let (tree, _reg) = fixture();
        let data = BundleTypeSocketSearchData { node_id: 3 };
        assert_eq!(
            bundle_type_string_search_exec(false, Some(&tree), &data, "Type"),
            SearchExecEffect::SyncNodeAndPushUndo
        );
        assert_eq!(
            bundle_type_string_search_exec(false, Some(&tree), &data, "Other"),
            SearchExecEffect::None
        );
        assert_eq!(
            bundle_type_string_search_exec(true, Some(&tree), &data, "Type"),
            SearchExecEffect::None
        );
    }
}
