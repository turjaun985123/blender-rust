//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/delete_unused.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_del_unused";
pub const BL_LABEL: &str = "Delete Unused Nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// BoolProperties (name, description, default), both default true.
pub const DELETE_MUTED: (&str, &str, bool) =
    ("Delete Muted", "Dissolve all muted nodes with reconnect", true);
pub const DELETE_FRAMES: (&str, &str, bool) =
    ("Delete Empty Frames", "Delete all frames that have no nodes inside them", true);
/// Node types never considered unused (`is_unused_node` end types).
pub const END_TYPES: &[&str] = &[
    "OUTPUT_MATERIAL", "OUTPUT", "VIEWER", "COMPOSITE", "SPLITVIEWER",
    "OUTPUT_FILE", "LEVELS", "OUTPUT_LIGHT", "OUTPUT_WORLD",
    "GROUP_INPUT", "GROUP_OUTPUT", "FRAME", "WARNING",
];
pub const POLL_TREE_TYPES: &[&str] =
    &["ShaderNodeTree", "CompositorNodeTree", "TextureNodeTree", "GeometryNodeTree"];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub select: bool,
    pub mute: bool,
    pub parent: Option<String>,
    /// For each output socket, whether it has links; also the names of
    /// nodes those links feed, so deletion can orphan upstream nodes.
    pub output_link_targets: Vec<Vec<String>>,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_not_empty: bool, tree_type: &str) -> bool {
    is_node_editor && has_tree && !tree_is_library && tree_not_empty
        && POLL_TREE_TYPES.contains(&tree_type)
}

/// `is_unused_node`: end types are kept; otherwise a node is unused
/// when no output socket has links.
pub fn is_unused_node(node: &Node, alive: &[String]) -> bool {
    if END_TYPES.contains(&node.node_type.as_str()) { return false; }
    !node.output_link_targets.iter().flatten().any(|t| alive.contains(t))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// Unique deleted node names (upstream reports one INFO per name,
    /// in set order), then the summary message.
    pub deleted: Vec<String>,
    pub summary: String,
    /// Selection restored at the end (survivors that were selected).
    pub restored_selection: Vec<String>,
}

/// Mirror of `execute` (invoked through a confirm dialog upstream).
/// Passes repeat until a pass deletes nothing new, then empty frames
/// (repeatedly, for nesting) and finally muted nodes are dissolved
/// with reconnect when the options allow.
pub fn execute(nodes: &[Node], delete_muted: bool, delete_frames: bool) -> Report {
    let selection: Vec<String> = nodes.iter().filter(|n| n.select)
        .map(|n| n.name.clone()).collect();
    let mut alive: Vec<String> = nodes.iter().map(|n| n.name.clone()).collect();
    let mut deleted: Vec<String> = Vec::new();
    let by_name = |name: &str| nodes.iter().find(|n| n.name == name);
    for _ in 0..nodes.len() {
        let before = deleted.clone();
        for node in nodes {
            if alive.contains(&node.name) && is_unused_node(node, &alive) {
                deleted.push(node.name.clone());
                alive.retain(|n| n != &node.name);
            }
        }
        if before == deleted { break; }
    }
    if delete_frames {
        loop {
            let frames_in_use: Vec<String> = alive.iter()
                .filter_map(|name| by_name(name).and_then(|n| n.parent.clone())).collect();
            let mut repeat = false;
            let mut to_delete = Vec::new();
            for name in &alive {
                if let Some(node) = by_name(name) {
                    if node.node_type == "FRAME" && !frames_in_use.contains(name) {
                        to_delete.push(name.clone());
                        if node.parent.is_some() { repeat = true; }
                    }
                }
            }
            for name in to_delete {
                deleted.push(name.clone());
                alive.retain(|n| n != &name);
            }
            if !repeat { break; }
        }
    }
    if delete_muted {
        for node in nodes {
            if node.mute && alive.contains(&node.name) {
                deleted.push(node.name.clone());
                alive.retain(|n| n != &node.name);
            }
        }
    }
    deleted.sort();
    deleted.dedup();
    let summary = match deleted.len() {
        0 => "Nothing to delete".to_string(),
        1 => "Deleted 1 node".to_string(),
        n => format!("Deleted {} nodes", n),
    };
    let restored_selection = selection.into_iter().filter(|n| alive.contains(n)).collect();
    Report { deleted, summary, restored_selection }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, ty: &str, targets: Vec<Vec<&str>>) -> Node {
        Node { name: name.into(), node_type: ty.into(), select: false, mute: false,
            parent: None,
            output_link_targets: targets.into_iter()
                .map(|v| v.into_iter().map(|s| s.to_string()).collect()).collect() }
    }
    #[test]
    fn chain_collapses_to_output() {
        let nodes = vec![
            node("Tex", "TEX_IMAGE", vec![vec!["Mix"]]),
            node("Mix", "MIX_RGB", vec![vec![]]),
            node("Out", "OUTPUT_MATERIAL", vec![]),
        ];
        let report = execute(&nodes, true, true);
        assert_eq!(report.deleted, vec!["Mix".to_string(), "Tex".to_string()]);
        assert_eq!(report.summary, "Deleted 2 nodes");
    }
    #[test]
    fn empty_frame_and_muted_removed() {
        let mut frame = node("F", "FRAME", vec![]);
        frame.mute = false;
        let mut muted = node("M", "MATH", vec![vec!["Out"]]);
        muted.mute = true;
        let nodes = vec![frame, muted, node("Out", "OUTPUT_MATERIAL", vec![])];
        assert_eq!(execute(&nodes, true, true).deleted.len(), 2);
        assert_eq!(execute(&nodes, false, false).deleted.len(), 0);
    }
}
