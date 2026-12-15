// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_fill_edgeloop.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Fill discrete edge loop(s) with faces: the input edges must form one or
// more closed loops (unique vert count == edge count, every vert touched
// by exactly two input edges); each loop becomes one ngon unless an
// identical face already exists. New faces take `mat_nr` / `use_smooth`.
// Omissions: operator slot plumbing / BMesh flags; algorithm reproduced
// on a self-contained index mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_fill_edgeloop.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Face>,
}
impl Mesh {
    /// Upstream `BM_face_exists`: same vertex ring, any rotation/direction.
    pub fn face_exists(&self, ring: &[usize]) -> bool {
        self.faces.iter().filter(|f| f.alive && f.verts.len() == ring.len()).any(|f| {
            let n = ring.len();
            (0..n).any(|shift| {
                (0..n).all(|i| f.verts[(shift + i) % n] == ring[i])
                    || (0..n).all(|i| f.verts[(shift + n - i) % n] == ring[i])
            })
        })
    }
}

/// Slots: `edges`, `mat_nr`, `use_smooth`. Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct EdgeloopFillParams {
    pub edges: Vec<usize>,
    pub mat_nr: i16,
    pub use_smooth: bool,
}

/// `bmo_edgeloop_fill_exec`; returns `faces.out` (empty on invalid input).
pub fn edgeloop_fill_exec(mesh: &mut Mesh, params: &EdgeloopFillParams) -> Vec<usize> {
    let tote = params.edges.len();
    if tote == 0 { return Vec::new(); }

    // Collect unique verts; upstream bails if counts differ (open loop or
    // branching), because a closed loop has #verts == #edges.
    let mut verts: Vec<usize> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new(); // vert -> edge idxs
    for &ei in &params.edges {
        let Some(&edge) = mesh.edges.get(ei) else { return Vec::new() };
        for v in edge {
            if seen.insert(v) { verts.push(v); }
            adjacency.entry(v).or_default().push(ei);
        }
    }
    if verts.len() != tote { return Vec::new(); }
    // Sanity: exactly two flagged edges per vertex.
    if verts.iter().any(|v| adjacency[v].len() != 2) { return Vec::new(); }

    let other_vert = |mesh: &Mesh, ei: usize, v: usize| -> usize {
        let e = mesh.edges[ei];
        if e[0] == v { e[1] } else { e[0] }
    };

    let mut faces_out = Vec::new();
    let mut unused: HashSet<usize> = verts.iter().copied().collect();
    // Pick each loop's start vert by scanning `verts` in discovery order
    // (input-edge order), as upstream does when it scans its `verts` array
    // for the first still-flagged vert. Iterating `unused` directly would
    // make loop/face order depend on HashSet's randomized iteration order.
    while let Some(start) = verts.iter().copied().find(|v| unused.contains(v)) {
        // Walk the loop, always leaving by the edge we did not arrive on.
        let mut ring = Vec::new();
        let mut v = start;
        let mut e_prev: Option<usize> = None;
        loop {
            ring.push(v);
            unused.remove(&v);
            let next_edge = adjacency[&v].iter().copied()
                .find(|&ei| Some(ei) != e_prev)
                .expect("degree checked == 2");
            e_prev = Some(next_edge);
            v = other_vert(mesh, next_edge, v);
            if v == start { break; }
            if ring.len() > tote { return faces_out; } // malformed; stop
        }
        if ring.len() >= 3 && !mesh.face_exists(&ring) {
            let fi = mesh.faces.len();
            mesh.faces.push(Face {
                verts: ring,
                mat_nr: params.mat_nr,
                smooth: params.use_smooth,
                alive: true,
            });
            faces_out.push(fi);
        }
    }
    faces_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn square_with_diagonal_verts() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0],
                        [0.0, 1.0, 0.0], [3.0, 0.0, 0.0], [4.0, 0.0, 0.0], [3.5, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 4]],
            faces: vec![],
        }
    }
    #[test]
    fn fills_two_disconnected_loops() {
        let mut mesh = square_with_diagonal_verts();
        let out = edgeloop_fill_exec(&mut mesh, &EdgeloopFillParams {
            edges: vec![0, 1, 2, 3, 4, 5, 6], mat_nr: 5, use_smooth: true,
        });
        assert_eq!(out.len(), 2);
        assert_eq!(mesh.faces[out[0]].verts.len(), 4);
        assert_eq!(mesh.faces[out[1]].verts.len(), 3);
        assert!(out.iter().all(|&f| mesh.faces[f].mat_nr == 5 && mesh.faces[f].smooth));
    }
    #[test]
    fn open_loop_and_existing_face_rejected() {
        let mut mesh = square_with_diagonal_verts();
        // Three edges of the square: 4 verts != 3 edges.
        let out = edgeloop_fill_exec(&mut mesh, &EdgeloopFillParams {
            edges: vec![0, 1, 2], mat_nr: 0, use_smooth: false,
        });
        assert!(out.is_empty());
        // Fill once, then again: face exists, no duplicate.
        let p = EdgeloopFillParams { edges: vec![0, 1, 2, 3], mat_nr: 0, use_smooth: false };
        assert_eq!(edgeloop_fill_exec(&mut mesh, &p).len(), 1);
        assert!(edgeloop_fill_exec(&mut mesh, &p).is_empty());
    }
    #[test]
    fn branching_vertex_rejected() {
        let mut mesh = square_with_diagonal_verts();
        mesh.edges.push([0, 2]); // diagonal: verts 0,2 now degree 3 in set
        let out = edgeloop_fill_exec(&mut mesh, &EdgeloopFillParams {
            edges: vec![0, 1, 2, 3, 7], mat_nr: 0, use_smooth: false,
        });
        assert!(out.is_empty());
    }
}
