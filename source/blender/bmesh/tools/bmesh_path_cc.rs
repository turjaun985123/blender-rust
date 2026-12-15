//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Shortest path between two vertices, edges or faces (Dijkstra).
//! All three searches share the upstream cost model: geometric length
//! biased against sharp turns, or 1 per step for topology distance.
//! Element indices replace pointers; the visited/tag flags upstream
//! stores on elements are local arrays here, so the mesh is not mutated.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path.cc";
pub const ORIGINAL_LINES: u32 = 596;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug, Default)]
pub struct CalcPathParams {
    pub use_topology_distance: bool,
    pub use_step_face: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_co: Vec<[f32; 3]>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
}

// --- small vector helpers -------------------------------------------------

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    len(sub(a, b))
}
fn normalize(a: [f32; 3]) -> ([f32; 3], f32) {
    let l = len(a);
    if l > 0.0 {
        (scale(a, 1.0 / l), l)
    } else {
        ([0.0; 3], 0.0)
    }
}

/// Cost of stepping `v1 -> v2 -> v3`: summed lengths, biased up for
/// sharp turns so equal-length paths prefer fewer turns. Skip flags
/// measure from a boundary (endpoint face centers are ignored).
fn step_cost_3_ex(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3], skip_12: bool, skip_23: bool) -> f32 {
    let (d1, cost_12) = normalize(sub(v2, v1));
    let (d2, cost_23) = normalize(sub(v3, v2));
    let cost = (if skip_12 { 0.0 } else { cost_12 }) + (if skip_23 { 0.0 } else { cost_23 });
    cost * (1.0 + 0.5 * (2.0 - dot(d1, d2).abs().sqrt()))
}

fn step_cost_3(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3]) -> f32 {
    step_cost_3_ex(v1, v2, v3, false, false)
}

// --- Dijkstra core --------------------------------------------------------

#[derive(PartialEq)]
struct HeapItem {
    cost: f32,
    elem: usize,
}
impl Eq for HeapItem {}
impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap; invert for min-first.
        other.cost.total_cmp(&self.cost)
    }
}

struct Search {
    heap: BinaryHeap<HeapItem>,
    cost: Vec<f32>,
    prev: Vec<Option<usize>>,
    visited: Vec<bool>,
}

impl Search {
    fn new(count: usize, blocked: &[bool], src: usize) -> Self {
        let mut visited = blocked.to_vec();
        visited.resize(count, false);
        let mut search = Self {
            heap: BinaryHeap::new(),
            cost: vec![f32::MAX; count],
            prev: vec![None; count],
            visited,
        };
        search.cost[src] = 0.0;
        search.heap.push(HeapItem { cost: 0.0, elem: src });
        search
    }

    fn relax(&mut self, from: usize, to: usize, step: f32) {
        if self.visited[to] {
            return;
        }
        let cost_new = self.cost[from] + step;
        if self.cost[to] > cost_new {
            self.cost[to] = cost_new;
            self.prev[to] = Some(from);
            self.heap.push(HeapItem { cost: cost_new, elem: to });
        }
    }

    /// Run until `dst` is popped; `expand` relaxes neighbours of a
    /// freshly visited element. Returns the path src..=dst.
    fn run(
        mut self,
        dst: usize,
        mut expand: impl FnMut(&mut Search, usize),
    ) -> Vec<usize> {
        let mut reached = false;
        while let Some(item) = self.heap.pop() {
            let elem = item.elem;
            if elem == dst {
                reached = true;
                break;
            }
            if !self.visited[elem] {
                self.visited[elem] = true;
                expand(&mut self, elem);
            }
        }
        if !reached {
            return Vec::new();
        }
        let mut path = vec![dst];
        let mut cur = dst;
        while let Some(p) = self.prev[cur] {
            path.push(p);
            cur = p;
        }
        path.reverse();
        path
    }
}

impl Mesh {
    fn vert_edges(&self) -> Vec<Vec<usize>> {
        let mut map = vec![Vec::new(); self.vert_co.len()];
        for (ei, e) in self.edges.iter().enumerate() {
            map[e[0]].push(ei);
            map[e[1]].push(ei);
        }
        map
    }

    fn vert_faces(&self) -> Vec<Vec<usize>> {
        let mut map = vec![Vec::new(); self.vert_co.len()];
        for (fi, f) in self.faces.iter().enumerate() {
            for &v in f {
                map[v].push(fi);
            }
        }
        map
    }

    fn edge_faces(&self, e: usize) -> Vec<usize> {
        let [a, b] = self.edges[e];
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                let n = f.len();
                (0..n).any(|i| {
                    let (x, y) = (f[i], f[(i + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })
            .map(|(fi, _)| fi)
            .collect()
    }

    /// Median-weighted face center (weights: adjacent edge lengths).
    fn face_center(&self, f: usize) -> [f32; 3] {
        let face = &self.faces[f];
        let n = face.len();
        let mut cent = [0.0; 3];
        let mut totw = 0.0;
        let mut w_prev = dist(self.vert_co[face[n - 1]], self.vert_co[face[0]]);
        for i in 0..n {
            let w_curr = dist(self.vert_co[face[i]], self.vert_co[face[(i + 1) % n]]);
            let w = w_curr + w_prev;
            cent = add(cent, scale(self.vert_co[face[i]], w));
            totw += w;
            w_prev = w_curr;
        }
        if totw != 0.0 {
            cent = scale(cent, 1.0 / totw);
        }
        cent
    }

    /// `BM_mesh_calc_path_vert`.
    pub fn calc_path_vert(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let blocked: Vec<bool> = (0..self.vert_co.len()).map(|v| !filter_fn(v)).collect();
        let vert_edges = self.vert_edges();
        let vert_faces = self.vert_faces();
        let search = Search::new(self.vert_co.len(), &blocked, src);
        search.run(dst, |search, v_a| {
            let step = |v_b: usize| {
                if params.use_topology_distance {
                    1.0
                } else {
                    dist(self.vert_co[v_a], self.vert_co[v_b])
                }
            };
            for &ei in &vert_edges[v_a] {
                let e = self.edges[ei];
                let v_b = if e[0] == v_a { e[1] } else { e[0] };
                search.relax(v_a, v_b, step(v_b));
            }
            if params.use_step_face {
                for &fi in &vert_faces[v_a] {
                    let face = &self.faces[fi];
                    if face.len() > 3 {
                        let pos = face.iter().position(|&v| v == v_a).unwrap();
                        // All face verts except v_a and its neighbours.
                        for k in 2..face.len() - 1 {
                            let v_b = face[(pos + k) % face.len()];
                            search.relax(v_a, v_b, step(v_b));
                        }
                    }
                }
            }
        })
    }

    /// `BM_mesh_calc_path_edge`.
    pub fn calc_path_edge(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let blocked: Vec<bool> = (0..self.edges.len()).map(|e| !filter_fn(e)).collect();
        let vert_edges = self.vert_edges();
        // Vertices of visited edges are tagged too, preventing the
        // path from overlapping itself (upstream #137456).
        let mut vert_visited = vec![false; self.vert_co.len()];
        let search = Search::new(self.edges.len(), &blocked, src);
        search.run(dst, |search, e_a| {
            vert_visited[self.edges[e_a][0]] = true;
            vert_visited[self.edges[e_a][1]] = true;
            if !params.use_step_face || self.edge_faces(e_a).is_empty() {
                // Step to edges sharing a vertex (not through the
                // vertex the path arrived from).
                for &v in &self.edges[e_a] {
                    if let Some(prev) = search.prev[e_a] {
                        if self.edges[prev].contains(&v) {
                            continue;
                        }
                    }
                    for &e_b in &vert_edges[v] {
                        let other = if self.edges[e_b][0] == v {
                            self.edges[e_b][1]
                        } else {
                            self.edges[e_b][0]
                        };
                        if vert_visited[other] {
                            continue;
                        }
                        let step = if params.use_topology_distance {
                            1.0
                        } else {
                            let v1 = self.edges[e_a]
                                .iter()
                                .find(|&&x| x != v)
                                .map(|&x| self.vert_co[x])
                                .unwrap();
                            step_cost_3(v1, self.vert_co[v], self.vert_co[other])
                        };
                        search.relax(e_a, e_b, step);
                    }
                }
            } else {
                // Step over faces: other edges of each face using e_a
                // (selects an edge ring instead of a loop).
                for fi in self.edge_faces(e_a) {
                    let face = &self.faces[fi];
                    let n = face.len();
                    for i in 0..n {
                        let (a, b) = (face[i], face[(i + 1) % n]);
                        if [a, b] == self.edges[e_a] || [b, a] == self.edges[e_a] {
                            continue;
                        }
                        let Some(e_b) = self
                            .edges
                            .iter()
                            .position(|e| *e == [a, b] || *e == [b, a])
                        else {
                            continue;
                        };
                        let step = if params.use_topology_distance {
                            1.0
                        } else {
                            // Upstream measures from each edge's first
                            // vertex (midpoint of a point with itself),
                            // not the edge midpoint; kept as-is.
                            step_cost_3(
                                self.vert_co[self.edges[e_a][0]],
                                self.vert_co[self.edges[e_b][0]],
                                self.face_center(fi),
                            )
                        };
                        search.relax(e_a, e_b, step);
                    }
                }
            }
        })
    }

    /// `BM_mesh_calc_path_face`.
    pub fn calc_path_face(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let blocked: Vec<bool> = (0..self.faces.len()).map(|f| !filter_fn(f)).collect();
        let vert_faces = self.vert_faces();
        let endpoints = [src, dst];
        let search = Search::new(self.faces.len(), &blocked, src);
        search.run(dst, |search, f_a| {
            let face_a = self.faces[f_a].clone();
            let n = face_a.len();
            // Across shared edges.
            for i in 0..n {
                let (a, b) = (face_a[i], face_a[(i + 1) % n]);
                for &f_b in &vert_faces[a] {
                    if f_b == f_a || !self.faces[f_b].contains(&b) {
                        continue;
                    }
                    // Must share the edge, not just both vertices.
                    let fb = &self.faces[f_b];
                    let m = fb.len();
                    let shares = (0..m).any(|j| {
                        let (x, y) = (fb[j], fb[(j + 1) % m]);
                        (x == a && y == b) || (x == b && y == a)
                    });
                    if !shares {
                        continue;
                    }
                    let step = if params.use_topology_distance {
                        1.0
                    } else {
                        facetag_cut_cost_edge(
                            self.face_center(f_a),
                            self.face_center(f_b),
                            self.vert_co[a],
                            self.vert_co[b],
                            f_a == endpoints[0],
                            f_b == endpoints[1],
                        )
                    };
                    search.relax(f_a, f_b, step);
                }
            }
            if params.use_step_face {
                // Across shared vertices, excluding faces that also
                // share an edge with f_a at that vertex.
                for &v in &face_a {
                    for &f_b in &vert_faces[v] {
                        if f_b == f_a {
                            continue;
                        }
                        let shares_edge = {
                            let fb = &self.faces[f_b];
                            let pos_b = fb.iter().position(|&x| x == v).unwrap();
                            let pos_a = face_a.iter().position(|&x| x == v).unwrap();
                            let a_next = face_a[(pos_a + 1) % n];
                            let a_prev = face_a[(pos_a + n - 1) % n];
                            let b_next = fb[(pos_b + 1) % fb.len()];
                            let b_prev = fb[(pos_b + fb.len() - 1) % fb.len()];
                            [a_next, a_prev].iter().any(|x| *x == b_next || *x == b_prev)
                        };
                        if shares_edge {
                            continue;
                        }
                        let step = if params.use_topology_distance {
                            1.0
                        } else {
                            step_cost_3_ex(
                                self.face_center(f_a),
                                self.vert_co[v],
                                self.face_center(f_b),
                                f_a == endpoints[0],
                                f_b == endpoints[1],
                            )
                        };
                        search.relax(f_a, f_b, step);
                    }
                }
            }
        })
    }
}

/// Face-step cost through a shared edge: measure via the point on the
/// edge closest to the line between face centers (better for fans).
fn facetag_cut_cost_edge(
    f_a_cent: [f32; 3],
    f_b_cent: [f32; 3],
    e_v1: [f32; 3],
    e_v2: [f32; 3],
    skip_a: bool,
    skip_b: bool,
) -> f32 {
    // Closest point parameter on e_v1..e_v2 to the center line.
    let d1 = sub(e_v2, e_v1);
    let d2 = sub(f_b_cent, f_a_cent);
    let r = sub(e_v1, f_a_cent);
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let (c, b) = (dot(d1, r), dot(d1, d2));
    let denom = a * e - b * b;
    let factor = if denom > 0.0 {
        (b * f - c * e) / denom
    } else {
        0.0
    };
    let e_cent = if factor < 0.0 {
        e_v1
    } else if factor > 1.0 {
        e_v2
    } else {
        add(e_v1, scale(d1, factor))
    };
    step_cost_3_ex(f_a_cent, e_cent, f_b_cent, skip_a, skip_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Mesh {
        // 3x3 vertex grid, quads; edges along grid lines.
        let mut mesh = Mesh::default();
        for y in 0..3 {
            for x in 0..3 {
                mesh.vert_co.push([x as f32, y as f32, 0.0]);
            }
        }
        for y in 0..3 {
            for x in 0..3 {
                if x < 2 {
                    mesh.edges.push([y * 3 + x, y * 3 + x + 1]);
                }
                if y < 2 {
                    mesh.edges.push([y * 3 + x, (y + 1) * 3 + x]);
                }
            }
        }
        for y in 0..2 {
            for x in 0..2 {
                let a = y * 3 + x;
                mesh.faces.push(vec![a, a + 1, a + 4, a + 3]);
            }
        }
        mesh
    }

    #[test]
    fn vert_path_crosses_grid() {
        let mesh = grid();
        let path = mesh.calc_path_vert(0, 8, &CalcPathParams::default(), &|_| true);
        assert_eq!(path.first(), Some(&0));
        assert_eq!(path.last(), Some(&8));
        assert_eq!(path.len(), 5); // Manhattan distance 4
    }

    #[test]
    fn blocked_verts_force_detour_or_fail() {
        let mesh = grid();
        // Block the whole middle column except the center row ends.
        let path = mesh.calc_path_vert(0, 2, &CalcPathParams::default(), &|v| v != 1);
        assert_eq!(path, vec![0, 3, 4, 5, 2]);
        let none = mesh.calc_path_vert(0, 2, &CalcPathParams::default(), &|v| ![1, 4, 7].contains(&v));
        assert!(none.is_empty());
    }

    #[test]
    fn face_path_and_topology_distance() {
        let mesh = grid();
        let params = CalcPathParams { use_topology_distance: true, use_step_face: false };
        let path = mesh.calc_path_face(0, 3, &params, &|_| true);
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], 0);
        assert_eq!(path[2], 3);
    }

    #[test]
    fn edge_path_connects() {
        let mesh = grid();
        let path = mesh.calc_path_edge(0, 1, &CalcPathParams::default(), &|_| true);
        assert_eq!(path.first(), Some(&0));
        assert_eq!(path.last(), Some(&1));
        assert!(path.len() >= 2);
    }
}
