//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_region.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Region defined by the shortest path(s) between two elements
//! (unordered). Breadth-first topological depths are computed from
//! both endpoints; an element is in the region when the summed depths
//! of its vertices are below the pass count needed to connect them,
//! i.e. it lies on some shortest path. Chains of two-edge manifold
//! vertices are treated as a single edge.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_region.cc";
pub const ORIGINAL_LINES: u32 = 482;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem {
    Vert(usize),
    Edge(usize),
    Face(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_count: usize,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PathType {
    Vert,
    Edge,
    Face,
}

impl Mesh {
    fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.contains(&v))
            .map(|(ei, _)| ei)
            .collect()
    }

    fn edge_face_count(&self, e: usize) -> usize {
        let [a, b] = self.edges[e];
        self.faces
            .iter()
            .filter(|f| {
                let n = f.len();
                (0..n).any(|i| {
                    let (x, y) = (f[i], f[(i + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })
            .count()
    }

    fn other_vert(&self, e: usize, v: usize) -> usize {
        if self.edges[e][0] == v {
            self.edges[e][1]
        } else {
            self.edges[e][0]
        }
    }

    /// Exactly two incident edges, both manifold (two faces each).
    fn vert_is_edge_pair_manifold(&self, v: usize) -> bool {
        let edges = self.vert_edges(v);
        edges.len() == 2 && edges.iter().all(|&e| self.edge_face_count(e) == 2)
    }

    /// Endpoints of the edge chain through a two-edge vertex.
    /// `None` when the chain loops back on itself.
    fn vert_pair_ends(&self, pivot: usize) -> Option<[usize; 2]> {
        let mut ends = [0; 2];
        for (j, &e) in self.vert_edges(pivot).iter().enumerate() {
            let mut e_chain = e;
            let mut v_other = self.other_vert(e_chain, pivot);
            while self.vert_is_edge_pair_manifold(v_other) {
                let e_next = *self
                    .vert_edges(v_other)
                    .iter()
                    .find(|&&x| x != e_chain)
                    .unwrap();
                v_other = self.other_vert(e_next, v_other);
                if v_other == pivot {
                    return None;
                }
                e_chain = e_next;
            }
            ends[j] = v_other;
        }
        Some(ends)
    }

    fn elem_verts(&self, elem: Elem) -> Vec<usize> {
        match elem {
            Elem::Vert(v) => vec![v],
            Elem::Edge(e) => self.edges[e].to_vec(),
            Elem::Face(f) => self.faces[f].clone(),
        }
    }

    /// Core search. `vert_blocked` vertices are not walked over
    /// (upstream: tagged); result elements additionally pass
    /// `elem_blocked` for the edge/face variants.
    fn calc_path_region_elem(
        &self,
        src: Elem,
        dst: Elem,
        path_type: PathType,
        vert_blocked: &[bool],
        elem_blocked: &[bool],
    ) -> Vec<usize> {
        let ele_verts = [self.elem_verts(src), self.elem_verts(dst)];
        let mut depths: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
        let mut pass = 0i32;
        let mut found_all = false;

        for side in 0..2 {
            let side_other = 1 - side;
            depths[side] = vec![-1; self.vert_count];
            let mut stack: Vec<usize> = Vec::new();
            for &v in &ele_verts[side] {
                depths[side][v] = 0;
                if !self.vert_edges(v).is_empty() && !vert_blocked[v] {
                    stack.push(v);
                }
            }
            // Expand chain endpoints so starting mid-chain behaves.
            if path_type != PathType::Face {
                for &v in &ele_verts[side] {
                    if self.vert_is_edge_pair_manifold(v) {
                        if let Some(ends) = self.vert_pair_ends(v) {
                            for v_end in ends {
                                if depths[side][v_end] == -1 {
                                    depths[side][v_end] = 0;
                                    if !vert_blocked[v_end] {
                                        stack.push(v_end);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            found_all = false;
            pass = 1;
            while !stack.is_empty() {
                let mut stack_other: Vec<usize> = Vec::new();
                while let Some(v_a) = stack.pop() {
                    for e in self.vert_edges(v_a) {
                        let mut v_b = self.other_vert(e, v_a);
                        if depths[side][v_b] != -1 {
                            continue;
                        }
                        // Walk along a chain of two-edge vertices,
                        // filling depths until a 3+ edge vertex.
                        let mut e_chain = e;
                        while self.vert_is_edge_pair_manifold(v_b)
                            && depths[side][v_b] == -1
                        {
                            depths[side][v_b] = pass;
                            let e_next = *self
                                .vert_edges(v_b)
                                .iter()
                                .find(|&&x| x != e_chain)
                                .unwrap();
                            v_b = self.other_vert(e_next, v_b);
                            e_chain = e_next;
                        }
                        if depths[side][v_b] == -1 {
                            depths[side][v_b] = pass;
                            if !vert_blocked[v_b] {
                                stack_other.push(v_b);
                            }
                        }
                    }
                }
                found_all = ele_verts[side_other]
                    .iter()
                    .all(|&v| depths[side][v] != -1);
                if found_all {
                    pass += 1;
                    break;
                }
                stack = stack_other;
                pass += 1;
            }
            if !found_all {
                break;
            }
        }

        if !found_all {
            return Vec::new();
        }

        let region_test = |v: usize| {
            depths[0][v] != -1 && depths[1][v] != -1 && depths[0][v] + depths[1][v] < pass
        };
        let region_test_chain = |v: usize| {
            if region_test(v) {
                return true;
            }
            if self.vert_is_edge_pair_manifold(v) {
                if let Some(ends) = self.vert_pair_ends(v) {
                    return region_test(ends[0]) && region_test(ends[1]);
                }
            }
            false
        };

        match path_type {
            PathType::Face => self
                .faces
                .iter()
                .enumerate()
                .filter(|(fi, f)| {
                    if elem_blocked.get(*fi).copied().unwrap_or(false) {
                        return false;
                    }
                    // One failing vertex is allowed on n-gons: fewer
                    // gaps in what a user considers the region.
                    let mut ok_tests = if f.len() > 3 { 1 } else { 0 };
                    for &v in f.iter() {
                        if !region_test_chain(v) {
                            if ok_tests == 0 {
                                return false;
                            }
                            ok_tests -= 1;
                        }
                    }
                    true
                })
                .map(|(fi, _)| fi)
                .collect(),
            PathType::Edge => self
                .edges
                .iter()
                .enumerate()
                .filter(|(ei, e)| {
                    !elem_blocked.get(*ei).copied().unwrap_or(false)
                        && e.iter().all(|&v| region_test_chain(v))
                })
                .map(|(ei, _)| ei)
                .collect(),
            PathType::Vert => (0..self.vert_count)
                .filter(|&v| region_test_chain(v))
                .collect(),
        }
    }

    /// `BM_mesh_calc_path_region_vert`.
    pub fn calc_path_region_vert(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let vert_blocked: Vec<bool> = (0..self.vert_count).map(|v| !filter_fn(v)).collect();
        self.calc_path_region_elem(src, dst, PathType::Vert, &vert_blocked, &[])
    }

    /// `BM_mesh_calc_path_region_edge`. The edge filter is flushed to
    /// vertices: a vertex is walkable if any passing edge uses it.
    pub fn calc_path_region_edge(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let elem_blocked: Vec<bool> = (0..self.edges.len()).map(|e| !filter_fn(e)).collect();
        let mut vert_blocked = vec![true; self.vert_count];
        for (ei, e) in self.edges.iter().enumerate() {
            if !elem_blocked[ei] {
                vert_blocked[e[0]] = false;
                vert_blocked[e[1]] = false;
            }
        }
        self.calc_path_region_elem(src, dst, PathType::Edge, &vert_blocked, &elem_blocked)
    }

    /// `BM_mesh_calc_path_region_face`. The face filter is flushed to
    /// vertices likewise.
    pub fn calc_path_region_face(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let elem_blocked: Vec<bool> = (0..self.faces.len()).map(|f| !filter_fn(f)).collect();
        let mut vert_blocked = vec![true; self.vert_count];
        for (fi, f) in self.faces.iter().enumerate() {
            if !elem_blocked[fi] {
                for &v in f {
                    vert_blocked[v] = false;
                }
            }
        }
        self.calc_path_region_elem(src, dst, PathType::Face, &vert_blocked, &elem_blocked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip() -> Mesh {
        // Three quads in a row: verts 0..8, faces 0,1,2.
        let mut mesh = Mesh { vert_count: 8, ..Default::default() };
        for i in 0..3 {
            let a = i * 2;
            mesh.faces.push(vec![a, a + 1, a + 3, a + 2]);
        }
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f[i], f[(i + 1) % 4]];
                if !mesh.edges.iter().any(|x| *x == e || *x == [e[1], e[0]]) {
                    mesh.edges.push(e);
                }
            }
        }
        mesh
    }

    #[test]
    fn face_region_spans_strip() {
        let mesh = strip();
        let region =
            mesh.calc_path_region_face(Elem::Face(0), Elem::Face(2), &|_| true);
        assert_eq!(region, vec![0, 1, 2]);
    }

    #[test]
    fn vert_region_between_ends() {
        let mesh = strip();
        let region =
            mesh.calc_path_region_vert(Elem::Vert(0), Elem::Vert(7), &|_| true);
        assert!(region.contains(&0));
        assert!(region.contains(&7));
        assert!(!region.is_empty());
    }

    #[test]
    fn disconnected_region_is_empty() {
        let mut mesh = strip();
        mesh.vert_count = 9; // isolated vertex 8
        let region =
            mesh.calc_path_region_vert(Elem::Vert(0), Elem::Vert(8), &|_| true);
        assert!(region.is_empty());
    }
}
