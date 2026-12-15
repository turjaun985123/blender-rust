//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_edgenet.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Edge-net fill: find cycles of boundary/wire edges and create faces
//! from them. Two breadth-first walks grow from either end of a seed
//! edge (passes `+n` / `-n`); when they meet through an edge whose
//! sides touch different faces (or no face), the joined walk is a
//! face. Candidate faces are re-checked against every edge of the
//! cycle so a shorter cycle wins over a long strange one.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_edgenet.cc";
pub const ORIGINAL_LINES: u32 = 482;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct Vert {
    pub co: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

const FLAG_IS_MIXFACE: u8 = 1 << 0;

#[derive(Clone, Copy, Default)]
struct VertNetInfo {
    prev: usize,
    pass: i32,
    /// Face connected to the edge from `prev`, or -1 for wire.
    face: i32,
    flag: u8,
}

impl Mesh {
    fn edge_faces(&self, e: usize) -> Vec<usize> {
        let [a, b] = self.edges[e].v;
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                let n = f.verts.len();
                (0..n).any(|i| {
                    let (x, y) = (f.verts[i], f.verts[(i + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })
            .map(|(fi, _)| fi)
            .collect()
    }

    /// Edge can be used in a path: tagged, boundary or wire.
    fn edge_step_ok(&self, e: usize) -> bool {
        self.edges[e].tag && self.edge_faces(e).len() <= 1
    }

    fn edge_face(&self, e: usize) -> i32 {
        self.edge_faces(e).first().map(|&f| f as i32).unwrap_or(-1)
    }

    fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.v.contains(&v))
            .map(|(ei, _)| ei)
            .collect()
    }

    fn other_vert(&self, e: usize, v: usize) -> usize {
        if self.edges[e].v[0] == v {
            self.edges[e].v[1]
        } else {
            self.edges[e].v[0]
        }
    }

    fn edge_exists(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|e| e.v == [a, b] || e.v == [b, a])
    }

    /// Half a loop: walk `prev` links while the pass matches.
    fn path_from_pass(&self, mut v: usize, info: &[VertNetInfo]) -> Vec<usize> {
        let pass = info[v].pass;
        let mut path = Vec::new();
        loop {
            path.push(v);
            v = info[v].prev;
            if info[v].pass != pass {
                break;
            }
        }
        path
    }

    /// Would the cycle through `v1`/`v2` overlap an existing face
    /// whose vertices are a subset of the cycle?
    fn path_check_overlap(&self, v1: usize, v2: usize, info: &[VertNetInfo]) -> bool {
        let mut verts = self.path_from_pass(v1, info);
        verts.extend(self.path_from_pass(v2, info));
        if verts.is_empty() {
            return false;
        }
        self.faces.iter().any(|f| {
            f.verts.len() <= verts.len() && f.verts.iter().all(|v| verts.contains(v))
        })
    }

    /// Step from `v_curr` to unvisited neighbours; returns the
    /// connecting edge when the two walks meet.
    fn path_step(
        &self,
        mut v_curr: usize,
        next: &mut Vec<usize>,
        info: &mut [VertNetInfo],
    ) -> Option<usize> {
        loop {
            let mut tot = 0;
            let mut added = 0;
            for e in self.vert_edges(v_curr) {
                let v_next = self.other_vert(e, v_curr);
                if v_next == info[v_curr].prev {
                    continue;
                }
                if self.edge_step_ok(e) {
                    if info[v_curr].pass != info[v_next].pass {
                        if info[v_curr].pass == -info[v_next].pass {
                            if info[v_curr].flag & FLAG_IS_MIXFACE != 0
                                || info[v_next].flag & FLAG_IS_MIXFACE != 0
                            {
                                if !self.path_check_overlap(v_curr, v_next, info) {
                                    return Some(e);
                                }
                            }
                        } else {
                            let face = self.edge_face(e);
                            info[v_next].face = face;
                            info[v_next].pass = info[v_curr].pass;
                            info[v_next].prev = v_curr;
                            info[v_next].flag &= !FLAG_IS_MIXFACE;
                            if info[v_curr].flag & FLAG_IS_MIXFACE != 0
                                || face == -1
                                || face != info[v_curr].face
                            {
                                info[v_next].flag |= FLAG_IS_MIXFACE;
                            }
                            next.push(v_next);
                            added += 1;
                        }
                    }
                }
                tot += 1;
            }
            // Walk straight along wire-edge chains without recursing.
            if added == 1 && tot == 1 {
                v_curr = next.pop().unwrap();
                continue;
            }
            return None;
        }
    }

    /// Given a seed edge, find the first cycle that can form a face.
    /// Returns `(path, cost)`; cost is BFS layers spent.
    fn path_calc(
        &mut self,
        e: usize,
        pass_nr: i32,
        path_cost_max: u32,
        info: &mut [VertNetInfo],
    ) -> Option<(Vec<usize>, u32)> {
        debug_assert!(self.edge_step_ok(e));
        let [v1, v2] = self.edges[e].v;
        let f_index = self.edge_face(e);
        let flag = if f_index == -1 { FLAG_IS_MIXFACE } else { 0 };
        info[v1] = VertNetInfo { prev: v2, pass: pass_nr, face: f_index, flag };
        info[v2] = VertNetInfo { prev: v1, pass: -pass_nr, face: f_index, flag };

        let mut prev_layer = vec![v2, v1];
        let mut path_cost = 0u32;
        loop {
            if path_cost >= path_cost_max {
                return None;
            }
            let mut next_layer: Vec<usize> = Vec::new();
            let mut found = false;
            while let Some(v) = prev_layer.pop() {
                let before = next_layer.len();
                if let Some(e_found) = self.path_step(v, &mut next_layer, info) {
                    let [a, b] = self.edges[e_found].v;
                    let mut path = self.path_from_pass(a, info);
                    path.reverse();
                    path.extend(self.path_from_pass(b, info));
                    return Some((path, path_cost));
                }
                if next_layer.len() != before {
                    found = true;
                }
            }
            path_cost += 1;
            prev_layer = next_layer;
            if !found {
                break;
            }
        }
        // Tag not to search again.
        self.edges[e].tag = false;
        None
    }

    /// `path_calc`, then verify no edge of the cycle yields a
    /// cheaper (shorter) cycle; keep the best found.
    fn path_calc_best(
        &mut self,
        e: usize,
        pass_nr: &mut i32,
        info: &mut [VertNetInfo],
    ) -> Option<Vec<usize>> {
        let (mut path, mut path_cost) = self.path_calc(e, *pass_nr, u32::MAX, info)?;
        *pass_nr += 1;
        if path_cost < 1 {
            return Some(path);
        }
        let n = path.len();
        for i in 0..n {
            let e_other = self.edge_exists(path[i], path[(i + n - 1) % n]).unwrap();
            if e_other != e {
                if let Some((path_test, cost_test)) =
                    self.path_calc(e_other, *pass_nr, path_cost, info)
                {
                    debug_assert!(cost_test < path_cost);
                    path = path_test;
                    path_cost = cost_test;
                }
                *pass_nr += 1;
            }
        }
        Some(path)
    }

    /// `BM_mesh_edgenet`. New faces may be flipped arbitrarily and
    /// have no calculated normals; the caller orients them.
    pub fn mesh_edgenet(&mut self, use_edge_tag: bool, use_new_face_tag: bool) {
        if !use_edge_tag {
            for e in 0..self.edges.len() {
                let ok = self.edge_faces(e).len() <= 1;
                self.edges[e].tag = ok;
            }
        }
        let mut info = vec![VertNetInfo::default(); self.verts.len()];
        let mut edge_queue: Vec<usize> = Vec::new();
        let mut pass_nr = 1i32;

        loop {
            // Next seed edge: queued first, else scan.
            let mut seed = None;
            while let Some(e) = edge_queue.pop() {
                if self.edge_step_ok(e) {
                    seed = Some(e);
                    break;
                }
            }
            if seed.is_none() {
                seed = (0..self.edges.len()).find(|&e| self.edge_step_ok(e));
            }
            let Some(e) = seed else { break };

            if let Some(path) = self.path_calc_best(e, &mut pass_nr, &mut info) {
                // Create the face; its edges may seed further fills.
                let n = path.len();
                for i in 0..n {
                    if let Some(ei) = self.edge_exists(path[i], path[(i + 1) % n]) {
                        if self.edge_step_ok(ei) {
                            edge_queue.push(ei);
                        }
                    }
                }
                self.faces.push(Face { verts: path, tag: use_new_face_tag });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_wire() -> Mesh {
        Mesh {
            verts: (0..4).map(|_| Vert::default()).collect(),
            edges: vec![
                Edge { v: [0, 1], tag: false },
                Edge { v: [1, 2], tag: false },
                Edge { v: [2, 3], tag: false },
                Edge { v: [3, 0], tag: false },
            ],
            faces: Vec::new(),
        }
    }

    #[test]
    fn fills_wire_square() {
        let mut mesh = square_wire();
        mesh.mesh_edgenet(false, true);
        assert_eq!(mesh.faces.len(), 1);
        assert_eq!(mesh.faces[0].verts.len(), 4);
        assert!(mesh.faces[0].tag);
    }

    #[test]
    fn fills_open_box_top() {
        // Cube without top face: boundary square gets filled, the
        // existing faces are not duplicated.
        let mut mesh = square_wire();
        for v in 0..4 {
            mesh.verts.push(Vert::default());
            mesh.edges.push(Edge { v: [v, v + 4], tag: false });
        }
        for i in 0..4 {
            mesh.edges.push(Edge { v: [4 + i, 4 + (i + 1) % 4], tag: false });
        }
        mesh.faces.push(Face { verts: vec![0, 3, 2, 1], tag: false });
        for i in 0..4 {
            mesh.faces.push(Face {
                verts: vec![i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i],
                tag: false,
            });
        }
        mesh.mesh_edgenet(false, false);
        assert_eq!(mesh.faces.len(), 6);
        let top = mesh.faces.last().unwrap();
        assert!(top.verts.iter().all(|&v| v >= 4));
    }

    #[test]
    fn tagged_only_respects_tags() {
        let mut mesh = square_wire();
        mesh.mesh_edgenet(true, false); // nothing tagged
        assert!(mesh.faces.is_empty());
    }
}
