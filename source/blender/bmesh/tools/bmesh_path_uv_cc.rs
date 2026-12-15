//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_uv.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Shortest path between two elements in UV space (Dijkstra over
//! loops/faces). Steps only cross where UVs are shared, so seams bound
//! the search. Loops carry their UVs directly instead of a custom-data
//! offset; `cd_loop_uv_offset` is kept in the params for parity.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_uv.cc";
pub const ORIGINAL_LINES: u32 = 619;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug)]
pub struct CalcPathUvParams {
    pub use_topology_distance: bool,
    pub use_step_face: bool,
    pub cd_loop_uv_offset: i32,
    /// UV y is divided by this before measuring. Must be non-zero.
    pub aspect_y: f32,
}

impl Default for CalcPathUvParams {
    fn default() -> Self {
        Self {
            use_topology_distance: false,
            use_step_face: false,
            cd_loop_uv_offset: 0,
            aspect_y: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Loop {
    pub vert: usize,
    pub uv: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_count: usize,
    /// Explicit edges (for edge identity / radial lookup).
    pub edges: Vec<[usize; 2]>,
    /// Faces as loops in winding order.
    pub faces: Vec<Vec<Loop>>,
}

impl Mesh {
    pub fn loop_count(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }

    /// Flattened loop index of `(face, corner)`.
    pub fn loop_index(&self, face: usize, corner: usize) -> usize {
        self.faces[..face].iter().map(|f| f.len()).sum::<usize>() + corner
    }

    fn loop_at(&self, index: usize) -> (usize, usize) {
        let mut rest = index;
        for (fi, f) in self.faces.iter().enumerate() {
            if rest < f.len() {
                return (fi, rest);
            }
            rest -= f.len();
        }
        panic!("loop index out of range");
    }

    fn get_loop(&self, index: usize) -> Loop {
        let (fi, ci) = self.loop_at(index);
        self.faces[fi][ci]
    }

    fn next_loop(&self, index: usize) -> usize {
        let (fi, ci) = self.loop_at(index);
        self.loop_index(fi, (ci + 1) % self.faces[fi].len())
    }

    fn prev_loop(&self, index: usize) -> usize {
        let (fi, ci) = self.loop_at(index);
        let n = self.faces[fi].len();
        self.loop_index(fi, (ci + n - 1) % n)
    }

    fn loop_edge(&self, index: usize) -> [usize; 2] {
        [self.get_loop(index).vert, self.get_loop(self.next_loop(index)).vert]
    }

    /// Loops at a vertex.
    fn loops_of_vert(&self, vert: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut base = 0;
        for f in &self.faces {
            for (ci, l) in f.iter().enumerate() {
                if l.vert == vert {
                    out.push(base + ci);
                }
            }
            base += f.len();
        }
        out
    }

    /// Loops whose edge is `edge` (either direction): the radial cycle.
    fn loops_of_edge(&self, edge: [usize; 2]) -> Vec<usize> {
        let mut out = Vec::new();
        let mut base = 0;
        for f in &self.faces {
            for ci in 0..f.len() {
                let idx = base + ci;
                let e = self.loop_edge(idx);
                if e == edge || e == [edge[1], edge[0]] {
                    out.push(idx);
                }
            }
            base += f.len();
        }
        out
    }

    fn share_vert_uv(&self, a: usize, b: usize) -> bool {
        let (la, lb) = (self.get_loop(a), self.get_loop(b));
        la.vert == lb.vert && la.uv == lb.uv
    }

    fn share_edge_uv(&self, a: usize, b: usize) -> bool {
        if self.loop_edge(a) != self.loop_edge(b)
            && self.loop_edge(a) != [self.loop_edge(b)[1], self.loop_edge(b)[0]]
        {
            return false;
        }
        let (a0, a1) = (self.get_loop(a), self.get_loop(self.next_loop(a)));
        let (mut b0, mut b1) = (self.get_loop(b), self.get_loop(self.next_loop(b)));
        if a0.vert != b0.vert {
            std::mem::swap(&mut b0, &mut b1);
        }
        a0.uv == b0.uv && a1.uv == b1.uv
    }

    fn uv_aspect(&self, index: usize, aspect_y: f32) -> [f32; 2] {
        let uv = self.get_loop(index).uv;
        [uv[0], uv[1] / aspect_y]
    }

    /// Median-weighted UV face center, aspect applied then reversed
    /// (upstream returns un-aspected coordinates; callers re-apply).
    fn face_uv_center(&self, face: usize, aspect: [f32; 2]) -> [f32; 2] {
        let f = &self.faces[face];
        let n = f.len();
        let uv = |i: usize| [f[i].uv[0] * aspect[0], f[i].uv[1] * aspect[1]];
        let mut cent = [0.0; 2];
        let mut totw = 0.0;
        let mut w_prev = dist2(uv(n - 1), uv(0));
        for i in 0..n {
            let w_curr = dist2(uv(i), uv((i + 1) % n));
            let w = w_curr + w_prev;
            cent = add2(cent, scale2(uv(i), w));
            totw += w;
            w_prev = w_curr;
        }
        if totw != 0.0 {
            cent = scale2(cent, 1.0 / totw);
        }
        [cent[0] / aspect[0], cent[1] / aspect[1]]
    }

    /// `BM_mesh_calc_path_uv_vert`: path of loops from `src` to any
    /// loop sharing `dst`'s vertex and UV.
    pub fn calc_path_uv_vert(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        assert!(params.aspect_y != 0.0);
        let blocked: Vec<bool> = (0..self.loop_count()).map(|l| !filter_fn(l)).collect();
        dijkstra(self.loop_count(), &blocked, src, |search, l_a| {
            if self.share_vert_uv(l_a, dst) {
                return true;
            }
            let uv_a = self.uv_aspect(l_a, params.aspect_y);
            for l in self.loops_of_vert(self.get_loop(l_a).vert) {
                if self.get_loop(l).uv != self.get_loop(l_a).uv {
                    continue;
                }
                // Tag all loops at this UV vert to avoid re-walking.
                search.visited[l] = true;
                let (fi, ci) = self.loop_at(l);
                let n = self.faces[fi].len();
                let corners: Vec<usize> = if params.use_step_face {
                    (1..n).map(|k| (ci + k) % n).collect()
                } else {
                    vec![(ci + 1) % n, (ci + n - 1) % n]
                };
                for corner in corners {
                    let l_b = self.loop_index(fi, corner);
                    let step = if params.use_topology_distance {
                        1.0
                    } else {
                        dist2(uv_a, self.uv_aspect(l_b, params.aspect_y))
                    };
                    search.relax(l_a, l_b, step);
                }
            }
            false
        })
    }

    /// `BM_mesh_calc_path_uv_edge`: path of loops (each naming its
    /// edge) from `src` to any loop sharing `dst`'s edge and UVs.
    pub fn calc_path_uv_edge(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        assert!(params.aspect_y != 0.0);
        let blocked: Vec<bool> = (0..self.loop_count()).map(|l| !filter_fn(l)).collect();
        dijkstra(self.loop_count(), &blocked, src, |search, l_a| {
            if self.loop_edge(l_a) == self.loop_edge(dst)
                || self.loop_edge(l_a) == [self.loop_edge(dst)[1], self.loop_edge(dst)[0]]
            {
                if self.share_edge_uv(l_a, dst) {
                    return true;
                }
            }
            if !params.use_step_face {
                for l_a_vert in [l_a, self.next_loop(l_a)] {
                    // Skip the UV vert the path arrived through.
                    if let Some(l_prev) = search.prev[l_a] {
                        let prev_vert_loop = if self.get_loop(l_a_vert).vert
                            == self.get_loop(l_prev).vert
                        {
                            Some(l_prev)
                        } else if self.get_loop(l_a_vert).vert
                            == self.get_loop(self.next_loop(l_prev)).vert
                        {
                            Some(self.next_loop(l_prev))
                        } else {
                            None
                        };
                        if let Some(pv) = prev_vert_loop {
                            if self.share_vert_uv(l_a_vert, pv) {
                                continue;
                            }
                        }
                    }
                    let vert = self.get_loop(l_a_vert).vert;
                    for e in &self.edges {
                        if !e.contains(&vert) {
                            continue;
                        }
                        for l_b in self.loops_of_edge(*e) {
                            let l_b_vert = if self.get_loop(l_b).vert == vert {
                                l_b
                            } else {
                                self.next_loop(l_b)
                            };
                            if !self.share_vert_uv(l_a_vert, l_b_vert) {
                                continue;
                            }
                            let step = if params.use_topology_distance {
                                1.0
                            } else {
                                self.edgetag_cut_cost_vert(l_a, l_b, l_a_vert, params.aspect_y)
                            };
                            search.relax(l_a, l_b, step);
                        }
                    }
                }
            } else {
                let aspect = [1.0, 1.0 / params.aspect_y];
                for l_iter in self.loops_of_edge(self.loop_edge(l_a)) {
                    if !self.share_edge_uv(l_a, l_iter) {
                        continue;
                    }
                    let (fi, ci) = self.loop_at(l_iter);
                    let n = self.faces[fi].len();
                    for k in 1..n {
                        let l_b = self.loop_index(fi, (ci + k) % n);
                        let step = if params.use_topology_distance {
                            1.0
                        } else {
                            self.edgetag_cut_cost_face(l_a, l_b, fi, aspect)
                        };
                        search.relax(l_a, l_b, step);
                    }
                }
            }
            false
        })
    }

    fn edgetag_cut_cost_vert(
        &self,
        l_e_a: usize,
        l_e_b: usize,
        l_v: usize,
        aspect_y: f32,
    ) -> f32 {
        let pick = |l_e: usize| {
            if self.get_loop(l_v).vert == self.get_loop(l_e).vert {
                self.next_loop(l_e)
            } else {
                l_e
            }
        };
        step_cost_3_v2(
            self.uv_aspect(pick(l_e_a), aspect_y),
            self.uv_aspect(l_v, aspect_y),
            self.uv_aspect(pick(l_e_b), aspect_y),
        )
    }

    fn edgetag_cut_cost_face(
        &self,
        l_e_a: usize,
        l_e_b: usize,
        face: usize,
        aspect: [f32; 2],
    ) -> f32 {
        // Upstream measures from each edge loop's own UV (midpoint of
        // a point with itself), aspect-scaled; kept as-is.
        let cent = |l: usize| {
            let uv = self.get_loop(l).uv;
            [uv[0] * aspect[0], uv[1] * aspect[1]]
        };
        let f_cent = self.face_uv_center(face, aspect);
        let f_cent = [f_cent[0] * aspect[0], f_cent[1] * aspect[1]];
        step_cost_3_v2(cent(l_e_a), cent(l_e_b), f_cent)
    }

    /// `BM_mesh_calc_path_uv_face`.
    pub fn calc_path_uv_face(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let aspect = [1.0, 1.0 / params.aspect_y];
        let blocked: Vec<bool> = (0..self.faces.len()).map(|f| !filter_fn(f)).collect();
        let endpoints = [src, dst];
        dijkstra(self.faces.len(), &blocked, src, |search, f_a| {
            if f_a == dst {
                return true;
            }
            // Across UV-shared edges.
            for ci in 0..self.faces[f_a].len() {
                let l_a = self.loop_index(f_a, ci);
                for l_iter in self.loops_of_edge(self.loop_edge(l_a)) {
                    let (f_b, _) = self.loop_at(l_iter);
                    if f_b == f_a || !self.share_edge_uv(l_a, l_iter) {
                        continue;
                    }
                    let step = if params.use_topology_distance {
                        1.0
                    } else {
                        self.facetag_cut_cost_edge(
                            f_a,
                            f_b,
                            l_iter,
                            endpoints,
                            aspect,
                        )
                    };
                    search.relax(f_a, f_b, step);
                }
            }
            if params.use_step_face {
                // Across UV-shared vertices (not sharing an edge).
                for ci in 0..self.faces[f_a].len() {
                    let l_a = self.loop_index(f_a, ci);
                    for l_b in self.loops_of_vert(self.get_loop(l_a).vert) {
                        let (f_b, _) = self.loop_at(l_b);
                        if f_b == f_a {
                            continue;
                        }
                        let share_edge = [self.next_loop(l_a), self.prev_loop(l_a)]
                            .iter()
                            .any(|&x| {
                                self.get_loop(x).vert
                                    == self.get_loop(self.next_loop(l_b)).vert
                                    || self.get_loop(x).vert
                                        == self.get_loop(self.prev_loop(l_b)).vert
                            });
                        if share_edge || !self.share_vert_uv(l_a, l_b) {
                            continue;
                        }
                        let step = if params.use_topology_distance {
                            1.0
                        } else {
                            self.facetag_cut_cost_vert(f_a, f_b, l_a, endpoints, aspect)
                        };
                        search.relax(f_a, f_b, step);
                    }
                }
            }
            false
        })
    }

    fn facetag_cut_cost_edge(
        &self,
        f_a: usize,
        f_b: usize,
        l_edge: usize,
        endpoints: [usize; 2],
        aspect: [f32; 2],
    ) -> f32 {
        let mut f_a_cent = self.face_uv_center(f_a, aspect);
        let mut f_b_cent = self.face_uv_center(f_b, aspect);
        let co_v1 = self.get_loop(l_edge).uv;
        let co_v2 = self.get_loop(self.next_loop(l_edge)).uv;
        // Point on the edge closest to the center line (fan-friendly).
        let ix = isect_line_line_v2(co_v1, co_v2, f_a_cent, f_b_cent);
        let factor = line_point_factor_v2(ix, co_v1, co_v2);
        let mut e_cent = if factor < 0.0 {
            co_v1
        } else if factor > 1.0 {
            co_v2
        } else {
            ix
        };
        for p in [&mut f_a_cent, &mut f_b_cent, &mut e_cent] {
            p[0] *= aspect[0];
            p[1] *= aspect[1];
        }
        step_cost_3_v2_ex(f_a_cent, e_cent, f_b_cent, f_a == endpoints[0], f_b == endpoints[1])
    }

    fn facetag_cut_cost_vert(
        &self,
        f_a: usize,
        f_b: usize,
        l_vert: usize,
        endpoints: [usize; 2],
        aspect: [f32; 2],
    ) -> f32 {
        let mut f_a_cent = self.face_uv_center(f_a, aspect);
        let mut f_b_cent = self.face_uv_center(f_b, aspect);
        let mut v_cent = self.get_loop(l_vert).uv;
        for p in [&mut f_a_cent, &mut f_b_cent, &mut v_cent] {
            p[0] *= aspect[0];
            p[1] *= aspect[1];
        }
        step_cost_3_v2_ex(f_a_cent, v_cent, f_b_cent, f_a == endpoints[0], f_b == endpoints[1])
    }
}

// --- 2D helpers -----------------------------------------------------------

fn sub2(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn add2(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn scale2(a: [f32; 2], s: f32) -> [f32; 2] {
    [a[0] * s, a[1] * s]
}
fn dot2(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 {
    dot2(sub2(a, b), sub2(a, b)).sqrt()
}

fn step_cost_3_v2_ex(
    v1: [f32; 2],
    v2: [f32; 2],
    v3: [f32; 2],
    skip_12: bool,
    skip_23: bool,
) -> f32 {
    let norm = |d: [f32; 2]| {
        let l = dot2(d, d).sqrt();
        if l > 0.0 {
            (scale2(d, 1.0 / l), l)
        } else {
            ([0.0; 2], 0.0)
        }
    };
    let (d1, cost_12) = norm(sub2(v2, v1));
    let (d2, cost_23) = norm(sub2(v3, v2));
    let cost = (if skip_12 { 0.0 } else { cost_12 }) + (if skip_23 { 0.0 } else { cost_23 });
    cost * (1.0 + 0.5 * (2.0 - dot2(d1, d2).abs().sqrt()))
}

fn step_cost_3_v2(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> f32 {
    step_cost_3_v2_ex(v1, v2, v3, false, false)
}

fn isect_line_line_v2(p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], p4: [f32; 2]) -> [f32; 2] {
    let d1 = sub2(p2, p1);
    let d2 = sub2(p4, p3);
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom == 0.0 {
        return p1;
    }
    let t = ((p3[0] - p1[0]) * d2[1] - (p3[1] - p1[1]) * d2[0]) / denom;
    add2(p1, scale2(d1, t))
}

fn line_point_factor_v2(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let d = sub2(b, a);
    let len_sq = dot2(d, d);
    if len_sq == 0.0 {
        0.0
    } else {
        dot2(sub2(p, a), d) / len_sq
    }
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
}

/// `expand` returns true when the popped element is the destination.
fn dijkstra(
    count: usize,
    blocked: &[bool],
    src: usize,
    mut expand: impl FnMut(&mut Search, usize) -> bool,
) -> Vec<usize> {
    let mut visited = blocked.to_vec();
    visited.resize(count, false);
    let mut search = Search {
        heap: BinaryHeap::new(),
        cost: vec![f32::MAX; count],
        prev: vec![None; count],
        visited,
    };
    search.cost[src] = 0.0;
    search.heap.push(HeapItem { cost: 0.0, elem: src });
    let mut found = None;
    while let Some(item) = search.heap.pop() {
        let elem = item.elem;
        // Destination test happens before the visited test upstream.
        if expand(&mut search, elem) {
            found = Some(elem);
            break;
        }
        // Re-expanding an already-visited element on a stale heap
        // entry is harmless: relax() skips visited targets and only
        // pushes on strict cost improvement.
        search.visited[elem] = true;
    }
    let Some(dst) = found else {
        return Vec::new();
    };
    let mut path = vec![dst];
    let mut cur = dst;
    while let Some(p) = search.prev[cur] {
        path.push(p);
        cur = p;
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_quads(seam: bool) -> Mesh {
        // Two quads side by side; optionally the shared edge has
        // different UVs on the right quad (a seam).
        let l = |vert: usize, uv: [f32; 2]| Loop { vert, uv };
        let right_uv = if seam { 0.5 } else { 1.0 };
        Mesh {
            vert_count: 6,
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [1, 4], [4, 5], [5, 2]],
            faces: vec![
                vec![l(0, [0.0, 0.0]), l(1, [1.0, 0.0]), l(2, [1.0, 1.0]), l(3, [0.0, 1.0])],
                vec![
                    l(1, [right_uv, 0.0]),
                    l(4, [2.0, 0.0]),
                    l(5, [2.0, 1.0]),
                    l(2, [right_uv, 1.0]),
                ],
            ],
        }
    }

    #[test]
    fn vert_path_crosses_shared_uv() {
        let mesh = two_quads(false);
        let src = mesh.loop_index(0, 0);
        let dst = mesh.loop_index(1, 2);
        let path = mesh.calc_path_uv_vert(src, dst, &CalcPathUvParams::default(), &|_| true);
        assert_eq!(path.first(), Some(&src));
        assert!(!path.is_empty());
    }

    #[test]
    fn seam_blocks_vert_path() {
        let mesh = two_quads(true);
        let src = mesh.loop_index(0, 0);
        let dst = mesh.loop_index(1, 2);
        let path = mesh.calc_path_uv_vert(src, dst, &CalcPathUvParams::default(), &|_| true);
        assert!(path.is_empty());
    }

    #[test]
    fn face_path_respects_seam() {
        let open = two_quads(false);
        let path = open.calc_path_uv_face(0, 1, &CalcPathUvParams::default(), &|_| true);
        assert_eq!(path, vec![0, 1]);
        let seamed = two_quads(true);
        let path = seamed.calc_path_uv_face(0, 1, &CalcPathUvParams::default(), &|_| true);
        assert!(path.is_empty());
    }
}
