//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_region_uv.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Region defined by the shortest path(s) between two UV elements.
//! Same two-sided breadth-first depth method as the mesh path region,
//! but walking loops: depth flushes across loops that share a vertex
//! and UV, so UV seams bound the region. Chains of two-edge manifold
//! vertices are treated as a single edge.
//! Omissions: loops carry UVs directly (no custom-data offset); the
//! face variant flushes the face filter to loops, where upstream
//! flushes it to vertices and leaves loop tags stale.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_region_uv.cc";
pub const ORIGINAL_LINES: u32 = 505;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvElem {
    /// A loop: its vertex (vert variant) or its edge (edge variant).
    Loop(usize),
    Face(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Loop {
    pub vert: usize,
    pub uv: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_count: usize,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<Loop>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PathType {
    Vert,
    Edge,
    Face,
}

impl Mesh {
    pub fn loop_count(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }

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

    fn share_vert_uv(&self, a: usize, b: usize) -> bool {
        let (la, lb) = (self.get_loop(a), self.get_loop(b));
        la.vert == lb.vert && la.uv == lb.uv
    }

    fn edge_face_count(&self, e: [usize; 2]) -> usize {
        self.faces
            .iter()
            .filter(|f| {
                let n = f.len();
                (0..n).any(|i| {
                    let (x, y) = (f[i].vert, f[(i + 1) % n].vert);
                    (x == e[0] && y == e[1]) || (x == e[1] && y == e[0])
                })
            })
            .count()
    }

    fn vert_is_edge_pair_manifold(&self, v: usize) -> bool {
        let edges: Vec<[usize; 2]> =
            self.edges.iter().copied().filter(|e| e.contains(&v)).collect();
        edges.len() == 2 && edges.iter().all(|&e| self.edge_face_count(e) == 2)
    }

    /// Loops at the ends of the edge chain through this loop's vertex,
    /// walking prev/next around the face. `None` if it loops back.
    fn loop_pair_ends(&self, pivot: usize) -> Option<[usize; 2]> {
        let mut ends = [0; 2];
        for j in 0..2 {
            let mut other = if j == 1 {
                self.next_loop(pivot)
            } else {
                self.prev_loop(pivot)
            };
            while self.vert_is_edge_pair_manifold(self.get_loop(other).vert) {
                other = if j == 1 {
                    self.next_loop(other)
                } else {
                    self.prev_loop(other)
                };
                if other == pivot {
                    return None;
                }
            }
            ends[j] = other;
        }
        Some(ends)
    }

    fn elem_loops(&self, elem: UvElem, path_type: PathType) -> Vec<usize> {
        match elem {
            UvElem::Face(f) => (0..self.faces[f].len())
                .map(|ci| self.loop_index(f, ci))
                .collect(),
            UvElem::Loop(l) => match path_type {
                PathType::Edge => vec![l, self.next_loop(l)],
                PathType::Vert => vec![l],
                PathType::Face => panic!("loop endpoint for face region"),
            },
        }
    }

    fn calc_path_region_elem(
        &self,
        src: UvElem,
        dst: UvElem,
        path_type: PathType,
        loop_blocked: &[bool],
        face_blocked: &[bool],
    ) -> Vec<usize> {
        let ele_loops = [
            self.elem_loops(src, path_type),
            self.elem_loops(dst, path_type),
        ];
        let totloop = self.loop_count();
        let mut depths: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
        let mut pass = 0i32;
        let mut found_all = false;

        for side in 0..2 {
            let side_other = 1 - side;
            depths[side] = vec![-1; totloop];
            let mut stack: Vec<usize> = Vec::new();
            for &l in &ele_loops[side] {
                depths[side][l] = 0;
                if !loop_blocked[l] {
                    stack.push(l);
                }
            }
            if path_type != PathType::Face {
                for &l in &ele_loops[side] {
                    if self.vert_is_edge_pair_manifold(self.get_loop(l).vert) {
                        if let Some(ends) = self.loop_pair_ends(l) {
                            for l_end in ends {
                                if depths[side][l_end] == -1 {
                                    depths[side][l_end] = 0;
                                    if !loop_blocked[l_end] {
                                        stack.push(l_end);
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
                while let Some(l_a) = stack.pop() {
                    for l_iter in self.loops_of_vert(self.get_loop(l_a).vert) {
                        if loop_blocked[l_iter] || !self.share_vert_uv(l_a, l_iter) {
                            continue;
                        }
                        // Flush depth to UV-connected loops.
                        if depths[side][l_iter] == -1 {
                            depths[side][l_iter] = depths[side][l_a];
                        }
                        for j in 0..2 {
                            let mut l_b = if j == 1 {
                                self.next_loop(l_iter)
                            } else {
                                self.prev_loop(l_iter)
                            };
                            if depths[side][l_b] != -1 {
                                continue;
                            }
                            // Walk the two-edge chain.
                            while self.vert_is_edge_pair_manifold(self.get_loop(l_b).vert)
                                && depths[side][l_b] == -1
                                && l_b
                                    != if j == 1 {
                                        self.prev_loop(l_iter)
                                    } else {
                                        self.next_loop(l_iter)
                                    }
                            {
                                depths[side][l_b] = pass;
                                l_b = if j == 1 {
                                    self.next_loop(l_b)
                                } else {
                                    self.prev_loop(l_b)
                                };
                            }
                            if depths[side][l_b] == -1 {
                                depths[side][l_b] = pass;
                                if !loop_blocked[l_b] {
                                    stack_other.push(l_b);
                                }
                            }
                        }
                    }
                }
                found_all = ele_loops[side_other]
                    .iter()
                    .all(|&l| depths[side][l] != -1);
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

        let region_test = |l: usize| {
            depths[0][l] != -1 && depths[1][l] != -1 && depths[0][l] + depths[1][l] < pass
        };
        let region_test_chain = |l: usize| {
            if region_test(l) {
                return true;
            }
            if self.vert_is_edge_pair_manifold(self.get_loop(l).vert) {
                if let Some(ends) = self.loop_pair_ends(l) {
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
                    if face_blocked.get(*fi).copied().unwrap_or(false) {
                        return false;
                    }
                    let mut ok_tests = if f.len() > 3 { 1 } else { 0 };
                    for ci in 0..f.len() {
                        if !region_test_chain(self.loop_index(*fi, ci)) {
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
            PathType::Edge => {
                // Loops whose own and next corner are in the region.
                let mut out = Vec::new();
                for fi in 0..self.faces.len() {
                    let n = self.faces[fi].len();
                    let mut next_in = region_test_chain(self.loop_index(fi, 0));
                    for ci in 0..n {
                        let in_chain = next_in;
                        next_in =
                            region_test_chain(self.loop_index(fi, (ci + 1) % n));
                        if in_chain && next_in {
                            out.push(self.loop_index(fi, ci));
                        }
                    }
                }
                out
            }
            PathType::Vert => (0..totloop).filter(|&l| region_test_chain(l)).collect(),
        }
    }

    /// `BM_mesh_calc_path_uv_region_vert` (result: loop indices).
    pub fn calc_path_uv_region_vert(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        assert!(cd_loop_uv_offset >= 0);
        let loop_blocked: Vec<bool> =
            (0..self.loop_count()).map(|l| !filter_fn(l)).collect();
        self.calc_path_region_elem(src, dst, PathType::Vert, &loop_blocked, &[])
    }

    /// `BM_mesh_calc_path_uv_region_edge` (result: loop indices).
    pub fn calc_path_uv_region_edge(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        assert!(cd_loop_uv_offset >= 0);
        let loop_blocked: Vec<bool> =
            (0..self.loop_count()).map(|l| !filter_fn(l)).collect();
        self.calc_path_region_elem(src, dst, PathType::Edge, &loop_blocked, &[])
    }

    /// `BM_mesh_calc_path_uv_region_face` (result: face indices).
    pub fn calc_path_uv_region_face(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        assert!(cd_loop_uv_offset >= 0);
        let face_blocked: Vec<bool> =
            (0..self.faces.len()).map(|f| !filter_fn(f)).collect();
        let mut loop_blocked = vec![true; self.loop_count()];
        for (fi, f) in self.faces.iter().enumerate() {
            if !face_blocked[fi] {
                for ci in 0..f.len() {
                    loop_blocked[self.loop_index(fi, ci)] = false;
                }
            }
        }
        self.calc_path_region_elem(src, dst, PathType::Face, &loop_blocked, &face_blocked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(seam: bool) -> Mesh {
        // Three quads in a row with continuous UVs, optional seam
        // between quad 0 and quad 1 (shifted UVs on the right part).
        let l = |vert: usize, uv: [f32; 2]| Loop { vert, uv };
        let shift = if seam { 10.0 } else { 0.0 };
        Mesh {
            vert_count: 8,
            edges: vec![
                [0, 1], [1, 3], [3, 2], [2, 0], [3, 5], [5, 4], [4, 2], [5, 7], [7, 6],
                [6, 4],
            ],
            faces: vec![
                vec![l(0, [0.0, 0.0]), l(1, [1.0, 0.0]), l(3, [1.0, 1.0]), l(2, [0.0, 1.0])],
                vec![
                    l(2, [shift, 1.0]),
                    l(3, [1.0 + shift, 1.0]),
                    l(5, [2.0 + shift, 1.0]),
                    l(4, [1.0 + shift, 0.0]),
                ],
                vec![
                    l(4, [1.0 + shift, 0.0]),
                    l(5, [2.0 + shift, 1.0]),
                    l(7, [3.0 + shift, 1.0]),
                    l(6, [2.0 + shift, 0.0]),
                ],
            ],
        }
    }

    #[test]
    fn face_region_spans_strip() {
        let mesh = strip(false);
        let region = mesh.calc_path_uv_region_face(
            UvElem::Face(0),
            UvElem::Face(2),
            0,
            &|_| true,
        );
        assert_eq!(region, vec![0, 1, 2]);
    }

    #[test]
    fn seam_empties_region() {
        let mesh = strip(true);
        let region = mesh.calc_path_uv_region_face(
            UvElem::Face(0),
            UvElem::Face(2),
            0,
            &|_| true,
        );
        assert!(region.is_empty());
    }
}
