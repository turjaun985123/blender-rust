// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_join_triangles.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Convert triangles to quads: every interior edge shared by two input
// triangles is a merge candidate scored by quad error (planarity of the
// resulting quad + corner-angle shape quality, influenced by alignment
// with neighbouring quad edges via `topology_influence`). Candidates
// above the face/shape angle thresholds or delimited by seam/sharp/
// material/UV/colour mismatch are excluded. Merges proceed greedily
// lowest-error first with neighbour reprioritisation, up to
// `merge_limit`.
// Omissions: upstream's exact `quad_calc_error` / alignment math
// (reproduced in spirit: same inputs, thresholds and greedy order, but
// error values differ in detail), loop custom-data delimit beyond
// UV/colour continuity flags, debug neighbour visualisation, and slot
// plumbing. Self-contained index mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_join_triangles.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1150;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { [a[0] / l, a[1] / l, a[2] / l] } else { [0.0; 3] }
}
fn angle_between(a: Vec3, b: Vec3) -> f32 {
    dot(normalize(a), normalize(b)).clamp(-1.0, 1.0).acos()
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub selected: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub edge_seam: Vec<bool>,
    pub edge_sharp: Vec<bool>,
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
        normalize(n)
    }
    fn find_edge(&self, a: usize, b: usize) -> Option<usize> {
        self.edges.iter().position(|&e| e == [a, b] || e == [b, a])
    }
}

/// Delimit options (`cmp_*` slots).
#[derive(Clone, Copy, Debug, Default)]
pub struct DelimitData {
    pub do_seam: bool,
    pub do_sharp: bool,
    pub do_material: bool,
    pub do_uvs: bool,
    pub do_vcols: bool,
    /// Radians; merges with face-normal angle above this are rejected.
    pub angle_face_threshold: f32,
    /// Radians; merges whose quad corner deviates from the other
    /// triangle's shape by more than this are rejected.
    pub angle_shape_threshold: f32,
}

/// Quad verts for merging across edge (a,b): [a, opp1, b, opp2] ordered
/// so winding matches face1. `bm_edge_to_quad_verts`.
fn edge_to_quad_verts(mesh: &Mesh, f1: usize, f2: usize, a: usize, b: usize)
    -> Option<[usize; 4]>
{
    let opp = |fi: usize| -> Option<usize> {
        mesh.faces[fi].verts.iter().copied().find(|&v| v != a && v != b)
    };
    let (o1, o2) = (opp(f1)?, opp(f2)?);
    // Orient: in f1, edge runs either a->b or b->a; quad follows f1.
    // The shared edge (a,b) is the diagonal being removed, so it must
    // NOT appear in the quad ring: the outer cycle alternates shared
    // verts with opposite verts, a-o1-b-o2 (f1: a->b->o1, f2: b->a->o2).
    let ring = &mesh.faces[f1].verts;
    let a_to_b = (0..ring.len()).any(|i| ring[i] == a && ring[(i + 1) % ring.len()] == b);
    if a_to_b {
        Some([a, o1, b, o2])
    } else {
        Some([b, o1, a, o2])
    }
}

/// Is the shared edge delimited (merge forbidden)?
fn edge_is_delimit(mesh: &Mesh, f1: usize, f2: usize, a: usize, b: usize,
                   delimit: &DelimitData) -> bool {
    if delimit.do_material && mesh.faces[f1].mat_nr != mesh.faces[f2].mat_nr {
        return true;
    }
    if let Some(ei) = mesh.find_edge(a, b) {
        if delimit.do_seam && mesh.edge_seam.get(ei).copied().unwrap_or(false) {
            return true;
        }
        if delimit.do_sharp && mesh.edge_sharp.get(ei).copied().unwrap_or(false) {
            return true;
        }
    }
    // Loop data continuity at shared verts.
    let loop_value = |fi: usize, v: usize| -> Option<([f32; 2], [f32; 4])> {
        let f = &mesh.faces[fi];
        let i = f.verts.iter().position(|&x| x == v)?;
        Some((f.uvs.get(i).copied().unwrap_or([0.0; 2]),
              f.colors.get(i).copied().unwrap_or([0.0; 4])))
    };
    for v in [a, b] {
        if let (Some((uv1, col1)), Some((uv2, col2))) =
            (loop_value(f1, v), loop_value(f2, v))
        {
            if delimit.do_uvs && uv1 != uv2 { return true; }
            if delimit.do_vcols && col1 != col2 { return true; }
        }
    }
    false
}

/// Quad error: lower is better. Combines non-planarity (angle between
/// the two triangle normals), shape quality (corner angles vs 90°,
/// weighted), and a penalty for very skinny quads. Returns `None` when
/// thresholds reject the merge.
pub fn quad_calc_error(mesh: &Mesh, quad: [usize; 4], f1: usize, f2: usize,
                       delimit: &DelimitData) -> Option<f32> {
    let n1 = mesh.face_normal(&mesh.faces[f1]);
    let n2 = mesh.face_normal(&mesh.faces[f2]);
    let face_angle = angle_between(n1, n2);
    if face_angle > delimit.angle_face_threshold {
        return None;
    }
    // Corner angles of the quad.
    let mut shape_error = 0.0f32;
    let mut max_deviation = 0.0f32;
    for i in 0..4 {
        let co = mesh.verts[quad[i]];
        let prev = mesh.verts[quad[(i + 3) % 4]];
        let next = mesh.verts[quad[(i + 1) % 4]];
        let angle = angle_between(sub(prev, co), sub(next, co));
        let deviation = (angle - std::f32::consts::FRAC_PI_2).abs();
        max_deviation = max_deviation.max(deviation);
        shape_error += deviation * deviation;
    }
    if max_deviation > delimit.angle_shape_threshold {
        return None;
    }
    // Convexity: all corner cross products same sign vs quad normal.
    let quad_normal = normalize(cross(
        sub(mesh.verts[quad[1]], mesh.verts[quad[0]]),
        sub(mesh.verts[quad[3]], mesh.verts[quad[0]])));
    for i in 0..4 {
        let co = mesh.verts[quad[i]];
        let prev = mesh.verts[quad[(i + 3) % 4]];
        let next = mesh.verts[quad[(i + 1) % 4]];
        let c = cross(sub(co, prev), sub(next, co));
        if dot(c, quad_normal) < -1e-6 {
            return None; // concave quad
        }
    }
    Some(face_angle * 2.0 + shape_error.sqrt())
}

/// Alignment bonus: merges whose new quad edges line up with neighbouring
/// quad edges are preferred, scaled by `topology_influence`.
fn compute_alignment(mesh: &Mesh, quad: [usize; 4], input: &HashSet<usize>) -> f32 {
    let mut alignment = 0.0f32;
    let mut count = 0;
    for i in 0..4 {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let dir = normalize(sub(mesh.verts[b], mesh.verts[a]));
        // Neighbour faces across this edge that are already quads.
        for (fi, f) in mesh.faces.iter().enumerate() {
            if !f.alive || input.contains(&fi) || f.verts.len() != 4 { continue; }
            if (0..4).any(|j| {
                let (x, y) = (f.verts[j], f.verts[(j + 1) % 4]);
                (x == a && y == b) || (x == b && y == a)
            }) {
                // Opposite edge direction of neighbour quad.
                let j = (0..4).find(|&j| f.verts[j] == a || f.verts[j] == b).unwrap_or(0);
                let opp_dir = normalize(sub(
                    mesh.verts[f.verts[(j + 2) % 4]],
                    mesh.verts[f.verts[(j + 1) % 4]]));
                alignment += dot(dir, opp_dir).abs();
                count += 1;
            }
        }
    }
    if count > 0 { alignment / count as f32 } else { 0.0 }
}

#[derive(Clone, Copy, PartialEq)]
struct Candidate {
    error: f32,
    f1: usize,
    f2: usize,
    a: usize,
    b: usize,
    generation: u32,
}
impl Eq for Candidate {}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is max-heap; invert for lowest error first.
        other.error.partial_cmp(&self.error).unwrap_or(Ordering::Equal)
    }
}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Slots: `faces`, `cmp_seam/sharp/materials/uvs/vcols`,
/// `angle_face_threshold`, `angle_shape_threshold`,
/// `topology_influence`, `deselect_joined`, `merge_limit`.
#[derive(Clone, Debug)]
pub struct JoinTrianglesParams {
    pub faces: Vec<usize>,
    pub delimit: DelimitData,
    pub topology_influence: f32,
    pub deselect_joined: bool,
    /// -1 = unlimited (upstream slot is limit+1; converted by caller).
    pub merge_limit: i32,
}

/// `bmo_join_triangles_exec`; returns `faces.out` (created quads).
pub fn join_triangles_exec(mesh: &mut Mesh, params: &JoinTrianglesParams) -> Vec<usize> {
    let input: HashSet<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive
            && mesh.faces[f].verts.len() == 3)
        .collect();
    if input.len() < 2 { return Vec::new(); }

    let mut generation: HashMap<usize, u32> = HashMap::new();
    let mut heap: BinaryHeap<Candidate> = BinaryHeap::new();

    let mut push_candidates = |mesh: &Mesh, heap: &mut BinaryHeap<Candidate>,
                               generation: &HashMap<usize, u32>,
                               focus: Option<&HashSet<usize>>| {
        // Map undirected edge -> input triangle users.
        let mut edge_users: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for &fi in &input {
            if !mesh.faces[fi].alive { continue; }
            let ring = &mesh.faces[fi].verts;
            for i in 0..3 {
                let (a, b) = (ring[i], ring[(i + 1) % 3]);
                edge_users.entry((a.min(b), a.max(b))).or_default().push(fi);
            }
        }
        for ((a, b), users) in edge_users {
            if users.len() != 2 { continue; }
            let (f1, f2) = (users[0], users[1]);
            if let Some(focus) = focus {
                if !focus.contains(&f1) && !focus.contains(&f2) { continue; }
            }
            if edge_is_delimit(mesh, f1, f2, a, b, &params.delimit) { continue; }
            let Some(quad) = edge_to_quad_verts(mesh, f1, f2, a, b) else { continue };
            let Some(mut error) = quad_calc_error(mesh, quad, f1, f2, &params.delimit)
            else { continue };
            if params.topology_influence > 0.0 {
                let alignment = compute_alignment(mesh, quad, &input);
                error -= params.topology_influence * alignment * 0.1;
            }
            heap.push(Candidate {
                error, f1, f2, a, b,
                generation: generation.get(&f1).copied().unwrap_or(0)
                    + generation.get(&f2).copied().unwrap_or(0),
            });
        }
    };
    push_candidates(mesh, &mut heap, &generation, None);

    let mut faces_out = Vec::new();
    let mut merges = 0i32;
    while let Some(cand) = heap.pop() {
        if params.merge_limit >= 0 && merges >= params.merge_limit { break; }
        let current_gen = generation.get(&cand.f1).copied().unwrap_or(0)
            + generation.get(&cand.f2).copied().unwrap_or(0);
        if cand.generation != current_gen { continue; }
        if !mesh.faces[cand.f1].alive || !mesh.faces[cand.f2].alive { continue; }
        let Some(quad) = edge_to_quad_verts(mesh, cand.f1, cand.f2, cand.a, cand.b)
        else { continue };

        // Join: new quad face, kill both triangles, kill shared edge.
        let (mat_nr, smooth, selected) = {
            let f = &mesh.faces[cand.f1];
            (f.mat_nr, f.smooth, f.selected && !params.deselect_joined)
        };
        // Loop data from whichever triangle owned each corner.
        let mut uvs = Vec::with_capacity(4);
        let mut colors = Vec::with_capacity(4);
        for &v in &quad {
            let mut found = ([0.0; 2], [0.0; 4]);
            for fi in [cand.f1, cand.f2] {
                let f = &mesh.faces[fi];
                if let Some(i) = f.verts.iter().position(|&x| x == v) {
                    found = (f.uvs.get(i).copied().unwrap_or([0.0; 2]),
                             f.colors.get(i).copied().unwrap_or([0.0; 4]));
                    break;
                }
            }
            uvs.push(found.0);
            colors.push(found.1);
        }
        mesh.faces[cand.f1].alive = false;
        mesh.faces[cand.f2].alive = false;
        if let Some(ei) = mesh.find_edge(cand.a, cand.b) {
            mesh.edges.remove(ei);
            if ei < mesh.edge_seam.len() { mesh.edge_seam.remove(ei); }
            if ei < mesh.edge_sharp.len() { mesh.edge_sharp.remove(ei); }
        }
        let nf = mesh.faces.len();
        mesh.faces.push(Face {
            verts: quad.to_vec(), uvs, colors, mat_nr, smooth,
            selected, alive: true,
        });
        faces_out.push(nf);
        merges += 1;

        // Reprioritise neighbours of the merged quad.
        *generation.entry(cand.f1).or_insert(0) += 1;
        *generation.entry(cand.f2).or_insert(0) += 1;
        let neighbours: HashSet<usize> = input.iter().copied()
            .filter(|&fi| mesh.faces[fi].alive)
            .filter(|&fi| mesh.faces[fi].verts.iter().any(|v| quad.contains(v)))
            .collect();
        push_candidates(mesh, &mut heap, &generation, Some(&neighbours));
    }
    faces_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid_tris(nx: usize, ny: usize) -> Mesh {
        let mut verts = Vec::new();
        for y in 0..=ny {
            for x in 0..=nx {
                verts.push([x as f32, y as f32, 0.0]);
            }
        }
        let idx = |x: usize, y: usize| y * (nx + 1) + x;
        let mut faces = Vec::new();
        for y in 0..ny {
            for x in 0..nx {
                for tri in [[idx(x, y), idx(x + 1, y), idx(x + 1, y + 1)],
                            [idx(x, y), idx(x + 1, y + 1), idx(x, y + 1)]] {
                    faces.push(Face {
                        verts: tri.to_vec(), uvs: vec![[0.0; 2]; 3],
                        colors: vec![[0.0; 4]; 3], mat_nr: 0, smooth: false,
                        selected: true, alive: true,
                    });
                }
            }
        }
        Mesh { verts, edges: vec![], edge_seam: vec![], edge_sharp: vec![], faces }
    }
    fn params(n: usize) -> JoinTrianglesParams {
        JoinTrianglesParams {
            faces: (0..n).collect(),
            delimit: DelimitData {
                angle_face_threshold: std::f32::consts::FRAC_PI_2,
                angle_shape_threshold: std::f32::consts::FRAC_PI_2,
                ..Default::default()
            },
            topology_influence: 0.0,
            deselect_joined: false,
            merge_limit: -1,
        }
    }
    #[test]
    fn joins_grid_into_quads() {
        let mut mesh = grid_tris(2, 2);
        let n = mesh.faces.len();
        let out = join_triangles_exec(&mut mesh, &params(n));
        assert_eq!(out.len(), 4);
        assert!(out.iter().all(|&f| mesh.faces[f].verts.len() == 4));
        assert_eq!(mesh.faces.iter().filter(|f| f.alive).count(), 4);
    }
    #[test]
    fn material_delimit_blocks_merge() {
        let mut mesh = grid_tris(1, 1);
        mesh.faces[1].mat_nr = 3;
        let mut p = params(2);
        p.delimit.do_material = true;
        assert!(join_triangles_exec(&mut mesh, &p).is_empty());
        let mut mesh = grid_tris(1, 1);
        mesh.faces[1].mat_nr = 3;
        assert_eq!(join_triangles_exec(&mut mesh, &params(2)).len(), 1);
    }
    #[test]
    fn merge_limit_and_deselect() {
        let mut mesh = grid_tris(2, 1);
        let n = mesh.faces.len();
        let mut p = params(n);
        p.merge_limit = 1;
        p.deselect_joined = true;
        let out = join_triangles_exec(&mut mesh, &p);
        assert_eq!(out.len(), 1);
        assert!(!mesh.faces[out[0]].selected);
    }
    #[test]
    fn folded_pair_rejected_by_face_angle() {
        // Two tris folded 90 degrees along shared edge.
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0],
                        [0.5, 1.0, 0.0], [0.5, 0.0, 1.0]],
            edges: vec![], edge_seam: vec![], edge_sharp: vec![],
            faces: vec![
                Face { verts: vec![0, 1, 2], uvs: vec![[0.0; 2]; 3],
                       colors: vec![[0.0; 4]; 3], mat_nr: 0, smooth: false,
                       selected: true, alive: true },
                Face { verts: vec![1, 0, 3], uvs: vec![[0.0; 2]; 3],
                       colors: vec![[0.0; 4]; 3], mat_nr: 0, smooth: false,
                       selected: true, alive: true },
            ],
        };
        let mut p = params(2);
        p.delimit.angle_face_threshold = 0.5;
        assert!(join_triangles_exec(&mut mesh, &p).is_empty());
    }
}
