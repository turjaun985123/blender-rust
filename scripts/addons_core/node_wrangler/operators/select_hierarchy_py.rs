//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/select_hierarchy.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_select_parent_child";
pub const BL_LABEL: &str = "Select Parent or Children";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const PARENT_DESC: &str = "Select frame containing the selected nodes";
pub const CHILD_DESC: &str = "Select members of the selected frame";
pub const OPTION_ITEMS: &[(&str, &str, &str)] = &[
    ("PARENT", "Select Parent", PARENT_DESC),
    ("CHILD", "Select Children", CHILD_DESC),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchyOption { Parent, Child }

/// Dynamic operator description per option.
pub fn description(option: HierarchyOption) -> &'static str {
    match option { HierarchyOption::Parent => PARENT_DESC, HierarchyOption::Child => CHILD_DESC }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub select: bool,
    pub parent: Option<String>,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// Mirror of `execute`: additionally select parents (frames) of the
/// selection, or direct children of selected frames. Returns the full
/// resulting selection; always `FINISHED`.
pub fn execute(nodes: &[Node], option: HierarchyOption) -> Vec<String> {
    let mut selected: Vec<String> = nodes.iter().filter(|n| n.select)
        .map(|n| n.name.clone()).collect();
    let originally: Vec<&Node> = nodes.iter().filter(|n| n.select).collect();
    for node in originally {
        match option {
            HierarchyOption::Parent => {
                if let Some(parent) = &node.parent {
                    if !selected.contains(parent) { selected.push(parent.clone()); }
                }
            }
            HierarchyOption::Child => {
                for child in nodes.iter().filter(|n| n.parent.as_deref() == Some(&node.name)) {
                    if !selected.contains(&child.name) { selected.push(child.name.clone()); }
                }
            }
        }
    }
    selected
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, select: bool, parent: Option<&str>) -> Node {
        Node { name: name.into(), select, parent: parent.map(|s| s.to_string()) }
    }
    #[test]
    fn parent_and_child() {
        let nodes = vec![node("F", false, None), node("A", true, Some("F")),
                         node("B", false, Some("F"))];
        assert_eq!(execute(&nodes, HierarchyOption::Parent), vec!["A", "F"]);
        let nodes = vec![node("F", true, None), node("A", false, Some("F"))];
        assert_eq!(execute(&nodes, HierarchyOption::Child), vec!["F", "A"]);
    }
}
