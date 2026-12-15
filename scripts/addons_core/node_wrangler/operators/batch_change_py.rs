//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/batch_change.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_batch_change";
pub const BL_LABEL: &str = "Batch Change";
pub const BL_DESCRIPTION: &str = "Batch change blend type and math operation";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// Enum properties: `blend_type` items are the Mix blend types plus the
/// navigation entries, `operation` the Math operations plus navigation.
/// Translation contexts are `color` and `id_nodetree` respectively.
pub const BLEND_TYPE_TRANSLATION_CONTEXT: &str = "color";
pub const OPERATION_TRANSLATION_CONTEXT: &str = "id_nodetree";
pub const NAV_ITEMS: &[(&str, &str, &str)] = &[
    ("CURRENT", "Current", "Leave at current state"),
    ("NEXT", "Next", "Next blend type/operation"),
    ("PREV", "Prev", "Previous blend type/operation"),
];
pub const POLL_TREE_TYPES: &[&str] =
    &["ShaderNodeTree", "CompositorNodeTree", "TextureNodeTree", "GeometryNodeTree"];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub bl_idname: String,
    /// `data_type` for `ShaderNodeMix`, empty otherwise.
    pub data_type: String,
    pub blend_type: String,
    pub operation: String,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_type: &str, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library
        && POLL_TREE_TYPES.contains(&tree_type) && selected >= 1
}

fn is_nav(value: &str) -> bool { NAV_ITEMS.iter().any(|(id, _, _)| *id == value) }

/// Resolve a possibly-navigation value against an enum item list,
/// wrapping at both ends exactly like upstream. `CURRENT` and direct
/// values pass through; unknown current values yield `None` (upstream
/// would raise `IndexError`).
pub fn resolve(value: &str, current: &str, items: &[&str]) -> Option<String> {
    if !is_nav(value) { return Some(value.to_string()); }
    if value == "CURRENT" { return Some(current.to_string()); }
    let index = items.iter().position(|item| *item == current)?;
    let next = if value == "NEXT" {
        if index == items.len() - 1 { items[0] } else { items[index + 1] }
    } else if index == 0 { items[items.len() - 1] } else { items[index - 1] };
    Some(next.to_string())
}

pub fn is_mix_node(node: &Node) -> bool {
    node.node_type == "MIX_RGB"
        || (node.bl_idname == "ShaderNodeMix" && node.data_type == "RGBA")
}
pub fn is_math_node(node: &Node) -> bool {
    node.node_type == "MATH" || node.bl_idname == "ShaderNodeMath"
}

/// Mirror of `execute`: returns (node name, new blend type, new
/// operation) for every selected node; unchanged fields repeat the
/// current value. Always `FINISHED` upstream.
pub fn execute(selected: &[Node], blend_type: &str, operation: &str,
               blend_types: &[&str], operations: &[&str])
    -> Vec<(String, String, String)> {
    selected.iter().map(|node| {
        let new_blend = if is_mix_node(node) {
            resolve(blend_type, &node.blend_type, blend_types)
                .unwrap_or_else(|| node.blend_type.clone())
        } else { node.blend_type.clone() };
        let new_op = if is_math_node(node) {
            resolve(operation, &node.operation, operations)
                .unwrap_or_else(|| node.operation.clone())
        } else { node.operation.clone() };
        (node.name.clone(), new_blend, new_op)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn next_and_prev_wrap() {
        let items = ["MIX", "ADD", "MULTIPLY"];
        assert_eq!(resolve("NEXT", "MULTIPLY", &items).as_deref(), Some("MIX"));
        assert_eq!(resolve("PREV", "MIX", &items).as_deref(), Some("MULTIPLY"));
        assert_eq!(resolve("CURRENT", "ADD", &items).as_deref(), Some("ADD"));
        assert_eq!(resolve("ADD", "MIX", &items).as_deref(), Some("ADD"));
    }
    #[test]
    fn only_matching_node_kinds_change() {
        let mix = Node { name: "M".into(), node_type: "MIX_RGB".into(),
            bl_idname: "ShaderNodeMix".into(), data_type: "RGBA".into(),
            blend_type: "MIX".into(), operation: "ADD".into() };
        let out = execute(&[mix], "NEXT", "NEXT", &["MIX", "ADD"], &["ADD", "SUBTRACT"]);
        assert_eq!(out[0].1, "ADD");
        assert_eq!(out[0].2, "ADD");
    }
}
