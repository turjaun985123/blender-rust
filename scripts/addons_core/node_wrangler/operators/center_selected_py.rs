//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/center_selected.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_center_nodes";
pub const BL_LABEL: &str = "Center Nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub select: bool,
    /// Parent frame name, if parented.
    pub parent: Option<String>,
    /// Local location (what upstream finally shifts).
    pub location: (f32, f32),
    /// Absolute location (local plus all frame parents).
    pub location_absolute: (f32, f32),
    pub width: f32,
    pub height: f32,
    /// `get_bottom` result for regular nodes.
    pub bottom: f32,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// Outermost selected nodes: those whose parent is not also selected.
pub fn outermost<'a>(selection: &[&'a Node], all: &[Node]) -> Vec<&'a Node> {
    selection.iter().cloned().filter(|node| match &node.parent {
        Some(parent) => !all.iter().any(|n| &n.name == parent && n.select),
        None => true,
    }).collect()
}

/// Bounding centre of the picked nodes. Frames use width/height,
/// reroutes are points, other nodes use width and `get_bottom`.
/// Note upstream reads `get_bottom(node)` with the loop variable of the
/// earlier selection loop (the last selected node) for every regular
/// node; `last_selected_bottom` reproduces that quirk faithfully.
pub fn bound_center(nodes: &[&Node], last_selected_bottom: f32) -> (f32, f32) {
    let mut min_x = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut max_right = f32::NEG_INFINITY;
    let mut min_bottom = f32::INFINITY;
    for node in nodes {
        let (x, y) = node.location_absolute;
        min_x = min_x.min(x);
        max_y = max_y.max(y);
        let (right, bottom) = match node.node_type.as_str() {
            "FRAME" => (x + node.width, y - node.height),
            "REROUTE" => (x, y),
            _ => (x + node.width, last_selected_bottom),
        };
        max_right = max_right.max(right);
        min_bottom = min_bottom.min(bottom);
    }
    ((min_x + max_right) / 2.0, (max_y + min_bottom) / 2.0)
}

/// Mirror of `execute`: shift each outermost node's local location by
/// the negative bound centre so the selection centres on the origin.
/// `dpi_fac` is computed upstream but unused; kept as a parameter.
pub fn execute(all: &[Node], _dpi_fac: f32) -> Vec<(String, (f32, f32))> {
    let selection: Vec<&Node> = all.iter().filter(|n| n.select).collect();
    if selection.is_empty() { return Vec::new(); }
    let last_bottom = selection[selection.len() - 1].bottom;
    let picked = outermost(&selection, all);
    let (mid_x, mid_y) = bound_center(&picked, last_bottom);
    picked.iter().map(|n| (n.name.clone(),
        (n.location.0 - mid_x, n.location.1 - mid_y))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, x: f32, y: f32) -> Node {
        Node { name: name.into(), node_type: "MATH".into(), select: true, parent: None,
            location: (x, y), location_absolute: (x, y), width: 100.0, height: 50.0,
            bottom: y - 50.0 }
    }
    #[test]
    fn single_node_centres_on_origin() {
        let out = execute(&[node("A", 100.0, 100.0)], 1.0);
        assert_eq!(out[0].1, (-50.0, 25.0));
    }
    #[test]
    fn child_of_selected_frame_is_skipped() {
        let mut frame = node("F", 0.0, 0.0); frame.node_type = "FRAME".into();
        let mut child = node("C", 10.0, -10.0); child.parent = Some("F".into());
        let out = execute(&[frame, child], 1.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, "F");
    }
}
