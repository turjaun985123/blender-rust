//! Viewer-path handling for Geometry Nodes viewers: activating a
//! viewer node, parsing a viewer path (object-only or full geometry
//! nodes viewer), finding/existence checks, updating the active
//! viewer, and compute-context <-> path-element conversion. Path
//! elements are stand-in records; parsing/matching is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_viewer_path.hh";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: node-tree/compute-context execution recorded via stand-in records";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewerPathElem {
    Object { object: u64 },
    Modifier { uid: i32 },
    NodeGroup { node_id: i32 },
    ViewerNode { node_id: i32, item_identifier: Option<i32> },
    SimulationZone { node_id: i32 },
    RepeatZone { node_id: i32 },
}
impl ViewerPathElem {
    pub fn node_id(&self) -> Option<i32> {
        match self {
            Self::NodeGroup { node_id } | Self::ViewerNode { node_id, .. }
            | Self::SimulationZone { node_id } | Self::RepeatZone { node_id } => Some(*node_id),
            Self::Object { .. } | Self::Modifier { .. } => None,
        }
    }
    /// Stable key used to derive a compute context for this element.
    pub fn compute_context_key(&self) -> String {
        match self {
            Self::Object { object } => format!("object:{object}"),
            Self::Modifier { uid } => format!("modifier:{uid}"),
            Self::NodeGroup { node_id } => format!("group:{node_id}"),
            Self::ViewerNode { node_id, item_identifier } =>
                format!("viewer:{node_id}:{}", item_identifier.unwrap_or(-1)),
            Self::SimulationZone { node_id } => format!("sim:{node_id}"),
            Self::RepeatZone { node_id } => format!("repeat:{node_id}"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerPath {
    pub elems: Vec<ViewerPathElem>,
}
impl ViewerPath {
    pub fn is_empty(&self) -> bool { self.elems.is_empty() }
    pub fn clear(&mut self) { self.elems.clear(); }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ViewerPathAction {
    ActivateGeometryNode { node_id: i32, item_identifier: Option<i32> },
    TagDepsgraphUpdate { object: u64 },
}

/// Activate a geometry-nodes viewer: rebuild the path as
/// object -> modifier -> node path -> viewer node.
pub fn activate_geometry_node(path: &mut ViewerPath, object: u64, modifier_uid: i32,
                              node_path: &[i32], viewer_node_id: i32,
                              item_identifier: Option<i32>) -> Vec<ViewerPathAction> {
    path.elems.clear();
    path.elems.push(ViewerPathElem::Object { object });
    path.elems.push(ViewerPathElem::Modifier { uid: modifier_uid });
    for &node_id in node_path {
        path.elems.push(ViewerPathElem::NodeGroup { node_id });
    }
    path.elems.push(ViewerPathElem::ViewerNode {
        node_id: viewer_node_id, item_identifier });
    vec![
        ViewerPathAction::ActivateGeometryNode {
            node_id: viewer_node_id, item_identifier },
        ViewerPathAction::TagDepsgraphUpdate { object },
    ]
}

pub fn parse_object_only(path: &ViewerPath) -> Option<u64> {
    match path.elems.as_slice() {
        [ViewerPathElem::Object { object }] => Some(*object),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerPathForGeometryNodesViewer {
    pub object: u64,
    pub modifier_uid: i32,
    pub node_path: Vec<ViewerPathElem>,
    pub viewer_node_id: i32,
    pub item_identifier: Option<i32>,
}

pub fn parse_geometry_nodes_viewer(path: &ViewerPath)
                                   -> Option<ViewerPathForGeometryNodesViewer> {
    let mut iter = path.elems.iter();
    let object = match iter.next()? {
        ViewerPathElem::Object { object } => *object,
        _ => return None,
    };
    let modifier_uid = match iter.next()? {
        ViewerPathElem::Modifier { uid } => *uid,
        _ => return None,
    };
    let rest: Vec<&ViewerPathElem> = iter.collect();
    let (last, node_path) = rest.split_last()?;
    let (viewer_node_id, item_identifier) = match last {
        ViewerPathElem::ViewerNode { node_id, item_identifier } =>
            (*node_id, *item_identifier),
        _ => return None,
    };
    Some(ViewerPathForGeometryNodesViewer {
        object, modifier_uid,
        node_path: node_path.iter().map(|e| (*e).clone()).collect(),
        viewer_node_id, item_identifier,
    })
}

/// Find the viewer node in a node-editor space stand-in: the space
/// must be editing the tree that contains the viewer node.
pub fn find_geometry_nodes_viewer(path: &ViewerPath, space_node_ids: &[i32]) -> Option<i32> {
    let parsed = parse_geometry_nodes_viewer(path)?;
    space_node_ids.contains(&parsed.viewer_node_id)
        .then_some(parsed.viewer_node_id)
}

pub fn exists_geometry_nodes_viewer(parsed: &ViewerPathForGeometryNodesViewer,
                                    existing_objects: &[u64],
                                    existing_viewer_nodes: &[i32]) -> bool {
    existing_objects.contains(&parsed.object)
        && existing_viewer_nodes.contains(&parsed.viewer_node_id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateActiveResult { StillActive, Updated, NotActive }

/// Reconcile the active viewer path with reality: keep it when the
/// viewer still exists, retarget to `fallback` when provided, else
/// clear and report not-active.
pub fn update_active_geometry_nodes_viewer(path: &mut ViewerPath,
                                           existing_objects: &[u64],
                                           existing_viewer_nodes: &[i32],
                                           fallback: Option<ViewerPath>)
                                           -> UpdateActiveResult {
    if let Some(parsed) = parse_geometry_nodes_viewer(path) {
        if exists_geometry_nodes_viewer(&parsed, existing_objects, existing_viewer_nodes) {
            return UpdateActiveResult::StillActive;
        }
    } else if path.is_empty() {
        return UpdateActiveResult::NotActive;
    }
    match fallback {
        Some(new_path) => { *path = new_path; UpdateActiveResult::Updated }
        None => { path.clear(); UpdateActiveResult::NotActive }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeContext {
    pub key: String,
    pub parent_key: Option<String>,
}
pub fn compute_context_for_viewer_path_elem(elem: &ViewerPathElem,
                                            parent: Option<&ComputeContext>)
                                            -> ComputeContext {
    ComputeContext {
        key: elem.compute_context_key(),
        parent_key: parent.map(|p| p.key.clone()),
    }
}
pub fn viewer_path_elem_for_compute_context(ctx: &ComputeContext) -> Option<ViewerPathElem> {
    let (kind, rest) = ctx.key.split_once(':')?;
    Some(match kind {
        "object" => ViewerPathElem::Object { object: rest.parse().ok()? },
        "modifier" => ViewerPathElem::Modifier { uid: rest.parse().ok()? },
        "group" => ViewerPathElem::NodeGroup { node_id: rest.parse().ok()? },
        "sim" => ViewerPathElem::SimulationZone { node_id: rest.parse().ok()? },
        "repeat" => ViewerPathElem::RepeatZone { node_id: rest.parse().ok()? },
        "viewer" => {
            let (node, item) = rest.split_once(':')?;
            let item: i32 = item.parse().ok()?;
            ViewerPathElem::ViewerNode {
                node_id: node.parse().ok()?,
                item_identifier: (item >= 0).then_some(item),
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activate_parse_update() {
        let mut path = ViewerPath::default();
        activate_geometry_node(&mut path, 7, 3, &[10, 11], 42, Some(5));
        assert_eq!(parse_object_only(&path), None);
        let parsed = parse_geometry_nodes_viewer(&path).unwrap();
        assert_eq!(parsed.object, 7);
        assert_eq!(parsed.viewer_node_id, 42);
        assert_eq!(find_geometry_nodes_viewer(&path, &[42]), Some(42));
        assert_eq!(update_active_geometry_nodes_viewer(
            &mut path, &[7], &[42], None), UpdateActiveResult::StillActive);
        assert_eq!(update_active_geometry_nodes_viewer(
            &mut path, &[7], &[], None), UpdateActiveResult::NotActive);
        assert!(path.is_empty());
    }
    #[test]
    fn compute_context_round_trip() {
        let elem = ViewerPathElem::ViewerNode { node_id: 42, item_identifier: Some(5) };
        let ctx = compute_context_for_viewer_path_elem(&elem, None);
        assert_eq!(viewer_path_elem_for_compute_context(&ctx), Some(elem));
    }
}
