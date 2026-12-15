//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_symmetrize.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Upstream pipeline: bisect_plane (clear_outer, snap center) -> duplicate
//! -> scale by -1 on the axis -> reverse_faces -> weld cut verts. Here the
//! same pipeline runs on a local indexed mesh: faces are clipped to the
//! kept half-space (Sutherland-Hodgman against the axis plane, vertices
//! within `dist` snapped onto it), the clipped mesh is mirrored with
//! reversed winding, and mirrored cut vertices weld onto the originals.
//! `direction` 0..2 keeps the negative side of X/Y/Z (plane normal +axis,
//! outer cleared), 3..5 keeps the positive side, matching upstream
//! `axis = direction % 3`, `plane_no[axis] = direction > 2 ? -1 : 1`.
//! Omissions: BMOperator slot plumbing, shape keys, custom-data mirroring,
//! exact bisect edge/face splitting attributes.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_symmetrize.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 104;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

/// Clip one polygon to `sign * co[axis] <= dist` (kept side), snapping
/// near-plane vertices onto the plane. Returns clipped positions.
fn clip_face(
    mesh: &Mesh,
    face: &[usize],
    axis: usize,
    sign: f32,
    dist: f32,
) -> Vec<[f32; 3]> {
    let signed = |co: [f32; 3]| sign * co[axis];
    let mut out: Vec<[f32; 3]> = Vec::new();
    for i in 0..face.len() {
        let cur = mesh.verts[face[i]];
        let prev = mesh.verts[face[(i + face.len() - 1) % face.len()]];
        let (dc, dp) = (signed(cur), signed(prev));
        let (in_cur, in_prev) = (dc <= dist, dp <= dist);
        if in_cur != in_prev {
            let t = (dist - dp) / (dc - dp);
            let mut hit = [0.0; 3];
            for k in 0..3 {
                hit[k] = prev[k] + (cur[k] - prev[k]) * t;
            }
            hit[axis] = sign * dist;
            out.push(hit);
        }
        if in_cur {
            let mut co = cur;
            if dc.abs() <= dist {
                co[axis] = 0.0; // use_snap_center
            }
            out.push(co);
        }
    }
    // Drop consecutive duplicates introduced by snapping.
    out.dedup_by(|a, b| a == b);
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// `bmo_symmetrize_exec` equivalent. Returns indices of all output faces.
pub fn symmetrize(mesh: &mut Mesh, direction: i32, dist: f32) -> Vec<usize> {
    let axis = (direction.rem_euclid(6) % 3) as usize;
    let sign = if direction > 2 { -1.0 } else { 1.0 };

    // Bisect: clip every face to the kept half, re-indexing by position
    // so shared corners stay shared.
    let mut kept = Mesh::default();
    let mut index_of: HashMap<[u32; 3], usize> = HashMap::new();
    let mut intern = |kept: &mut Mesh, co: [f32; 3]| -> usize {
        let key = co.map(|c| (c + 0.0).to_bits());
        if let Some(&i) = index_of.get(&key) {
            return i;
        }
        kept.verts.push(co);
        let i = kept.verts.len() - 1;
        index_of.insert(key, i);
        i
    };
    for face in &mesh.faces {
        let clipped = clip_face(mesh, face, axis, sign, dist);
        if clipped.len() >= 3 {
            let idx: Vec<usize> = clipped.iter().map(|&co| intern(&mut kept, co)).collect();
            if idx.iter().collect::<std::collections::HashSet<_>>().len() == idx.len() {
                kept.faces.push(idx);
            }
        }
    }

    // Duplicate + scale(-1 on axis) + reverse faces, welding cut verts
    // (those on the plane) onto their originals.
    let base = kept.verts.len();
    let mut mirror_of = vec![usize::MAX; base];
    for i in 0..base {
        let co = kept.verts[i];
        if co[axis].abs() <= dist.max(1e-6) {
            mirror_of[i] = i; // weld target
        } else {
            let mut mirrored = co;
            mirrored[axis] = -mirrored[axis];
            kept.verts.push(mirrored);
            mirror_of[i] = kept.verts.len() - 1;
        }
    }
    let orig_faces = kept.faces.clone();
    for face in orig_faces {
        let mut mirrored: Vec<usize> = face.iter().map(|&v| mirror_of[v]).collect();
        mirrored.reverse();
        if mirrored.iter().collect::<std::collections::HashSet<_>>().len() == mirrored.len() {
            kept.faces.push(mirrored);
        }
    }

    *mesh = kept;
    (0..mesh.faces.len()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube() -> Mesh {
        let verts = vec![
            [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
        ];
        let faces = vec![
            vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
            vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7],
        ];
        Mesh { verts, faces }
    }

    #[test]
    fn symmetrize_x_keeps_symmetric_cube() {
        let mut mesh = cube();
        symmetrize(&mut mesh, 0, 0.0001);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for v in &mesh.verts {
            lo = lo.min(v[0]);
            hi = hi.max(v[0]);
        }
        assert!((lo + 1.0).abs() < 1e-5 && (hi - 1.0).abs() < 1e-5);
        assert!(mesh.faces.len() >= 6);
        // Welded: no duplicate positions remain.
        let mut seen = std::collections::HashSet::new();
        for v in &mesh.verts {
            assert!(seen.insert(v.map(|c| c.to_bits())));
        }
    }

    #[test]
    fn direction_selects_side() {
        // Asymmetric box x in [-2, 1]: direction 0 keeps -x half, mirrored
        // result spans [-2, 2]; direction 3 keeps +x half -> [-1, 1].
        let mut mesh = cube();
        for v in &mut mesh.verts {
            v[0] = if v[0] < 0.0 { -2.0 } else { 1.0 };
        }
        let mut a = mesh.clone();
        symmetrize(&mut a, 0, 0.0001);
        assert!(a.verts.iter().any(|v| (v[0] - 2.0).abs() < 1e-5));
        symmetrize(&mut mesh, 3, 0.0001);
        assert!(mesh.verts.iter().all(|v| v[0].abs() <= 1.0 + 1e-5));
    }
}
