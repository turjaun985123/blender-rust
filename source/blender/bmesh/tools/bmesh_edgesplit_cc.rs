//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_edgesplit.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Edge split: duplicate vertices along tagged edges so the face fans
//! on either side no longer share vertices (or edges).
//! Omissions: no custom-data layers (vertex copies inherit position,
//! tag and selection only); selection history is a plain element list
//! instead of `BMEditSelection` records. The separation itself is done
//! in one rebuild pass rather than upstream's per-vertex kernel calls,
//! with the same result: fans connected only through split edges get
//! distinct vertex copies, and split edges become one edge per side.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_edgesplit.cc";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem {
    Vert(usize),
    Edge(usize),
    Face(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Vert {
    pub co: [f32; 3],
    pub tag: bool,
    pub select: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
    pub select: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
    pub select: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
    /// Selection history, oldest first.
    pub selected: Vec<Elem>,
}

impl Mesh {
    fn edge_index(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|e| (e.v == [a, b]) || (e.v == [b, a]))
    }

    /// Faces using edge `e`, as `(face, corner)` where the corner is
    /// the index of `e.v[0]`-side vertex in the face loop if the loop
    /// runs `v[0] -> v[1]`, else of the other endpoint.
    fn edge_face_count(&self, e: usize) -> usize {
        let [a, b] = self.edges[e].v;
        self.faces
            .iter()
            .filter(|f| {
                let n = f.verts.len();
                (0..n).any(|i| {
                    let (x, y) = (f.verts[i], f.verts[(i + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })
            .count()
    }

    /// `BM_mesh_edgesplit`. Returns, per original vertex, the list of
    /// vertices it became (first entry is the original index).
    pub fn mesh_edgesplit(
        &mut self,
        use_verts: bool,
        tag_only: bool,
        copy_select: bool,
    ) -> Vec<Vec<usize>> {
        if !tag_only {
            for e in &mut self.edges {
                e.tag = true;
            }
            if use_verts {
                for v in &mut self.verts {
                    v.tag = true;
                }
            }
        }

        // Which vertices to separate at. Upstream tags the endpoints
        // of every tagged edge; with `use_verts` the caller tagged
        // vertices, but a tagged edge with both ends untagged would
        // leave a duplicate edge, so both ends are tagged then.
        let mut split_vert = vec![false; self.verts.len()];
        if use_verts {
            for (i, v) in self.verts.iter().enumerate() {
                split_vert[i] = v.tag;
            }
            for e in &self.edges {
                if e.tag && !split_vert[e.v[0]] && !split_vert[e.v[1]] {
                    split_vert[e.v[0]] = true;
                    split_vert[e.v[1]] = true;
                }
            }
        } else {
            for e in &self.edges {
                if e.tag {
                    split_vert[e.v[0]] = true;
                    split_vert[e.v[1]] = true;
                }
            }
        }

        // For each split vertex, partition its incident face corners
        // (and wire-edge ends) into fans: two corners are in the same
        // fan when joined around the vertex by an edge that is not
        // being split. Each fan gets its own vertex copy.
        // corner_key: (face, corner) -> copy vertex index.
        let mut corner_vert: HashMap<(usize, usize), usize> = HashMap::new();
        // wire edge end: (edge, end) -> copy vertex index.
        let mut wire_end_vert: HashMap<(usize, usize), usize> = HashMap::new();
        let mut vert_copies: Vec<Vec<usize>> =
            (0..self.verts.len()).map(|i| vec![i]).collect();

        for v in 0..self.verts.len() {
            if !split_vert[v] {
                continue;
            }
            // Nodes: face corners at v, then wire-edge ends at v.
            let mut corners: Vec<(usize, usize)> = Vec::new();
            for (fi, f) in self.faces.iter().enumerate() {
                for (ci, &fv) in f.verts.iter().enumerate() {
                    if fv == v {
                        corners.push((fi, ci));
                    }
                }
            }
            let wire_ends: Vec<(usize, usize)> = self
                .edges
                .iter()
                .enumerate()
                .filter(|(ei, e)| e.v.contains(&v) && self.edge_face_count(*ei) == 0)
                .map(|(ei, e)| (ei, if e.v[0] == v { 0 } else { 1 }))
                .collect();

            let node_count = corners.len() + wire_ends.len();
            if node_count <= 1 {
                continue;
            }
            // Union-find over nodes.
            let mut parent: Vec<usize> = (0..node_count).collect();
            fn find(parent: &mut [usize], mut x: usize) -> usize {
                while parent[x] != x {
                    parent[x] = parent[parent[x]];
                    x = parent[x];
                }
                x
            }
            // Corners sharing a non-split edge incident to v join.
            for (ai, &(fa, ca)) in corners.iter().enumerate() {
                let face_a = &self.faces[fa];
                let na = face_a.verts.len();
                let neighbours = [
                    face_a.verts[(ca + na - 1) % na],
                    face_a.verts[(ca + 1) % na],
                ];
                for other in neighbours {
                    let Some(ei) = self.edge_index(v, other) else {
                        continue;
                    };
                    if self.edges[ei].tag {
                        continue; // split edge: fans stay apart
                    }
                    for (bi, &(fb, cb)) in corners.iter().enumerate() {
                        if bi == ai {
                            continue;
                        }
                        let face_b = &self.faces[fb];
                        let nb = face_b.verts.len();
                        let b_neighbours = [
                            face_b.verts[(cb + nb - 1) % nb],
                            face_b.verts[(cb + 1) % nb],
                        ];
                        if b_neighbours.contains(&other) {
                            let (ra, rb) = (find(&mut parent, ai), find(&mut parent, bi));
                            if ra != rb {
                                parent[ra] = rb;
                            }
                        }
                    }
                }
            }
            // Wire ends never join a fan through the vertex itself;
            // each is its own component unless it is the only node.

            // Assign copies in first-seen component order; the first
            // component keeps the original vertex.
            let mut comp_vert: HashMap<usize, usize> = HashMap::new();
            for node in 0..node_count {
                let root = find(&mut parent, node);
                let copy = match comp_vert.get(&root) {
                    Some(&copy) => copy,
                    None => {
                        let copy = if comp_vert.is_empty() {
                            v
                        } else {
                            let mut nv = self.verts[v].clone();
                            nv.tag = false;
                            self.verts.push(nv);
                            let idx = self.verts.len() - 1;
                            vert_copies[v].push(idx);
                            idx
                        };
                        comp_vert.insert(root, copy);
                        copy
                    }
                };
                if node < corners.len() {
                    corner_vert.insert(corners[node], copy);
                } else {
                    wire_end_vert.insert(wire_ends[node - corners.len()], copy);
                }
            }
        }

        // Rewrite face corners to their copies.
        for (fi, f) in self.faces.iter_mut().enumerate() {
            for (ci, fv) in f.verts.iter_mut().enumerate() {
                if let Some(&copy) = corner_vert.get(&(fi, ci)) {
                    *fv = copy;
                }
            }
        }

        // Rebuild edges: one per face side pair (split edges appear
        // once per side, with distinct vertices), plus wire edges
        // re-ended at their copies. Tag/selection come from the
        // original edge between the source vertices.
        let old_edges = std::mem::take(&mut self.edges);
        let mut new_edges: Vec<Edge> = Vec::new();
        let mut edge_map: HashMap<(usize, usize), usize> = HashMap::new();
        let mut old_to_new: Vec<Vec<usize>> = vec![Vec::new(); old_edges.len()];
        let orig_of: Vec<usize> = {
            let mut m: Vec<usize> = (0..self.verts.len()).collect();
            for (orig, copies) in vert_copies.iter().enumerate() {
                for &c in copies {
                    if c < m.len() {
                        m[c] = orig;
                    }
                }
            }
            m
        };
        let mut add_edge = |new_edges: &mut Vec<Edge>,
                            edge_map: &mut HashMap<(usize, usize), usize>,
                            old_to_new: &mut Vec<Vec<usize>>,
                            a: usize,
                            b: usize| {
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(&idx) = edge_map.get(&key) {
                return idx;
            }
            let (oa, ob) = (orig_of[a], orig_of[b]);
            let old = old_edges
                .iter()
                .position(|e| e.v == [oa, ob] || e.v == [ob, oa]);
            let (tag, select) = old
                .map(|oi| (old_edges[oi].tag, old_edges[oi].select && copy_select))
                .unwrap_or((false, false));
            let idx = new_edges.len();
            new_edges.push(Edge { v: [a, b], tag, select });
            edge_map.insert(key, idx);
            if let Some(oi) = old {
                old_to_new[oi].push(idx);
            }
            idx
        };
        for f in &self.faces {
            let n = f.verts.len();
            for i in 0..n {
                add_edge(
                    &mut new_edges,
                    &mut edge_map,
                    &mut old_to_new,
                    f.verts[i],
                    f.verts[(i + 1) % n],
                );
            }
        }
        for (ei, e) in old_edges.iter().enumerate() {
            let is_wire = !self.faces.iter().any(|f| {
                let n = f.verts.len();
                (0..n).any(|i| {
                    let (x, y) = (orig_of[f.verts[i]], orig_of[f.verts[(i + 1) % n]]);
                    (x == e.v[0] && y == e.v[1]) || (x == e.v[1] && y == e.v[0])
                })
            });
            if is_wire {
                let a = wire_end_vert.get(&(ei, 0)).copied().unwrap_or(e.v[0]);
                let b = wire_end_vert.get(&(ei, 1)).copied().unwrap_or(e.v[1]);
                if a != b {
                    add_edge(&mut new_edges, &mut edge_map, &mut old_to_new, a, b);
                }
            }
        }
        self.edges = new_edges;

        // Selection history: copies of selected verts/edges are
        // appended after the original entry (upstream stores them
        // right after the source entry; order among copies is kept).
        if copy_select {
            let mut selected = Vec::new();
            for elem in std::mem::take(&mut self.selected) {
                match elem {
                    Elem::Vert(v) if v < vert_copies.len() => {
                        for &c in &vert_copies[v] {
                            selected.push(Elem::Vert(c));
                        }
                    }
                    Elem::Edge(e) if e < old_to_new.len() && !old_to_new[e].is_empty() => {
                        for &ne in &old_to_new[e] {
                            selected.push(Elem::Edge(ne));
                        }
                    }
                    other => selected.push(other),
                }
            }
            self.selected = selected;
        }

        debug_assert!(
            {
                let mut seen = std::collections::HashSet::new();
                self.edges
                    .iter()
                    .filter(|e| e.tag)
                    .all(|e| seen.insert(if e.v[0] < e.v[1] {
                        (e.v[0], e.v[1])
                    } else {
                        (e.v[1], e.v[0])
                    }))
            },
            "edgesplit left double edges"
        );

        vert_copies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_quads() -> Mesh {
        // Two quads sharing edge 1-2.
        let co = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ];
        let mut mesh = Mesh {
            verts: co.iter().map(|&co| Vert { co, ..Default::default() }).collect(),
            faces: vec![
                Face { verts: vec![0, 1, 2, 3], ..Default::default() },
                Face { verts: vec![1, 4, 5, 2], ..Default::default() },
            ],
            ..Default::default()
        };
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 5), (5, 2)] {
            mesh.edges.push(Edge { v: [a, b], ..Default::default() });
        }
        mesh
    }

    #[test]
    fn splitting_shared_edge_disconnects_quads() {
        let mut mesh = two_quads();
        mesh.edges[1].tag = true; // shared edge 1-2
        let copies = mesh.mesh_edgesplit(false, true, false);
        assert_eq!(copies[1].len(), 2);
        assert_eq!(copies[2].len(), 2);
        let shared: Vec<usize> = mesh.faces[0]
            .verts
            .iter()
            .filter(|v| mesh.faces[1].verts.contains(v))
            .copied()
            .collect();
        assert!(shared.is_empty());
        // The split edge now exists twice, once per quad.
        assert_eq!(mesh.edges.len(), 8);
    }

    #[test]
    fn untagged_mesh_is_unchanged() {
        let mut mesh = two_quads();
        let copies = mesh.mesh_edgesplit(false, true, false);
        assert!(copies.iter().all(|c| c.len() == 1));
        assert_eq!(mesh.verts.len(), 6);
        assert_eq!(mesh.edges.len(), 7);
    }
}
