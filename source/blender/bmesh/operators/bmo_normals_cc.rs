//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_normals.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Recalculate face normals to point outside: faces are grouped by
//! manifold-edge connectivity; for each group containing an input face,
//! the outermost loop (furthest vertex from the area-weighted centre,
//! tie-broken by edge direction then loop-normal alignment) decides
//! whether the group starts flipped, then winding consistency propagates
//! across manifold edges with an explicit stack. Only input faces are
//! actually flipped.
//! Omissions: operator slot plumbing / BMesh flags; algorithm reproduced
//! on a self-contained index mesh (face normals derived from winding).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_normals.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 296;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}

#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub alive: bool }
#[derive(Clone, Debug, Default)]
pub struct Mesh { pub verts: Vec<Vec3>, pub faces: Vec<Face> }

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
        normalize(n)
    }
    pub fn face_area(&self, face: &Face) -> f32 {
        if face.verts.len() < 3 { return 0.0; }
        let origin = self.verts[face.verts[0]];
        (1..face.verts.len() - 1).map(|i| {
            0.5 * length(cross(sub(self.verts[face.verts[i]], origin),
                               sub(self.verts[face.verts[i + 1]], origin)))
        }).sum()
    }
    pub fn face_center_median_weighted(&self, face: &Face) -> Vec3 {
        if face.verts.is_empty() { return [0.0; 3]; }
        let origin = self.verts[face.verts[0]];
        let (mut accum, mut total) = ([0.0f32; 3], 0.0f32);
        for i in 1..face.verts.len().saturating_sub(1) {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[i + 1]];
            let area = 0.5 * length(cross(sub(a, origin), sub(b, origin)));
            accum = add(accum, scale(scale(add(add(origin, a), b), 1.0 / 3.0), area));
            total += area;
        }
        if total > 0.0 { scale(accum, 1.0 / total) } else {
            let mut c = [0.0f32; 3];
            for &v in &face.verts { c = add(c, self.verts[v]); }
            scale(c, 1.0 / face.verts.len() as f32)
        }
    }
    /// Directed edge -> faces using it that way.
    fn edge_users(&self) -> HashMap<(usize, usize), Vec<usize>> {
        let mut map: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (fi, f) in self.faces.iter().enumerate() {
            if !f.alive { continue; }
            for i in 0..f.verts.len() {
                map.entry((f.verts[i], f.verts[(i + 1) % f.verts.len()]))
                    .or_default().push(fi);
            }
        }
        map
    }
    /// Manifold edge: exactly two face users in total.
    fn is_manifold_edge(users: &HashMap<(usize, usize), Vec<usize>>,
                        a: usize, b: usize) -> bool {
        let fwd = users.get(&(a, b)).map_or(0, |v| v.len());
        let bwd = users.get(&(b, a)).map_or(0, |v| v.len());
        fwd + bwd == 2
    }
}

/// `recalc_face_normals_find_index`: pick the start face and whether it
/// must flip so normals point away from the group centre. The furthest
/// vertex wins; ties broken by best edge alignment with the radial
/// direction, then by loop-normal alignment (sign gives flip).
fn recalc_find_index(mesh: &Mesh, faces: &[usize]) -> (usize, bool) {
    let eps = f32::EPSILON;
    let cent_fac = 1.0 / faces.len().max(1) as f32;
    let mut cent = [0.0f32; 3];
    let mut cent_area = 0.0f32;
    for &fi in faces {
        let f = &mesh.faces[fi];
        let area = mesh.face_area(f);
        cent = add(cent, scale(mesh.face_center_median_weighted(f), cent_fac * area));
        cent_area += area;
    }
    if cent_area != 0.0 { cent = scale(cent, 1.0 / cent_area); }

    #[derive(Clone, Copy)]
    struct Best { dist_sq: f32, edge_dot: f32, loop_dot: f32 }
    let mut best = Best { dist_sq: eps, edge_dot: -f32::MAX, loop_dot: -f32::MAX };
    let mut start = 0usize;
    let mut is_flip = false;

    for (idx, &fi) in faces.iter().enumerate() {
        let f = &mesh.faces[fi];
        let face_no = mesh.face_normal(f);
        for i in 0..f.verts.len() {
            let v = mesh.verts[f.verts[i]];
            let dir_raw = sub(v, cent);
            let dist_sq = dot(dir_raw, dir_raw);
            let is_best_dist = dist_sq > best.dist_sq;
            if !is_best_dist && dist_sq != best.dist_sq { continue; }
            if dist_sq <= 0.0 { continue; }
            let dir = scale(dir_raw, 1.0 / dist_sq.sqrt());
            let next = mesh.verts[f.verts[(i + 1) % f.verts.len()]];
            let prev = mesh.verts[f.verts[(i + f.verts.len() - 1) % f.verts.len()]];
            let e_next_raw = sub(next, v);
            let e_prev_raw = sub(prev, v);
            if length(e_next_raw) <= eps || length(e_prev_raw) <= eps { continue; }
            let e_next = normalize(e_next_raw);
            let e_prev = normalize(e_prev_raw);
            let edge_dot = dot(dir, e_next).max(dot(dir, e_prev));
            let is_best_edge = edge_dot > best.edge_dot;
            if !is_best_dist && !is_best_edge && edge_dot != best.edge_dot { continue; }
            let mut loop_dir = cross(e_next, e_prev);
            if length(loop_dir) <= eps { continue; }
            loop_dir = normalize(loop_dir);
            if dot(loop_dir, face_no) < 0.0 { loop_dir = scale(loop_dir, -1.0); }
            let loop_dot_signed = dot(dir, loop_dir);
            let loop_dot = loop_dot_signed.abs();
            if is_best_dist || is_best_edge || loop_dot > best.loop_dot {
                best = Best { dist_sq, edge_dot, loop_dot };
                start = idx;
                is_flip = loop_dot_signed < 0.0;
            }
        }
    }
    (start, is_flip)
}

/// `bmo_recalc_face_normals_array` for one connected group; only faces in
/// `input` are flipped.
fn recalc_array(mesh: &mut Mesh, faces: &[usize], input: &HashSet<usize>) {
    if faces.is_empty() { return; }
    let users = mesh.edge_users();
    let (start_idx, is_flip) = recalc_find_index(mesh, faces);
    let mut flip: HashMap<usize, bool> = HashMap::new();
    let mut visited: HashSet<usize> = HashSet::new();
    let start_face = faces[start_idx];
    flip.insert(start_face, is_flip);
    visited.insert(start_face);
    let mut stack = vec![start_face];
    while let Some(fi) = stack.pop() {
        let flip_state = flip[&fi];
        let ring = mesh.faces[fi].verts.clone();
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if !Mesh::is_manifold_edge(&users, a, b) { continue; }
            // The other user of this edge.
            let others: Vec<usize> = users.get(&(a, b)).cloned().unwrap_or_default()
                .into_iter().chain(users.get(&(b, a)).cloned().unwrap_or_default())
                .filter(|&g| g != fi).collect();
            for gi in others {
                if visited.contains(&gi) { continue; }
                visited.insert(gi);
                // Same direction => neighbour winding disagrees.
                let same_dir = users.get(&(a, b)).map_or(false, |v| v.contains(&gi));
                flip.insert(gi, same_dir != flip_state);
                stack.push(gi);
            }
        }
    }
    for &fi in faces {
        if input.contains(&fi) && flip.get(&fi).copied().unwrap_or(false) {
            mesh.faces[fi].verts.reverse();
        }
    }
}

/// Slots: `faces`.
#[derive(Clone, Debug)]
pub struct RecalcFaceNormalsParams { pub faces: Vec<usize> }

/// `bmo_recalc_face_normals_exec`: group all faces by manifold-edge
/// connectivity; recalc each group containing at least one input face.
pub fn recalc_face_normals_exec(mesh: &mut Mesh, params: &RecalcFaceNormalsParams) {
    let input: HashSet<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive).collect();
    if input.is_empty() { return; }
    let users = mesh.edge_users();
    let mut seen: HashSet<usize> = HashSet::new();
    for seed in 0..mesh.faces.len() {
        if !mesh.faces[seed].alive || seen.contains(&seed) { continue; }
        // BFS group through manifold edges.
        let mut group = Vec::new();
        let mut stack = vec![seed];
        seen.insert(seed);
        while let Some(fi) = stack.pop() {
            group.push(fi);
            let ring = mesh.faces[fi].verts.clone();
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if !Mesh::is_manifold_edge(&users, a, b) { continue; }
                for gi in users.get(&(a, b)).cloned().unwrap_or_default()
                    .into_iter().chain(users.get(&(b, a)).cloned().unwrap_or_default())
                {
                    if seen.insert(gi) { stack.push(gi); }
                }
            }
        }
        if group.iter().any(|f| input.contains(f)) {
            recalc_array(mesh, &group, &input);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube(inward: bool) -> Mesh {
        let verts = vec![
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
        ];
        let mut quads = vec![
            vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
            vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7],
        ];
        if inward {
            for q in quads.iter_mut() { q.reverse(); }
        }
        Mesh { verts, faces: quads.into_iter()
            .map(|verts| Face { verts, alive: true }).collect() }
    }
    fn outward(mesh: &Mesh) -> bool {
        let center = [0.5, 0.5, 0.5];
        mesh.faces.iter().all(|f| {
            let n = mesh.face_normal(f);
            let c = mesh.face_center_median_weighted(f);
            dot(n, sub(c, center)) > 0.0
        })
    }
    #[test]
    fn inward_cube_flips_outward() {
        let mut mesh = cube(true);
        assert!(!outward(&mesh));
        recalc_face_normals_exec(&mut mesh, &RecalcFaceNormalsParams {
            faces: (0..6).collect(),
        });
        assert!(outward(&mesh));
    }
    #[test]
    fn outward_cube_unchanged_and_mixed_fixed() {
        let mut mesh = cube(false);
        let before: Vec<Vec<usize>> = mesh.faces.iter().map(|f| f.verts.clone()).collect();
        recalc_face_normals_exec(&mut mesh, &RecalcFaceNormalsParams {
            faces: (0..6).collect(),
        });
        assert_eq!(before, mesh.faces.iter().map(|f| f.verts.clone()).collect::<Vec<_>>());

        let mut mesh = cube(false);
        mesh.faces[1].verts.reverse();
        mesh.faces[4].verts.reverse();
        recalc_face_normals_exec(&mut mesh, &RecalcFaceNormalsParams {
            faces: (0..6).collect(),
        });
        assert!(outward(&mesh));
    }
    #[test]
    fn only_input_faces_flip() {
        let mut mesh = cube(true);
        // Only one input face: only it may flip.
        recalc_face_normals_exec(&mut mesh, &RecalcFaceNormalsParams { faces: vec![1] });
        let flipped = mesh.faces.iter().filter(|f| {
            let n = mesh.face_normal(f);
            dot(n, sub(mesh.face_center_median_weighted(f), [0.5, 0.5, 0.5])) > 0.0
        }).count();
        assert_eq!(flipped, 1);
    }
}
