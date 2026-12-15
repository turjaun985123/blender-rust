// Capturing the identity of a mesh's topology arrays so later code can
// tell whether topology is still the same shared data, not merely equal.

use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_topology_state.cc";
pub const ORIGINAL_LINES: usize = 67;
pub const STATUS: &str = "written";

/// Identity snapshot of one attribute array.
#[derive(Clone, Debug)]
pub enum ArrayState<T> {
    Empty,
    Single(T),
    Shared { data: Rc<Vec<T>>, offset: usize, len: usize },
}

impl<T> Default for ArrayState<T> {
    fn default() -> Self {
        ArrayState::Empty
    }
}

impl<T> ArrayState<T> {
    pub fn is_empty(&self) -> bool {
        matches!(self, ArrayState::Empty)
    }
    pub fn from_shared(data: Rc<Vec<T>>) -> Self {
        let len = data.len();
        ArrayState::Shared { data, offset: 0, len }
    }
}

impl<T: PartialEq> ArrayState<T> {
    pub fn same_as(&self, other: &ArrayState<T>) -> bool {
        match (self, other) {
            (ArrayState::Empty, ArrayState::Empty) => true,
            (ArrayState::Single(a), ArrayState::Single(b)) => a == b,
            (
                ArrayState::Shared { data: a, offset: oa, len: la },
                ArrayState::Shared { data: b, offset: ob, len: lb },
            ) => Rc::ptr_eq(a, b) && oa == ob && la == lb,
            _ => false,
        }
    }
}

/// A read view of an attribute: absent, single repeated value, or shared.
#[derive(Clone, Debug)]
pub enum AttributeReader<T> {
    Missing,
    Single(T),
    Array(Rc<Vec<T>>),
}

impl<T> Default for AttributeReader<T> {
    fn default() -> Self {
        AttributeReader::Missing
    }
}

pub fn attribute_reader_to_array_state<T: Clone>(attr: &AttributeReader<T>) -> ArrayState<T> {
    match attr {
        AttributeReader::Missing => ArrayState::Empty,
        AttributeReader::Single(v) => ArrayState::Single(v.clone()),
        AttributeReader::Array(data) => ArrayState::from_shared(Rc::clone(data)),
    }
}

pub fn attribute_reader_matches_array_state<T: PartialEq + Clone>(
    state: &ArrayState<T>,
    attr: &AttributeReader<T>,
) -> bool {
    match attr {
        AttributeReader::Missing => state.is_empty(),
        _ => state.same_as(&attribute_reader_to_array_state(attr)),
    }
}

/// Topology-relevant mesh arrays, duplicated locally.
#[derive(Clone, Debug, Default)]
pub struct MeshTopologyArrays {
    pub edge_verts: AttributeReader<[i32; 2]>,
    pub corner_verts: AttributeReader<i32>,
    pub corner_edges: AttributeReader<i32>,
    pub face_offsets: Option<Rc<Vec<i32>>>,
}

#[derive(Clone, Debug, Default)]
pub struct MeshTopologyState {
    edge_verts: ArrayState<[i32; 2]>,
    corner_verts: ArrayState<i32>,
    corner_edges: ArrayState<i32>,
    face_offset_indices: ArrayState<i32>,
}

impl MeshTopologyState {
    pub fn new(mesh: &MeshTopologyArrays) -> Self {
        MeshTopologyState {
            edge_verts: attribute_reader_to_array_state(&mesh.edge_verts),
            corner_verts: attribute_reader_to_array_state(&mesh.corner_verts),
            corner_edges: attribute_reader_to_array_state(&mesh.corner_edges),
            face_offset_indices: match &mesh.face_offsets {
                Some(o) => ArrayState::from_shared(Rc::clone(o)),
                None => ArrayState::Empty,
            },
        }
    }

    pub fn same_topology_as(&self, mesh: &MeshTopologyArrays) -> bool {
        if !attribute_reader_matches_array_state(&self.edge_verts, &mesh.edge_verts) {
            return false;
        }
        if !attribute_reader_matches_array_state(&self.corner_verts, &mesh.corner_verts) {
            return false;
        }
        if !attribute_reader_matches_array_state(&self.corner_edges, &mesh.corner_edges) {
            return false;
        }
        let offsets = match &mesh.face_offsets {
            Some(o) => ArrayState::from_shared(Rc::clone(o)),
            None => ArrayState::Empty,
        };
        self.face_offset_indices.same_as(&offsets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> MeshTopologyArrays {
        MeshTopologyArrays {
            edge_verts: AttributeReader::Array(Rc::new(vec![[0, 1], [1, 2], [2, 0]])),
            corner_verts: AttributeReader::Array(Rc::new(vec![0, 1, 2])),
            corner_edges: AttributeReader::Array(Rc::new(vec![0, 1, 2])),
            face_offsets: Some(Rc::new(vec![0, 3])),
        }
    }

    #[test]
    fn identical_shared_data_matches() {
        let mesh = sample();
        assert!(MeshTopologyState::new(&mesh).same_topology_as(&mesh));
    }

    #[test]
    fn equal_but_copied_data_does_not_match() {
        let mesh = sample();
        let state = MeshTopologyState::new(&mesh);
        let mut copy = mesh.clone();
        copy.corner_verts = AttributeReader::Array(Rc::new(vec![0, 1, 2]));
        assert!(!state.same_topology_as(&copy));
    }

    #[test]
    fn missing_matches_empty() {
        let mesh = MeshTopologyArrays::default();
        assert!(MeshTopologyState::new(&mesh).same_topology_as(&mesh));
    }
}
