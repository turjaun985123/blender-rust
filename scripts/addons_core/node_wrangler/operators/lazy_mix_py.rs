//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/lazy_mix.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_lazy_mix";
pub const BL_LABEL: &str = "Mix Nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// Draw-handler mode passed to the outline callback.
pub const DRAW_MODE: &str = "MIX";
/// Scene properties used as modal state (`NWBusyDrawing` holds the
/// source node name, empty when idle, `STOP` when disarmed).
pub const SCENE_PROPS: &[&str] = &["NWBusyDrawing", "NWLazySource", "NWLazyTarget"];
/// Merge invoked on release: `node.nw_merge_nodes(mode="MIX", merge_type="AUTO")`.
pub const MERGE_MODE: &str = "MIX";
pub const MERGE_TYPE: &str = "AUTO";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind { MouseMove, RightMouseRelease, Escape, Other }

#[derive(Debug, Clone, PartialEq)]
pub enum ModalResult {
    RunningModal,
    /// Released over a different node: select both and merge.
    FinishedMerge { source: String, target: String },
    /// Released over the source itself (or no target): finish, no merge.
    FinishedNoMerge,
    Cancelled,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_not_empty: bool) -> bool {
    is_node_editor && has_tree && !tree_is_library && tree_not_empty
}

/// `invoke`: only in a node editor; registers the POST_PIXEL draw
/// handler and the modal handler, resets the mouse path.
pub fn invoke(area_type: &str) -> Result<&'static str, &'static str> {
    if area_type != "NODE_EDITOR" {
        Err("Active editor should be a node editor for the operator to run")
    } else { Ok("RUNNING_MODAL") }
}

/// Resolve the source node for a modal step: when not busy drawing it
/// is the node under the mouse (and becomes the busy marker); when the
/// marker names a node that node is the source; `STOP` means none.
pub fn resolve_source(busy_drawing: &str, node_under_mouse: Option<&str>)
    -> (Option<String>, String) {
    if busy_drawing.is_empty() {
        match node_under_mouse {
            Some(name) => (Some(name.to_string()), name.to_string()),
            None => (None, String::new()),
        }
    } else if busy_drawing != "STOP" {
        (Some(busy_drawing.to_string()), busy_drawing.to_string())
    } else {
        (None, busy_drawing.to_string())
    }
}

/// Mirror of one `modal` step. Upstream also tags the area for redraw,
/// records source/target scene props, appends mouse positions on move,
/// and removes the draw handler on release/escape. Note it dereferences
/// the node under the mouse unconditionally for `NWLazyTarget`, so a
/// modal step with no node under the mouse would fail upstream; here
/// that is `target: None` and simply cannot merge.
pub fn modal(busy_drawing: &str, node_under_mouse: Option<&str>, event: EventKind)
    -> (ModalResult, String) {
    let (source, busy) = resolve_source(busy_drawing, node_under_mouse);
    match event {
        EventKind::MouseMove | EventKind::Other => (ModalResult::RunningModal, busy),
        EventKind::Escape => (ModalResult::Cancelled, busy),
        EventKind::RightMouseRelease => {
            let result = match (&source, node_under_mouse) {
                (Some(src), Some(dst)) if src != dst => ModalResult::FinishedMerge {
                    source: src.clone(), target: dst.to_string() },
                _ => ModalResult::FinishedNoMerge,
            };
            (result, String::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_over_other_node_merges() {
        let (r, busy) = modal("A", Some("B"), EventKind::RightMouseRelease);
        assert_eq!(r, ModalResult::FinishedMerge { source: "A".into(), target: "B".into() });
        assert_eq!(busy, "");
    }
    #[test]
    fn release_over_self_and_escape() {
        assert_eq!(modal("A", Some("A"), EventKind::RightMouseRelease).0,
            ModalResult::FinishedNoMerge);
        assert_eq!(modal("A", Some("B"), EventKind::Escape).0, ModalResult::Cancelled);
        assert!(invoke("VIEW_3D").is_err());
    }
}
