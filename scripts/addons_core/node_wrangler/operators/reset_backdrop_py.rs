//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/reset_backdrop.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_bg_reset";
pub const BL_LABEL: &str = "Reset Backdrop";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const POLL_TREE_TYPES: &[&str] = &["CompositorNodeTree"];

/// Backdrop state of the node editor space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Backdrop {
    pub zoom: f32,
    pub offset: (f32, f32),
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, tree_type: &str)
    -> bool {
    is_node_editor && has_tree && !tree_is_library && POLL_TREE_TYPES.contains(&tree_type)
}

/// Mirror of `execute`: zoom back to 1, offset back to (0, 0).
pub fn execute(_backdrop: Backdrop) -> Backdrop {
    Backdrop { zoom: 1.0, offset: (0.0, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resets_zoom_and_offset() {
        assert_eq!(execute(Backdrop { zoom: 2.5, offset: (10.0, -4.0) }),
            Backdrop { zoom: 1.0, offset: (0.0, 0.0) });
    }
}
