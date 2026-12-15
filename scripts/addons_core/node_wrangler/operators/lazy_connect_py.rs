//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/lazy_connect.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_lazy_connect";
pub const BL_LABEL: &str = "Lazy Connect";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// Helper operators and menus defined in this file.
pub const CALL_INPUTS_MENU_IDNAME: &str = "node.lazy_connect_call_inputs_menu";
pub const MAKE_LINK_IDNAME: &str = "node.lazy_connect_make_link";
pub const OUTPUTS_MENU_IDNAME: &str = "NODE_MT_lazy_connect_outputs";
pub const INPUTS_MENU_IDNAME: &str = "NODE_MT_lazy_connect_inputs";
/// Draw modes: plain link, or link with socket menu.
pub const DRAW_MODE_LINK: &str = "LINK";
pub const DRAW_MODE_LINK_MENU: &str = "LINKMENU";
pub const SCENE_PROPS: &[&str] =
    &["NWBusyDrawing", "NWLazySource", "NWLazyTarget", "NWSourceSocket"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind { MouseMove, RightMouseRelease, Escape, Other }

#[derive(Debug, Clone, PartialEq)]
pub enum ReleaseAction {
    /// Autolink source to target (see utils `autolink`); force update
    /// when it succeeds.
    AutoLink { source: String, target: String },
    /// Open the outputs menu (several enabled outputs, target has inputs).
    CallOutputsMenu,
    /// Single enabled output: go straight to the inputs menu operator
    /// with `from_socket = 0`.
    CallInputsMenu { from_socket: usize },
    /// Same node, or missing source/target: finish without linking.
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModalResult {
    RunningModal,
    Finished(ReleaseAction),
    Cancelled,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_not_empty: bool) -> bool {
    is_node_editor && has_tree && !tree_is_library && tree_not_empty
}

/// `invoke`: node editor only; the node under the mouse (if any)
/// becomes the busy-drawing source; draw handler mode follows
/// `with_menu`.
pub fn invoke(area_type: &str, with_menu: bool, node_under_mouse: Option<&str>)
    -> Result<(&'static str, String), &'static str> {
    if area_type != "NODE_EDITOR" {
        return Err("Active editor should be a node editor for the operator to run");
    }
    Ok((if with_menu { DRAW_MODE_LINK_MENU } else { DRAW_MODE_LINK },
        node_under_mouse.unwrap_or("").to_string()))
}

pub fn resolve_source(busy_drawing: &str, node_under_mouse: Option<&str>)
    -> (Option<String>, String) {
    if busy_drawing.is_empty() {
        match node_under_mouse {
            Some(name) => (Some(name.to_string()), name.to_string()),
            None => (None, String::new()),
        }
    } else if busy_drawing != "STOP" {
        (Some(busy_drawing.to_string()), busy_drawing.to_string())
    } else { (None, busy_drawing.to_string()) }
}

/// Mirror of one `modal` step. On release the draw handler is removed,
/// selection is temporarily replaced by source+target while linking
/// (then restored), and the busy marker is cleared. Upstream
/// dereferences the node under the mouse for `NWLazyTarget`
/// unconditionally; `None` here simply cannot link.
pub fn modal(busy_drawing: &str, node_under_mouse: Option<&str>, event: EventKind,
             with_menu: bool, source_enabled_outputs: usize, target_input_count: usize)
    -> (ModalResult, String) {
    let (source, busy) = resolve_source(busy_drawing, node_under_mouse);
    match event {
        EventKind::MouseMove | EventKind::Other => (ModalResult::RunningModal, busy),
        EventKind::Escape => (ModalResult::Cancelled, busy),
        EventKind::RightMouseRelease => {
            let action = match (&source, node_under_mouse) {
                (Some(src), Some(dst)) if src != dst => {
                    if with_menu {
                        if source_enabled_outputs > 1 && target_input_count > 0 {
                            ReleaseAction::CallOutputsMenu
                        } else if source_enabled_outputs == 1 {
                            ReleaseAction::CallInputsMenu { from_socket: 0 }
                        } else { ReleaseAction::None }
                    } else {
                        ReleaseAction::AutoLink { source: src.clone(), target: dst.to_string() }
                    }
                }
                _ => ReleaseAction::None,
            };
            (ModalResult::Finished(action), String::new())
        }
    }
}

/// `NODE_OT_lazy_connect_call_inputs_menu.execute`: remember the chosen
/// output in `NWSourceSocket`, then open the inputs menu when the
/// target has several inputs, or link directly to its only input.
#[derive(Debug, Clone, PartialEq)]
pub enum CallInputsAction {
    OpenInputsMenu,
    LinkDirect { from_socket: usize, to_socket: usize },
    None,
}
pub fn call_inputs_menu(from_socket: usize, target_input_count: usize) -> CallInputsAction {
    if target_input_count > 1 { CallInputsAction::OpenInputsMenu }
    else if target_input_count == 1 {
        CallInputsAction::LinkDirect { from_socket, to_socket: 0 }
    } else { CallInputsAction::None }
}

/// `NODE_OT_lazy_connect_make_link.execute`: link the chosen sockets
/// and force an update.
pub fn make_link(from_socket: usize, to_socket: usize) -> (usize, usize) {
    (from_socket, to_socket)
}

/// One menu row: operator idname, label, icon, socket index property.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuRow {
    pub operator: &'static str,
    pub text: String,
    pub icon: String,
    pub socket_index: usize,
}

/// Outputs menu draw: header label "From Socket" (RADIOBUT_OFF), then
/// one row per enabled output with its socket icon.
pub fn outputs_menu_rows(outputs: &[(String, bool, String)]) -> Vec<MenuRow> {
    outputs.iter().enumerate().filter(|(_, (_, enabled, _))| *enabled)
        .map(|(i, (name, _, icon))| MenuRow { operator: CALL_INPUTS_MENU_IDNAME,
            text: name.clone(), icon: icon.clone(), socket_index: i }).collect()
}

/// Inputs menu draw: header label "To Socket" (FORWARD), then one row
/// per enabled input carrying `from_socket` (the stored source socket)
/// and its own index as `to_socket`.
pub fn inputs_menu_rows(inputs: &[(String, bool, String)]) -> Vec<MenuRow> {
    inputs.iter().enumerate().filter(|(_, (_, enabled, _))| *enabled)
        .map(|(i, (name, _, icon))| MenuRow { operator: MAKE_LINK_IDNAME,
            text: name.clone(), icon: icon.clone(), socket_index: i }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_actions() {
        let (r, _) = modal("A", Some("B"), EventKind::RightMouseRelease, false, 2, 2);
        assert_eq!(r, ModalResult::Finished(ReleaseAction::AutoLink {
            source: "A".into(), target: "B".into() }));
        let (r, _) = modal("A", Some("B"), EventKind::RightMouseRelease, true, 2, 2);
        assert_eq!(r, ModalResult::Finished(ReleaseAction::CallOutputsMenu));
        let (r, _) = modal("A", Some("B"), EventKind::RightMouseRelease, true, 1, 2);
        assert_eq!(r, ModalResult::Finished(ReleaseAction::CallInputsMenu { from_socket: 0 }));
    }
    #[test]
    fn menus_skip_disabled_sockets() {
        let rows = outputs_menu_rows(&[("Color".into(), true, "i1".into()),
                                       ("Alpha".into(), false, "i2".into())]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].socket_index, 0);
    }
}
