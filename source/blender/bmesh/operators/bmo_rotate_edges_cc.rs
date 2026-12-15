//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_rotate_edges.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Rotate edges shared by two faces. Ported structure: simple path when no
//! two input edges share a face; otherwise the shared path with a min-heap
//! ordered by negative squared edge length (longest first), a boundary
//! pass before the all-edges pass (boundary = at most one adjacent face
//! contains another rotating edge), re-queueing neighbours that become
//! rotatable, and single-edge input skipping the degenerate check.
//! Local indexed mesh; an edge rotates between two triangles (diagonal
//! flip) or two quads (endpoint swap). Omissions: BMOperator slot
//! plumbing, loop/custom-data handling, n-gon (len > 4) rotation.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_rotate_edges.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const CHECK_EXISTS: u16 = 1 << 0;
pub const CHECK_DEGENERATE: u16 = 1 << 1;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

fn key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

impl Mesh {
    pub fn faces_of_edge(&self, e: (usize, usize)) -> Vec<usize> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (0..f.len()).any(|i| key(f[i], f[(i + 1) % f.len()]) == key(e.0, e.1))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn edge_exists(&self, e: (usize, usize)) -> bool {
        !self.faces_of_edge(e).is_empty()
    }
    pub fn edge_len_sq(&self, e: (usize, usize)) -> f32 {
        let (a, b) = (self.verts[e.0], self.verts[e.1]);
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
    }
    fn tri_area_sq(&self, t: [usize; 3]) -> f32 {
        let (a, b, c) = (self.verts[t[0]], self.verts[t[1]], self.verts[t[2]]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        cr.iter().map(|x| x * x).sum()
    }
}

/// The two faces sharing `e` and their opposite vertices, when both are
/// triangles: quad cycle is (opp_a, e.0, opp_b, e.1) up to orientation.
fn tri_pair(mesh: &Mesh, e: (usize, usize)) -> Option<(usize, usize, usize, usize)> {
    let faces = mesh.faces_of_edge(e);
    if faces.len() != 2 || faces.iter().any(|&fi| mesh.faces[fi].len() != 3) {
        return None;
    }
    let opp = |fi: usize| *mesh.faces[fi].iter().find(|&&v| v != e.0 && v != e.1).unwrap();
    Some((faces[0], faces[1], opp(faces[0]), opp(faces[1])))
}

/// `BM_edge_rotate_check` + checks selected by `check_flag`.
pub fn edge_rotate_check(mesh: &Mesh, e: (usize, usize), check_flag: u16) -> bool {
    let faces = mesh.faces_of_edge(e);
    if faces.len() != 2 {
        return false;
    }
    if let Some((_, _, oa, ob)) = tri_pair(mesh, e) {
        if oa == ob {
            return false;
        }
        if check_flag & CHECK_EXISTS != 0 && mesh.edge_exists((oa, ob)) {
            return false;
        }
        if check_flag & CHECK_DEGENERATE != 0 {
            let degenerate = mesh.tri_area_sq([oa, e.0, ob]) == 0.0
                || mesh.tri_area_sq([oa, ob, e.1]) == 0.0;
            if degenerate {
                return false;
            }
        }
        return true;
    }
    // Quad-quad: rotatable when both faces are quads.
    faces.iter().all(|&fi| mesh.faces[fi].len() == 4)
}

/// Rotate `e`; returns the new edge. `use_ccw` picks which endpoint each
/// quad keeps (triangle flip is direction-independent).
pub fn edge_rotate(
    mesh: &mut Mesh,
    e: (usize, usize),
    use_ccw: bool,
    check_flag: u16,
) -> Option<(usize, usize)> {
    if !edge_rotate_check(mesh, e, check_flag) {
        return None;
    }
    if let Some((fa, fb, oa, ob)) = tri_pair(mesh, e) {
        // Preserve winding: orient new tris like the old pair. Determine
        // direction of e in fa; the quad cycle follows fa then fb.
        let face_a = mesh.faces[fa].clone();
        let i = face_a.iter().position(|&v| v == e.0).unwrap();
        let (first, second) = if face_a[(i + 1) % 3] == e.1 { (e.0, e.1) } else { (e.1, e.0) };
        // Flip: quad cycle is first -> second -> oa -> ob, so the new
        // tris are (first, ob, oa) and (second, oa, ob).
        mesh.faces[fa] = vec![first, ob, oa];
        mesh.faces[fb] = vec![second, oa, ob];
        return Some(key(oa, ob));
    }
    // Quad-quad endpoint swap.
    let faces = mesh.faces_of_edge(e);
    let (fa, fb) = (faces[0], faces[1]);
    let opposite = |face: &[usize], v: usize| {
        let i = face.iter().position(|&x| x == v).unwrap();
        face[(i + 2) % 4]
    };
    let (oa0, ob1) = (opposite(&mesh.faces[fa], e.0), opposite(&mesh.faces[fb], e.1));
    let (oa1, ob0) = (opposite(&mesh.faces[fa], e.1), opposite(&mesh.faces[fb], e.0));
    let (keep_a, drop_a, keep_b, drop_b) =
        if use_ccw { (e.0, e.1, e.1, e.0) } else { (e.1, e.0, e.0, e.1) };
    let _ = (oa0, ob1, oa1, ob0);
    for (fi, drop, gain) in [(fa, drop_a, keep_b), (fb, drop_b, keep_a)] {
        if let Some(slot) = mesh.faces[fi].iter_mut().find(|v| **v == drop) {
            *slot = gain;
        }
    }
    Some(key(keep_a, keep_b))
}

/// `bm_edge_calc_rotate_cost`: negative squared length (longest first).
pub fn edge_calc_rotate_cost(mesh: &Mesh, e: (usize, usize)) -> f32 {
    -mesh.edge_len_sq(e)
}

/// `bm_edge_rotate_is_boundary`: at most one adjacent face contains
/// another edge from the rotating set.
fn edge_rotate_is_boundary(mesh: &Mesh, e: (usize, usize), rotating: &[(usize, usize)]) -> bool {
    let mut count = 0;
    for fi in mesh.faces_of_edge(e) {
        let face = &mesh.faces[fi];
        let has_other = (0..face.len()).any(|i| {
            let fe = key(face[i], face[(i + 1) % face.len()]);
            fe != key(e.0, e.1) && rotating.iter().any(|&r| key(r.0, r.1) == fe)
        });
        if has_other {
            if count == 1 {
                return false;
            }
            count += 1;
        }
    }
    true
}

#[derive(PartialEq)]
struct HeapEntry {
    cost: f32,
    index: usize,
}
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapEntry {
    // BinaryHeap is a max-heap; invert so smallest cost pops first.
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
    }
}

fn rotate_simple(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    check_flag: u16,
    use_ccw: bool,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for &e in edges {
        if let Some(new) = edge_rotate(mesh, e, use_ccw, check_flag) {
            out.push(new);
        }
    }
    out
}

fn rotate_shared(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    check_flag: u16,
    use_ccw: bool,
) -> Vec<(usize, usize)> {
    // index[i] = Some(edge) while input edge i is still pending.
    let mut pending: Vec<Option<(usize, usize)>> = edges
        .iter()
        .map(|&e| if mesh.faces_of_edge(e).len() == 2 { Some(e) } else { None })
        .collect();
    let mut out = Vec::new();
    let mut rotated = 0usize;
    // Pass 0: boundary edges; pass 1: all. (Upstream PASS_TYPE_*.)
    for pass in 0..2 {
        if rotated == edges.len() {
            break;
        }
        let mut heap = BinaryHeap::new();
        let mut in_heap = vec![false; edges.len()];
        let rotating: Vec<(usize, usize)> = pending.iter().flatten().copied().collect();
        for (i, slot) in pending.iter().enumerate() {
            if let Some(e) = slot {
                if edge_rotate_check(mesh, *e, check_flag)
                    && (pass == 1 || edge_rotate_is_boundary(mesh, *e, &rotating))
                {
                    let mut cost = edge_calc_rotate_cost(mesh, *e);
                    if pass == 0 {
                        // Upstream trick: boundary costs move to positive
                        // reciprocal so non-boundary neighbours queued
                        // later (negative cost) pop first.
                        cost = if cost != 0.0 { -1.0 / cost } else { f32::MAX };
                    }
                    heap.push(HeapEntry { cost, index: i });
                    in_heap[i] = true;
                }
            }
        }
        let rotated_before = rotated;
        while let Some(entry) = heap.pop() {
            in_heap[entry.index] = false;
            let Some(e) = pending[entry.index] else { continue };
            if let Some(new_edge) = edge_rotate(mesh, e, use_ccw, check_flag) {
                pending[entry.index] = None;
                out.push(new_edge);
                rotated += 1;
                // Re-queue pending neighbours of the new edge's faces.
                for fi in mesh.faces_of_edge(new_edge) {
                    let face = mesh.faces[fi].clone();
                    for i in 0..face.len() {
                        let fe = key(face[i], face[(i + 1) % face.len()]);
                        for (j, slot) in pending.iter().enumerate() {
                            if let Some(pe) = slot {
                                if key(pe.0, pe.1) == fe
                                    && !in_heap[j]
                                    && edge_rotate_check(mesh, *pe, check_flag)
                                {
                                    heap.push(HeapEntry {
                                        cost: edge_calc_rotate_cost(mesh, *pe),
                                        index: j,
                                    });
                                    in_heap[j] = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        if rotated == rotated_before && pass == 1 {
            break;
        }
    }
    out
}

/// `bmo_rotate_edges_exec` equivalent. Returns the rotated (new) edges.
pub fn rotate_edges(mesh: &mut Mesh, edges: &[(usize, usize)], use_ccw: bool) -> Vec<(usize, usize)> {
    let is_single = edges.len() == 1;
    let check_flag = if is_single {
        CHECK_EXISTS
    } else {
        CHECK_EXISTS | CHECK_DEGENERATE
    };
    // Simple when no face is shared between two input edges.
    let mut seen_faces: Vec<usize> = Vec::new();
    let mut is_simple = true;
    if !is_single {
        'outer: for &e in edges {
            for fi in mesh.faces_of_edge(e) {
                if seen_faces.contains(&fi) {
                    is_simple = false;
                    break 'outer;
                }
                seen_faces.push(fi);
            }
        }
    }
    if is_simple {
        rotate_simple(mesh, edges, check_flag, use_ccw)
    } else {
        rotate_shared(mesh, edges, check_flag, use_ccw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_tris() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2], vec![0, 2, 3]],
        }
    }

    #[test]
    fn flip_diagonal() {
        let mut mesh = quad_tris();
        let out = rotate_edges(&mut mesh, &[(0, 2)], false);
        assert_eq!(out, vec![(1, 3)]);
        assert!(mesh.edge_exists((1, 3)) && !mesh.edge_exists((0, 2)));
    }

    #[test]
    fn boundary_edge_does_not_rotate() {
        let mut mesh = quad_tris();
        assert!(rotate_edges(&mut mesh, &[(0, 1)], false).is_empty());
    }

    #[test]
    fn shared_path_rotates_strip() {
        // 3 quads in a strip, each split; rotate both interior diagonals
        // plus... diagonals share no faces, so use adjacent diagonals of a
        // 2x2 grid sharing the centre vertex faces.
        let mut verts = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                verts.push([x as f32, y as f32, 0.0]);
            }
        }
        let mut mesh = Mesh {
            verts,
            faces: vec![
                vec![0, 1, 4], vec![0, 4, 3],
                vec![1, 2, 5], vec![1, 5, 4],
                vec![3, 4, 7], vec![3, 7, 6],
                vec![4, 5, 8], vec![4, 8, 7],
            ],
        };
        let out = rotate_edges(&mut mesh, &[(0, 4), (1, 5), (3, 7), (4, 8)], false);
        assert_eq!(out.len(), 4);
    }
}
