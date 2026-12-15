//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/reset_selected.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_reset_nodes";
pub const BL_LABEL: &str = "Reset Nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const PROPS_TO_COPY: &[&str] = &["bl_idname", "name", "location", "height", "width"];
pub const GROUP_NODE_TYPES: &[&str] =
    &["CompositorNodeGroup", "GeometryNodeGroup", "ShaderNodeGroup"];
/// Zone input/output pairs are ignored: replacing one side would break
/// the zone (upstream TODO notes pairing APIs could reconstruct it).
pub const ZONE_NODE_TYPES: &[&str] = &[
    "GeometryNodeRepeatInput", "GeometryNodeRepeatOutput", "NodeClosureInput",
    "NodeClosureOutput", "GeometryNodeSimulationInput", "GeometryNodeSimulationOutput",
    "GeometryNodeForeachGeometryElementInput", "GeometryNodeForeachGeometryElementOutput",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub bl_idname: String,
    pub select: bool,
    pub parent: Option<String>,
    pub location: (f32, f32),
    pub height: f32,
    pub width: f32,
}

pub fn is_frame_node(node: &Node) -> bool { node.bl_idname == "NodeFrame" }

pub fn ignore_node(node: &Node) -> bool {
    GROUP_NODE_TYPES.contains(&node.bl_idname.as_str())
        || ZONE_NODE_TYPES.contains(&node.bl_idname.as_str())
        || node.bl_idname == "NodeFrame" || node.bl_idname == "NodeReroute"
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// One reset step: create a fresh node of the same type, copy
/// name/location/height/width, transfer links, remove the old node,
/// rename back, restore parent and location, leave it deselected.
#[derive(Debug, Clone, PartialEq)]
pub struct Replacement {
    pub name: String,
    pub bl_idname: String,
    pub location: (f32, f32),
    pub height: f32,
    pub width: f32,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished {
        replacements: Vec<Replacement>,
        info_messages: Vec<String>,
        /// Names reselected afterwards (all originally selected names,
        /// including ignored nodes, which still exist).
        reselected: Vec<String>,
        /// Active node restored when it was selected.
        active: Option<String>,
    },
    /// Error "No valid node(s) in selection".
    Cancelled,
}

/// Mirror of `execute`.
pub fn execute(selected: &[Node], active_name: Option<&str>) -> Outcome {
    let active_node_name = active_name.and_then(|name|
        selected.iter().find(|n| n.name == name && n.select).map(|_| name.to_string()));
    let valid: Vec<&Node> = selected.iter().filter(|n| !ignore_node(n)).collect();
    if valid.is_empty() { return Outcome::Cancelled; }
    let mut messages = Vec::new();
    if valid.len() != selected.len() {
        let ignored: Vec<&str> = selected.iter().filter(|n| ignore_node(n))
            .map(|n| n.name.as_str()).collect();
        messages.push(format!("Ignored {}", ignored.join(", ")));
    }
    let replacements: Vec<Replacement> = valid.iter().map(|node| Replacement {
        name: node.name.clone(), bl_idname: node.bl_idname.clone(),
        location: node.location, height: node.height, width: node.width,
        parent: node.parent.clone(),
    }).collect();
    let success: Vec<&str> = replacements.iter().map(|r| r.name.as_str()).collect();
    messages.push(format!("Successfully reset {}", success.join(", ")));
    Outcome::Finished {
        replacements,
        info_messages: messages,
        reselected: selected.iter().map(|n| n.name.clone()).collect(),
        active: active_node_name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, bl: &str) -> Node {
        Node { name: name.into(), bl_idname: bl.into(), select: true, parent: None,
            location: (0.0, 0.0), height: 100.0, width: 140.0 }
    }
    #[test]
    fn group_and_zone_nodes_ignored() {
        let sel = vec![node("M", "ShaderNodeMath"), node("G", "ShaderNodeGroup"),
                       node("Z", "GeometryNodeRepeatInput")];
        match execute(&sel, Some("M")) {
            Outcome::Finished { replacements, active, .. } => {
                assert_eq!(replacements.len(), 1);
                assert_eq!(active.as_deref(), Some("M"));
            }
            Outcome::Cancelled => panic!("expected reset"),
        }
    }
    #[test]
    fn only_ignored_cancels() {
        assert_eq!(execute(&[node("F", "NodeFrame")], None), Outcome::Cancelled);
    }
}
