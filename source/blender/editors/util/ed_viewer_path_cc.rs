//! Rust equivalent of upstream `source/blender/editors/util/ed_viewer_path.cc`.
//! Viewer-path elements modeled as data; node-tree lookup over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_viewer_path.cc";
pub const ORIGINAL_LINES: u32 = 585;
pub const STATUS: &str = "written-partial: compute-context cache, depsgraph/editor activation side effects replaced by stand-in path model";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewerPathElem {
    Object { object: String },
    Modifier { modifier_uid: i32 },
    GroupNode { node_id: i32, tree: String },
    SimulationZone { node_id: i32 },
    RepeatZone { node_id: i32, iteration: i32 },
    ViewerNode { node_id: i32 },
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerPath { pub elems: Vec<ViewerPathElem> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerPathForGeometryNodesViewer {
    pub object: String,
    pub modifier_uid: i32,
    pub node_path: Vec<ViewerPathElem>,
    pub viewer_node_id: i32,
}
pub fn parse_object_only(path: &ViewerPath) -> Option<&str> {
    match path.elems.as_slice() {
        [ViewerPathElem::Object { object }] => Some(object),
        _ => None,
    }
}
/// Valid shape: Object, Modifier, then group/simulation/repeat elements,
/// ending in the viewer node.
pub fn parse_geometry_nodes_viewer(path: &ViewerPath)
    -> Option<ViewerPathForGeometryNodesViewer> {
    let (object, modifier_uid, rest) = match path.elems.as_slice() {
        [ViewerPathElem::Object { object },
         ViewerPathElem::Modifier { modifier_uid }, rest @ ..] =>
            (object.clone(), *modifier_uid, rest),
        _ => return None,
    };
    let (last, middle) = rest.split_last()?;
    let viewer_node_id = match last {
        ViewerPathElem::ViewerNode { node_id } => *node_id,
        _ => return None,
    };
    if !middle.iter().all(|e| matches!(e,
        ViewerPathElem::GroupNode { .. } | ViewerPathElem::SimulationZone { .. }
        | ViewerPathElem::RepeatZone { .. })) { return None; }
    Some(ViewerPathForGeometryNodesViewer {
        object, modifier_uid, node_path: middle.to_vec(), viewer_node_id })
}
#[derive(Clone, Debug, Default)]
pub struct SceneState {
    pub objects: Vec<String>,
    /// (object, modifier_uid) pairs that still exist.
    pub modifiers: Vec<(String, i32)>,
    /// Node ids present in the relevant trees.
    pub node_ids: Vec<i32>,
    pub active_viewer_path: Option<ViewerPath>,
}
pub fn exists_geometry_nodes_viewer(state: &SceneState,
                                    parsed: &ViewerPathForGeometryNodesViewer) -> bool {
    state.objects.contains(&parsed.object)
        && state.modifiers.contains(&(parsed.object.clone(), parsed.modifier_uid))
        && state.node_ids.contains(&parsed.viewer_node_id)
        && parsed.node_path.iter().all(|e| match e {
            ViewerPathElem::GroupNode { node_id, .. }
            | ViewerPathElem::SimulationZone { node_id }
            | ViewerPathElem::RepeatZone { node_id, .. } => state.node_ids.contains(node_id),
            _ => false,
        })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateActiveResult { StillActive, Updated, NotActive }
/// If the path still parses and exists it stays; a repeat-zone iteration
/// drift is corrected in place (Updated); anything else is NotActive.
pub fn update_active_geometry_nodes_viewer(state: &SceneState, path: &mut ViewerPath)
    -> UpdateActiveResult {
    let parsed = match parse_geometry_nodes_viewer(path) {
        Some(p) => p, None => return UpdateActiveResult::NotActive,
    };
    if !exists_geometry_nodes_viewer(state, &parsed) { return UpdateActiveResult::NotActive; }
    if let Some(active) = &state.active_viewer_path {
        if active == path { return UpdateActiveResult::StillActive; }
        if let Some(active_parsed) = parse_geometry_nodes_viewer(active) {
            if active_parsed.object == parsed.object
                && active_parsed.viewer_node_id == parsed.viewer_node_id {
                *path = active.clone();
                return UpdateActiveResult::Updated;
            }
        }
        return UpdateActiveResult::NotActive;
    }
    UpdateActiveResult::StillActive
}
/// Build the path an editor would store when a geometry node is activated.
pub fn viewer_path_for_geometry_node(object: &str, modifier_uid: i32,
                                     node_path: &[ViewerPathElem], viewer_node_id: i32)
    -> ViewerPath {
    let mut elems = vec![ViewerPathElem::Object { object: object.into() },
                         ViewerPathElem::Modifier { modifier_uid }];
    elems.extend(node_path.iter().cloned());
    elems.push(ViewerPathElem::ViewerNode { node_id: viewer_node_id });
    ViewerPath { elems }
}
pub fn activate_geometry_node(state: &mut SceneState, object: &str, modifier_uid: i32,
                              node_path: &[ViewerPathElem], viewer_node_id: i32) {
    state.active_viewer_path =
        Some(viewer_path_for_geometry_node(object, modifier_uid, node_path, viewer_node_id));
}
pub fn find_geometry_nodes_viewer<'a>(path: &ViewerPath, editor_node_ids: &'a [i32])
    -> Option<&'a i32> {
    let parsed = parse_geometry_nodes_viewer(path)?;
    editor_node_ids.iter().find(|id| **id == parsed.viewer_node_id)
}
/// Compute-context identity of an element, when it has one.
pub fn viewer_path_elem_for_compute_context(elem: &ViewerPathElem) -> Option<String> {
    match elem {
        ViewerPathElem::GroupNode { node_id, tree } => Some(format!("group:{tree}:{node_id}")),
        ViewerPathElem::SimulationZone { node_id } => Some(format!("simulation:{node_id}")),
        ViewerPathElem::RepeatZone { node_id, iteration } =>
            Some(format!("repeat:{node_id}:{iteration}")),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn path() -> ViewerPath {
        viewer_path_for_geometry_node("Cube", 7,
            &[ViewerPathElem::GroupNode { node_id: 3, tree: "GN".into() }], 9)
    }
    fn state() -> SceneState {
        SceneState { objects: vec!["Cube".into()], modifiers: vec![("Cube".into(), 7)],
                     node_ids: vec![3, 9], active_viewer_path: None }
    }
    #[test] fn parse_and_exists() {
        let p = parse_geometry_nodes_viewer(&path()).unwrap();
        assert_eq!(p.viewer_node_id, 9);
        assert!(exists_geometry_nodes_viewer(&state(), &p));
        assert_eq!(parse_object_only(&ViewerPath { elems: vec![
            ViewerPathElem::Object { object: "Cube".into() }] }), Some("Cube"));
        assert_eq!(parse_object_only(&path()), None);
    }
    #[test] fn update_states() {
        let mut st = state(); let mut p = path();
        assert_eq!(update_active_geometry_nodes_viewer(&st, &mut p),
                   UpdateActiveResult::StillActive);
        activate_geometry_node(&mut st, "Cube", 7,
            &[ViewerPathElem::GroupNode { node_id: 3, tree: "GN".into() }], 9);
        assert_eq!(update_active_geometry_nodes_viewer(&st, &mut p),
                   UpdateActiveResult::StillActive);
        st.node_ids.clear();
        assert_eq!(update_active_geometry_nodes_viewer(&st, &mut p),
                   UpdateActiveResult::NotActive);
        assert_eq!(find_geometry_nodes_viewer(&path(), &[1, 9]), Some(&9));
    }
}
