//! Rust port of `source/blender/nodes/intern/node_common.h` (upstream 7d892b4e).
//! Declarations for node-group label/poll, reroute update and group description,
//! over local stand-ins (implementation lives in the `node_common_cc` port).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_common.h";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BNodeTree {
    pub name: String,
    pub tree_type: i32,
    pub description: Option<String>,
    pub asset_description: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BNode {
    pub name: String,
    pub group: Option<Box<BNodeTree>>,
    pub poll_ok: bool,
}

/// Groups display their internal tree name as label (`id->name + 2` upstream,
/// skipping the 2-char ID prefix); missing data-block otherwise.
pub fn node_group_label(node: &BNode) -> String {
    match &node.group {
        Some(tree) => tree.name.chars().skip(2).collect(),
        None => "Missing Data-Block".to_string(),
    }
}

pub fn node_group_poll_instance(
    node: &BNode,
    nodetree: &BNodeTree,
) -> (bool, Option<&'static str>) {
    if !node.poll_ok {
        return (false, None);
    }
    match &node.group {
        None => (true, None),
        Some(group) => node_group_poll(Some(nodetree), Some(group)),
    }
}

/// Unspecified group allowed; self-nesting and type mismatch denied.
pub fn node_group_poll(
    nodetree: Option<&BNodeTree>,
    grouptree: Option<&BNodeTree>,
) -> (bool, Option<&'static str>) {
    let (Some(tree), Some(group)) = (nodetree, grouptree) else {
        return (true, None);
    };
    if std::ptr::eq(tree, group) {
        return (false, Some("Nesting a node group inside of itself is not allowed"));
    }
    if tree.tree_type != group.tree_type {
        return (false, Some("Node group has different type"));
    }
    (true, None)
}

/// Tree-wide reroute update declaration; full propagation in `node_common_cc`.
pub fn ntree_update_reroute_nodes<'a>(reroute_names: &[&'a str]) -> Vec<&'a str> {
    reroute_names.to_vec()
}

/// Asset description wins, then tree description, else empty.
pub fn node_group_ui_description(node: &BNode) -> String {
    let Some(group) = &node.group else { return String::new() };
    if let Some(d) = &group.asset_description {
        return d.clone();
    }
    group.description.clone().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tree(name: &str, ty: i32) -> BNodeTree {
        BNodeTree { name: name.into(), tree_type: ty, ..Default::default() }
    }
    #[test]
    fn label_strips_id_prefix() {
        let n = BNode {
            group: Some(Box::new(tree("NTMy Group", 1))),
            poll_ok: true,
            ..Default::default()
        };
        assert_eq!(node_group_label(&n), "My Group");
        assert_eq!(node_group_label(&BNode::default()), "Missing Data-Block");
    }
    #[test]
    fn poll_rules() {
        let t = tree("NTA", 1);
        assert_eq!(node_group_poll(Some(&t), None), (true, None));
        assert!(!node_group_poll(Some(&t), Some(&t)).0);
        assert!(!node_group_poll(Some(&t), Some(&tree("NTB", 2))).0);
        assert!(node_group_poll(Some(&t), Some(&tree("NTB", 1))).0);
    }
    #[test]
    fn description_precedence() {
        let mut g = tree("NTG", 1);
        g.description = Some("tree".into());
        let n = BNode { group: Some(Box::new(g.clone())), ..Default::default() };
        assert_eq!(node_group_ui_description(&n), "tree");
        g.asset_description = Some("asset".into());
        let n = BNode { group: Some(Box::new(g)), ..Default::default() };
        assert_eq!(node_group_ui_description(&n), "asset");
        assert_eq!(node_group_ui_description(&BNode::default()), "");
    }
}
