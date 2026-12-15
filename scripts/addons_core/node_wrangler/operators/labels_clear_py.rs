//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/labels_clear.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 41;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_clear_label";
pub const BL_LABEL: &str = "Clear Label";
pub const BL_DESCRIPTION: &str = "Clear labels on selected nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// The `option` BoolProperty has no name/description/default upstream;
/// when true, `invoke` skips the confirm dialog.

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invoke { ExecuteNow, ConfirmDialog }

pub fn invoke(option: bool) -> Invoke {
    if option { Invoke::ExecuteNow } else { Invoke::ConfirmDialog }
}

/// Mirror of `execute`: clear the label of every selected node.
/// Returns (node name, new label) assignments; always `FINISHED`.
pub fn execute(nodes: &[(String, bool, String)]) -> Vec<(String, String)> {
    nodes.iter().filter(|(_, select, _)| *select)
        .map(|(name, _, _)| (name.clone(), String::new())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_selected_cleared() {
        let nodes = vec![("A".into(), true, "x".into()), ("B".into(), false, "y".into())];
        assert_eq!(execute(&nodes), vec![("A".to_string(), String::new())]);
        assert_eq!(invoke(false), Invoke::ConfirmDialog);
    }
}
