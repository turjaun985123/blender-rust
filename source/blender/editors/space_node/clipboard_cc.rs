//! Node clipboard: local node-set copying (selection, parent remapping,
//! internal links), copy-buffer file naming, paste offset maths and the
//! scene-filtering rule used when merging a pasted file.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/clipboard.cc";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str =
    "written-partial: blend-file partial write/read and Main merging modelled as plans over stand-in trees";

pub const COPYBUFFER_FILENAME: &str = "copybuffer_nodes.blend";
pub const COPY_TREE_NAME: &str = "Copy Tree";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub register: bool,
    pub undo: bool,
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        idname: "NODE_OT_clipboard_copy",
        name: "Copy to Clipboard",
        description: "Copy the selected nodes to the internal clipboard",
        poll: "ED_operator_node_active",
        register: false,
        undo: false,
    },
    OperatorDef {
        idname: "NODE_OT_clipboard_paste",
        name: "Paste from Clipboard",
        description: "Paste nodes from the internal clipboard to the active node tree",
        poll: "ED_operator_node_editable",
        register: true,
        undo: true,
    },
];

/// The `offset` property of the paste operator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffsetProperty {
    pub label: &'static str,
    pub hidden: bool,
    pub skip_save: bool,
    pub step: f32,
}
pub const OFFSET_PROPERTY: OffsetProperty = OffsetProperty {
    label: "Location",
    hidden: true,
    skip_save: true,
    step: 1.0,
};

pub fn node_copybuffer_filepath_get(temp_dir: &str) -> String {
    if temp_dir.is_empty() || temp_dir.ends_with('/') {
        format!("{temp_dir}{COPYBUFFER_FILENAME}")
    } else {
        format!("{temp_dir}/{COPYBUFFER_FILENAME}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub idname: String,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub selected: bool,
    pub parent: Option<String>,
    /// Whether this node type may be instantiated in the destination tree.
    pub poll_ok: bool,
    pub disabled_hint: Option<String>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

impl Node {
    pub fn new(name: &str, location: [f32; 2]) -> Self {
        Self {
            name: name.to_string(),
            idname: String::new(),
            location,
            width: 140.0,
            height: 100.0,
            selected: false,
            parent: None,
            poll_ok: true,
            disabled_hint: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub from_node: String,
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
    pub multi_input_sort_id: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub type_idname: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

impl NodeTree {
    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.name == name)
    }
    pub fn deselect_all(&mut self) {
        for node in &mut self.nodes {
            node.selected = false;
        }
    }
}

/// Grid step used when snapping pasted nodes (node grid is 20 units).
pub fn nearest_node_grid_coord(value: f32) -> f32 {
    (value / 20.0).round() * 20.0
}

fn unique_name(tree: &NodeTree, base: &str, allow_duplicate: bool) -> String {
    if allow_duplicate || tree.node(base).is_none() {
        return base.to_string();
    }
    for suffix in 1..1000 {
        let candidate = format!("{base}.{suffix:03}");
        if tree.node(&candidate).is_none() {
            return candidate;
        }
    }
    base.to_string()
}

#[derive(Debug, Default)]
pub struct CopyReport {
    pub copied: usize,
    pub errors: Vec<String>,
}

/// Copy selected nodes (with paired frame parents already selected by the
/// caller) from one tree to another. Links are recreated only when both
/// ends were copied and the sockets still exist by identifier.
pub fn node_copy_local(
    from_tree: &NodeTree,
    to_tree: &mut NodeTree,
    allow_duplicate_names: bool,
    offset: [f32; 2],
    snap_to_grid: bool,
) -> CopyReport {
    let mut report = CopyReport::default();
    // old name -> new name
    let mut node_map: Vec<(String, String)> = Vec::new();

    for node in from_tree.nodes.iter().filter(|n| n.selected) {
        if !node.poll_ok {
            let tree_name = to_tree.name.trim_start_matches("NT");
            match &node.disabled_hint {
                Some(hint) => report.errors.push(format!(
                    "Cannot add node {} into node tree {}: {}",
                    node.name, tree_name, hint
                )),
                None => report.errors.push(format!(
                    "Cannot add node {} into node tree {}",
                    node.name, tree_name
                )),
            }
            continue;
        }
        let mut new_node = node.clone();
        new_node.name = unique_name(to_tree, &node.name, allow_duplicate_names);
        new_node.location[0] += offset[0];
        new_node.location[1] += offset[1];
        if snap_to_grid {
            new_node.location[0] = nearest_node_grid_coord(new_node.location[0]);
            new_node.location[1] = nearest_node_grid_coord(new_node.location[1]);
        }
        node_map.push((node.name.clone(), new_node.name.clone()));
        to_tree.nodes.push(new_node);
    }

    if node_map.is_empty() {
        return report;
    }
    report.copied = node_map.len();

    let mapped = |old: &str| {
        node_map.iter().find(|(o, _)| o == old).map(|(_, n)| n.clone())
    };

    // Parents: remap when copied, detach otherwise.
    for node in to_tree.nodes.iter_mut() {
        if node_map.iter().any(|(_, n)| n == &node.name) {
            if let Some(parent) = node.parent.clone() {
                node.parent = mapped(&parent);
            }
        }
    }

    for link in &from_tree.links {
        let (Some(from_sel), Some(to_sel)) =
            (from_tree.node(&link.from_node), from_tree.node(&link.to_node))
        else {
            continue;
        };
        if !from_sel.selected || !to_sel.selected {
            continue;
        }
        let (Some(new_from), Some(new_to)) =
            (mapped(&link.from_node), mapped(&link.to_node))
        else {
            continue;
        };
        let from_ok = to_tree
            .node(&new_from)
            .map(|n| n.outputs.contains(&link.from_socket))
            .unwrap_or(false);
        let to_ok = to_tree
            .node(&new_to)
            .map(|n| n.inputs.contains(&link.to_socket))
            .unwrap_or(false);
        if !from_ok || !to_ok {
            continue;
        }
        to_tree.links.push(Link {
            from_node: new_from,
            from_socket: link.from_socket.clone(),
            to_node: new_to,
            to_socket: link.to_socket.clone(),
            multi_input_sort_id: link.multi_input_sort_id,
        });
    }
    report
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyOutcome {
    Cancelled,
    Finished { message: String },
}

/// Plan for the copy operator: build a clipboard-marked tree of the same
/// type, copy into it, and only write the buffer when something copied.
pub fn clipboard_copy_plan(
    source: &NodeTree,
    temp_dir: &str,
) -> (CopyOutcome, NodeTree, String) {
    let mut copy_tree = NodeTree {
        name: COPY_TREE_NAME.to_string(),
        type_idname: source.type_idname.clone(),
        ..Default::default()
    };
    let report = node_copy_local(source, &mut copy_tree, true, [0.0, 0.0], false);
    let filepath = node_copybuffer_filepath_get(temp_dir);
    if report.copied == 0 {
        (CopyOutcome::Cancelled, copy_tree, filepath)
    } else {
        (
            CopyOutcome::Finished {
                message: format!("Copied {} selected node(s)", report.copied),
            },
            copy_tree,
            filepath,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneRef {
    pub name: String,
    pub library_filepath: String,
    pub packed: bool,
}

pub fn scene_lib_filepath(scene: &SceneRef) -> &str {
    &scene.library_filepath
}

/// Scenes arriving with the paste that do not already exist (by name and
/// library path) in the destination are deleted before merging; packed
/// scenes are left alone on both sides.
pub fn scenes_to_delete_before_merge(
    dst_scenes: &[SceneRef],
    src_scenes: &[SceneRef],
) -> Vec<String> {
    let existing: Vec<(&str, &str)> = dst_scenes
        .iter()
        .filter(|s| !s.packed)
        .map(|s| (s.name.as_str(), scene_lib_filepath(s)))
        .collect();
    src_scenes
        .iter()
        .filter(|s| !s.packed)
        .filter(|s| !existing.contains(&(s.name.as_str(), scene_lib_filepath(s))))
        .map(|s| s.name.clone())
        .collect()
}

/// Bounding-box centre of the pasted nodes, using the same extents as the
/// original: x by location+width, y by location and location-height/2.
pub fn nodes_center(nodes: &[Node]) -> Option<[f32; 2]> {
    let mut iter = nodes.iter();
    let first = iter.next()?;
    let (mut xmin, mut ymin) = (first.location[0], first.location[1]);
    let (mut xmax, mut ymax) = (
        first.location[0] + first.width,
        first.location[1] - first.height / 2.0,
    );
    for node in iter {
        xmin = xmin.min(node.location[0]);
        ymin = ymin.min(node.location[1]);
        xmax = xmax.max(node.location[0] + node.width);
        ymax = ymax.max(node.location[1] - node.height / 2.0);
    }
    Some([(xmin + xmax) / 2.0, (ymin + ymax) / 2.0])
}

/// Offset that centres the pasted set on the mouse location.
pub fn paste_offset(
    from_tree: &NodeTree,
    mouse_location: Option<[f32; 2]>,
    ui_scale: f32,
) -> [f32; 2] {
    let (Some(mouse), Some(center)) = (mouse_location, nodes_center(&from_tree.nodes))
    else {
        return [0.0, 0.0];
    };
    [mouse[0] / ui_scale - center[0], mouse[1] / ui_scale - center[1]]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteOutcome {
    NoData,
    /// Even a zero-node paste finishes, to keep the undo stack consistent
    /// after the two files were merged.
    Finished { copied: usize },
}

pub fn clipboard_paste(
    clipboard_tree: Option<&NodeTree>,
    to_tree: &mut NodeTree,
    mouse_location: Option<[f32; 2]>,
    ui_scale: f32,
    snap_to_grid: bool,
) -> PasteOutcome {
    let Some(from_tree) = clipboard_tree else {
        return PasteOutcome::NoData;
    };
    to_tree.deselect_all();
    let offset = paste_offset(from_tree, mouse_location, ui_scale);
    let report = node_copy_local(from_tree, to_tree, false, offset, snap_to_grid);
    PasteOutcome::Finished { copied: report.copied }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> NodeTree {
        let mut a = Node::new("A", [0.0, 0.0]);
        a.selected = true;
        a.outputs = vec!["Out".into()];
        let mut b = Node::new("B", [200.0, 0.0]);
        b.selected = true;
        b.inputs = vec!["In".into()];
        b.parent = Some("Frame".into());
        NodeTree {
            name: "Tree".into(),
            type_idname: "GeometryNodeTree".into(),
            nodes: vec![a, b],
            links: vec![Link {
                from_node: "A".into(),
                from_socket: "Out".into(),
                to_node: "B".into(),
                to_socket: "In".into(),
                multi_input_sort_id: 0,
            }],
        }
    }

    #[test]
    fn copy_local_links_and_parent_detach() {
        let src = tree();
        let mut dst = NodeTree::default();
        let report = node_copy_local(&src, &mut dst, false, [10.0, 5.0], false);
        assert_eq!(report.copied, 2);
        assert_eq!(dst.links.len(), 1);
        assert_eq!(dst.node("B").unwrap().parent, None);
        assert_eq!(dst.node("A").unwrap().location, [10.0, 5.0]);
    }

    #[test]
    fn copy_plan_and_filepath() {
        let (outcome, copy_tree, path) = clipboard_copy_plan(&tree(), "/tmp");
        assert_eq!(path, "/tmp/copybuffer_nodes.blend");
        assert_eq!(copy_tree.type_idname, "GeometryNodeTree");
        assert!(matches!(outcome, CopyOutcome::Finished { .. }));
        let empty = NodeTree::default();
        assert_eq!(clipboard_copy_plan(&empty, "/tmp/").0, CopyOutcome::Cancelled);
    }

    #[test]
    fn scene_filter_and_paste() {
        let dst = vec![SceneRef { name: "Scene".into(), library_filepath: "".into(), packed: false }];
        let src = vec![
            SceneRef { name: "Scene".into(), library_filepath: "".into(), packed: false },
            SceneRef { name: "Other".into(), library_filepath: "".into(), packed: false },
            SceneRef { name: "Packed".into(), library_filepath: "".into(), packed: true },
        ];
        assert_eq!(scenes_to_delete_before_merge(&dst, &src), vec!["Other".to_string()]);
        let mut to = NodeTree::default();
        assert_eq!(clipboard_paste(None, &mut to, None, 1.0, false), PasteOutcome::NoData);
        assert_eq!(
            clipboard_paste(Some(&tree()), &mut to, Some([0.0, 0.0]), 1.0, false),
            PasteOutcome::Finished { copied: 2 }
        );
    }
}
