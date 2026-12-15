//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/labels_modify.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_modify_labels";
pub const BL_LABEL: &str = "Modify Labels";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// StringProperties (attribute, UI name); all default to empty.
pub const PROPERTIES: &[(&str, &str)] = &[
    ("prepend", "Add to Beginning"),
    ("append", "Add to End"),
    ("replace_from", "Text to Replace"),
    ("replace_to", "Replace with"),
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModifyLabels {
    pub prepend: String,
    pub append: String,
    pub replace_from: String,
    pub replace_to: String,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// `invoke` resets prepend/append (and a stray `remove` attribute that
/// is not a declared property) and opens the properties dialog.
pub fn invoke() -> ModifyLabels { ModifyLabels::default() }

/// One label rewrite: prepend + label with all occurrences of
/// `replace_from` replaced by `replace_to` + append. An empty
/// `replace_from` follows Python `str.replace` semantics (insert
/// between every character); Rust `str::replace` matches that.
pub fn modify_label(label: &str, props: &ModifyLabels) -> String {
    format!("{}{}{}", props.prepend,
        label.replace(&props.replace_from, &props.replace_to), props.append)
}

/// Mirror of `execute` over selected nodes; always `FINISHED`.
pub fn execute(nodes: &[(String, bool, String)], props: &ModifyLabels)
    -> Vec<(String, String)> {
    nodes.iter().filter(|(_, select, _)| *select)
        .map(|(name, _, label)| (name.clone(), modify_label(label, props))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prepend_replace_append() {
        let props = ModifyLabels { prepend: "[".into(), append: "]".into(),
            replace_from: "old".into(), replace_to: "new".into() };
        assert_eq!(modify_label("old node", &props), "[new node]");
    }
}
