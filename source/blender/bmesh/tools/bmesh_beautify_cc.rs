//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_beautify.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Beautify by rotating edges between triangles until no rotation improves
//! beauty. Ported: `EdRotState` visited-state sets per edge slot (prevents
//! eternal rotation loops), area method (project quad to dominant-axis 2D,
//! compare sum of area/perimeter of both triangle pairs, with upstream's
//! flipped/degenerate sign rules) and angle method (dihedral improvement),
//! heap ordered by cost with neighbour cost updates after each rotation.
//! Local indexed triangle mesh. Omissions: BMOperator flags output
//! (returned instead), loop/custom-data handling, DEBUG_TIME timing.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_beautify.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 399;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};

pub const VERT_RESTRICT_TAG: u16 = 1 << 0;
pub const EDGE_RESTRICT_DEGENERATE: u16 = 1 << 1;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub vert_tags: Vec<bool>,
    pub faces: Vec<[usize; 3]>,
}

fn key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
/// Unit normal of triangle, or `None` when degenerate (zero area).
fn normal_tri(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<[f32; 3]> {
    let n = cross(sub(b, a), sub(c, a));
    let l = len(n);
    if l == 0.0 { None } else { Some([n[0] / l, n[1] / l, n[2] / l]) }
}
fn angle_between(a: [f32; 3], b: [f32; 3]) -> f32 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}

/// Angle method: dihedral angle of the (1-3) state minus the (2-4) state;
/// `f32::MAX` if the new state is degenerate.
fn rotate_beauty_angle(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3], v4: [f32; 3]) -> f32 {
    let (Some(no_a), Some(no_b)) = (normal_tri(v2, v3, v4), normal_tri(v2, v4, v1)) else {
        return f32::MAX;
    };
    let angle_24 = angle_between(no_a, no_b);
    let (Some(no_a), Some(no_b)) = (normal_tri(v1, v2, v3), normal_tri(v1, v3, v4)) else {
        return f32::MAX;
    };
    angle_between(no_a, no_b) - angle_24
}

fn cross_tri_2d(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn len_2d(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
fn signum_ex(x: f32, eps: f32) -> i32 {
    if x > eps { 1 } else if x < -eps { -1 } else { 0 }
}

/// Area method on projected 2D quad (upstream polyfill rule): negative
/// when the (1-3) diagonal gives better area/perimeter than (2-4).
fn quad_rotate_calc_2d(
    v1: [f32; 2],
    v2: [f32; 2],
    v3: [f32; 2],
    v4: [f32; 2],
    lock_degenerate: bool,
) -> f32 {
    const EPS_ZERO_AREA: f32 = 1e-12;
    let area_234 = cross_tri_2d(v2, v3, v4);
    let area_241 = cross_tri_2d(v2, v4, v1);
    let area_123 = cross_tri_2d(v1, v2, v3);
    let area_134 = cross_tri_2d(v1, v3, v4);
    // Unusable new state: flipped or zero-area.
    if (area_123 >= 0.0) != (area_134 >= 0.0)
        || area_123.abs() <= EPS_ZERO_AREA
        || area_134.abs() <= EPS_ZERO_AREA
    {
        return f32::MAX;
    }
    // Unusable current state: always rotate, unless degenerate is locked.
    if (area_234 >= 0.0) != (area_241 >= 0.0) {
        return if lock_degenerate { f32::MAX } else { -f32::MAX };
    }
    if area_234.abs() <= EPS_ZERO_AREA || area_241.abs() <= EPS_ZERO_AREA {
        return -f32::MAX;
    }
    let (l12, l23, l34, l41) =
        (len_2d(v1, v2), len_2d(v2, v3), len_2d(v3, v4), len_2d(v4, v1));
    let (l13, l24) = (len_2d(v1, v3), len_2d(v2, v4));
    let fac_24 = area_234.abs() / (l23 + l34 + l24) + area_241.abs() / (l41 + l12 + l24);
    let fac_13 = area_123.abs() / (l12 + l23 + l13) + area_134.abs() / (l34 + l41 + l13);
    fac_24 - fac_13
}

/// Area method in 3D: project along the dominant axis of the summed face
/// normals, rejecting already-flipped input pairs.
fn rotate_beauty_area(
    v1: [f32; 3],
    v2: [f32; 3],
    v3: [f32; 3],
    v4: [f32; 3],
    lock_degenerate: bool,
) -> f32 {
    let no_a = cross(sub(v3, v2), sub(v4, v2));
    let no_b = cross(sub(v4, v2), sub(v1, v2));
    let no = [no_a[0] + no_b[0], no_a[1] + no_b[1], no_a[2] + no_b[2]];
    let no_scale = len(no);
    if no_scale == 0.0 {
        return f32::MAX;
    }
    let axis = (0..3).max_by(|&i, &j| no[i].abs().partial_cmp(&no[j].abs()).unwrap()).unwrap();
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    // Keep projection orientation consistent with the normal sign.
    let flip = if no[axis] < 0.0 { -1.0 } else { 1.0 };
    let proj = |v: [f32; 3]| [v[u], flip * v[w]];
    let (p1, p2, p3, p4) = (proj(v1), proj(v2), proj(v3), proj(v4));
    const EPS: f32 = 1e-5;
    if signum_ex(cross_tri_2d(p2, p3, p4) / no_scale, EPS)
        + signum_ex(cross_tri_2d(p2, p4, p1) / no_scale, EPS)
        == 0
    {
        return f32::MAX;
    }
    quad_rotate_calc_2d(p1, p2, p3, p4, lock_degenerate)
}

/// `BM_verts_calc_rotate_beauty`: triangles share edge (v2, v4); score
/// replacing it with (v1, v3). Tags are the caller's `vert_tags` values
/// for v1/v3 when `VERT_RESTRICT_TAG` is set.
pub fn verts_calc_rotate_beauty(
    v: [[f32; 3]; 4],
    tags: [bool; 2],
    flag: u16,
    method: i16,
) -> f32 {
    if flag & VERT_RESTRICT_TAG != 0 && tags[0] == tags[1] {
        return f32::MAX;
    }
    if v[0] == v[2] {
        return f32::MAX;
    }
    if method == 0 {
        rotate_beauty_area(v[0], v[1], v[2], v[3], flag & EDGE_RESTRICT_DEGENERATE != 0)
    } else {
        rotate_beauty_angle(v[0], v[1], v[2], v[3])
    }
}

/// Quad corners around edge `e` in beautify order (v1, v2, v3, v4) plus
/// the two face indices, when `e` is manifold between two triangles.
fn quad_around(mesh: &Mesh, e: (usize, usize)) -> Option<([usize; 4], [usize; 2])> {
    let faces: Vec<usize> = mesh
        .faces
        .iter()
        .enumerate()
        .filter(|(_, f)| (0..3).any(|i| key(f[i], f[(i + 1) % 3]) == key(e.0, e.1)))
        .map(|(i, _)| i)
        .collect();
    if faces.len() != 2 {
        return None;
    }
    let opp = |fi: usize| *mesh.faces[fi].iter().find(|&&v| v != e.0 && v != e.1).unwrap();
    let (oa, ob) = (opp(faces[0]), opp(faces[1]));
    if oa == ob {
        return None;
    }
    // Orient: in face A, traverse e as (first -> second); then the quad
    // cycle is first, oa... beautify order needs diagonal (v2, v4) = e
    // with tris (v2, v3, v4) and (v2, v4, v1).
    let face_a = mesh.faces[faces[0]];
    let i = face_a.iter().position(|&v| v == e.0).unwrap();
    let (first, second) = if face_a[(i + 1) % 3] == e.1 { (e.0, e.1) } else { (e.1, e.0) };
    // Face A is (first, second, oa); set v2=second, v3=oa, v4=first, v1=ob
    // gives tris (second, oa, first) and (second, first, ob): same pair.
    Some(([ob, second, oa, first], [faces[0], faces[1]]))
}

fn edge_calc_rotate_beauty(mesh: &Mesh, e: (usize, usize), flag: u16, method: i16) -> f32 {
    match quad_around(mesh, e) {
        Some((q, _)) => {
            let tags = [
                mesh.vert_tags.get(q[0]).copied().unwrap_or(false),
                mesh.vert_tags.get(q[2]).copied().unwrap_or(false),
            ];
            verts_calc_rotate_beauty(
                [mesh.verts[q[0]], mesh.verts[q[1]], mesh.verts[q[2]], mesh.verts[q[3]]],
                tags,
                flag,
                method,
            )
        }
        None => f32::MAX,
    }
}

/// Rotation state: ordered edge pair + ordered opposite pair.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EdRotState {
    v_pair: (usize, usize),
    f_pair: (usize, usize),
}

fn erot_state(mesh: &Mesh, e: (usize, usize), alternate: bool) -> Option<EdRotState> {
    let (q, _) = quad_around(mesh, e)?;
    let (v_pair, f_pair) = (key(q[1], q[3]), key(q[0], q[2]));
    Some(if alternate {
        EdRotState { v_pair: f_pair, f_pair: v_pair }
    } else {
        EdRotState { v_pair, f_pair }
    })
}

#[derive(PartialEq)]
struct HeapEntry {
    cost: f32,
    slot: usize,
    edge: (usize, usize),
}
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
    }
}

/// `BM_mesh_beautify_fill`: rotate `edges` while beauty improves.
/// Returns (rotated edges, faces touched) for the caller's flag output.
pub fn mesh_beautify_fill(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    flag: u16,
    method: i16,
) -> (Vec<(usize, usize)>, Vec<usize>) {
    let mut edge_array: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| key(a, b)).collect();
    let mut state_sets: Vec<HashSet<EdRotState>> = vec![HashSet::new(); edge_array.len()];
    let mut heap = BinaryHeap::new();
    for (i, &e) in edge_array.iter().enumerate() {
        let cost = edge_calc_rotate_beauty(mesh, e, flag, method);
        if cost < 0.0 {
            heap.push(HeapEntry { cost, slot: i, edge: e });
        }
    }
    let mut rotated_out = Vec::new();
    let mut faces_out: Vec<usize> = Vec::new();
    while let Some(entry) = heap.pop() {
        let i = entry.slot;
        // Stale entry: slot's edge changed since queueing.
        if edge_array[i] != entry.edge {
            continue;
        }
        let Some((q, faces)) = quad_around(mesh, entry.edge) else { continue };
        // Flip diagonal (v2, v4) -> (v1, v3), preserving winding.
        mesh.faces[faces[0]] = [q[1], q[2], q[0]];
        mesh.faces[faces[1]] = [q[3], q[0], q[2]];
        let new_edge = key(q[0], q[2]);
        edge_array[i] = new_edge;
        if let Some(state) = erot_state(mesh, new_edge, false) {
            state_sets[i].insert(state);
        }
        rotated_out.push(new_edge);
        for fi in faces {
            if !faces_out.contains(&fi) {
                faces_out.push(fi);
            }
        }
        // Update costs of the four surrounding edges.
        let around = [
            key(q[1], q[2]),
            key(q[2], q[3]),
            key(q[3], q[0]),
            key(q[0], q[1]),
        ];
        for e in around {
            if let Some(slot) = edge_array.iter().position(|&x| x == e) {
                if let Some(alt) = erot_state(mesh, e, true) {
                    if state_sets[slot].contains(&alt) {
                        continue; // would revisit a previous state
                    }
                }
                let cost = edge_calc_rotate_beauty(mesh, e, flag, method);
                if cost < 0.0 {
                    heap.push(HeapEntry { cost, slot, edge: e });
                }
            }
        }
    }
    (rotated_out, faces_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skinny_quad_flips_to_better_diagonal() {
        // Long thin quad: diagonal (0,2) makes skinny tris; (1,3) is short.
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [10.0, 1.0, 0.0], [11.0, 0.0, 0.0], [1.0, -1.0, 0.0]],
            vert_tags: vec![false; 4],
            faces: vec![[0, 1, 2], [0, 2, 3]],
        };
        let (rotated, _) = mesh_beautify_fill(&mut mesh, &[(0, 2)], 0, 0);
        assert_eq!(rotated, vec![(1, 3)]);
    }

    #[test]
    fn square_is_already_beautiful() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            vert_tags: vec![false; 4],
            faces: vec![[0, 1, 2], [0, 2, 3]],
        };
        let (rotated, _) = mesh_beautify_fill(&mut mesh, &[(0, 2)], 0, 0);
        assert!(rotated.is_empty());
    }

    #[test]
    fn angle_method_flat_quad_no_gain() {
        let v = [[0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0]];
        assert!(verts_calc_rotate_beauty(v, [false, false], 0, 1).abs() < 1e-6);
    }
}
