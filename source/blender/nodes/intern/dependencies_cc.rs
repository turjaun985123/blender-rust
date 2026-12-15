// Rust port of `source/blender/nodes/intern/dependencies.cc` (upstream
// 7d892b4e). Evaluation dependencies gathered from a node tree: ID and
// object dependencies from socket defaults and node data, own-transform
// / active-camera / scene-render-params / time flags, recursing into
// node groups. IDs, sockets and nodes are stand-in records; the
// gathering rules and node-type tables mirror upstream.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/dependencies.cc";
pub const ORIGINAL_LINES: u32 = 330;
pub const STATUS: &str =
    "written-partial: real ID/node-tree runtime omitted (record stand-ins)";

/// Socket type ids (DNA_node_types.h).
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_INT: i32 = 6;
pub const SOCK_OBJECT: i32 = 8;
pub const SOCK_IMAGE: i32 = 9;
pub const SOCK_COLLECTION: i32 = 11;
pub const SOCK_TEXTURE: i32 = 12;
pub const SOCK_MATERIAL: i32 = 13;
pub const SOCK_FONT: i32 = 19;
pub const SOCK_SCENE: i32 = 20;
pub const SOCK_TEXT_ID: i32 = 21;
pub const SOCK_MASK: i32 = 22;
pub const SOCK_SOUND: i32 = 23;

/// ID types relevant here (`GS(id->name)` codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType {
    Object,
    Image,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdRef {
    pub session_uid: u32,
    pub id_type: IdType,
    /// Animated image (time dependency) when `id_type == Image`.
    pub image_is_animated: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectDependencyInfo {
    pub geometry: bool,
    pub transform: bool,
    pub camera_parameters: bool,
    pub pose: bool,
}

impl ObjectDependencyInfo {
    pub fn all() -> Self {
        Self { geometry: true, transform: true, camera_parameters: true, pose: true }
    }
    fn merge(&mut self, other: ObjectDependencyInfo) {
        self.geometry |= other.geometry;
        self.transform |= other.transform;
        self.camera_parameters |= other.camera_parameters;
        self.pose |= other.pose;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EvalDependencies {
    /// session_uid -> id
    pub ids: BTreeMap<u32, IdRef>,
    pub objects_info: BTreeMap<u32, ObjectDependencyInfo>,
    pub needs_own_transform: bool,
    pub needs_active_camera: bool,
    pub needs_scene_render_params: bool,
    pub time_dependent: bool,
}

impl EvalDependencies {
    pub fn add_generic_id(&mut self, id: Option<IdRef>) {
        if let Some(id) = id {
            self.ids.insert(id.session_uid, id);
        }
    }

    pub fn add_generic_id_full(&mut self, id: Option<IdRef>) {
        match id {
            Some(id) if id.id_type == IdType::Object => {
                self.add_object(Some(id), ObjectDependencyInfo::all())
            }
            other => self.add_generic_id(other),
        }
    }

    pub fn add_object(&mut self, object: Option<IdRef>, info: ObjectDependencyInfo) {
        let Some(object) = object else {
            return;
        };
        self.add_generic_id(Some(object));
        self.objects_info
            .entry(object.session_uid)
            .or_insert(info)
            .merge(info);
    }

    pub fn merge(&mut self, other: &EvalDependencies) {
        for id in other.ids.values() {
            self.add_generic_id(Some(*id));
        }
        for (uid, info) in &other.objects_info {
            if let Some(id) = other.ids.get(uid) {
                self.add_object(Some(*id), *info);
            }
        }
        self.needs_own_transform |= other.needs_own_transform;
        self.needs_active_camera |= other.needs_active_camera;
        self.needs_scene_render_params |= other.needs_scene_render_params;
        self.time_dependent |= other.time_dependent;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultInputType {
    None,
    SelfObject,
    SceneFrame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketStandIn {
    pub socket_type: i32,
    pub is_input: bool,
    pub is_logically_linked: bool,
    pub default_input_type: Option<DefaultInputType>,
    /// ID held in the socket default value, if any.
    pub default_id: Option<IdRef>,
}

pub fn is_used_default_input(socket: &SocketStandIn, ty: DefaultInputType) -> bool {
    socket.is_input
        && !socket.is_logically_linked
        && socket.default_input_type == Some(ty)
}

pub fn add_eval_dependencies_from_socket(socket: &SocketStandIn, deps: &mut EvalDependencies) {
    if socket.is_input && socket.is_logically_linked {
        return;
    }
    match socket.socket_type {
        SOCK_OBJECT => {
            if is_used_default_input(socket, DefaultInputType::SelfObject) {
                deps.needs_own_transform = true;
            } else if socket.default_id.is_some() {
                deps.add_object(socket.default_id, ObjectDependencyInfo::all());
            }
        }
        SOCK_COLLECTION | SOCK_MATERIAL | SOCK_TEXTURE | SOCK_IMAGE | SOCK_FONT
        | SOCK_SCENE | SOCK_TEXT_ID | SOCK_MASK | SOCK_SOUND => {
            deps.add_generic_id(socket.default_id);
        }
        SOCK_INT | SOCK_FLOAT => {
            if is_used_default_input(socket, DefaultInputType::SceneFrame) {
                deps.time_dependent = true;
            }
        }
        _ => {}
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeStandIn {
    pub idname: String,
    pub muted: bool,
    pub is_group: bool,
    pub node_id: Option<IdRef>,
    /// For Collection/Object Info: relative transform space.
    pub transform_space_relative: bool,
    /// For Camera Info: "Projection Matrix" output linked.
    pub projection_matrix_linked: bool,
    /// Group tree index into the tree list, for group nodes.
    pub group_tree: Option<usize>,
}

impl NodeStandIn {
    pub fn new(idname: &str) -> Self {
        Self {
            idname: idname.to_string(),
            muted: false,
            is_group: false,
            node_id: None,
            transform_space_relative: false,
            projection_matrix_linked: false,
            group_tree: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeStandIn {
    pub sockets: Vec<SocketStandIn>,
    pub nodes: Vec<NodeStandIn>,
    pub is_animated: bool,
}

pub fn has_enabled_nodes_of_type(tree: &TreeStandIn, idname: &str) -> bool {
    tree.nodes.iter().any(|n| n.idname == idname && !n.muted)
}

pub fn add_eval_dependencies_from_node_data(tree: &TreeStandIn, deps: &mut EvalDependencies) {
    for node in &tree.nodes {
        if node.muted || node.is_group {
            continue;
        }
        let Some(id) = node.node_id else {
            continue;
        };
        match id.id_type {
            IdType::Object => deps.add_object(Some(id), ObjectDependencyInfo::all()),
            IdType::Image => {
                if id.image_is_animated {
                    deps.time_dependent = true;
                }
                deps.add_generic_id(Some(id));
            }
            IdType::Other => deps.add_generic_id(Some(id)),
        }
    }
}

pub fn add_own_transform_dependencies(tree: &TreeStandIn, deps: &mut EvalDependencies) {
    let mut needs = has_enabled_nodes_of_type(tree, "GeometryNodeSelfObject")
        || has_enabled_nodes_of_type(tree, "GeometryNodeDeformCurvesOnSurface");
    for node in &tree.nodes {
        if node.muted {
            continue;
        }
        if (node.idname == "GeometryNodeCollectionInfo"
            || node.idname == "GeometryNodeObjectInfo")
            && node.transform_space_relative
        {
            needs = true;
        }
    }
    deps.needs_own_transform |= needs;
}

pub fn needs_scene_render_params(tree: &TreeStandIn) -> bool {
    tree.nodes.iter().any(|node| {
        node.idname == "GeometryNodeCameraInfo"
            && !node.muted
            && node.projection_matrix_linked
    })
}

/// Node types that make a tree time-dependent.
pub const TIME_DEPENDENT_NODE_TYPES: &[&str] = &[
    "GeometryNodeSimulationInput",
    "GeometryNodeInputSceneTime",
    "CompositorNodeSceneTime",
    "CompositorNodeTime",
    "CompositorNodeTrackPos",
    "CompositorNodeStabilize",
    "CompositorNodePlaneTrackDeform",
    "CompositorNodeMovieDistortion",
    "CompositorNodeMovieClip",
    "CompositorNodeKeyingScreen",
];

pub fn gather_tree_dependencies(
    tree: &TreeStandIn,
    get_group_deps: &dyn Fn(usize) -> Option<EvalDependencies>,
) -> EvalDependencies {
    let mut deps = EvalDependencies::default();
    for socket in &tree.sockets {
        add_eval_dependencies_from_socket(socket, &mut deps);
    }
    deps.needs_active_camera |=
        has_enabled_nodes_of_type(tree, "GeometryNodeInputActiveCamera");
    deps.needs_scene_render_params |= needs_scene_render_params(tree);
    deps.time_dependent |= tree.is_animated
        || TIME_DEPENDENT_NODE_TYPES
            .iter()
            .any(|idname| has_enabled_nodes_of_type(tree, idname));
    add_eval_dependencies_from_node_data(tree, &mut deps);
    add_own_transform_dependencies(tree, &mut deps);
    for node in &tree.nodes {
        if node.is_group {
            if let Some(group) = node.group_tree {
                if let Some(group_deps) = get_group_deps(group) {
                    deps.merge(&group_deps);
                }
            }
        }
    }
    deps
}

/// Cached variant: group deps come from a precomputed cache.
pub fn gather_eval_dependencies_with_cache(
    tree: &TreeStandIn,
    cache: &BTreeMap<usize, EvalDependencies>,
) -> EvalDependencies {
    gather_tree_dependencies(tree, &|group| cache.get(&group).cloned())
}

/// Recursive variant over a list of trees; each tree computed once.
pub fn gather_eval_dependencies_recursive(
    trees: &[TreeStandIn],
    root: usize,
) -> EvalDependencies {
    fn compute(
        trees: &[TreeStandIn],
        index: usize,
        // Interior mutability: `gather_tree_dependencies` takes an `Fn`
        // callback, so the recursive callback cannot capture `&mut` cache.
        cache: &std::cell::RefCell<BTreeMap<usize, EvalDependencies>>,
    ) -> EvalDependencies {
        if let Some(deps) = cache.borrow().get(&index) {
            return deps.clone();
        }
        // Insert a placeholder first to break group cycles.
        cache.borrow_mut().insert(index, EvalDependencies::default());
        let deps = gather_tree_dependencies(&trees[index], &|group| {
            Some(compute(trees, group, cache))
        });
        cache.borrow_mut().insert(index, deps.clone());
        deps
    }
    let cache = std::cell::RefCell::new(BTreeMap::new());
    compute(trees, root, &cache)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(uid: u32, id_type: IdType) -> IdRef {
        IdRef { session_uid: uid, id_type, image_is_animated: false }
    }

    #[test]
    fn socket_dependencies() {
        let mut deps = EvalDependencies::default();
        let self_socket = SocketStandIn {
            socket_type: SOCK_OBJECT,
            is_input: true,
            is_logically_linked: false,
            default_input_type: Some(DefaultInputType::SelfObject),
            default_id: None,
        };
        add_eval_dependencies_from_socket(&self_socket, &mut deps);
        assert!(deps.needs_own_transform);

        let frame_socket = SocketStandIn {
            socket_type: SOCK_FLOAT,
            is_input: true,
            is_logically_linked: false,
            default_input_type: Some(DefaultInputType::SceneFrame),
            default_id: None,
        };
        add_eval_dependencies_from_socket(&frame_socket, &mut deps);
        assert!(deps.time_dependent);

        let linked = SocketStandIn { is_logically_linked: true, ..frame_socket };
        let mut deps2 = EvalDependencies::default();
        add_eval_dependencies_from_socket(&linked, &mut deps2);
        assert!(!deps2.time_dependent);
    }

    #[test]
    fn tree_flags_and_groups() {
        let mut group_tree = TreeStandIn::default();
        group_tree.nodes.push(NodeStandIn::new("GeometryNodeInputSceneTime"));
        let mut root = TreeStandIn::default();
        root.nodes.push(NodeStandIn::new("GeometryNodeSelfObject"));
        let mut muted = NodeStandIn::new("GeometryNodeInputActiveCamera");
        muted.muted = true;
        root.nodes.push(muted);
        let mut group_node = NodeStandIn::new("GeometryNodeGroup");
        group_node.is_group = true;
        group_node.group_tree = Some(1);
        group_node.node_id = Some(id(9, IdType::Other));
        root.nodes.push(group_node);
        let deps = gather_eval_dependencies_recursive(&[root, group_tree], 0);
        assert!(deps.needs_own_transform);
        assert!(!deps.needs_active_camera);
        assert!(deps.time_dependent);
        assert!(deps.ids.is_empty());
    }

    #[test]
    fn object_info_merges() {
        let mut deps = EvalDependencies::default();
        let object = id(3, IdType::Object);
        deps.add_object(
            Some(object),
            ObjectDependencyInfo { geometry: true, ..Default::default() },
        );
        deps.add_object(
            Some(object),
            ObjectDependencyInfo { transform: true, ..Default::default() },
        );
        let info = deps.objects_info[&3];
        assert!(info.geometry && info.transform && !info.pose);
    }
}
