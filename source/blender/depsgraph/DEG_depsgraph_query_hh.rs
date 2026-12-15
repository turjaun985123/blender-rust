// Query API: input/evaluated data access, object & ID iteration
// with dupli instances, ancestor/dependent traversal, and timing.
// Implemented over a local index-based graph model.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_query.hh";
pub const ORIGINAL_LINES: usize = 485;
pub const STATUS: &str = "written-partial: DNA Object/DupliObject/ViewerPath and copy-on-eval storage omitted; query, iterator filtering, dupli visibility and component traversal implemented on local model";

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum EvaluationMode {
    #[default]
    Viewport = 0,
    Render = 1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ObjectComponentType {
    #[default]
    Any = 0,
    Parameters = 1,
    Animation = 2,
    Transform = 3,
    Geometry = 4,
    EvalPose = 5,
    Bone = 6,
    Shading = 7,
    Cache = 8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SceneComponentType {
    #[default]
    Parameters = 0,
    Animation = 1,
    Sequencer = 2,
    Compositor = 3,
}

// Object iterator flags (verified against the header).
pub const DEG_ITER_OBJECT_FLAG_LINKED_DIRECTLY: u32 = 1 << 0;
pub const DEG_ITER_OBJECT_FLAG_LINKED_INDIRECTLY: u32 = 1 << 1;
pub const DEG_ITER_OBJECT_FLAG_LINKED_VIA_SET: u32 = 1 << 2;
pub const DEG_ITER_OBJECT_FLAG_VISIBLE: u32 = 1 << 3;
pub const DEG_ITER_OBJECT_FLAG_DUPLI: u32 = 1 << 4;
pub const DEG_OBJECT_ITER_FOR_RENDER_ENGINE_FLAGS: u32 = DEG_ITER_OBJECT_FLAG_LINKED_DIRECTLY
    | DEG_ITER_OBJECT_FLAG_LINKED_VIA_SET
    | DEG_ITER_OBJECT_FLAG_VISIBLE
    | DEG_ITER_OBJECT_FLAG_DUPLI;

pub const DEG_FOREACH_COMPONENT_IGNORE_TRANSFORM_SOLVERS: i32 = 1 << 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}

#[derive(Clone, Debug)]
pub struct IdNodeInfo {
    pub id_orig: u64,
    pub id_eval: u64,
    pub id_type: i16,
    pub linked_state: u32, // iterator linked flag bit for this ID
    pub visible_viewport: bool,
    pub visible_render: bool,
    pub updated: bool,
    pub user_modified: bool,
    pub fully_evaluated: bool,
    pub geometry_evaluated: bool,
    pub transform_evaluated: bool,
    pub eval_flags: u32,
    pub customdata_mask: CustomDataMeshMasks,
    pub duplis: Vec<DupliObject>,
}

impl IdNodeInfo {
    pub fn new(id_orig: u64, id_eval: u64, id_type: i16) -> Self {
        Self {
            id_orig,
            id_eval,
            id_type,
            linked_state: DEG_ITER_OBJECT_FLAG_LINKED_DIRECTLY,
            visible_viewport: true,
            visible_render: true,
            updated: false,
            user_modified: false,
            fully_evaluated: true,
            geometry_evaluated: true,
            transform_evaluated: true,
            eval_flags: 0,
            customdata_mask: CustomDataMeshMasks::default(),
            duplis: Vec::new(),
        }
    }
    pub fn is_visible(&self, mode: EvaluationMode) -> bool {
        match mode {
            EvaluationMode::Viewport => self.visible_viewport,
            EvaluationMode::Render => self.visible_render,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DupliObject {
    pub object_orig: u64,
    pub object_eval: u64,
    pub visible_viewport: bool,
    pub visible_render: bool,
    /// Column-major 4x4 instance matrix.
    pub matrix: [f32; 16],
}
impl DupliObject {
    pub fn is_visible(&self, mode: EvaluationMode) -> bool {
        match mode {
            EvaluationMode::Viewport => self.visible_viewport,
            EvaluationMode::Render => self.visible_render,
        }
    }
}

/// Component-level edge for traversal queries.
#[derive(Clone, Debug)]
pub struct ComponentEdge {
    pub from_id: u64,
    pub from_component: ObjectComponentType,
    pub from_name: String,
    pub to_id: u64,
    pub to_component: ObjectComponentType,
    pub to_name: String,
    pub is_transform_solver: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub scene_id: u64,
    pub view_layer_id: u64,
    pub main_id: u64,
    pub evaluated_scene_id: u64,
    pub evaluated_view_layer_id: u64,
    pub mode: EvaluationMode,
    pub ctime: f32,
    pub relations_need_update: bool,
    pub last_evaluation_time: Option<f64>,
    pub id_nodes: Vec<IdNodeInfo>,
    pub component_edges: Vec<ComponentEdge>,
    pub scene_components_user_modified: HashSet<SceneComponentType>,
    pub scene_components_depend_on_time: HashSet<SceneComponentType>,
}

impl Depsgraph {
    pub fn get_input_scene(&self) -> u64 {
        self.scene_id
    }
    pub fn get_input_view_layer(&self) -> u64 {
        self.view_layer_id
    }
    pub fn get_bmain(&self) -> u64 {
        self.main_id
    }
    pub fn get_mode(&self) -> EvaluationMode {
        self.mode
    }
    pub fn get_ctime(&self) -> f32 {
        self.ctime
    }
    pub fn get_evaluated_scene(&self) -> u64 {
        self.evaluated_scene_id
    }
    pub fn get_evaluated_view_layer(&self) -> u64 {
        self.evaluated_view_layer_id
    }
    fn find_orig(&self, id: u64) -> Option<&IdNodeInfo> {
        self.id_nodes.iter().find(|n| n.id_orig == id)
    }
    fn find_eval(&self, id: u64) -> Option<&IdNodeInfo> {
        self.id_nodes.iter().find(|n| n.id_eval == id)
    }
    pub fn id_type_updated(&self, id_type: i16) -> bool {
        self.id_nodes.iter().any(|n| n.id_type == id_type && n.updated)
    }
    pub fn id_type_any_updated(&self) -> bool {
        self.id_nodes.iter().any(|n| n.updated)
    }
    pub fn id_type_any_exists(&self, id_type: i16) -> bool {
        self.id_nodes.iter().any(|n| n.id_type == id_type)
    }
    pub fn id_is_user_modified(&self, id: u64) -> bool {
        self.find_orig(id).is_some_and(|n| n.user_modified)
    }
    pub fn scene_component_is_user_modified(&self, component: SceneComponentType) -> bool {
        self.scene_components_user_modified.contains(&component)
    }
    pub fn get_eval_flags_for_id(&self, id: u64) -> u32 {
        self.find_orig(id).map_or(0, |n| n.eval_flags)
    }
    pub fn get_customdata_mask_for_object(&self, object: u64) -> CustomDataMeshMasks {
        self.find_orig(object).map_or_default(|n| n.customdata_mask)
    }
    /// Evaluated counterpart of an original ID; identity if absent
    /// (upstream asserts expansion, callers here get the original).
    pub fn get_evaluated_id(&self, id: u64) -> u64 {
        self.find_orig(id).map_or(id, |n| n.id_eval)
    }
    pub fn get_original_id(&self, id_eval: u64) -> u64 {
        self.find_eval(id_eval).map_or(id_eval, |n| n.id_orig)
    }
    pub fn is_original_id(&self, id: u64) -> bool {
        self.find_eval(id).is_none() || self.find_orig(id).is_some_and(|n| n.id_orig == id)
            && self.find_eval(id).is_none_or(|n| n.id_orig == id)
    }
    pub fn is_evaluated_id(&self, id: u64) -> bool {
        self.find_eval(id).is_some_and(|n| n.id_eval != n.id_orig)
    }
    pub fn is_fully_evaluated(&self) -> bool {
        !self.relations_need_update && !self.id_type_any_updated()
    }
    pub fn relations_need_update(&self) -> bool {
        self.relations_need_update
    }
    pub fn id_is_fully_evaluated(&self, id_eval: u64) -> bool {
        self.find_eval(id_eval).is_some_and(|n| n.fully_evaluated)
    }
    pub fn object_geometry_is_evaluated(&self, object_eval: u64) -> bool {
        // Objects outside any depsgraph count as evaluated.
        self.find_eval(object_eval).is_none_or(|n| n.geometry_evaluated)
    }
    pub fn object_transform_is_evaluated(&self, object_eval: u64) -> bool {
        self.find_eval(object_eval).is_none_or(|n| n.transform_evaluated)
    }
    pub fn collection_geometry_is_evaluated(&self, member_objects_eval: &[u64]) -> bool {
        member_objects_eval.iter().all(|&o| self.object_geometry_is_evaluated(o))
    }
    pub fn scene_component_depends_on_time(&self, component: SceneComponentType) -> bool {
        self.scene_components_depend_on_time.contains(&component)
    }
    pub fn get_last_evaluation_time(&self) -> Option<f64> {
        self.last_evaluation_time
    }

    /// All IDs in the graph.
    pub fn foreach_id(&self, mut callback: impl FnMut(u64)) {
        for node in &self.id_nodes {
            callback(node.id_orig);
        }
    }

    fn reachable_ids(&self, start: u64, forward: bool) -> Vec<u64> {
        let mut seen: HashSet<u64> = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        let mut order = Vec::new();
        while let Some(current) = queue.pop_front() {
            for edge in &self.component_edges {
                let (a, b) = if forward {
                    (edge.from_id, edge.to_id)
                } else {
                    (edge.to_id, edge.from_id)
                };
                if a == current && seen.insert(b) {
                    order.push(b);
                    queue.push_back(b);
                }
            }
        }
        order
    }
    pub fn foreach_ancestor_id(&self, id: u64, mut callback: impl FnMut(u64)) {
        for ancestor in self.reachable_ids(id, false) {
            callback(ancestor);
        }
    }
    pub fn foreach_dependent_id(&self, id: u64, mut callback: impl FnMut(u64)) {
        for dependent in self.reachable_ids(id, true) {
            callback(dependent);
        }
    }

    /// Dependent components of a source component. The callback
    /// returns whether to continue into that branch.
    pub fn foreach_dependent_component(
        &self,
        start_id: u64,
        start_component: ObjectComponentType,
        start_name: &str,
        ignore_transform_solvers: bool,
        mut callback: impl FnMut(u64, ObjectComponentType, &str) -> bool,
    ) {
        type Key = (u64, ObjectComponentType, String);
        let start: Key = (start_id, start_component, start_name.to_string());
        let mut seen: HashSet<Key> = HashSet::from([start.clone()]);
        let mut queue = VecDeque::from([start]);
        while let Some((id, comp, name)) = queue.pop_front() {
            for edge in &self.component_edges {
                if edge.from_id != id || edge.from_component != comp {
                    continue;
                }
                if !name.is_empty() && edge.from_name != name {
                    continue;
                }
                if ignore_transform_solvers && edge.is_transform_solver {
                    continue;
                }
                let key: Key = (edge.to_id, edge.to_component, edge.to_name.clone());
                if seen.insert(key.clone()) {
                    if callback(key.0, key.1, &key.2) {
                        queue.push_back(key);
                    }
                }
            }
        }
    }

    pub fn foreach_dependent_id_component(
        &self,
        id: u64,
        source_component: ObjectComponentType,
        flags: i32,
        mut callback: impl FnMut(u64, ObjectComponentType),
    ) {
        self.foreach_dependent_component(
            id,
            source_component,
            "",
            flags & DEG_FOREACH_COMPONENT_IGNORE_TRANSFORM_SOLVERS != 0,
            |dep_id, comp, _name| {
                callback(dep_id, comp);
                true
            },
        );
    }
}

/// Evaluated RNA pointer: owner remapped through the graph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerRna {
    pub owner_id: u64,
    pub data: usize,
    pub type_id: u64,
}
pub fn get_evaluated_rna_pointer(graph: &Depsgraph, ptr: &PointerRna) -> PointerRna {
    PointerRna { owner_id: graph.get_evaluated_id(ptr.owner_id), ..*ptr }
}

/// Which graph owns an evaluated ID, by searching known graphs.
pub fn get_depsgraph_by_id<'a>(graphs: &'a [Depsgraph], id_eval: u64) -> Option<&'a Depsgraph> {
    graphs.iter().find(|g| g.is_evaluated_id(id_eval))
}

#[derive(Clone, Debug, Default)]
pub struct ObjectIterSettings {
    pub flags: u32,
    /// Original objects to restrict to, if non-empty.
    pub included_objects: HashSet<u64>,
    pub viewer_path_object: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IterObject {
    Object { object_eval: u64, object_orig: u64 },
    Dupli { parent_eval: u64, dupli: DupliObject },
}

/// Object iteration with linked-state, visibility, inclusion and
/// dupli filtering, in ID-node order.
pub fn iterate_objects(graph: &Depsgraph, settings: &ObjectIterSettings) -> Vec<IterObject> {
    let mut result = Vec::new();
    let want_dupli = settings.flags & DEG_ITER_OBJECT_FLAG_DUPLI != 0;
    let want_visible = settings.flags & DEG_ITER_OBJECT_FLAG_VISIBLE != 0;
    for node in &graph.id_nodes {
        if settings.flags & node.linked_state == 0 {
            continue;
        }
        if !settings.included_objects.is_empty()
            && !settings.included_objects.contains(&node.id_orig)
            && !node.duplis.iter().any(|d| settings.included_objects.contains(&d.object_orig))
        {
            continue;
        }
        if want_visible && !node.is_visible(graph.mode) {
            continue;
        }
        result.push(IterObject::Object { object_eval: node.id_eval, object_orig: node.id_orig });
        if want_dupli {
            for dupli in &node.duplis {
                if want_visible && !dupli.is_visible(graph.mode) {
                    continue;
                }
                result.push(IterObject::Dupli { parent_eval: node.id_eval, dupli: dupli.clone() });
            }
        }
    }
    result
}

pub fn iterator_object_is_visible(mode: EvaluationMode, node: &IdNodeInfo) -> bool {
    node.is_visible(mode)
}
pub fn iterator_dupli_is_visible(dupli: &DupliObject, mode: EvaluationMode) -> bool {
    dupli.is_visible(mode)
}

/// Temporary object materialized from a dupli instance.
#[derive(Clone, Debug, PartialEq)]
pub struct TempDupliObject {
    pub object_eval: u64,
    pub matrix: [f32; 16],
    pub negative_scale: bool,
}

/// Build a temp object for a dupli; `None` when it should not be
/// visible. Matrix setup computes the negative-scale flag from the
/// determinant sign of the basis.
pub fn iterator_temp_object_from_dupli(
    dupli: &DupliObject,
    mode: EvaluationMode,
    do_matrix_setup: bool,
) -> Option<TempDupliObject> {
    if !dupli.is_visible(mode) {
        return None;
    }
    let m = &dupli.matrix;
    let det = m[0] * (m[5] * m[10] - m[6] * m[9])
        - m[4] * (m[1] * m[10] - m[2] * m[9])
        + m[8] * (m[1] * m[6] - m[2] * m[5]);
    Some(TempDupliObject {
        object_eval: dupli.object_eval,
        matrix: if do_matrix_setup { dupli.matrix } else { [0.0; 16] },
        negative_scale: do_matrix_setup && det < 0.0,
    })
}

#[derive(Clone, Debug, Default)]
pub struct IdIterData {
    pub only_updated: bool,
}
pub fn iterate_ids(graph: &Depsgraph, data: &IdIterData) -> Vec<u64> {
    graph
        .id_nodes
        .iter()
        .filter(|n| !data.only_updated || n.updated)
        .map(|n| n.id_eval)
        .collect()
}

/// Map original -> evaluated for every node (convenience view).
pub fn evaluated_map(graph: &Depsgraph) -> HashMap<u64, u64> {
    graph.id_nodes.iter().map(|n| (n.id_orig, n.id_eval)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Depsgraph {
        let mut a = IdNodeInfo::new(1, 101, 17);
        a.updated = true;
        a.user_modified = true;
        a.duplis.push(DupliObject {
            object_orig: 2,
            object_eval: 102,
            visible_viewport: true,
            visible_render: false,
            matrix: [
                -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        });
        let mut b = IdNodeInfo::new(2, 102, 17);
        b.linked_state = DEG_ITER_OBJECT_FLAG_LINKED_INDIRECTLY;
        b.visible_viewport = false;
        Depsgraph {
            scene_id: 10,
            evaluated_scene_id: 110,
            mode: EvaluationMode::Viewport,
            id_nodes: vec![a, b],
            component_edges: vec![ComponentEdge {
                from_id: 1,
                from_component: ObjectComponentType::Transform,
                from_name: String::new(),
                to_id: 2,
                to_component: ObjectComponentType::Geometry,
                to_name: String::new(),
                is_transform_solver: false,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn evaluated_original_mapping() {
        let g = sample();
        assert_eq!(g.get_evaluated_id(1), 101);
        assert_eq!(g.get_original_id(101), 1);
        assert!(g.is_evaluated_id(101));
        assert!(!g.is_evaluated_id(1));
        assert!(g.id_type_updated(17));
        assert!(g.id_is_user_modified(1));
        assert!(!g.is_fully_evaluated());
    }

    #[test]
    fn object_iteration_filters() {
        let g = sample();
        let settings = ObjectIterSettings {
            flags: DEG_OBJECT_ITER_FOR_RENDER_ENGINE_FLAGS,
            ..Default::default()
        };
        let items = iterate_objects(&g, &settings);
        // Directly linked visible object + its visible dupli; the
        // indirectly linked hidden object is excluded.
        assert_eq!(items.len(), 2);
        let ids = iterate_ids(&g, &IdIterData { only_updated: true });
        assert_eq!(ids, vec![101]);
    }

    #[test]
    fn traversal_ancestors_and_dependents() {
        let g = sample();
        let mut deps = Vec::new();
        g.foreach_dependent_id(1, |id| deps.push(id));
        assert_eq!(deps, vec![2]);
        let mut ancestors = Vec::new();
        g.foreach_ancestor_id(2, |id| ancestors.push(id));
        assert_eq!(ancestors, vec![1]);
        let mut comps = Vec::new();
        g.foreach_dependent_id_component(1, ObjectComponentType::Transform, 0, |id, c| {
            comps.push((id, c));
        });
        assert_eq!(comps, vec![(2, ObjectComponentType::Geometry)]);
    }

    #[test]
    fn temp_dupli_negative_scale() {
        let g = sample();
        let dupli = &g.id_nodes[0].duplis[0];
        let temp = iterator_temp_object_from_dupli(dupli, EvaluationMode::Viewport, true)
            .expect("visible in viewport");
        assert!(temp.negative_scale);
        assert!(iterator_temp_object_from_dupli(dupli, EvaluationMode::Render, true).is_none());
    }
}
