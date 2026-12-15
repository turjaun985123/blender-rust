//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_validate.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Slow debug validation of mesh structure: hidden+selected elements,
//! duplicate/degenerate edges, radial-loop consistency, duplicate
//! verts/edges/loops inside a face, face length, and duplicate faces
//! (winding-insensitive). Upstream is compiled out in release builds
//! (`#ifndef NDEBUG`) and prints to stderr; here errors are collected.
//! Omission: pointer prev/next and radial_prev/next identity checks —
//! the index model below stores loops explicitly, so those links are
//! checked as index consistency (loop's face/edge/vert references and
//! next-vert-in-edge) instead of pointer identity.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_validate.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 254;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;

#[derive(Clone, Debug, Default)]
pub struct BmValidateVert {
    pub hflag: u8,
    /// A representative incident edge, if any.
    pub edge: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct BmValidateEdge {
    pub hflag: u8,
    pub v1: usize,
    pub v2: usize,
    /// Loops using this edge (radial cycle).
    pub loops: Vec<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct BmValidateLoop {
    pub vert: usize,
    pub edge: usize,
    pub face: usize,
    pub next: usize,
    pub prev: usize,
    pub radial_next: usize,
    pub radial_prev: usize,
}
#[derive(Clone, Debug, Default)]
pub struct BmValidateFace {
    pub hflag: u8,
    /// Declared length; checked against the actual loop count.
    pub len: usize,
    pub first_loop: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct BmValidateMesh {
    pub verts: Vec<BmValidateVert>,
    pub edges: Vec<BmValidateEdge>,
    pub loops: Vec<BmValidateLoop>,
    pub faces: Vec<BmValidateFace>,
}

impl BmValidateMesh {
    /// Build a consistent mesh from faces-as-vertex-loops (edges and
    /// loops derived), handy for tests and simple callers.
    pub fn from_faces(totvert: usize, faces: &[Vec<usize>]) -> Self {
        let mut mesh = BmValidateMesh {
            verts: vec![BmValidateVert::default(); totvert],
            ..Default::default()
        };
        let mut edge_map: HashMap<(usize, usize), usize> = HashMap::new();
        for (fi, face) in faces.iter().enumerate() {
            let first = mesh.loops.len();
            for i in 0..face.len() {
                let (a, b) = (face[i], face[(i + 1) % face.len()]);
                let key = (a.min(b), a.max(b));
                let ei = *edge_map.entry(key).or_insert_with(|| {
                    mesh.edges.push(BmValidateEdge { v1: key.0, v2: key.1, ..Default::default() });
                    mesh.edges.len() - 1
                });
                if mesh.verts[a].edge.is_none() {
                    mesh.verts[a].edge = Some(ei);
                }
                let li = mesh.loops.len();
                mesh.edges[ei].loops.push(li);
                mesh.loops.push(BmValidateLoop {
                    vert: a,
                    edge: ei,
                    face: fi,
                    next: first + (i + 1) % face.len(),
                    prev: first + (i + face.len() - 1) % face.len(),
                    radial_next: li,
                    radial_prev: li,
                });
            }
            mesh.faces.push(BmValidateFace {
                len: face.len(),
                first_loop: if face.is_empty() { None } else { Some(first) },
                ..Default::default()
            });
        }
        // Wire radial cycles.
        for e in &mesh.edges {
            let ls = e.loops.clone();
            for (i, &li) in ls.iter().enumerate() {
                mesh.loops[li].radial_next = ls[(i + 1) % ls.len()];
                mesh.loops[li].radial_prev = ls[(i + ls.len() - 1) % ls.len()];
            }
        }
        mesh
    }

    fn face_loops(&self, f: &BmValidateFace) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(first) = f.first_loop {
            let mut l = first;
            loop {
                out.push(l);
                l = self.loops[l].next;
                if l == first || out.len() > self.loops.len() {
                    break;
                }
            }
        }
        out
    }
}

fn hidden_and_selected(hflag: u8) -> bool {
    hflag & (BM_ELEM_SELECT | BM_ELEM_HIDDEN) == (BM_ELEM_SELECT | BM_ELEM_HIDDEN)
}

/// Canonical face key: vertex cycle rotated to start at the minimum
/// vertex, direction chosen so the smaller neighbour comes second —
/// flipped windings of the same face produce the same key.
fn canonical_face_verts(verts: &[usize]) -> Vec<usize> {
    if verts.is_empty() {
        return Vec::new();
    }
    let min_pos = (0..verts.len()).min_by_key(|&i| verts[i]).unwrap();
    let n = verts.len();
    let next = verts[(min_pos + 1) % n];
    let prev = verts[(min_pos + n - 1) % n];
    if next < prev {
        (0..n).map(|i| verts[(min_pos + i) % n]).collect()
    } else {
        (0..n).map(|i| verts[(min_pos + n - i) % n]).collect()
    }
}

/// Validate; returns every error found (empty = valid). This is a
/// debugging aid and is intentionally slow / exhaustive.
pub fn bm_mesh_validate(bm: &BmValidateMesh) -> Vec<String> {
    let mut errors = Vec::new();
    let in_edge = |e: &BmValidateEdge, v: usize| e.v1 == v || e.v2 == v;

    for (i, v) in bm.verts.iter().enumerate() {
        if hidden_and_selected(v.hflag) {
            errors.push(format!("vert {i}: is hidden and selected"));
        }
        if let Some(ei) = v.edge {
            if !in_edge(&bm.edges[ei], i) {
                errors.push(format!("vert {i}: is not in its referenced edge: {ei}"));
            }
        }
    }

    let mut edge_hash: HashMap<(usize, usize), usize> = HashMap::new();
    for (i, e) in bm.edges.iter().enumerate() {
        if e.v1 == e.v2 {
            errors.push(format!("edge {i}: duplicate index: {}", e.v1));
        }
        let key = (e.v1.min(e.v2), e.v1.max(e.v2));
        if let Some(&prev) = edge_hash.get(&key) {
            errors.push(format!("edge {i}, {prev}: are duplicates"));
        } else {
            edge_hash.insert(key, i);
        }
    }

    for (i, e) in bm.edges.iter().enumerate() {
        if hidden_and_selected(e.hflag) {
            errors.push(format!("edge {i}: is hidden and selected"));
        }
        for &li in &e.loops {
            let l = &bm.loops[li];
            if l.edge != i {
                errors.push(format!(
                    "edge {i}: has invalid loop, loop is of face {}",
                    l.face
                ));
            } else if !in_edge(e, l.vert) {
                errors.push(format!(
                    "edge {i}: has invalid loop with vert not in edge, loop is of face {}",
                    l.face
                ));
            } else if !in_edge(e, bm.loops[l.next].vert) {
                errors.push(format!(
                    "edge {i}: has invalid loop with next vert not in edge, loop is of face {}",
                    l.face
                ));
            }
        }
    }

    let mut face_map: HashMap<Vec<usize>, usize> = HashMap::new();
    for (i, f) in bm.faces.iter().enumerate() {
        if hidden_and_selected(f.hflag) {
            errors.push(format!("face {i}: is hidden and selected"));
        }
        let loops = bm.face_loops(f);
        if loops.len() != f.len {
            errors.push(format!(
                "face {i}: has length of {} but should be {}",
                f.len,
                loops.len()
            ));
        }
        let mut seen_loops = HashSet::new();
        let mut seen_verts = HashSet::new();
        let mut seen_edges = HashSet::new();
        for (j, &li) in loops.iter().enumerate() {
            let l = &bm.loops[li];
            if !seen_loops.insert(li) {
                errors.push(format!("face {i}: has duplicate loop at corner: {j}"));
            }
            if !seen_verts.insert(l.vert) {
                errors.push(format!(
                    "face {i}: has duplicate vert: {}, at corner: {j}",
                    l.vert
                ));
            }
            if !seen_edges.insert(l.edge) {
                errors.push(format!(
                    "face {i}: has duplicate edge: {}, at corner: {j}",
                    l.edge
                ));
            }
            if l.face != i {
                errors.push(format!(
                    "face {i}: has loop that points to face: {} at corner: {j}",
                    l.face
                ));
            }
            if bm.loops[l.prev].next != li {
                errors.push(format!("face {i}: has invalid 'prev/next' at corner: {j}"));
            }
            if bm.loops[l.next].prev != li {
                errors.push(format!("face {i}: has invalid 'next/prev' at corner: {j}"));
            }
            if bm.loops[l.radial_prev].radial_next != li {
                errors.push(format!(
                    "face {i}: has invalid 'radial_prev/radial_next' at corner: {j}"
                ));
            }
            if bm.loops[l.radial_next].radial_prev != li {
                errors.push(format!(
                    "face {i}: has invalid 'radial_next/radial_prev' at corner: {j}"
                ));
            }
        }
        let verts: Vec<usize> = loops.iter().map(|&li| bm.loops[li].vert).collect();
        let key = canonical_face_verts(&verts);
        if let Some(&prev) = face_map.get(&key) {
            errors.push(format!("face {i}: duplicate of {prev}"));
        } else {
            face_map.insert(key, i);
        }
    }
    errors
}

/// Upstream `BM_mesh_is_valid`.
pub fn bm_mesh_is_valid(bm: &BmValidateMesh) -> bool {
    bm_mesh_validate(bm).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_cube_face_pair() {
        let bm = BmValidateMesh::from_faces(6, &[vec![0, 1, 4, 3], vec![1, 2, 5, 4]]);
        assert!(bm_mesh_is_valid(&bm), "{:?}", bm_mesh_validate(&bm));
    }
    #[test]
    fn detects_problems() {
        // Duplicate face (flipped winding) + hidden&selected vert.
        let mut bm = BmValidateMesh::from_faces(4, &[vec![0, 1, 2, 3], vec![3, 2, 1, 0]]);
        bm.verts[0].hflag = BM_ELEM_SELECT | BM_ELEM_HIDDEN;
        let errors = bm_mesh_validate(&bm);
        assert!(errors.iter().any(|e| e.contains("hidden and selected")));
        assert!(errors.iter().any(|e| e.contains("duplicate of 0")));
        assert!(!bm_mesh_is_valid(&bm));
        // Degenerate edge.
        let mut bm = BmValidateMesh::from_faces(3, &[vec![0, 1, 2]]);
        bm.edges.push(BmValidateEdge { v1: 1, v2: 1, ..Default::default() });
        assert!(bm_mesh_validate(&bm).iter().any(|e| e.contains("duplicate index")));
    }
}
