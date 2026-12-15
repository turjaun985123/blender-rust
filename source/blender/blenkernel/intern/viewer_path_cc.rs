//! Rust port of upstream `source/blender/blenkernel/intern/viewer_path.cc`.
//! A viewer path identifies where geometry-node viewer data came from: a
//! chain of elements (datablock, modifier, group node, zones, viewer node,
//! closure evaluation). Equality, hashing, ID iteration/remapping and
//! blend-file serialisation (as a snapshot record) are implemented here;
//! IDs are session UIDs instead of pointers.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/viewer_path.cc";
pub const ORIGINAL_LINES: u32 = 500;
pub const STATUS: &str =
    "written-partial: blend IO is a snapshot record instead of the .blend byte format; IDs are session UIDs";

/// Element kinds (`ViewerPathElemType` in DNA_viewer_path_types.h).
pub const VIEWER_PATH_ELEM_TYPE_ID: i32 = 0;
pub const VIEWER_PATH_ELEM_TYPE_MODIFIER: i32 = 1;
pub const VIEWER_PATH_ELEM_TYPE_GROUP_NODE: i32 = 2;
pub const VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE: i32 = 3;
pub const VIEWER_PATH_ELEM_TYPE_VIEWER_NODE: i32 = 4;
pub const VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE: i32 = 5;
pub const VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE: i32 = 6;
pub const VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE: i32 = 7;

/// Equality options (`ViewerPathEqualFlag` in BKE_viewer_path.hh).
pub const VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION: u32 = 1 << 0;
pub const VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME: u32 = 1 << 1;

/// Payload of one path element; the variant is the element type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewerPathElemKind {
    Id { id_session_uid: u64 },
    Modifier { modifier_uid: i32 },
    GroupNode { node_id: i32 },
    SimulationZone { sim_output_node_id: i32 },
    ViewerNode { node_id: i32 },
    RepeatZone { repeat_output_node_id: i32, iteration: i32 },
    ForeachGeometryElementZone { zone_output_node_id: i32, index: i32 },
    EvaluateClosure {
        evaluate_node_id: i32,
        source_output_node_id: i32,
        source_node_tree_session_uid: u64,
    },
}

impl ViewerPathElemKind {
    pub fn type_id(&self) -> i32 {
        match self {
            ViewerPathElemKind::Id { .. } => VIEWER_PATH_ELEM_TYPE_ID,
            ViewerPathElemKind::Modifier { .. } => VIEWER_PATH_ELEM_TYPE_MODIFIER,
            ViewerPathElemKind::GroupNode { .. } => VIEWER_PATH_ELEM_TYPE_GROUP_NODE,
            ViewerPathElemKind::SimulationZone { .. } => VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE,
            ViewerPathElemKind::ViewerNode { .. } => VIEWER_PATH_ELEM_TYPE_VIEWER_NODE,
            ViewerPathElemKind::RepeatZone { .. } => VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE,
            ViewerPathElemKind::ForeachGeometryElementZone { .. } => {
                VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE
            }
            ViewerPathElemKind::EvaluateClosure { .. } => {
                VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE
            }
        }
    }

    /// Default element of the given type, as `BKE_viewer_path_elem_new`.
    pub fn new_of_type(type_id: i32) -> Option<Self> {
        Some(match type_id {
            VIEWER_PATH_ELEM_TYPE_ID => ViewerPathElemKind::Id { id_session_uid: 0 },
            VIEWER_PATH_ELEM_TYPE_MODIFIER => {
                ViewerPathElemKind::Modifier { modifier_uid: 0 }
            }
            VIEWER_PATH_ELEM_TYPE_GROUP_NODE => ViewerPathElemKind::GroupNode { node_id: 0 },
            VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE => {
                ViewerPathElemKind::SimulationZone { sim_output_node_id: 0 }
            }
            VIEWER_PATH_ELEM_TYPE_VIEWER_NODE => ViewerPathElemKind::ViewerNode { node_id: 0 },
            VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE => ViewerPathElemKind::RepeatZone {
                repeat_output_node_id: 0,
                iteration: 0,
            },
            VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE => {
                ViewerPathElemKind::ForeachGeometryElementZone {
                    zone_output_node_id: 0,
                    index: 0,
                }
            }
            VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE => ViewerPathElemKind::EvaluateClosure {
                evaluate_node_id: 0,
                source_output_node_id: 0,
                source_node_tree_session_uid: 0,
            },
            _ => return None,
        })
    }
}

/// One path element: kind plus optional UI name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewerPathElem {
    pub kind: ViewerPathElemKind,
    pub ui_name: Option<String>,
}

impl ViewerPathElem {
    pub fn new(kind: ViewerPathElemKind) -> Self {
        ViewerPathElem { kind, ui_name: None }
    }
    pub fn with_ui_name(mut self, name: impl Into<String>) -> Self {
        self.ui_name = Some(name.into());
        self
    }
    pub fn type_id(&self) -> i32 {
        self.kind.type_id()
    }

    // Constructors mirroring the upstream `*_elem_new_*` family.
    pub fn new_id(id_session_uid: u64) -> Self {
        Self::new(ViewerPathElemKind::Id { id_session_uid })
    }
    pub fn new_modifier(modifier_uid: i32) -> Self {
        Self::new(ViewerPathElemKind::Modifier { modifier_uid })
    }
    pub fn new_group_node(node_id: i32) -> Self {
        Self::new(ViewerPathElemKind::GroupNode { node_id })
    }
    pub fn new_simulation_zone(sim_output_node_id: i32) -> Self {
        Self::new(ViewerPathElemKind::SimulationZone { sim_output_node_id })
    }
    pub fn new_viewer_node(node_id: i32) -> Self {
        Self::new(ViewerPathElemKind::ViewerNode { node_id })
    }
    pub fn new_repeat_zone(repeat_output_node_id: i32, iteration: i32) -> Self {
        Self::new(ViewerPathElemKind::RepeatZone {
            repeat_output_node_id,
            iteration,
        })
    }
    pub fn new_foreach_geometry_element_zone(zone_output_node_id: i32, index: i32) -> Self {
        Self::new(ViewerPathElemKind::ForeachGeometryElementZone {
            zone_output_node_id,
            index,
        })
    }
    pub fn new_evaluate_closure(
        evaluate_node_id: i32,
        source_output_node_id: i32,
        source_node_tree_session_uid: u64,
    ) -> Self {
        Self::new(ViewerPathElemKind::EvaluateClosure {
            evaluate_node_id,
            source_output_node_id,
            source_node_tree_session_uid,
        })
    }

    /// Flag-aware equality (`BKE_viewer_path_elem_equal`).
    pub fn equal(&self, other: &Self, flag: u32) -> bool {
        if self.type_id() != other.type_id() {
            return false;
        }
        if flag & VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME != 0
            && self.ui_name.as_deref().unwrap_or("") != other.ui_name.as_deref().unwrap_or("")
        {
            return false;
        }
        let ignore_iteration = flag & VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION != 0;
        match (&self.kind, &other.kind) {
            (
                ViewerPathElemKind::RepeatZone {
                    repeat_output_node_id: a,
                    iteration: ia,
                },
                ViewerPathElemKind::RepeatZone {
                    repeat_output_node_id: b,
                    iteration: ib,
                },
            ) => a == b && (ignore_iteration || ia == ib),
            (
                ViewerPathElemKind::ForeachGeometryElementZone {
                    zone_output_node_id: a,
                    index: ia,
                },
                ViewerPathElemKind::ForeachGeometryElementZone {
                    zone_output_node_id: b,
                    index: ib,
                },
            ) => a == b && (ignore_iteration || ia == ib),
            (a, b) => a == b,
        }
    }

    /// Hash over type and identity fields (`BKE_viewer_path_elem_hash`);
    /// UI name deliberately excluded, as upstream.
    pub fn hash_value(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.type_id().hash(&mut h);
        match &self.kind {
            ViewerPathElemKind::Id { id_session_uid } => id_session_uid.hash(&mut h),
            ViewerPathElemKind::Modifier { modifier_uid } => modifier_uid.hash(&mut h),
            ViewerPathElemKind::GroupNode { node_id } => node_id.hash(&mut h),
            ViewerPathElemKind::SimulationZone { sim_output_node_id } => {
                sim_output_node_id.hash(&mut h)
            }
            ViewerPathElemKind::ViewerNode { node_id } => node_id.hash(&mut h),
            ViewerPathElemKind::RepeatZone {
                repeat_output_node_id,
                iteration,
            } => {
                repeat_output_node_id.hash(&mut h);
                iteration.hash(&mut h);
            }
            ViewerPathElemKind::ForeachGeometryElementZone {
                zone_output_node_id,
                index,
            } => {
                zone_output_node_id.hash(&mut h);
                index.hash(&mut h);
            }
            ViewerPathElemKind::EvaluateClosure {
                evaluate_node_id,
                source_output_node_id,
                source_node_tree_session_uid,
            } => {
                evaluate_node_id.hash(&mut h);
                source_output_node_id.hash(&mut h);
                source_node_tree_session_uid.hash(&mut h);
            }
        }
        h.finish()
    }

    /// Session UIDs this element references (weak links upstream).
    pub fn referenced_ids(&self) -> Vec<u64> {
        match &self.kind {
            ViewerPathElemKind::Id { id_session_uid } if *id_session_uid != 0 => {
                vec![*id_session_uid]
            }
            ViewerPathElemKind::EvaluateClosure {
                source_node_tree_session_uid,
                ..
            } if *source_node_tree_session_uid != 0 => vec![*source_node_tree_session_uid],
            _ => Vec::new(),
        }
    }
}

/// Serialised size of the DNA struct for a type, used when reading old
/// files. Base element is next/prev pointers + type + pad + ui_name
/// pointer; payloads follow. Sizes are for 64-bit, as in blend files.
pub fn viewer_path_elem_struct_size(type_id: i32) -> usize {
    const BASE: usize = 8 + 8 + 4 + 4 + 8;
    match type_id {
        VIEWER_PATH_ELEM_TYPE_ID => BASE + 8,
        VIEWER_PATH_ELEM_TYPE_MODIFIER
        | VIEWER_PATH_ELEM_TYPE_GROUP_NODE
        | VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE
        | VIEWER_PATH_ELEM_TYPE_VIEWER_NODE => BASE + 8,
        VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE
        | VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE => BASE + 8,
        VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE => BASE + 4 + 4 + 8,
        _ => BASE,
    }
}

/// The whole path: an ordered chain of elements.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewerPath {
    pub path: Vec<ViewerPathElem>,
}

impl ViewerPath {
    pub fn new() -> Self {
        ViewerPath::default()
    }
    pub fn clear(&mut self) {
        self.path.clear();
    }
    pub fn push(&mut self, elem: ViewerPathElem) {
        self.path.push(elem);
    }
    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }
    pub fn len(&self) -> usize {
        self.path.len()
    }

    pub fn equal(&self, other: &Self, flag: u32) -> bool {
        self.path.len() == other.path.len()
            && self
                .path
                .iter()
                .zip(other.path.iter())
                .all(|(a, b)| a.equal(b, flag))
    }

    pub fn hash_value(&self) -> u64 {
        let mut hash = 0u64;
        for elem in &self.path {
            let mut h = DefaultHasher::new();
            hash.hash(&mut h);
            elem.hash_value().hash(&mut h);
            hash = h.finish();
        }
        hash
    }

    /// Visit referenced ID session UIDs (weak links).
    pub fn foreach_id<F: FnMut(u64)>(&self, mut f: F) {
        for elem in &self.path {
            for uid in elem.referenced_ids() {
                f(uid);
            }
        }
    }

    /// Remap the ID element (upstream only remaps that one; the closure
    /// source tree is visited but not remapped there either).
    pub fn id_remap(&mut self, mappings: &HashMap<u64, u64>) {
        for elem in &mut self.path {
            if let ViewerPathElemKind::Id { id_session_uid } = &mut elem.kind {
                if let Some(new) = mappings.get(id_session_uid) {
                    *id_session_uid = *new;
                }
            }
        }
    }

    /// Snapshot form for blend write: (type, payload words, ui_name).
    pub fn blend_write(&self) -> Vec<(i32, Vec<i64>, Option<String>)> {
        self.path
            .iter()
            .map(|elem| {
                let words: Vec<i64> = match &elem.kind {
                    ViewerPathElemKind::Id { id_session_uid } => {
                        vec![*id_session_uid as i64]
                    }
                    ViewerPathElemKind::Modifier { modifier_uid } => vec![*modifier_uid as i64],
                    ViewerPathElemKind::GroupNode { node_id } => vec![*node_id as i64],
                    ViewerPathElemKind::SimulationZone { sim_output_node_id } => {
                        vec![*sim_output_node_id as i64]
                    }
                    ViewerPathElemKind::ViewerNode { node_id } => vec![*node_id as i64],
                    ViewerPathElemKind::RepeatZone {
                        repeat_output_node_id,
                        iteration,
                    } => vec![*repeat_output_node_id as i64, *iteration as i64],
                    ViewerPathElemKind::ForeachGeometryElementZone {
                        zone_output_node_id,
                        index,
                    } => vec![*zone_output_node_id as i64, *index as i64],
                    ViewerPathElemKind::EvaluateClosure {
                        evaluate_node_id,
                        source_output_node_id,
                        source_node_tree_session_uid,
                    } => vec![
                        *evaluate_node_id as i64,
                        *source_output_node_id as i64,
                        *source_node_tree_session_uid as i64,
                    ],
                };
                (elem.type_id(), words, elem.ui_name.clone())
            })
            .collect()
    }

    /// Inverse of `blend_write`; unknown types are dropped, matching the
    /// upstream reader ignoring unrecognised payloads.
    pub fn blend_read_data(records: &[(i32, Vec<i64>, Option<String>)]) -> Self {
        let mut path = ViewerPath::new();
        for (type_id, words, ui_name) in records {
            let w = |i: usize| words.get(i).copied().unwrap_or(0);
            let kind = match *type_id {
                VIEWER_PATH_ELEM_TYPE_ID => ViewerPathElemKind::Id {
                    id_session_uid: w(0) as u64,
                },
                VIEWER_PATH_ELEM_TYPE_MODIFIER => ViewerPathElemKind::Modifier {
                    modifier_uid: w(0) as i32,
                },
                VIEWER_PATH_ELEM_TYPE_GROUP_NODE => ViewerPathElemKind::GroupNode {
                    node_id: w(0) as i32,
                },
                VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE => ViewerPathElemKind::SimulationZone {
                    sim_output_node_id: w(0) as i32,
                },
                VIEWER_PATH_ELEM_TYPE_VIEWER_NODE => ViewerPathElemKind::ViewerNode {
                    node_id: w(0) as i32,
                },
                VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE => ViewerPathElemKind::RepeatZone {
                    repeat_output_node_id: w(0) as i32,
                    iteration: w(1) as i32,
                },
                VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE => {
                    ViewerPathElemKind::ForeachGeometryElementZone {
                        zone_output_node_id: w(0) as i32,
                        index: w(1) as i32,
                    }
                }
                VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE => ViewerPathElemKind::EvaluateClosure {
                    evaluate_node_id: w(0) as i32,
                    source_output_node_id: w(1) as i32,
                    source_node_tree_session_uid: w(2) as u64,
                },
                _ => continue,
            };
            path.push(ViewerPathElem {
                kind,
                ui_name: ui_name.clone(),
            });
        }
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ViewerPath {
        let mut p = ViewerPath::new();
        p.push(ViewerPathElem::new_id(42).with_ui_name("Object"));
        p.push(ViewerPathElem::new_modifier(7));
        p.push(ViewerPathElem::new_repeat_zone(3, 2));
        p.push(ViewerPathElem::new_viewer_node(9));
        p
    }

    #[test]
    fn equality_flags() {
        let a = sample();
        let mut b = sample();
        assert!(a.equal(&b, 0));
        assert_eq!(a.hash_value(), b.hash_value());
        b.path[2] = ViewerPathElem::new_repeat_zone(3, 5);
        assert!(!a.equal(&b, 0));
        assert!(a.equal(&b, VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION));
        b.path[0] = ViewerPathElem::new_id(42).with_ui_name("Other");
        assert!(a.equal(&b, VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION));
        assert!(!a.equal(
            &b,
            VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION | VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME
        ));
    }

    #[test]
    fn blend_round_trip_and_remap() {
        let mut p = sample();
        p.push(ViewerPathElem::new_evaluate_closure(1, 2, 99));
        let restored = ViewerPath::blend_read_data(&p.blend_write());
        assert!(p.equal(&restored, VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME));

        let mut ids = Vec::new();
        p.foreach_id(|uid| ids.push(uid));
        assert_eq!(ids, vec![42, 99]);

        let mut map = HashMap::new();
        map.insert(42u64, 100u64);
        p.id_remap(&map);
        assert_eq!(p.path[0].kind, ViewerPathElemKind::Id { id_session_uid: 100 });
    }

    #[test]
    fn struct_sizes_cover_all_types() {
        for t in 0..8 {
            assert!(viewer_path_elem_struct_size(t) >= 40);
            assert!(ViewerPathElemKind::new_of_type(t).is_some());
        }
        assert!(ViewerPathElemKind::new_of_type(99).is_none());
    }
}
