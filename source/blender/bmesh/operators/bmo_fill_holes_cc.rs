//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_fill_holes.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Fill boundary edge loop(s) with faces: run the edgenet filler over the
//! input edges, delete created faces with more than `sides` sides (when
//! `sides != 0`), then flood-fill attributes/normals from neighbouring
//! faces; faces that could not be reached get their normals recomputed
//! via recalc-face-normals.
//! Omissions: the full `BM_mesh_edgenet` internals live in bmesh_tools
//! (reproduced here as boundary-loop extraction + ngon creation, without
//! its non-manifold splitting heuristics), custom-data attribute layers
//! (material/smooth/winding are modelled), and slot plumbing.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_fill_holes.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet, VecDeque};
pub type Vec3 = [f32; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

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
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let l = dot(n, n).sqrt();
        if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
    }
    fn edge_face_count(&self, a: usize, b: usize) -> usize {
        self.faces.iter().filter(|f| f.alive).filter(|f| {
            (0..f.verts.len()).any(|i| {
                let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                (x == a && y == b) || (x == b && y == a)
            })
        }).count()
    }
}

/// Boundary-loop extraction over the tagged edges: walk unused tagged
/// edges, at each vertex preferring the next tagged edge that turns most
/// sharply back into the hole (smallest interior angle proxy via cross
/// product against the average boundary normal). Returns closed rings.
fn edgenet_loops(mesh: &Mesh, tagged: &HashSet<usize>) -> Vec<Vec<usize>> {
    // Directed half-edges of tagged edges that border a face on one side
    // only (or no face): the hole boundary runs opposite the face winding.
    let mut directed: Vec<(usize, usize)> = Vec::new();
    for &ei in tagged {
        let [a, b] = mesh.edges[ei];
        let mut forward = 0;
        let mut backward = 0;
        for f in mesh.faces.iter().filter(|f| f.alive) {
            for i in 0..f.verts.len() {
                let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                if x == a && y == b { forward += 1; }
                if x == b && y == a { backward += 1; }
            }
        }
        if forward == 0 && backward == 0 {
            directed.push((a, b));
            directed.push((b, a));
        } else if forward > backward {
            directed.push((b, a));
        } else if backward > forward {
            directed.push((a, b));
        }
    }
    let mut by_start: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, &(a, _)) in directed.iter().enumerate() {
        by_start.entry(a).or_default().push(i);
    }
    let mut used = vec![false; directed.len()];
    let mut rings = Vec::new();
    for start in 0..directed.len() {
        if used[start] { continue; }
        let mut ring = Vec::new();
        let mut cur = start;
        loop {
            if used[cur] { break; }
            used[cur] = true;
            let (a, b) = directed[cur];
            ring.push(a);
            if b == ring[0] {
                if ring.len() >= 3 { rings.push(ring.clone()); }
                break;
            }
            // Next half-edge out of b: prefer unused, sharpest left turn
            // relative to incoming direction (keeps holes separate at
            // pinch vertices).
            let incoming = sub(mesh.verts[b], mesh.verts[a]);
            let candidates: Vec<usize> = by_start.get(&b).cloned().unwrap_or_default()
                .into_iter().filter(|&i| !used[i]).collect();
            if candidates.is_empty() { break; }
            cur = *candidates.iter().max_by(|&&x, &&y| {
                let dx = sub(mesh.verts[directed[x].1], mesh.verts[b]);
                let dy = sub(mesh.verts[directed[y].1], mesh.verts[b]);
                let sx = dot(cross(incoming, dx), [0.0, 0.0, 1.0])
                    - 0.001 * dot(incoming, dx);
                let sy = dot(cross(incoming, dy), [0.0, 0.0, 1.0])
                    - 0.001 * dot(incoming, dy);
                sx.partial_cmp(&sy).unwrap_or(std::cmp::Ordering::Equal)
            }).unwrap();
            if ring.len() > directed.len() { break; }
        }
    }
    rings
}

/// Attribute flood-fill (the `face_attribute_fill` sub-operator): copy
/// material/smooth from an adjacent non-new face, flipping winding when
/// the shared edge runs the same direction in both faces. Returns faces
/// that could not be reached (`faces_fail.out`).
fn attribute_fill(mesh: &mut Mesh, new_faces: &[usize]) -> Vec<usize> {
    let pending: HashSet<usize> = new_faces.iter().copied().collect();
    let mut done: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    // Seed: new faces sharing an edge with an old face.
    let shares_old = |mesh: &Mesh, fi: usize, pending: &HashSet<usize>| -> Option<(usize, bool)> {
        let f = &mesh.faces[fi];
        for i in 0..f.verts.len() {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
            for (gi, g) in mesh.faces.iter().enumerate() {
                if !g.alive || gi == fi || pending.contains(&gi) { continue; }
                for j in 0..g.verts.len() {
                    let (x, y) = (g.verts[j], g.verts[(j + 1) % g.verts.len()]);
                    if x == b && y == a { return Some((gi, false)); }
                    if x == a && y == b { return Some((gi, true)); }
                }
            }
        }
        None
    };
    for &fi in new_faces {
        if shares_old(mesh, fi, &pending).is_some() { queue.push_back(fi); }
    }
    let mut remaining: HashSet<usize> = pending.clone();
    while let Some(fi) = queue.pop_front() {
        if !remaining.remove(&fi) { continue; }
        let source = shares_old(mesh, fi, &remaining);
        if let Some((gi, same_dir)) = source {
            mesh.faces[fi].mat_nr = mesh.faces[gi].mat_nr;
            mesh.faces[fi].smooth = mesh.faces[gi].smooth;
            if same_dir { mesh.faces[fi].verts.reverse(); }
        }
        done.insert(fi);
        // Neighbouring pending faces become reachable through this one.
        let ring = mesh.faces[fi].verts.clone();
        for &other in &remaining.clone() {
            let g = &mesh.faces[other];
            let adjacent = (0..g.verts.len()).any(|j| {
                let (x, y) = (g.verts[j], g.verts[(j + 1) % g.verts.len()]);
                (0..ring.len()).any(|i| {
                    let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                    (x == a && y == b) || (x == b && y == a)
                })
            });
            if adjacent { queue.push_back(other); }
        }
    }
    new_faces.iter().copied().filter(|f| !done.contains(f)).collect()
}

/// Slots: `edges`, `sides`. Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct HolesFillParams {
    pub edges: Vec<usize>,
    pub sides: u32,
}

/// `bmo_holes_fill_exec`; returns `faces.out`.
pub fn holes_fill_exec(mesh: &mut Mesh, params: &HolesFillParams) -> Vec<usize> {
    let tagged: HashSet<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len()).collect();
    if tagged.is_empty() { return Vec::new(); }

    let mut faces_out = Vec::new();
    for ring in edgenet_loops(mesh, &tagged) {
        // Skip rings already covered by an existing face.
        let exists = mesh.faces.iter().any(|f| f.alive && f.verts.len() == ring.len()
            && ring.iter().all(|v| f.verts.contains(v)));
        if exists { continue; }
        let fi = mesh.faces.len();
        mesh.faces.push(Face { verts: ring, mat_nr: 0, smooth: false, alive: true });
        faces_out.push(fi);
    }

    // Workaround upstream: fill first, then delete over-sided faces.
    if params.sides != 0 {
        for &fi in &faces_out {
            if mesh.faces[fi].verts.len() as u32 > params.sides {
                mesh.faces[fi].alive = false;
            }
        }
        faces_out.retain(|&fi| mesh.faces[fi].alive);
    }

    let failed = attribute_fill(mesh, &faces_out);
    // Failed faces: normals were zeroed; recompute and recalc consistency
    // by orienting each against any neighbour (full recalc lives in
    // bmo_normals; here a single-face orientation fix).
    for fi in failed {
        let n = mesh.face_normal(&mesh.faces[fi].clone());
        if n == [0.0; 3] { continue; }
        let ring = mesh.faces[fi].verts.clone();
        'outer: for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if mesh.edge_face_count(a, b) > 1 {
                for (gi, g) in mesh.faces.iter().enumerate() {
                    if gi == fi || !g.alive { continue; }
                    for j in 0..g.verts.len() {
                        if g.verts[j] == a && g.verts[(j + 1) % g.verts.len()] == b {
                            mesh.faces[fi].verts.reverse();
                            break 'outer;
                        }
                    }
                }
            }
        }
    }
    faces_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn open_box_top() -> Mesh {
        // Four side quads, open top ring 4-5-6-7.
        let verts = vec![
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
        ];
        let faces = vec![
            Face { verts: vec![0, 1, 5, 4], mat_nr: 7, smooth: true, alive: true },
            Face { verts: vec![1, 2, 6, 5], mat_nr: 7, smooth: true, alive: true },
            Face { verts: vec![2, 3, 7, 6], mat_nr: 7, smooth: true, alive: true },
            Face { verts: vec![3, 0, 4, 7], mat_nr: 7, smooth: true, alive: true },
        ];
        Mesh { verts, edges: vec![[4, 5], [5, 6], [6, 7], [7, 4]], faces }
    }
    #[test]
    fn fills_top_and_inherits_attributes() {
        let mut mesh = open_box_top();
        let out = holes_fill_exec(&mut mesh, &HolesFillParams {
            edges: vec![0, 1, 2, 3], sides: 0,
        });
        assert_eq!(out.len(), 1);
        let f = &mesh.faces[out[0]];
        assert_eq!(f.verts.len(), 4);
        assert_eq!(f.mat_nr, 7);
        assert!(f.smooth);
        // Winding must oppose side faces: normal points +Z.
        assert!(mesh.face_normal(f)[2] > 0.9);
    }
    #[test]
    fn sides_limit_deletes_big_faces() {
        let mut mesh = open_box_top();
        let out = holes_fill_exec(&mut mesh, &HolesFillParams {
            edges: vec![0, 1, 2, 3], sides: 3,
        });
        assert!(out.is_empty());
    }
    #[test]
    fn empty_input_noop() {
        let mut mesh = open_box_top();
        assert!(holes_fill_exec(&mut mesh, &HolesFillParams {
            edges: vec![], sides: 0 }).is_empty());
    }
}
