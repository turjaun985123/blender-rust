//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/detach_outputs.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_detach_outputs";
pub const BL_LABEL: &str = "Detach Outputs";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// bpy operators invoked by `execute`, in order.
pub const INVOKED_OPERATORS: &[&str] = &[
    "node.duplicate_move_keep_inputs",
    "node.select_all (DESELECT)",
    "node.delete_reconnect",
    "transform.translate (INVOKE_DEFAULT)",
];

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// One step of the detach sequence over named nodes.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Duplicate selected nodes keeping their input links; the copies
    /// become the new selection.
    DuplicateKeepInputs(Vec<String>),
    DeselectAll,
    Select(Vec<String>),
    /// Delete selected originals, reconnecting around them, so the
    /// copies keep inputs but lose the originals' output links.
    DeleteReconnect,
    /// Interactive translate of the copies.
    TranslateInteractive,
}

/// Mirror of `execute`: duplicate keeping inputs, delete the originals
/// with reconnect, then grab-move the copies. Always `FINISHED`.
pub fn execute(selected: &[String]) -> Vec<Step> {
    let copies: Vec<String> = selected.iter().map(|n| format!("{}.001", n)).collect();
    vec![
        Step::DuplicateKeepInputs(selected.to_vec()),
        Step::DeselectAll,
        Step::Select(selected.to_vec()),
        Step::DeleteReconnect,
        Step::DeselectAll,
        Step::Select(copies),
        Step::TranslateInteractive,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_detaches_and_grabs_copies() {
        let steps = execute(&["Mix".to_string()]);
        assert_eq!(steps.len(), 7);
        assert_eq!(steps[5], Step::Select(vec!["Mix.001".to_string()]));
        assert_eq!(steps[6], Step::TranslateInteractive);
    }
}
