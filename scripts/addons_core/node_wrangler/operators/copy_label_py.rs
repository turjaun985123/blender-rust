//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/copy_label.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_copy_label";
pub const BL_LABEL: &str = "Copy Label";
pub const BL_DESCRIPTION: &str = "Copy label from active to selected nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const OPTION_ITEMS: &[(&str, &str, &str)] = &[
    ("FROM_ACTIVE", "From Active", "From active node"),
    ("FROM_NODE", "From Node", "From node linked to selected node"),
    ("FROM_SOCKET", "From Socket", "From socket linked to selected node"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyOption { FromActive, FromNode, FromSocket }

#[derive(Debug, Clone, PartialEq)]
pub struct InputLink {
    pub from_node_label: String,
    pub from_socket_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub label: String,
    pub select: bool,
    /// First link of each input socket, `None` when unlinked.
    pub input_first_links: Vec<Option<InputLink>>,
}

/// Poll requires at least two selected nodes.
pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 2
}

/// Mirror of `execute`: returns (node name, new label) assignments.
/// Always `FINISHED` upstream, even when nothing changes.
pub fn execute(nodes: &[Node], active_name: Option<&str>, option: CopyOption)
    -> Vec<(String, String)> {
    let mut out = Vec::new();
    match option {
        CopyOption::FromActive => {
            if let Some(active) = active_name.and_then(|n| nodes.iter().find(|x| x.name == n)) {
                for node in nodes.iter().filter(|n| n.select && n.name != active.name) {
                    out.push((node.name.clone(), active.label.clone()));
                }
            }
        }
        CopyOption::FromNode | CopyOption::FromSocket => {
            for node in nodes.iter().filter(|n| n.select) {
                for link in node.input_first_links.iter().flatten() {
                    let label = if option == CopyOption::FromNode {
                        link.from_node_label.clone()
                    } else { link.from_socket_name.clone() };
                    out.push((node.name.clone(), label));
                    break;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, label: &str) -> Node {
        Node { name: name.into(), label: label.into(), select: true, input_first_links: vec![] }
    }
    #[test]
    fn from_active_skips_active() {
        let nodes = vec![node("A", "Hero"), node("B", "")];
        assert_eq!(execute(&nodes, Some("A"), CopyOption::FromActive),
            vec![("B".to_string(), "Hero".to_string())]);
    }
    #[test]
    fn from_socket_uses_first_linked_input() {
        let mut b = node("B", "");
        b.input_first_links = vec![None, Some(InputLink {
            from_node_label: "Src".into(), from_socket_name: "Color".into() })];
        assert_eq!(execute(&[b], None, CopyOption::FromSocket)[0].1, "Color");
    }
}
