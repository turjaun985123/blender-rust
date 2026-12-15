//! Test for mesh validation with missing edges: a triangle whose edges
//! are absent (or present but with an invalid corner-to-edge mapping)
//! must validate successfully when missing edges are allowed, ending
//! with a full edge array and a valid mesh. Self-contained: includes
//! the minimal validate/repair logic the test exercises.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_validate_test.cc";
pub const ORIGINAL_LINES: usize = 36;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct TestMesh {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
}

impl TestMesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
}

fn ordered(a: i32, b: i32) -> (i32, i32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Regenerate edges from faces, keeping existing edges first.
fn calc_edges(mesh: &mut TestMesh) {
    let mut map: HashMap<(i32, i32), usize> = HashMap::new();
    let mut edges: Vec<[i32; 2]> = Vec::new();
    for edge in &mesh.edges {
        let key = ordered(edge[0], edge[1]);
        if !map.contains_key(&key) {
            map.insert(key, edges.len());
            edges.push(*edge);
        }
    }
    for face in 0..mesh.faces_num() {
        let start = mesh.face_offsets[face] as usize;
        let size = (mesh.face_offsets[face + 1] - mesh.face_offsets[face]) as usize;
        for i in 0..size {
            let corner = start + i;
            let next = start + (i + 1) % size;
            let a = mesh.corner_verts[corner];
            let b = mesh.corner_verts[next];
            let index = *map.entry(ordered(a, b)).or_insert_with(|| {
                edges.push([a, b]);
                edges.len() - 1
            });
            mesh.corner_edges[corner] = index as i32;
        }
    }
    mesh.edges = edges;
}

/// Validate; with `allow_missing_edges`, missing face edges and an
/// invalid corner-to-edge mapping are repaired instead of failing.
pub fn mesh_validate(mesh: &mut TestMesh, allow_missing_edges: bool) -> bool {
    let verts_num = mesh.positions.len();
    // Edge sanity: equal or out-of-range verts are invalid.
    let mut valid = true;
    let mut unique: HashSet<(i32, i32)> = HashSet::new();
    for edge in &mesh.edges {
        if edge[0] == edge[1]
            || edge.iter().any(|&v| v < 0 || v as usize >= verts_num)
            || !unique.insert(ordered(edge[0], edge[1]))
        {
            valid = false;
        }
    }
    // Face sanity and missing-edge detection.
    let mut any_missing = false;
    for face in 0..mesh.faces_num() {
        let start = mesh.face_offsets[face] as usize;
        let size = (mesh.face_offsets[face + 1] - mesh.face_offsets[face]) as usize;
        if size < 3 {
            valid = false;
            continue;
        }
        let mut seen = HashSet::new();
        for i in 0..size {
            let corner = start + i;
            let next = start + (i + 1) % size;
            let vert = mesh.corner_verts[corner];
            if vert < 0 || vert as usize >= verts_num || !seen.insert(vert) {
                valid = false;
            }
            if !unique.contains(&ordered(vert, mesh.corner_verts[next])) {
                any_missing = true;
            }
        }
    }
    if any_missing && !allow_missing_edges {
        valid = false;
    }
    if allow_missing_edges {
        // Rebuild edges and the corner-to-edge mapping from scratch;
        // the incoming mapping may be invalid (-1) and is not trusted.
        calc_edges(mesh);
    } else {
        // Corner edges must point at the matching mesh edge.
        for face in 0..mesh.faces_num() {
            let start = mesh.face_offsets[face] as usize;
            let size = (mesh.face_offsets[face + 1] - mesh.face_offsets[face]) as usize;
            for i in 0..size {
                let corner = start + i;
                let next = start + (i + 1) % size;
                let edge_index = mesh.corner_edges[corner];
                if edge_index < 0 || edge_index as usize >= mesh.edges.len() {
                    valid = false;
                    continue;
                }
                let stored = mesh.edges[edge_index as usize];
                if ordered(stored[0], stored[1])
                    != ordered(mesh.corner_verts[corner], mesh.corner_verts[next])
                {
                    valid = false;
                }
            }
        }
    }
    valid
}

pub fn mesh_is_valid(mesh: &TestMesh) -> bool {
    let mut copy = mesh.clone();
    mesh_validate(&mut copy, false)
}

/// The upstream test case, as a runnable function: for both 0 and 3
/// pre-existing edges, validation with missing edges allowed succeeds,
/// produces 3 edges, and leaves a valid mesh.
pub fn allow_missing_edges_without_corner_edge_mapping() -> bool {
    let all_edges = [[1, 2], [2, 0], [0, 1]];
    for edges_num in [0usize, 3] {
        let mut mesh = TestMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            edges: all_edges[..edges_num].to_vec(),
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            corner_edges: vec![-1, -1, -1],
        };
        if !mesh_validate(&mut mesh, true) {
            return false;
        }
        if mesh.edges.len() != 3 {
            return false;
        }
        if !mesh_is_valid(&mesh) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_missing_edges_without_corner_edge_mapping_test() {
        assert!(allow_missing_edges_without_corner_edge_mapping());
    }

    #[test]
    fn missing_edges_fail_when_not_allowed() {
        let mut mesh = TestMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            edges: Vec::new(),
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            corner_edges: vec![-1, -1, -1],
        };
        assert!(!mesh_validate(&mut mesh, false));
    }
}
