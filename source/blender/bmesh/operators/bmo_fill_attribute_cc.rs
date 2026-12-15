//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_fill_attribute.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Fill in geometry with attributes of adjacent data: tagged faces flood-
//! fill from untagged neighbours — each tagged face adjacent to an
//! untagged one copies its face/loop attributes (`use_data`) and flips
//! winding if the shared edge runs the same direction (`use_normals`),
//! then untags, letting the fill propagate layer by layer. Tagged faces
//! never reached are reported in `faces_fail.out`.
//! Omissions: real CustomData layers (modelled here as material, smooth
//! flag, and per-loop UVs copied by shared-vertex matching, which is what
//! `BM_face_copy_shared` does per loop) and slot plumbing.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_fill_attribute.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashSet, VecDeque};
pub type Vec3 = [f32; 3];

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    /// Per-loop UV, parallel to `verts`.
    pub uvs: Vec<[f32; 2]>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub faces: Vec<Face>,
}

/// One radial neighbour across edge (a,b) of face `fi`:
/// (other face, same_direction).
fn radial_neighbours(mesh: &Mesh, fi: usize) -> Vec<(usize, usize, bool)> {
    // Returns (edge_start_vert, other_face, same_direction).
    let f = &mesh.faces[fi];
    let mut result = Vec::new();
    for i in 0..f.verts.len() {
        let (a, b) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
        for (gi, g) in mesh.faces.iter().enumerate() {
            if gi == fi || !g.alive { continue; }
            for j in 0..g.verts.len() {
                let (x, y) = (g.verts[j], g.verts[(j + 1) % g.verts.len()]);
                if x == b && y == a { result.push((a, gi, false)); }
                else if x == a && y == b { result.push((a, gi, true)); }
            }
        }
    }
    result
}

/// `bm_loop_is_all_radial_tag`: every face around this edge is tagged.
fn edge_all_radial_tagged(mesh: &Mesh, fi: usize, edge_start: usize,
                          tagged: &HashSet<usize>) -> bool {
    radial_neighbours(mesh, fi).iter()
        .filter(|&&(a, _, _)| a == edge_start)
        .all(|&(_, gi, _)| tagged.contains(&gi))
}

/// `bm_face_copy_shared_all`: copy from the first untagged radial
/// neighbour across the seeding edge.
fn face_copy_shared_all(mesh: &mut Mesh, fi: usize, edge_start: usize,
                        tagged: &HashSet<usize>, use_normals: bool, use_data: bool) {
    let Some(&(_, gi, same_dir)) = radial_neighbours(mesh, fi).iter()
        .find(|&&(a, gi, _)| a == edge_start && !tagged.contains(&gi))
    else { return };
    if use_data {
        mesh.faces[fi].mat_nr = mesh.faces[gi].mat_nr;
        mesh.faces[fi].smooth = mesh.faces[gi].smooth;
        // Loop data: for each loop vert, copy UV from a loop of any
        // untagged face sharing that vert (BM_face_copy_shared).
        let ring = mesh.faces[fi].verts.clone();
        for (i, &v) in ring.iter().enumerate() {
            'search: for (hi, h) in mesh.faces.iter().enumerate() {
                if hi == fi || !h.alive || tagged.contains(&hi) { continue; }
                if let Some(j) = h.verts.iter().position(|&w| w == v) {
                    if let Some(uv) = h.uvs.get(j).copied() {
                        if i < mesh.faces[fi].uvs.len() {
                            mesh.faces[fi].uvs[i] = uv;
                        }
                    }
                    break 'search;
                }
            }
        }
    }
    if use_normals && same_dir {
        // Same edge direction in both faces => winding disagrees; flip.
        // UVs travel with their verts.
        mesh.faces[fi].verts.reverse();
        mesh.faces[fi].uvs.reverse();
    }
}

/// `bmesh_face_attribute_fill`: layered flood fill. Returns count filled.
fn face_attribute_fill(mesh: &mut Mesh, tagged: &mut HashSet<usize>,
                       use_normals: bool, use_data: bool) -> usize {
    // Seed queue: (face, edge_start) where some radial neighbour untagged.
    let mut queue_prev: VecDeque<(usize, usize)> = VecDeque::new();
    let mut queue_next: VecDeque<(usize, usize)> = VecDeque::new();
    for &fi in tagged.iter() {
        let ring = mesh.faces[fi].verts.clone();
        for &a in &ring {
            if !edge_all_radial_tagged(mesh, fi, a, tagged)
                && radial_neighbours(mesh, fi).iter().any(|&(x, _, _)| x == a)
            {
                queue_prev.push_back((fi, a));
            }
        }
    }
    let mut face_tot = 0;
    while !queue_prev.is_empty() {
        while let Some((fi, edge_start)) = queue_prev.pop_front() {
            if !tagged.contains(&fi) { continue; }
            tagged.remove(&fi);
            // Enqueue tagged radial neighbours for the next layer
            // (before flipping, matching upstream ordering note).
            for (_, gi, _) in radial_neighbours(mesh, fi) {
                if tagged.contains(&gi) {
                    // Seed edge: the shared edge as seen from gi.
                    let ring = mesh.faces[gi].verts.clone();
                    for i in 0..ring.len() {
                        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                        let mine = &mesh.faces[fi].verts;
                        let shared = (0..mine.len()).any(|j| {
                            let (x, y) = (mine[j], mine[(j + 1) % mine.len()]);
                            (x == a && y == b) || (x == b && y == a)
                        });
                        if shared { queue_next.push_back((gi, a)); break; }
                    }
                }
            }
            face_copy_shared_all(mesh, fi, edge_start, tagged, use_normals, use_data);
            face_tot += 1;
        }
        std::mem::swap(&mut queue_prev, &mut queue_next);
    }
    face_tot
}

/// Slots: `faces`, `use_normals`, `use_data`. Out: `faces_fail.out`.
#[derive(Clone, Debug)]
pub struct FaceAttributeFillParams {
    pub faces: Vec<usize>,
    pub use_normals: bool,
    pub use_data: bool,
}

/// `bmo_face_attribute_fill_exec`; returns `faces_fail.out`.
pub fn face_attribute_fill_exec(mesh: &mut Mesh,
                                params: &FaceAttributeFillParams) -> Vec<usize> {
    let mut tagged: HashSet<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive).collect();
    let input_len = params.faces.len();
    let filled = face_attribute_fill(mesh, &mut tagged, params.use_normals, params.use_data);
    if filled != input_len {
        let mut fail: Vec<usize> = tagged.into_iter().collect();
        fail.sort_unstable();
        fail
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip() -> Mesh {
        // Three quads in a row; middle+right are "new" (tagged).
        let verts = (0..8).map(|i| [(i % 4) as f32, (i / 4) as f32, 0.0]).collect();
        let mk = |verts: Vec<usize>, mat_nr: i16| Face {
            uvs: verts.iter().map(|&v| [v as f32, 0.0]).collect(),
            verts, mat_nr, smooth: mat_nr == 9, alive: true,
        };
        Mesh { verts, faces: vec![
            mk(vec![0, 1, 5, 4], 9),
            mk(vec![1, 2, 6, 5], 0),
            mk(vec![2, 3, 7, 6], 0),
            // Isolated tagged face: must fail.
            mk(vec![0, 3, 7, 4], 0),
        ] }
    }
    #[test]
    fn flood_fill_propagates_attributes() {
        let mut mesh = strip();
        // Remove the isolated face from this scenario by killing it and
        // not tagging it.
        mesh.faces[3].alive = false;
        let fail = face_attribute_fill_exec(&mut mesh, &FaceAttributeFillParams {
            faces: vec![1, 2], use_normals: true, use_data: true,
        });
        assert!(fail.is_empty());
        assert_eq!(mesh.faces[1].mat_nr, 9);
        assert_eq!(mesh.faces[2].mat_nr, 9);
        assert!(mesh.faces[2].smooth);
    }
    #[test]
    fn unreachable_face_reported() {
        let mut mesh = strip();
        // Face 3 shares edges with faces 0..2 though; tag only it and
        // kill neighbours to isolate it.
        mesh.faces[0].alive = false;
        mesh.faces[1].alive = false;
        mesh.faces[2].alive = false;
        let fail = face_attribute_fill_exec(&mut mesh, &FaceAttributeFillParams {
            faces: vec![3], use_normals: true, use_data: true,
        });
        assert_eq!(fail, vec![3]);
    }
    #[test]
    fn winding_flip_when_same_direction() {
        let mut mesh = strip();
        mesh.faces[3].alive = false;
        mesh.faces[1].verts.reverse(); // now shares edge 1-5 same direction as face 0? face0 has 5->4,1->5; reversed face1: 5,6,2,1 has 5->6,1->5? edge 5-1 reversed...
        let fail = face_attribute_fill_exec(&mut mesh, &FaceAttributeFillParams {
            faces: vec![1], use_normals: true, use_data: false,
        });
        assert!(fail.is_empty());
        // After fill, shared edge must run opposite in the two faces.
        let has = |f: &Face, a: usize, b: usize| (0..f.verts.len())
            .any(|i| f.verts[i] == a && f.verts[(i + 1) % f.verts.len()] == b);
        assert!(has(&mesh.faces[0], 1, 5));
        assert!(has(&mesh.faces[1], 5, 1));
    }
}
