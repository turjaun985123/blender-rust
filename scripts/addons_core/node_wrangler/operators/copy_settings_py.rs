//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/copy_settings.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 116;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_copy_settings";
pub const BL_LABEL: &str = "Copy Settings";
pub const BL_DESCRIPTION: &str = "Copy settings from active to selected nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// Properties read from the replaced node; `bl_idname` is dropped before
/// assignment, the rest are copied onto the duplicate of the active node.
pub const PROPS_TO_COPY: &[&str] = &["bl_idname", "name", "location", "height", "width"];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub parent: Option<String>,
    pub location: (f32, f32),
    pub height: f32,
    pub width: f32,
}

/// One replacement step: duplicate the active node, copy these
/// properties from the old node, transfer its links, remove it, rename
/// the duplicate back and restore parent/location.
#[derive(Debug, Clone, PartialEq)]
pub struct Replacement {
    pub old_name: String,
    pub new_name: String,
    pub location: (f32, f32),
    pub height: f32,
    pub width: f32,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished { replacements: Vec<Replacement>, info_messages: Vec<String> },
    /// Error: selected nodes are not of the same type as the active node.
    Cancelled { error: String },
}

/// Poll: active node exists, at least two selected, active is not a frame.
pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            active_selected: bool, active_type: &str, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && active_selected
        && selected >= 2 && active_type != "FRAME"
}

/// Mirror of `execute`. `selected` is in selection order with the active
/// node first among same-type nodes (upstream iterates `valid_nodes[1:]`,
/// assuming the active node heads that list). All selected nodes are
/// deselected first; at the end the original is reselected and active.
pub fn execute(active: &Node, selected: &[Node]) -> Outcome {
    let valid: Vec<&Node> = selected.iter().filter(|n| n.node_type == active.node_type).collect();
    if valid.len() <= 1 {
        return Outcome::Cancelled { error: format!(
            "Selected nodes are not of the same type as {}", active.name) };
    }
    let mut messages = Vec::new();
    if valid.len() != selected.len() {
        let mut invalid: Vec<&str> = selected.iter()
            .filter(|n| n.node_type != active.node_type).map(|n| n.name.as_str()).collect();
        invalid.sort_unstable();
        messages.push(format!("Ignored {} (not of the same type as {})",
            invalid.join(", "), active.name));
    }
    let replacements: Vec<Replacement> = valid[1..].iter().map(|node| Replacement {
        old_name: node.name.clone(),
        new_name: node.name.clone(),
        location: node.location,
        height: node.height,
        width: node.width,
        parent: node.parent.clone(),
    }).collect();
    let success: Vec<&str> = replacements.iter().map(|r| r.new_name.as_str()).collect();
    messages.push(format!("Successfully copied attributes from {} to {}",
        active.name, success.join(", ")));
    Outcome::Finished { replacements, info_messages: messages }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, ty: &str) -> Node {
        Node { name: name.into(), node_type: ty.into(), parent: None,
            location: (0.0, 0.0), height: 100.0, width: 140.0 }
    }
    #[test]
    fn mixed_types_report_ignored() {
        let active = node("A", "MATH");
        let sel = vec![node("A", "MATH"), node("B", "MATH"), node("C", "MIX_RGB")];
        match execute(&active, &sel) {
            Outcome::Finished { replacements, info_messages } => {
                assert_eq!(replacements.len(), 1);
                assert!(info_messages[0].contains("Ignored C"));
            }
            Outcome::Cancelled { .. } => panic!("expected success"),
        }
    }
    #[test]
    fn no_same_type_peer_cancels() {
        let active = node("A", "MATH");
        assert!(matches!(execute(&active, &[node("A", "MATH"), node("C", "MIX_RGB")]),
            Outcome::Cancelled { .. }));
    }
}
